// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The Scene handle the player drives, second half — the replay drains, the echo drops, the settle and the socket wake.

use super::*;

impl Scene {
    /// Take the pending play-mode pointer replays (the pass-through
    /// lane). Under the deferral law the queue only ever holds
    /// CLOSED gestures (press, motions, the closing release), so
    /// the player drains each one whole — on the schedule
    /// `overlay::pass_through` builds for it.
    pub fn take_pointer_replays(&mut self) -> Vec<PointerReplay> {
        std::mem::take(&mut self.state.pointer_replays)
    }

    /// True while a closed gesture waits in the replay queue. The
    /// player asks before it takes: the quiet lane (a held bubble
    /// key) leaves the queue standing (night-cybergym-18).
    pub fn has_pointer_replays(&self) -> bool {
        !self.state.pointer_replays.is_empty()
    }

    /// Drop every queued gesture — the quiet lane's patience ran out.
    /// Returns how many events left the queue.
    pub fn drop_pointer_replays(&mut self) -> usize {
        let dropped = self.state.pointer_replays.len();
        self.state.pointer_replays.clear();
        dropped
    }

    /// Empty the input region for a replay press (the synthetic
    /// gesture must fall through to the app below). The commit this
    /// writes is BUFFERED until a flush; the player rides
    /// [`Scene::sync_region`] right after, so the compositor applies
    /// the empty region before the synthetic press exists.
    pub fn begin_pass_through(&mut self) -> Result<(), BubbleError> {
        if self.state.pass_through {
            return Ok(());
        }
        self.state.pass_through = true;
        self.state.apply_input_region()
    }

    /// End the pass-through window: the rings (or the edit boxes)
    /// come back. The player rides this BEFORE the synthetic release
    /// (night-cybergym-18): the app below holds the implicit grab
    /// until the release lands, and the release is what hands the
    /// pointer focus back to the ring — the finger cursor returns
    /// with no synthetic motion. Ride [`Scene::sync_region`] after
    /// it, so the restored region is applied before the release.
    pub fn end_pass_through(&mut self) -> Result<(), BubbleError> {
        if !self.state.pass_through {
            return Ok(());
        }
        self.state.pass_through = false;
        self.state.apply_input_region()
    }

    /// Wait until the compositor APPLIED the region the last commit
    /// wrote (night-cybergym-18): a `wl_display.sync` roundtrip. The
    /// compositor answers the sync only after it processed every
    /// request that preceded it, so the roundtrip returning IS the
    /// proof the region stands. Every event the compositor sent on
    /// the way is dispatched here too — through the scene's own
    /// handlers, while the window flag still reads what the player
    /// last set — so an echo that arrives inside the window meets
    /// the echo law with the law armed.
    pub fn sync_region(&mut self) -> Result<usize, BubbleError> {
        let dispatched = self.queue.roundtrip(&mut self.state).map_err(|e| {
            self.state.closed = true;
            BubbleError::Disconnected(e.to_string())
        })?;
        self.conn.flush().map_err(|e| {
            self.state.closed = true;
            BubbleError::Disconnected(e.to_string())
        })?;
        Ok(dispatched)
    }

    /// Open the echo window around a synthetic press: the stamp is
    /// the kernel-clock millisecond read just before the write
    /// (night-cybergym-18, the echo identity).
    pub fn note_echo_press(&mut self, press_ms: u32) {
        self.state.echo_window = Some(pass_through::echo_window_opens(press_ms));
    }

    /// Close the echo window's far edge past a synthetic release.
    pub fn note_echo_release(&mut self, release_ms: u32) {
        if let Some(window) = self.state.echo_window {
            self.state.echo_window = Some(pass_through::echo_window_closes(window, release_ms));
        }
    }

    /// True while the compositor's pointer stands exactly where a
    /// gesture pressed (night-cybergym-18): the replay's press lands
    /// in place only then — a pointer that moved on (the gesture
    /// waited on a quiet lane) or left the ring gets the aim.
    pub fn pointer_stands_at(&self, x: i32, y: i32) -> bool {
        self.state.pointer == Some((f64::from(x), f64::from(y)))
    }

    /// Take the echo ledger: how many presses the two echo nets
    /// dropped since the last read (the verbose lane's own line).
    pub fn take_echo_drops(&mut self) -> u64 {
        std::mem::take(&mut self.state.echo_drops)
    }

    /// The parked console's config write, handed to the player —
    /// exactly the drops queue's shape (night-masterzen-3). A
    /// console drop is one save.
    pub fn take_console_drop(&mut self) -> Option<(i32, i32)> {
        self.state.console_drop.take()
    }

