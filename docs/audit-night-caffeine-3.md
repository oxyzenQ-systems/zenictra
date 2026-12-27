<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# night-caffeine-3 audit (2026-12-27)

The owner's task, as the night received it: verify the precision
works real (skip if peak, never a gimmick), adapt the frame pace to
the display's own refresh, follow the kernel's word on multitouch,
harden the set-master and the CLI, name the two backdrop candidates
the owner picks between, and prepare the LTS close. Every number
below was printed by a commit, a test pin, a CI run, or a log line
read this round.

## 1. The precision verification: real, at its stated peak

Re-verified against the tree, not the docs: the five caffeine-2
commits exist in history (`c2f8007` the krypton coverage, `33f4c3d`
the crystal-cut cell, `269dd2a` the header retirement, `4f000bc` the
dynamic footer, `36b0b4a` the rule margins) and the code matches the
claims — the capsule/SDI law in `src/overlay/font.rs`
(`KRYPTON_BRIDGE = 0.35`, the exact signed-distance union), the
chamfered octagon and its bevel in `paint_box.rs`
(`CELL_BEVEL_SEAT = 0.45`), `SHEET_HEADER_ROWS = 3`,
`SHEET_RULE_MARGIN = 3`, and the footer's `option_env!("GIT_HASH")`
in `sheet_lines.rs`. The estate's required lane (`build.sh check-all
-q`: fmt, clippy `-D warnings`, the test fleet) rode GREEN on every
push this round; the estate's A/B numbers stand as recorded
(1.53 ms/frame, ~653 fps ceiling, the mask cache the pins held).

The honest peak, restated: the 20 px small end stays the 5x7
source's own resolution — a tighter face is a SOURCE-table change,
the owner's call, not a rendering gap. Nothing here is a gimmick;
nothing here needed over-engineering. SKIP stands.

## 2. The reboot bug: fixed, with the evidence chain

`on` refused after every reboot with the generic "install the rule"
line while the rule WAS installed — `/dev/uinput` is born before any
seat session exists, so the uaccess ACL never lands. The refusal now
probes the three live states (`src/mtouch/uaccess.rs`: RuleMissing /
AclPending / NoSeat) plus the missing-node shape, and each names its
own one-command remedy — the reboot case's is
`sudo udevadm trigger --subsystem-match=misc --sysname-match=uinput`.
One truth, three readers (the open's EACCES arm, `doctor`'s row and
bullet, `setup`'s capability row). The grant itself is untouched: no
group fallback, no mode loosening — a diagnosis gap, not a design
gap. The remedies ride five pure pins; the probe never rides the
happy path nor miri.

## 3. The adaptive frame law: the display's own pace

The animations were paced at hardcoded timers (16/33 ms). The scene
now binds `wl_output` (optional, the proxy kept alive) and reads the
CURRENT mode's refresh; the brand flash, the press motion, the
window fade and the wake clock ride the display's own frame interval
— 60 -> 16 ms, 90 -> 11, 120 -> 8, 144 -> 6, 240 -> 4, 300 -> 3,
floored to the ms grid, clamped 1..=16 — the birth keeping its
designed 30-fps cap (`max(33, interval)`), the compositor-silent
sessions and every test riding the 16 ms fallback with ZERO drift
where no number exists (the pace table pinned pure in
`test/overlay/refresh_tests.rs`). Every animation's position is
computed from elapsed time: the pace touches smoothness, never the
timeline. `on -v` names the display's own Hz in the scene line.

## 4. The adaptive slot band: the kernel's word

The multitouch ceiling was never a hardcoded 10 — the virtual
touchscreen declares the domain's 50-slot band (slot i is bubble i,
the realtime slot law). What changed: the arm now FOLLOWS THE
KERNEL'S WORD — a `UI_DEV_CREATE` EINVAL halves the band and re-arms
down to the eight-slot floor, and the armed count is what the
verbose line reports. The kernel's own truth is named in `doctor`:
protocol-B relays every slot the device declares (the uinput core
sets no slot ceiling — the abs band IS the declaration); the
consumers above the kernel carry their own. The per-kernel proof
rides the E2E battery's kernel span: 5.4, 5.15, 6.1, 6.6, 6.8, 6.12
and 7.4 arm the same band in every green run of this round's pushes
(the 7.4.0 mainline witness, the 6.8 LTS span, the 6.6 floor seat
and the below-floor witnesses all PASS).

## 5. The hardening pass: the posture read, the peak confirmed

The scan read the whole `src/` tree this round:

- ZERO `.unwrap()` in runtime source — every fallible lane returns a
  classified error (the `TouchError`/`BubbleError` families), the
  CLI prints and decides, nothing panics on the input path.
- The `unsafe` surface stays inside its declared boundaries: the shm
  mapping (scene state/buffers), the BPF syscall lane (ebpf loader),
  the fd/signal lanes (player) — each with its SAFETY comment; no
  new unsafe was added this round.
- The input paths ride the bounds guards (`check`/`check_slot`, the
  anti-tornado mask book), the eBPF filter validates at the tap, the
  uaccess state machine added this round closes the grant's
  diagnosis gap WITHOUT widening the grant (no group, no mode).

Verdict: the hardening posture is at its peak for the LTS close —
the estate's own cybergym rounds already own this ground. SKIP
stands; nothing was invented to look busy.

## 6. The two backdrop candidates (the owner's decision)

Both are implemented and pinned (`src/overlay/scene/paint_window.rs`,
`test/overlay/backdrop_tests.rs`); ONE word (`WINDOW_BACKDROP`)
carries the pick, and the flip is a one-word commit:

- **AuroraVault** — the body pools the brand purple's deep twin
  (#A855F7 at 30% luminance, #32194A) from the base upward: a
  shaped, eased (t^1.8), ordered-dithered sweep that never steps
  into bands. The header tier and the rim stay BYTE-black (the
  owner's header law holds exactly). The strict-black-header
  candidate.
- **NebulaVignette** — the purple breathes from the body's CENTER:
  a radial glow behind the machinery, eased by the estate's own
  ease-out cubic family, the rim a black vault; the glow may bleed
  faintly under the header's seam — that bleed IS the nebula's
  character.

Both: the light reads as light BEHIND smoke (the rows' ink sits
above it), the banding is killed by one 4x4 ordered dither
(+-1/64 of the weight), the paint rides the panel's own rounded
silhouette at the panel's alpha. Neither is a CSS-rotate linear
gradient. The owner picks; the unpicked variant stays implemented
and pinned.

## 7. The LTS close: readiness

What is ready: the CI estate (12/13 lanes green on the round's
heads, the required lane always green), the docs (CHANGELOG,
audit, doctor/verbose texts), the reboot bug, the two adaptive laws,
the backdrop candidates. What is the OWNER's alone:

- the version bump and its tag (the one command, `version-to.sh` —
  never the agent's);
- the E2E write-band pin (the 49 us morning was fleet weather —
  the write read 30/33 us green before, 26 us green after, and the
  band was never widened);
- the Miri wall's remedy (seven legs die at the 12-minute cap on
  the interpreted fleet; the evidence now uploads on every wall
  death via the `cancelled()` fix; the cap is the owner's number);
- the backdrop pick (Section 6).

## 8. Limits, stated

No compositor or uinput device lives in this sandbox: the adaptive
frame law's wl_output read, the backdrop's rendered look, and the
touch lane's arming ride CI's compositor lanes (Proof, E2E — green
this round) and the owner's desktop. The compile gates ride CI
(no toolchain here; the required lane was green at every push). The
Miri wall's evidence is collected; the diagnosis of where its
seconds go rides the artifacts the `cancelled()` fix now uploads.

## 9. The continuation round (the same night, later)

The owner's follow-up: the drag felt heavy and glitched once the
backdrop landed, the reboot uinput bug still bit after `attach`,
the verbose lane must SHOW the multitouch truth, and the oklab
question stood. All landed this round, each with its own commit
and its own evidence:

- **The drag's clock** (`87f5fd9`): two stacked causes, both fixed.
  The pace — `WINDOW_DRAG_PACE` was the last hardcoded 16 ms gate
  while every other clock went adaptive; the drag now rides the
  display's own frame interval (120 Hz -> 8 ms coalescing, 300 Hz
  -> 3, silent seats keep the 16 ms fallback), one law for the
  window drag, the scroll and the resize through one pace gate.
  The paint — the backdrop's exclusion test ran the whole rects
  vec for EVERY pixel (O(pixels x rects), ~13M rect tests on the
  real panel); the banded lane resolves one ROW's spans once and
  walks them linearly, the row-constant math hoisted. The A/B pair
  measured 2.2-2.8x per frame at the real panel's geometry,
  byte-identical by the pins.
- **The root lane heals the reboot case** (`65c6458`): the owner's
  own report walked it — `sudo zenictra attach` answered "already
  attached, nothing to do" while the session's /dev/uinput ACL had
  never landed. The heal lane now rides attach's root moments (the
  idempotent early return AND the fresh plant): the reboot-case
  udev trigger runs when and only when the three-state probe
  reads AclPending, and the summary names what happened. The
  doctor's uinput verdict became the REAL open (O_RDWR, closed at
  once — the same lane `on` rides), replacing access(2)'s
  arithmetic. Proven live on a uinput-less sandbox: ENOENT named,
  exit 1, the remedies rendered.
- **The verbose lane owns one truth per line** (`155da94`): the
  scene-live line no longer hardcodes "50 slots" before the
  touchscreen exists; the touchscreen line owns the armed band
  (the kernel's own word), and a new kernel-support line names the
  law — protocol B carries the declared band, no cap below it, a
  wider band on a future kernel lands by the same declaration.
- **The light fades on the perceptual axis** (`15fe535`): the oklab
  question answered by measurement — the gamma ramp's worst
  adjacent perceptual step reads 0.0564, the oklab interpolation
  0.0045 (12.5x smoother), and the purple's identity holds through
  the band where the gamma ramp drains toward grey. The cost
  (per-pixel cbrt) removed by a 256-entry LUT sampled once —
  finer than the 8-bit output's own resolution. Both engines stay
  implemented and pinned (`BackdropColor`); the pick is one word,
  oklab today.
- **The no-mercy warning law** (`fa70f0a` + `d0a08dd`): rustc
  warnings are denied in the MANIFESTS (root, ebpf, fuzz) — every
  cargo lane fails on any warning, no per-lane RUSTFLAGS to drift.
  The law's first CI round caught what the local stable lanes
  could not see: the kani verifier's plain-build compile of the
  proof seats and the miri lane's small-fixture compile each held
  a warning the deny correctly refused (kani_frame.rs now rides
  #[cfg(kani)] like its parent; the dead mtouch imports in
  mod proofs retired; the miri fixture's bind carries its cfg
  read). Root-caused from the CI logs; the fix heals the proof,
  miri and e2e family at the one shared crate compile.

## 10. The UI/UX premium verdict (the deep audit ask)

Read against the tree, not the claims: the estate's face is the
capsule/SDI krypton font (the 0.35 signed-distance union, the
20 px small end at its 5x7 source's own resolution — a source-table
question, never a rendering gap), the crystal-cut chamfered
octagon with its machined bevel, the pure-black neutrality law
(SCRIM_BLACK — no theme ever warms the control center), the
ordered-dither discipline that kills banding at +-1/64, and now
the oklab perceptual fade behind the machinery. The floating
window's furniture (the retired grey header, the smooth rule bars,
the smooth scroll thumb, the height-resize handle) speaks one
bevel language; the press sink and the six motion lanes give the
premium touch; the adaptive frame law paces every animation at
the display's own clock. Verdict: peak for the LTS close — the
identity is owner-frozen by law (MASTER-ASSET-GOVERNANCE), and
nothing here is a gimmick waiting to be redone. SKIP stands.

## 11. The performance verdict (stable over extreme, the kernel peak)

The estate's ledgers own the numbers, and they are measured, not
argued: the witness tax (the tap's presence cost, ABBA-measured,
published negative-as-noise), the drain knee (seat-aware, per
kernel line), the latency physics (kernel-stamped at both ends,
decomposed under strace), the syscall economy (K = 3 per touch
lifecycle), the verifier drift bands, the zero-drop arithmetic
(single-sourced constants, storm-proven) — every claim pinned per
kernel line from 5.4 through 7.4 on the KVM matrix, calibration
open where no reading exists yet. The design's own peak: ONE
fentry path (no fallback chain), no daemon (the competitor laugh
is measured in DAEMON_SHAPE_LEDGER), the passive tap, the ring's
burst capacity, and now the drag at the display's own clock with
a banded paint. The click/touch path cannot go lower than the
kernel's own input core — the tap IS at the kernel's front door,
and the ledgers prove the tax it pays for standing there. Verdict:
at the design's kernel peak; stable-by-measurement over
extreme-by-claim.
