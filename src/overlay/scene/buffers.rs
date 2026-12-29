// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//! The buffer slots — the release-synced draw's acquire, build and drop, over memfd.

use super::*;

impl SceneState {
    /// The draw-slot acquisition (night-cybergym-5): the first FREE
    /// slot after the round-robin cursor; a fully-busy set below the
    /// cap grows one slot; a fully-busy set AT the cap reuses the
    /// cursor's slot — a compositor that has quietly stopped sending
    /// releases must never stop the renderer (the degraded frame is
    /// the honest fallback, the hang is not an option).
    pub(super) fn acquire_slot(&mut self) -> Result<usize, BubbleError> {
        let cursor = self.slot_cursor;
        let busy: Vec<bool> = self.slots.iter().map(|slot| slot.busy).collect();
        if let Some(index) = next_free_slot(&busy, cursor) {
            self.slot_cursor = (index + 1) % self.slots.len().max(1);
            return Ok(index);
        }
        if self.slots.len() < MAX_BUFFER_SLOTS {
            let slot = self.build_slot()?;
            self.slots.push(slot);
            let index = self.slots.len() - 1;
            self.slot_cursor = (index + 1) % self.slots.len();
            return Ok(index);
        }
        let index = cursor % self.slots.len();
        self.slot_cursor = (index + 1) % self.slots.len();
        Ok(index)
    }

    /// Keep at least two draw slots alive for the configured size
    /// (the ping-pong pair; the growth lane lives in
    /// [`Self::acquire_slot`]).
    pub(super) fn ensure_slots(&mut self) -> Result<(), BubbleError> {
        if self.width <= 0 || self.height <= 0 {
            return Ok(());
        }
        while self.slots.len() < MIN_BUFFER_SLOTS {
            let slot = self.build_slot()?;
            self.slots.push(slot);
        }
        Ok(())
    }

    /// Build one draw slot: its own memfd-backed pool, buffer, and
    /// mapping for the configured size.
    pub(super) fn build_slot(&mut self) -> Result<SceneBuffer, BubbleError> {
        let len = (self.width * self.height * 4) as usize;
        let fd = memfd(len)?;
        // SAFETY: a fresh anonymous mapping of exactly `len` bytes;
        // the fd is ours (memfd) and the length is the ftruncate'd
        // size.
        let ptr = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                fd.as_raw_fd(),
                0,
            )
        };
        if ptr == libc::MAP_FAILED {
            return Err(BubbleError::Disconnected(
                "the scene's shared-memory buffer could not be mapped".to_string(),
            ));
        }
        let pool = self.shm.create_pool(fd.as_fd(), len as i32, &self.qh, ());
        let buffer = pool.create_buffer(
            0,
            self.width,
            self.height,
            self.width * 4,
            wl_shm::Format::Argb8888,
            &self.qh,
            (),
        );
        Ok(SceneBuffer {
            pool,
            buffer,
            mapping: ShmMapping {
                ptr: ptr as *mut u8,
                len,
            },
            busy: false,
        })
    }

    /// Drop the buffer stack (a resize's first step: the old pools
    /// were sized for the old output). The round-robin cursor
    /// resets with the stack — the fresh slots are all free.
    pub(super) fn drop_buffer(&mut self) {
        for slot in &self.slots {
            slot.buffer.destroy();
        }
        self.slots.clear();
        self.slot_cursor = 0;
    }
}

/// The draw-slot floor (night-cybergym-5): the ping-pong pair — one
/// frame committed while the next renders into the other.
pub(super) const MIN_BUFFER_SLOTS: usize = 2;
/// The draw-slot ceiling: a compositor that holds its releases may
/// push the set this far before the round-robin degrades to reuse
/// (never a hang).
pub(super) const MAX_BUFFER_SLOTS: usize = 4;

/// One draw slot (night-cybergym-5, the drag-glitch fix): its own
/// pool, buffer, and mapping. A slot is BUSY from its attach until
/// the compositor's `wl_buffer.release` frees it; the renderer only
/// ever writes a FREE slot, so the compositor's read and the next
/// frame's write never share pixels. The field order is the drop
/// order's law: the pool (and its buffer proxy) go before the
/// mapping unmaps.
pub(super) struct SceneBuffer {
    pub(super) pool: wl_shm_pool::WlShmPool,
    pub(super) buffer: wl_buffer::WlBuffer,
    pub(super) mapping: ShmMapping,
    /// True while the compositor may still be reading the buffer
    /// (attached, release not yet delivered).
    pub(super) busy: bool,
}

/// The free-slot search, PURE (the tests pin the policy): over the
/// slots' busy flags, the first non-busy slot at or after the
/// round-robin cursor, wrapping — `None` when every slot is busy.
/// `cursor` lands modulo the set's length; an empty set answers
/// None.
pub(super) fn next_free_slot(busy: &[bool], cursor: usize) -> Option<usize> {
    let len = busy.len();
    if len == 0 {
        return None;
    }
    (0..len)
        .map(|offset| (cursor + offset) % len)
        .find(|&index| !busy[index])
}

/// The AMBIENT lane's slot, PURE (night-cafe-8, the blink audit's
/// one tree-side tear lane): any free slot, else the growth slot
/// below the cap — and `None` when every slot is busy AT the cap. The
/// interactive repaint degrades to the cursor's busy slot there (a
/// frame that must land, the honest last resort); the ambient lane -
/// the rim's crests - would rather skip its beat: drawing into a
/// buffer the compositor may still be reading is the one frame the
/// desktop can watch tear, and a crest that arrives a beat late (its
/// clock walks the wall) costs nothing. An empty set answers the
/// first slot only under a positive cap.
pub(super) fn ambient_slot(busy: &[bool], cap: usize) -> Option<usize> {
    let len = busy.len();
    if len == 0 {
        return (cap > 0).then_some(0);
    }
    (0..len)
        .find(|&index| !busy[index])
        .or((len < cap).then_some(len))
}

/// One memfd ftruncate'd to `len` bytes — the wl_shm pool's backing.
pub(super) fn memfd(len: usize) -> Result<OwnedFd, BubbleError> {
    // SAFETY: a plain memfd_create call with a NUL-terminated name;
    // the returned fd is checked immediately.
    let fd = unsafe { libc::memfd_create(c"zenictra-scene".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return Err(BubbleError::Disconnected(
            "the scene's shared-memory buffer could not be created".to_string(),
        ));
    }
    // SAFETY: the fd is valid (checked above) and owned from here.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    // SAFETY: a plain ftruncate over our own fd.
    if unsafe { libc::ftruncate(fd.as_raw_fd(), len as libc::off_t) } < 0 {
        return Err(BubbleError::Disconnected(
            "the scene's shared-memory buffer could not be sized".to_string(),
        ));
    }
    Ok(fd)
}

// ── The Wayland dispatch surface ─────────────────────────────────────────
