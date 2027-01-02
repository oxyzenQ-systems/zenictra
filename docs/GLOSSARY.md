<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# zenictra Glossary

The vocabulary the docs, the CLI, and the commit history share. Every
term is defined once and used the same way everywhere — a term that
drifts between docs is a bug.

## The project

- **zenictra** — the binary and the project: a pure kernel-level
  eBPF input tap with a floating Wayland overlay. Zero daemon, zero
  X11.
- **zylaxion** — the owner's reference estate (the mechanical
  keyboard acoustic engine). zenictra's infra estate — the gates,
  the release pipeline, the proof instruments, the kernel matrix —
  ports zylaxion's mature shapes, adapted and documented with honest
  deltas (the audit records name each delta).
- **oxyzenQ / rezky_nightky** — the maintainer identity the whole
  estate shares (the commits, the GPG key, the support lanes).

## The kernel side

- **the tap** — the eBPF program: `fentry:input_event` into a ring
  buffer, planted by `attach`, resident while pinned.
- **attach** — the root verb: load the tap, pin the control plane,
  hand the pins to the invoking sudo user. Once per boot.
- **the floor** — the 6.6 LTS kernel law: releases below `(6, 6)`
  refuse at attach with the release named (`kernel_floor_verdict`).
- **the pin plane** — `/sys/fs/bpf/zenictra/`: `tap` (program),
  `tap_link` (link), `control` (gate + player pid), `events` (ring
  buffer), `dropped` (the overflow ledger). Inspectable with stock
  bpftool.
