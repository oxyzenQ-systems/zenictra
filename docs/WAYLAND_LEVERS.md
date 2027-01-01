<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Wayland's sharp edges — the levers zenictra rides

The owner's ask, translated: "make the most of Wayland's limits so
zenictra is maximal and very sharp — for example, have zenictra
exploit Wayland to its limit. Besides multitouch, what else is
sharp and rare?"

Wayland is not a smaller X11 — it is a set of small, hard edges, and
every edge cuts both ways. This file is the honest inventory: which
edges zenictra already rides to the limit, which it deliberately
does not touch, and which is the next sharp move. One rule holds the
whole file: **a lever counts only when a test can fail on it.**
Nothing here is a wish list of protocols; every row names what it
buys, what it costs, and where the proof lives.

## The law every lever hangs on: the input region

A Wayland surface receives pointer and touch events ONLY where its
input region covers the cursor. That single sentence is both the
product's foundation and its hardest limit:

- **The foundation:** zenictra's play mode is click-through because
  the input region is the bubbles' RING BANDS plus the console —
  everywhere else, the app below owns the pointer. The modal window
  widens the region to the whole output (every press must resolve
  it), and a pass-through replay empties it (the synthetic gesture
  must fall through). One law, three shapes, and the product stands
  on it. A region change is a request, and a request is not applied
  the moment it is written: the client buffers it until a flush, and
  the compositor applies it when it reads it. The replay therefore
  waits for each of its two swaps with a `wl_display.sync` roundtrip
  (the compositor answers the sync only after it processed the
  commit before it) — the empty region is APPLIED before the
  synthetic press exists, and the rings are applied again before the
  synthetic release (night-cybergym-18).
- **The limit:** the same law means **there is no passive pointer
  sight in Wayland.** A client cannot watch the pointer outside its
  own input region — not with a trick, not with a second surface (a
  second surface with a region takes the input it watches), not with
  a protocol. The pointer is therefore seen exactly where Wayland
  delivers it: the rings, the console, and the whole output while
  the oQs-control window stands open — and nothing in zenictra is
  built on sight it cannot get. This is documented as the truth it
  is, not papered over: the four ambient openings that leaned on
  that sight (event-horizon-hover, accretion-trail,
  constellation-link, zenith-breath) painted nothing real and were
  deleted at night-cybergym-13; the two that stand (the oQs
  opening — spelled `o-flash` until night-cybercryo-1 — and
  blackhole-birth) are event-driven.

## The levers zenictra rides today