    /// The parked oQs-control window's config write (night-cybergym-3,
    /// the drag-by-header law): the same lane a console drop rides —
    /// one park, one save, one banner.
    pub fn take_window_drop(&mut self) -> Option<(i32, i32)> {
        self.state.window_drop.take()
    }

    /// Settle a carry without dropping it elsewhere: the carried
    /// bubble parks exactly where it stands and its place joins the
    /// drops queue (the edit-exit settle lane — the owner's save law).
    /// The selection clears with it: a new edit session starts
    /// unselected.
    pub fn settle_carry(&mut self) {
        if let Some(carry) = self.state.carry.take() {
            if let Some(bubble) = self.state.bubbles.iter().find(|b| b.key == carry.key) {
                self.state.drops.push((bubble.key, bubble.x, bubble.y));
            }
            if self.state.apply_input_region().is_err() {
                self.state.closed = true;
            }
            if self.state.repaint().is_err() {
                self.state.closed = true;
            }
        }
        self.state.selected = None;
    }

    /// The rebind lane's write (night-cybergym-3 shape): the bubble
    /// keyed `from` becomes keyed `to` with the named inject — the
    /// same box, the new key's glyph and, for the arrow lane, the
    /// arrow's own real function. The config already refused the
    /// collision; this half only follows it. The carry and the
    /// selection follow the rekey (a carried or selected bubble
    /// rebinds in place — the owner's flow).
    pub fn rebind_bubble(
        &mut self,
        from: crate::keys::Key,
        to: crate::keys::Key,
        inject: crate::config::BubbleInject,
    ) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        if let Some(bubble) = self.state.bubbles.iter_mut().find(|b| b.key == from) {
            bubble.key = to;
            bubble.inject = inject;
        }
        if let Some(carry) = &mut self.state.carry
            && carry.key == from
        {
            carry.key = to;
        }
        if self.state.selected == Some(from) {
            self.state.selected = Some(to);
        }
        self.state.repaint()?;
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// Take the completed carries since the last call — the edit lane's
    /// output, the persistence contract.
    pub fn take_drops(&mut self) -> Drops {
        std::mem::take(&mut self.state.drops)
    }

    /// The del pill's drained key (the deferred lanes gone live):
    /// the player's config write — the bubble already left the
    /// live scene (the click removed it); the file follows here.
    pub fn take_deleted_bubble(&mut self) -> Option<crate::keys::Key> {
        self.state.deleted_bubble.take()
    }

    /// The browser's loaded layout (the deferred lanes gone live):
    /// the named session's bubbles — the live scene already swapped;
    /// the player writes them into the bubble config (zenictra.toml,
    /// the atomic writer) so the next `on` boots the loaded setup.
    pub fn take_loaded_layout(&mut self) -> Option<Vec<crate::config::Bubble>> {
        self.state.loaded_layout.take()
    }

    /// The loaded session's name (night-cybergym-12): paired with
    /// [`Self::take_loaded_layout`] — the banner that prints the load
    /// names the session it loaded.
    pub fn take_loaded_name(&mut self) -> Option<String> {
        self.state.loaded_name.take()
    }

    /// The window's layout edit (night-masterzen-3): the whole live
    /// layout after an add-bubble, a del-bubble, or a save-setup —
    /// the live scene already carries it; the player writes it into
    /// the bubble config so the next `on` boots the edited setup
    /// (the same lane a session load rides, its own name).
    pub fn take_layout_edit(&mut self) -> Option<Vec<crate::config::Bubble>> {
        self.state.layout_edit.take()
    }

    /// Spawn a NEW bubble (the add lane, the owner's ask: "user can
    /// add upto 50 key"): the key lands at [`spawn_position`]'s
    /// place (the center, cascading past collisions, clamped). The
    /// scene's live list takes it (the repaint and the input
    /// region follow); the CALLER adds the config's row (the
    /// player's lane) so the two lists never drift.
    pub fn spawn_bubble(&mut self, key: crate::keys::Key) -> Result<(i32, i32), BubbleError> {
        let size = self.state.style.size;
        let (x, y) = spawn_position(
            &self.state.bubbles,
            self.state.width,
            self.state.height,
            size,
        );
        // The key's own default (night-cybergym-3): an arrow key
        // spawns the arrow button — key and inject the arrow; a
        // character key spawns a pointer bubble.
        self.state.bubbles.push(crate::config::Bubble {
            key,
            x,
            y,
            inject: crate::config::default_inject_for(key),
        });
        if self.state.apply_input_region().is_err() {
            self.state.closed = true;
        }
        self.state.repaint()?;
        Ok((x, y))
    }

