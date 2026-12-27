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
