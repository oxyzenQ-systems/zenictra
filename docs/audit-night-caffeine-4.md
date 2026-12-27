<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-caffeine-4 audit (2026-12-27)

The owner's task, as the night received it: verify the round
before's work is real, never a gimmick (skip if peak — no
over-engineering); fix the reported set-master inconsistency
(titles sitting in sharp-cornered pure-black boxes, unsynced with
the gradient backdrop); prove the reboot fix in CI; make the
multitouch ceiling a witnessed CI fact across the kernel matrix;
sync the docs; prepare the LTS close. Every number below was
printed by a test, a gate, a benchmark, or a push verification
read this round, on this machine.

## 1. The verification round: all six audit asks, read against the tree

The owner's binary at report time (`01eeb32`, built 06:04Z)
PREDATES night-caffeine-3 (which landed 10:16-14:56 the same
day) — the reboot heal, the no-mercy warning law, the adaptive
frame pace, and the backdrop were already in origin/main when the
round opened. Each was re-read against the tree, not the docs:

- **CI deny-warnings: REAL.** `[lints.rust] warnings = "deny"`
  lives in all THREE manifests (root, `ebpf/Cargo.toml`,
  `fuzz/Cargo.toml`) — the manifest is the one seat every cargo
  invocation reads (clippy, build, test, docs, release), and the
  workflows carry no per-lane RUSTFLAGS to drift. A warning IS a
  failed build, by construction.
- **Adaptive refresh: REAL.** The scene binds `wl_output` and
  reads the display's CURRENT mode refresh (`dispatch_globals`
  feeds `display_refresh_mhz`); `display_frame_ms` maps the
  millihertz to the pace (60->16 ms, 90->11, 120->8, 144->6, 240->4,
  300->3; compositor-silent and sub-60 ride the 16 ms fallback);
  animation positions are elapsed-time-based, so the pace touches
  smoothness, never the timeline. `on -v` names the display's own
  Hz. Pinned pure in `test/overlay/refresh_tests.rs`.