    /// Replace the whole live layout (night-cybermaster-5, the
    /// pristine pad's lane): the scene's list becomes the caller's
    /// and the input region and the pixels follow at once — the
    /// same tail `spawn_bubble` rides. The caller keeps the config's
    /// own copy (the two lists never drift).
    pub fn replace_layout(
        &mut self,
        layout: Vec<crate::config::Bubble>,
    ) -> Result<(), BubbleError> {
        self.state.bubbles = layout;
        if self.state.apply_input_region().is_err() {
            self.state.closed = true;
        }
        self.state.repaint()
    }

    /// Hide the whole scene: the buffer detaches and the surface
    /// presents nothing (the M0 spike's hide phase, the diagnostic
    /// lane's eyes-off mode). `set_hidden(false)` repaints.
    pub fn set_hidden(&mut self, hidden: bool) -> Result<(), BubbleError> {
        if self.state.closed {
            return Err(BubbleError::Closed);
        }
        if self.state.hidden == hidden {
            return Ok(());
        }
        self.state.hidden = hidden;
        if hidden {
            self.state.surface.attach(None, 0, 0);
            self.state.surface.commit();
            self.conn
                .flush()
                .map_err(|e| BubbleError::Disconnected(e.to_string()))
        } else {
            self.state.repaint()?;
            self.conn
                .flush()
                .map_err(|e| BubbleError::Disconnected(e.to_string()))
        }
    }

    /// True when the compositor closed the surface (or the
    /// connection died) — the caller's shutdown verdict.
    pub fn is_closed(&self) -> bool {
        self.state.closed
    }

    /// The compositor connection's socket — for callers that poll
    /// [this fd, their own fds] in one loop.
    pub fn socket_fd(&self) -> BorrowedFd<'_> {
        let raw = self
            .conn
            .prepare_read()
            .expect("the single-threaded queue always prepares")
            .connection_fd()
            .as_raw_fd();
        // SAFETY: the raw fd is the connection's socket, owned by
        // self.conn, which outlives the returned borrow (the borrow
        // is tied to &self).
        unsafe { BorrowedFd::borrow_raw(raw) }
    }

    /// Flush pending requests to the compositor.
    pub fn flush(&self) -> Result<(), BubbleError> {
        self.conn
            .flush()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))
    }

    /// Run the handlers for events already read into the queue.
    ///
    /// The flush law: a dispatched handler may queue requests of its
    /// own — the seat's `get_pointer` when a pointer capability is
    /// announced mid-session, a pointer handler's repaint commits —
    /// and the client backend buffers every request until an
    /// explicit flush (a full out-buffer is the only other thing
    /// that empties it). Without this flush, the `get_pointer` for a
    /// pointer that appears after startup (a headless seat's virtual
    /// pointer; a USB mouse plugged in mid-session) never reaches
    /// the compositor, so the compositor has no wl_pointer to
    /// deliver to and every pointer event dies unread — the proof
    /// seat's press row, red since night-masterclass-2 while the
    /// owner's desktop worked (its seat owns a pointer from boot, so
    /// the bind rides the startup roundtrip). And on a live desktop
    /// the pointer-driven repaints (the selection ring, the carry's
    /// follow) froze in the buffer until it filled — the carried
    /// bubble sticking at its home through a whole drag, the exact
    /// "stuck in place" the owner reported.
    pub fn dispatch_pending(&mut self) -> Result<usize, BubbleError> {
        let dispatched = self.queue.dispatch_pending(&mut self.state).map_err(|e| {
            self.state.closed = true;
            BubbleError::Disconnected(e.to_string())
        })?;
        self.conn.flush().map_err(|e| {
            self.state.closed = true;
            BubbleError::Disconnected(e.to_string())
        })?;
        Ok(dispatched)
    }

    /// Read compositor events from the socket and dispatch them (one
    /// batch — call from a poll wake on [`Self::socket_fd`]).
    pub fn read_socket(&mut self) -> Result<usize, BubbleError> {
        let Some(guard) = self.conn.prepare_read() else {
            // Another thread is mid-read; our batch arrives with its
            // dispatch.
            return Ok(0);
        };
        guard
            .read()
            .map_err(|e| BubbleError::Disconnected(e.to_string()))?;
        self.dispatch_pending()
    }
}