| Lever | Protocol | What it buys | The proof |
| --- | --- | --- | --- |
| Click-through by construction | `wl_surface.set_input_region` + `wl_display.sync` | The overlay steals nothing: the region is the rings + the console in play mode, the whole output while a menu stands, empty during a replay — and each swap of the replay is waited for, so the press lands on the app below and the release finds the rings back | the input-region tests + the click battery (the region rects re-derived every loop tick, the resync law) + the replay schedule's modelled-compositor pins (`src/overlay/pass_through.rs`) |
| The layer, not a window | `zwlr_layer_shell_v1` v4, Top layer, `exclusive_zone(-1)`, keyboard interactivity None | The overlay floats above every app and never owns the keyboard | the scene's own bind + the headless sway seat in the proof battery |
| The touchscreen's own lane | `wl_seat.get_touch` + `wl_touch` (Down/Motion/Up/Frame/Cancel) | Fingers drive the overlay NATIVELY — the first finger adopted, its press/release/motion the same verdict the mouse gets (night-cybergym-12). No pointer emulation needed; a touch-only seat is no longer inert | the `touch_adopt` pin + the shared `pointer_button`/`pointer_motion`/`pointer_frame` methods |
| The capability negotiation | `wl_seat` v1..=9 + the Capabilities event | Pointer and touch are bound ONLY when the seat advertises them — a headless CI seat advertises nothing and kills nothing (the first M2 push died on exactly this) | the seat dispatch's once-only law + the headless CI lane |
| The software surface | `wl_shm` v1 + memfd pools + `damage_buffer` + `commit` | A musl static binary with zero graphics dependencies renders the whole estate; damage is one full-surface rect per repaint (the paint's economy lives in what it draws, not in what it damages) | the scene paint pins + the resource contract |
| The release-synced double buffer | `wl_buffer.release` | A repaint draws into a FREE slot while the compositor presents the committed one — the drag-glitch class is dead | the buffer-release dispatch + the window-drag pin |
| The compositor's batch boundary | `wl_pointer.frame` / `wl_touch.frame` | Many motion events, ONE coalesced repaint per batch — the "electric shock" law (the window drag lands where the cursor IS) | the window-drag pins + the drag battery |
| The scene's own clock | `poll(2)` + the wake pipe + the scene's wake law | No animation ever depends on the compositor speaking: the birth, the breath, the fade, and the reveal advance on the player's own clock | the wake tests + the clock pins |
| The finger cursor (night-cybergym-15) | `wp_cursor_shape_manager_v1` + `wp_cursor_shape_device_v1` (`set_shape`) | A pointer enter on zenictra's surface wears the theme's OWN pointing hand — the client sends a NAME (`pointer`), never pixels, so the finger lands whatever the OS theme spells, with zero new syscalls (the request rides the socket lane). A compositor without the extension degrades honestly: the default cursor stays, never a failure. The finger covers exactly what the input region owns (the finger law, night-cybergym-18): the bubble's center stays the app's pixel, because a bubble key's touch must land on the app through it | the `cursor_shape_verdict` pin + the enter handler's serial law (the enter's own serial is the only legal argument) + the input-region tests |

## The levers zenictra deliberately does not pull

- **`wp_presentation` (presentation feedback).** It would let a
  client pace frames against the compositor's vsync. zenictra's law
  is the opposite and it is a choice, not a gap: no animation ever
  depends on the compositor speaking (an idle compositor that stops
  answering must never freeze the birth or the breath). The ambient
  loops ride the player's poll clock at their own frame paces; the
  compositor presents what it presents. Re-litigating this needs a
  measured jank argument, not a protocol name.
- **`linux-dmabuf` (GPU zero-copy).** The estate's renderer is
  software by law — a musl static binary with no GPU stack and no
  toolkit dependency. A dmabuf path would buy bandwidth for a scene
  that costs ~0.5 ms per frame at 1920x1200; the cost is a GPU
  dependency the whole shipping shape refuses.
- **`fractional-scale-v1` + `viewporter`.** The canvas is 1:1; the
  pixel-honest embedded fonts would blur under a fractional scale.
  The estate ships one output, one scale.
- **`idle-notify-v1`.** The player already paints ZERO frames at rest
  (the poll's FOREVER block with the wake pipe) — the resource
  contract's idle window holds by construction, not by a protocol.
- **`xdg-activation-v1`.** The overlay is a layer, not a toplevel;
  it has nothing to raise or focus.

## The next sharp move (deferred, awaiting the owner's word)

**The tap's own pointer sight.** Wayland cannot show the pointer
outside the input region — but the eBPF tap sits at `input_event()`,
the kernel's own input core, and sees EVERY input event from EVERY
device. A pointer-sample lane in the tap (a second ring record
carrying the absolute coordinates of the touchscreen's ABS events)
would give the pointer-driven ambient modes a whole-output sight
without touching the input region at all — no stolen clicks, no
replay latency, the anti-tornado law intact. It is the one lever
that beats Wayland's hardest limit, and it is deferred for the
owner's word: it widens the tap's observation domain (a privacy
posture decision, not a technical one), and the ambient modes it
would sharpen are cosmetic. The shape, if it is ever built: a
separate ring buffer, paint-only consumers, the same zero-drop
ledger law every tap lane rides.

## The five-finger ceiling — what it is and what it is not

The owner's measurement: five held keys, then a sixth touch does
nothing; release one, and the next press works (the total stays at
five). The honest diagnosis, by elimination:

- **Not zenictra's wire.** The virtual touchscreen declares the
  LAW's ceiling — 50 slots (`keys::DOMAIN_SIZE`), the axis band
  0..=49 read by the kernel's input core; the player arms it at
  `on`, not the boot-time bubble count (night-cybergym-5's realtime
  slot law). The `on -v` banner names the declared band.
- **Not the kernel input core.** The MT protocol carries the slots
  the device declares; nothing in the kernel caps a 50-slot device
  at five.
- **Not Wayland.** `wl_touch` has no slot ceiling of its own; the
  compositor forwards the contacts it receives.
- **So the cap is upstream, and there are exactly two candidates:**
  the PANEL (a 5-point digitizer is the commonest touch hardware —
  its `ABS_MT_SLOT` maximum is 4, i.e. five physical fingers), or
  the CONSUMER (the app or game under the overlay may handle only
  five concurrent contacts). If the sixth press is a KEYBOARD key,
  the keyboard's own rollover is the third candidate — many boards
  register five concurrent keys and silently drop the sixth.

The measurement that names which one, in one command:

    sudo evtest /dev/input/eventX     # the panel: ABS_MT_SLOT max = 4 -> five fingers
    sudo libinput debug-events         # hold five keys, press a sixth:
                                       # no event for the sixth -> the keyboard's rollover

Since five is the owner's own satisfied number, the estate leaves
the ceiling alone and documents it here — exactly as asked
(translated: "if it is a limit, leave it — five is already
satisfying for me. Just document it too").