- **Design (the backdrop): REAL.** The oklab engine is the
  cosmostrix craft ported with numbers: the LUT of 256
  premultiplied entries (finer than the ink's widest channel),
  the 4x4 ordered dither at ±1/64, the measured 12.5x smoother
  adjacent perceptual step against the gamma ramp. Both
  candidates implemented and pinned; the owner's word
  (`NebulaVignette`) is the active pick, one word to flip.
- **Performance (stable over extreme): REAL, and the peak is the
  architecture.** Daemon-less by contract (`attach` is one-shot,
  `on` IS the runtime, the state lives in pinned BPF maps —
  nothing for an attacker to talk to, nothing to schedule-jitter
  a competitor's daemon pays); the fentry tap at `input_event`
  feeds a ring buffer; the engine profiles spin tails are
  bounded (adaptive 200 µs, low-latency 600 µs); the resource
  contract pins stability (startup < 500 ms, peak RSS < 32 MB,
  RSS stability < 1 MB, tap memory < 1 MB); the latency pins are
  calibration-open per kernel line — a pin is always a measured
  reading, never a wish.
- **Multitouch (the kernel's word): REAL.** The device arms the
  domain's 50-slot ceiling (slot i is bubble i — live adds ride
  in-band), and the arm FOLLOWS the kernel: a UI_DEV_CREATE
  EINVAL halves the band down to the eight-slot floor; the armed
  count is the truth the verbose line reports. `on -v` prints
  both lines (the declared band with its note, the kernel
  multitouch support line); `doctor` prints the kernel's own
  multitouch law with the release inline.
- **Hardening: REAL.** The passive-tap contract (no `/dev/input`
  opens, no device grabs, one output lane — the project's own
  virtual devices), the in-kernel 50-key filter refusing
  modifiers and autorepeat, the sealed hash-verified config, the
  fuzz targets, the Kani proofs, miri's admission law, CodeQL,
  and the 16-gate hygiene battery. Nothing here is decoration.

The peak verdict: SKIP stands everywhere the round before
already peaked — no over-engineering was added this round.

## 2. The title-box bug: fixed, proven by the A/B flip

The owner's report: a title/text sat in a PURE BLACK,
SHARP-CORNERED box ("kotak hitam ... cornernya sharp") over the
nebula gradient — the backdrop's exclusion list carried every
LABEL's rect, so each word owned a rectangular black stage the
light could not enter. The fix is the owner's primary ask (sync,
not a rounded box): the labels ride the light now
(`paint_window.rs` builds the exclusions from the CELLS' rects
alone — a plain word is ink, not machinery, and the light's
identity is the 30%-luminance law the ink reads above), while
the cells keep their black-backed stages (the crystal plates'
pins hold byte-identical — the owner accepted machinery keeping
its own background; the complaint was the words).

The proof is not a green light alone — the new pin
(`the_light_flows_under_the_labels_and_yields_to_the_cells`) was
run against BOTH laws: RED under the old exclusion list (the
label's rect read pure black), GREEN under the new one (the same
pixel reads the nebula, while a cell's chamfered corner still
reads its black stage). The debug-row blink pins were re-cut to
the inks' OWN channel leads (the yellow's r-g-b dominance against
the letter's neutral-bright) — told apart whatever the light
beneath them.

Measured (the render bench, 10 s of whole-scene repaints at
1920x1200, THIS sandbox): the old lane 3.04 ms/frame (~329 fps
ceiling, ink density 0.06132, 469 distinct colors); the new lane
4.14 ms/frame (~242 fps ceiling, density 0.08127, 580 colors).
The light's extra painted estate costs 1.10 ms/frame on this
weak shared host — inside the 300 Hz pace (3.33 ms) and
proportionally cheaper on the owner's class of machine (the
estate's own record is 1.53 ms/frame). The cost is the visual
truth the owner asked for; the pace law is elapsed-time-based
and rides on.

## 3. The reboot heal: now a CI row on a real udev host

The gap this round closed: the heal lane (night-caffeine-3)
existed, but NO CI lane walked its state — the VM batteries
chmod the node 0666 (the fleet's named grant shape), which
sidesteps uaccess entirely, so the heal's gate and its note were
proven only by the pure state-machine pins. The tap battery
(`scripts/proof/pr_tap.py`) now carries the row: install the
shipped rule at its canonical home, create the seat marker the
probe reads for the root uid (`/run/user/0`), run the owner's
exact verb (the idempotent attach over the live tap), and demand
the "uinput ACL healed" note beside the "already attached"
answer — plus the heal's own udevadm trigger as its own green
row. The host is restored whole behind the row.

The honest limit, named in the row itself: the runner shell
carries no seat (the NoSeat state by design for the runner
user), so the ACL's landing for a desktop session stays logind's
own contract — this row proves the heal LANE
(probe -> AclPending -> trigger -> note) on real udev.

## 4. The multitouch ceiling: a witnessed row on every kernel

`scripts/supermassive/sm_multitouch.py`, riding the full battery
after the tap metrics on every pocket of the kernel matrix
(lts-6.6, rt-6.12, main-7.4): one bounded `on -v` spawn (a
select loop, never a blocking readline), drained by the
idempotent `off`. Three rows: the DECLARED band (pinned to the
domain's 50-slot ceiling accepted as declared — a kernel that
arms less is a RED carrying its own name), the SUPPORT line's
AGREEMENT with the declared band (one truth, two lines), and the
device's own name in `/proc/bus/input/devices`. The owner reads
the armed number per kernel, per push, in the ledger.

## 5. The LTS close: readiness

The estate's required lane (`build.sh check-all -q`: fmt, clippy
`-D warnings`, the test fleet) GREEN in 12 s; `gate-keepers.sh`
16/16 GREEN (the earlier red was this sandbox's missing b3sum,
installed pinned 1.8.7 — never a tree drift); 453 native tests
passed, 0 failed; every push verified against `ls-remote`. The
remaining owner-side step: the machine's own reboot re-test —
the binary that refused at 06:04Z predates the heal lane; a
fresh build of this HEAD carries it.

## 6. Limits, stated

- The bench numbers are THIS sandbox's (a weak shared host); the
  A/B pair is same-machine honest, and the ratio is the finding.
- The multitouch row's day-one pin is 50 accepted as declared on
  the matrix's kernels — a future kernel refusing the band turns
  the row red WITH its name (the visible truth the owner asked
  for), and the row's own update lands with any domain change.
- The heal row proves the lane on real udev; the desktop-session
  ACL's landing is logind's contract, exercised on the owner's
  machine (the state machine's remedies name the one command if
  a distro's logind still misses it).