- **the burst capacity** (night-frontier-Z1) — the zero-drop law's
  own number: the ring holds 2730 whole records in flight (65536
  bytes of ring data, 16-byte records on the 8-byte kernel header —
  a 24-byte stride, floor-divided). A demand under the capacity is
  lossless by construction however instantaneously it arrives
  (`src/ebpf/ring.rs`, single-sourced; the floor law proven over its
  two orthogonal whole-space windows by the kani lane's
  ring-capacity family; re-derived at e2e time by the storm
  battery's construction row). The sustained half of the law: a
  rate past the consumer's drain is the counted ledger plus the
  anti-tornado resync — honest backpressure, never a silent loss.
- **the per-event kernel budget** (night-frontier-Z1) — the tap's
  fentry body as a counted straight line: the xlated instruction
  count (static, no loops to walk) beside the kernel's own measured
  run-time average (`bpf_stats_enabled`, armed for the typing window
  and restored after), the ceiling's margin labeled conservative —
  an engineering assumption, stated as one. Instruments: the tap
  battery's budget rows, through the stock bpftool.
- **the syscall economy** (night-frontier-Z2) — the touch
  lifecycle's own cost, counted with a finger: K = 3 syscalls per
  COMPLETE touch (press to lift) — two whole-frame write(2)s on the
  touchscreen (144 B down, 96 B lift, every event in one write) and
  one clock_nanosleep (the hold) — with zero ioctls, zero reads, no
  third write on the device fd. Pinned by the stock strace, exactly,
  per run: 5 keys = 10 writes + 5 sleeps, or the row goes red. The
  loop's own bookkeeping (poll wakes, bpf book lookups) rides an
  observed NOTE row only — the compositor's wake pattern is not
  this estate's contract. Instruments: the syscall economy battery
  (sm_economy.py).
- **the admission cost** (night-frontier-Z2) — the verifier's own
  price for admitting the tap on a given kernel: verified_insns,
  the count of instructions the verifier PROCESSED, read from the
  pinned program's own fd — bpf(BPF_OBJ_GET) on the pin hands the
  battery the fd (a pinned program cannot be open(2)ed, and no
  stock tool prints the field yet — the kernel's own syscall ABI
  is the instrument; the field is v5.16's, commit aba64c7da983),
  closed the moment the fdinfo is read. Pinned per push per kernel
  leg beside the program's xlated image count. The published
  number is the LTS-drift signal (a bump that changes the admission
  cost is named before a user meets it); the labeled engineering
  band (1000) is the fail line, stated as a band, never a law.
  Instruments: the tap battery's verifier rows (sm_tap.py), riding
  the runner lane and every full-battery KVM leg.
- **the environment survival** (night-frontier-Z3) — the two
  environment claims, instrumented: the tap is hotplug-safe
  (input devices churn around it — plug/unplug rounds and a
  keyboard destroyed mid-press — and the delivery stays whole,
  every letter counted, the dropped ledger at zero) and
  suspend-safe on the kernel's own S3 path (a REAL ACPI
  freeze/thaw with an RTC alarm wake, a held touch carried across
  it, and the pins the SAME objects after the thaw — the object
  ids read from the pins' own fdinfo — with the post-thaw letter
  arriving and the held touch lifting on the wire). The suspend
  row rides the KVM legs only, armed by the guest's own init
  after the kernel's power surface proves out (ZENMASS_SUSPEND);
  the runner lane carries the named note instead — a CI
  hypervisor nobody owns is nobody's to freeze. Instruments: the
  survival battery (sm_survival.py), the guest's S3 gate
  (zenictra-init.sh), and the local dry-run's controls
  (scripts/dev/dryrun-survival.py).
- **the torn-save impossibility** (night-frontier-Z4) — the
  atomic-save law made empirical: a crash mid-save leaves the old
  bytes or the new ones, never a torn one. The crash battery
  storms the product's own drag-save lane (the edit verb, the
  virtual-pointer drag, Config::save behind the release) with
  SIGKILLs at randomized offsets, and the judge accepts only the
  two exact byte streams the cycle planted and dragged — a
  splice, a truncation, a garbage tail, or a missing file is red
  with the cycle named. The stranded-temp census rides its own
  row: a crashed save MAY strand its temp (the law promises the
  config, not the temp's corpse), and the census is the number a
  future leak hunt reads. Instruments: the crash battery
  (sm_crash.py).
- **the drift table** (night-frontier-Z5) — the verifier's
  admission cost pinned per kernel LINE: a uname-keyed table
  (7.0 at 65, 6.6 at 70, 6.8 at 70, each pin with its
  provenance), a tight band of +-4 around each pin, drift
  between pushes red the push it moves, and an unpinned kernel
  line red as its own forcing row — a new LTS cannot land
  silently. Instruments: the drift battery (sm_drift.py) and
  the living ledger (VERIFIER_DRIFT_LEDGER.md).
- **the kernel-side ledger** (night-frontier-Z5) — the upstream
  history of the files whose behavior the drift signal rides:
  `kernel/bpf/verifier.c` (where every admission cost is born),
  `drivers/input/input.c` (where the fentry target
  `input_event()` is defined and exported — the one file whose
  drift can break the attach, watched since Z9 row B), and
  `drivers/input/evdev.c` (where every filtered input event is
  born), enumerated between line tags by the dev tool and
  quoted exactly as the API returned. Day-one finding: the
  verifier absorbed 119 and 476 commits across the two measured
  cycles while `evdev.c` absorbed zero and eight and `input.c`
  two and twenty-six, none of the twenty-six touching the
  target's signature — the drift's home is the verifier. (Row B
  also re-quoted the evdev row and corrected a transcription
  typo in it: the alloc_flex sha is 323bbfcf1ef8.) Instruments:
  the ledger builder (build_drift_ledger.py), the living doc
  (VERIFIER_DRIFT_LEDGER.md).
- **the syscall allowlist** (night-frontier-Z4) — the
  whole-binary economy: each lifecycle verb's syscall spend
  pinned as a CLOSED SET of names under an unfiltered strace — the
  pinned core (bpf, the pin plane's files, the config's
  atomic save, the signal bell, the exit lane) red on drift, the
  environment-open categories (the allocator terrain, the futex
  park lane, the socket family) observed as notes, and any name
  outside both red the push it lands. A dependency smuggling a
  new syscall into a lifecycle verb cannot land silently — the
  LTS drift signal at the binary level. Instruments: the
  allowlist battery (sm_allowlist.py).
- **the witness tax** (night-frontier-Z9) — the price the host's
  own input path pays for the tap being attached: the fentry
  dispatch and the in-kernel filter the host's write(2) on
  /dev/uinput now carries on every event. Measured as the
  pair-spanning w_r interval (one press is two writes — the
  KEY event, then the SYN — both dispatched through
  input_event(), the very call the tap hooks) attached against
  detached through the product's own verbs in one ABBA window:
  the level contrast (the mean of the two attached phase medians
  minus the mean of the two detached) kills a linear envelope
  exactly and carries the tax whole; the far pairing differenced
  against it is the pure drift meter (level minus far = 2R).
  The gates refuse a past-ceiling reading, a drifting window,
  and an unstable phase, while a NEGATIVE reading is published
  as the noise-floor finding, never a red (the tap cannot make
  the host's path faster; a negative is the noise's shape,
  never physics — the first live round's own lesson). The pins
  are baked from the first green e2e runs (6.6 at 2, 6.8 at 4,
  7.0 at 0, each +-6). Instruments: the
  witness battery (sm_witness.py), the dry-run's planted-tax
  control (dryrun-witness.py), and the living ledger
  (WITNESS_TAX_LEDGER.md).
- **the handover** — the SUDO_USER contract: attach runs as root and
  leaves the pins readable by the invoking user AND arms that
  user's /dev/uinput grant (one ACL entry, verified by a real open
  as that user), so `on`/`off`/`status` run unprivileged — one
  command, once per boot (night-latenight-1).
- **lockdown** — the kernel integrity/confidentiality modes; both
  refuse the tap with the fix named.

## The user side

- **the player** — the `on` verb's foreground process: the gate is
  open, the bubble renders observed keys, Ctrl+C or `off` ends it.
- **the bubble** — the layer-shell overlay: a software-rendered
  memfd circle with the embedded 5x7 glyphs (a letter, or an arrow
  since night-masterzen-1); in play mode only the outer RING BAND
  takes input (the gesture lane — centers and everything else stay
  click-through), and in the edit mode (the ring gesture or the
  console bubble) the
  region swaps to the bubbles' own boxes and the rings brighten.
- **the dropped ledger** (night-masterzen-4) — the tap's overflow
  counter: a failed ringbuf reservation (the ring full) drops the
  event AND increments the ledger. The player polls it every loop;
  growth means an event is missing, and a missing release leaks the
  held button — so the player lifts the button and every held
  arrow in one resync. A visible hiccup, never a stuck desktop.
  Pinned at `/sys/fs/bpf/zenictra/dropped`.
- **the atomic save** (night-masterzen-4) — the config write's
  shape: a temp file created O_EXCL (never written through a
  planted symlink), fsynced on the same handle, renamed into
  place. A crash mid-save leaves either the old file or the new
  one, never a torn one; a failed save unlinks its own temp.
- **the diff law** (night-kafein-1) — the atomic save's gate: the
  ONE writer reads the standing file first and compares its bytes
  against the text it would land; byte-for-byte equal answers
  `Unchanged` and the write lane never runs (no temp file, no
  fsync, no rename, no read-back). A repeated `save-setup` click
  while nothing moved costs nothing on disk; a real change writes
  under the full atomic law. Pinned by
  `the_diff_law_skips_the_write_when_no_byte_moved`.
- **the precise wait** (night-masterzen-4) — the injector's pause
  engine: `clock_nanosleep` to the ABSOLUTE deadline (no drift
  accumulation) plus a busy spin over the last 200 us (the
  scheduler's wakeup jitter is ~a millisecond; the spin tightens
  the landing to microseconds). The click battery pins the
  touch-down -> touch-lift gap within 2 ms of the schedule.
- **the oQs-control console** — the console (the "set" name and
  face night-masterzen-1, born night-masterzen-2, the `oQs` face
  and the drag night-masterzen-3, the settings window
  night-cybergym-3, the title night-cafe-3; NAMED oQs-control at
  night-cybermaster-2, 2026-12-30 — the owner's rename of the
  whole surface, window, console, cells and passage alike): reserved
  chrome, never a config bubble — no key, no binding, never
  colliding with the bubble list. Its single click TOGGLES the
  oQs-ZADC settings window (the retired double-click's and
  two-pill menu's replacement; since night-cybermaster-5 the
  window STANDS OPEN from `on` itself, so the click's usual work
  is the fold — a second click stands it open again). In the edit
  mode it is
  DRAGGABLE under the bubble grab law (press, walk, release parks
  it; a click that never leaves the floor opens the window
  instead), and its place persists as `console_x`/`console_y`.
- **the tornado** — the retired double-click flow's KWin verdict:
  a carry attached to a free cursor (no button held) with the
  whole-output region swallowing every click while the overlay
  thrashed per-motion, until `off`.
- **the krypton coverage** (night-caffeine-2): the oQs face's
  rendering law — the glyph drawn as STROKES (a disk at every ink
  cell's center, a capsule along every 4-adjacent pair, a thin
  bridge across every diagonal pair), every device pixel paying
  `clamp(0.5 - d*scale, 0, 1)` over the exact signed distance to
  that union, sampled once per glyph on a quarter-cell grid and
  cached, composed src-over the destination. One law for every
  scale: the aligned strokes render pixel-exact (an edge on the
  source grid lands on a device boundary), the arcs pay continuous
  fractions, a scale-1 pixel answers the classic bit, the ink never
  leaves the classic cell. Replaced the smooth twin
  (night-cybercryo-22) — whose quantized coverage rungs and whose
  half-alpha overwrite (a soft edge that punched a hole the
  compositor showed the desktop through) both died here.
- **the crystal cut** (night-caffeine-2): the oQs-control cell's
  silhouette — a chamfered octagon (a 45-degree corner cut, a third
  of the row's height) with a one-pixel machined bevel (a 0.58
  white lip on the top edge, a 0.45 black seat on the bottom), the
  theme gradient for the plate. The face's own cut vocabulary worn
  by the buttons; the window's furniture keeps the rounding law.
- **the rule margin** (night-caffeine-2): SHEET_RULE_MARGIN, 3 px
  of breathing every rule line carries on each side (the owner's
  "a gap like a 2.5px margin" ask, rounded UP to the integer grid) —
  around every content rule, between the header's rule and the
  content, and between the scrolled rows and the floor bar.
- **the independence law** (night-cybercryo-2, the oQs-ZADC
  architecture) — an open oQs-control claims only its own panel as
  input, never the whole output: the cursor outside it belongs to
  the apps below, the window stays open where it is, and only the
  cursor inside moves, scrolls and presses it. A window dragged by
  its grip, scrolled or resized is a carry (the whole output while
  the button is held). The law since
  night-masterzen-2: the release ALWAYS settles the carry — it
  exists only while the button is held.
- **the ring gesture** — three right-clicks on a bubble's ring
  within 1.5 s toggles the edit mode (night-masterzen-1, the
  owner's ask: no terminal, no key); the pure cadence law decides,
  and a pointer-locked game never delivers the events at all.
- **the arrow bubble** — a bubble with `inject = "up" | "down" |
  "left" | "right"` (night-masterzen-1): its keydown holds the
  real arrow key on the virtual device instead of clicking — the
  FPS movement pad; two held arrows walk a diagonal.
- **the grab-jitter law** — an AIMED grab jitters one pixel and back
  before its down (night-masterzen-1): a no-motion button-down
  ahead of a walk is the wire shape no human produces, and the
  kernel drops the no-op axis write anyway. Alive on the POINTER
  lane's aimed replay press — a drag, a touch-born gesture, or a
  pointer that moved since the press; since night-cybergym-18 a
  replayed click is not aimed (the pointer still stands there, so
  the button goes down in place with no motion on the wire). The
  touch lane never jitters — a touch-down with no motion is the
  natural touchscreen shape (oQs-ZADC).
- **the replay schedule** (night-cybergym-18) — the order the
  player talks to the compositor in when a ring click is replayed
  for the app below: the empty input region APPLIED (a sync
  roundtrip waits for it) before the synthetic press, the press in
  place for a click, a settle for the compositor to read the press,
  the ring region APPLIED again before the synthetic release (the
  app keeps the implicit grab, the finger cursor comes home on the
  release), and an echo known by the kernel's own stamp and dropped
  so it can never arm a second replay. Pinned against a modelled
  compositor in `src/overlay/pass_through.rs`.
- **the finger law** (night-cybergym-18, the owner's cursor ask) —
  the pointing finger covers exactly the pixels the overlay's input
  region owns: the bubble's outer ring band, the console's box, the
  open window's own panel (night-cybercryo-2: an open window never
  claims the whole output — the independence law), and the whole
  output while a window is dragged by its grip or a bubble is
  carried (the edit mode's whole bubble boxes included). The bubble's center is
  the app's own pixel by necessity — a bubble key injects a touch at
  the center, and covering it would hand every key back to the
  overlay — so the cursor there is whatever the app below wears.
  The shape is named (`pointer`), never drawn: the theme's own hand,
  on any Wayland compositor that ships the cursor-shape extension.
- **oQs-ZADC, the independent-channel architecture**
  (night-cyberblade-2) — the play mode's device split: the virtual
  TOUCHSCREEN (a Linux multitouch device, 50 slots armed — the
  domain ceiling, live adds riding free — no motion ever on the
  wire) takes every bubble press, while the
  virtual POINTER keeps the ring pass-through replays, the arrow
  keys, and the edit gestures. Retired with it: the one-button law
  and the drag walk for play mode (N bubbles are N simultaneous
  touches), and the aim jump (a touch needs no motion frame, so no
  swipe can be read from the wire — the owner's Free Fire law).
- **the multitouch law** (oQs-ZADC) — every bubble owns its
  touch slot: 'a' down + 'w' down are two simultaneous touches
  (exactly one BTN_TOUCH 1), each keyup lifts its own slot, and
  BTN_TOUCH 0 rides the LAST lift. The phone's own discipline. The
  wire carries N slots; a consumer below may cap simultaneous
  touch points below N (measured on Waydroid: ~2, the owner's beta
  run of 2026-12-20) — the consumer's law, not the wire's.
- **the aim-jump retirement** (oQs-ZADC) — the pointer's
  evdev node records ZERO events while bubbles press: the old
  single-pointer lane walked the pointer to each bubble first, and
  a game read the walk as a swipe (the owner's Free Fire report);
  a touch lands where it lives, so no walk exists.
- **the gate** — the control map's enabled bit; `on` opens it,
  `off` closes it (idempotent).
- **the one writer** — the player's single terminal door
  (night-cybercryo-1): `say!` (a notice), `fail!` (an error),
  `mark!` (a battery marker, verbatim), each closing the open
  letter line first, so no line glues onto typed letters or starts
  mid-column.
- **the observation domain** — the 50-key presses and releases,
  and nothing else: three evdev letter rows (16..=25, 30..=38,
  44..=50), the digit and symbol keys (2..=13, 26/27, 39/40, 43,
  51..=53) and the four arrows (103/105/106/108), enforced in the
  kernel. Letters only from night-masterclass-5 (F1 left the
  domain when the edit mode left the keyboard) until the real
  arrows needed observing — widened to the 50 at night-cybergym-3,
  by the owner's simplicity law: no chords, no space, no F-keys.

## The estate

- **oQs Guard** — the CI fleet's name: every lane on every push
  (named Dragon Guard until night-cybermaster-3, 2026-12-30 — the
  owner's rename; the dated records keep the old spelling).
- **the proof battery** — `scripts/proof/` (the python harness: tap
  lifecycle, latency, pixel facts, burst).
- **the resource contract** — `scripts/resource-contract/` (the RRC
  session: cold start, idle/sustained/burst CPU, RSS, self-exit, tap
  memory; the RRC-VERDICT sentinel).
- **supermassive** — `scripts/supermassive/` (the whole-chaos E2E:
  journey, metrics, storm, idle, static, repro, BTF; the
  MASS-VERDICT sentinel).
- **the kernel matrix** — `supermassive-e2e.yml`: KVM micro-VMs on
  real guest kernels; full batteries above the floor, refusal
  witnesses below it.
- **the gates** — `scripts/gate-keepers.sh` + `scripts/gates/` (the
  wholesale non-code checks) and the pre-commit hook that runs them
  at commit time.
- **MASS-RESULT / RRC-RESULT / PROOF-VERDICT** — the sentinel lines
  each instrument emits; the CI relay greps them (a VM cannot pass
  exit codes through qemu — the sentinels ARE the relay).
- **the ledger discipline** — a row states the fact it proved, not
  a smiley; a SKIP names its reason; superseded laws get named, not
  silently rewritten.
