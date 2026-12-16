<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->

# Audit — night-catch-1 (2026-12-14)

The first `night-vision-1` push burned five of the thirteen Dragon
Guard lanes. This is the dated record of the catch: each red lane,
its named root, the fix at the layer that owns it, and what was
verified for real on this machine. No law moved; the fixes ENFORCE
the standing laws (the named-refusal discipline, the config-as-state
law, the honesty laws).

## The red board and the roots

| The red lane | The named root | The fix |
| --- | --- | --- |
| Gate-keepers | codespell: the same misspelled word twice in the M2 doc comments (src/config.rs, src/commands/on.rs) — and once more, quoted, in this lane's own first record | The dictionary's own word, "unparsable", lands instead (not an ignore-list entry: it is not project vocabulary), and the records describe the misspelling without quoting it — the gate scans what the file says, not what the author meant |
| Cross-Arch Parity (arm64) | `src/inject.rs` built `uinput_user_dev`'s `name` as a hard-coded `[i8; 80]`; the field is C `char[80]` — `i8` on x86, `u8` on aarch64 — so the arm64 build died on E0308 | `device_name_array()`: the pure, unit-pinned builder in the kernel's own char width (`libc::c_char`), no hard-coded sign |
| Proof (the battery) | pr_click.py imported `EV_ABS` from pr_inject, whose M2 rewrite carries only the writer's ABI half | `EV_ABS` joins the reader's own ABI block in pr_click.py (beside ABS_X/ABS_Y/BTN_LEFT); the shared frame vocabulary (EV_KEY, EV_SYN, SYN_REPORT) still rides pr_inject |
| Supermassive (root lane) | The scene called `wl_seat.get_pointer` at bind time: a protocol error on a seat that never advertised the pointer capability (the headless CI seats), killing the connection and every player spawn with it | The bind rides the seat's `Capabilities` event, exactly once per scene (`pointer_bound`); a pointerless seat keeps its edit lane closed, play mode works untouched |
| Supermassive E2E (all three legs) | The engine runs as the micro-VM init's child with HOME="/"; the `sudo -E` player spawns inherit it, so the M2 config seed parked at `/.config/zenictra` and every player refused to start (the apt 404s in the same log were the fast path's stale index; the update lane recovered on its own) | The shared seat owns a session config home (workdir/config, chowned and torn down with the seat) and every spawn carries `XDG_CONFIG_HOME` explicitly — the proof battery's own fixture discipline, brought to the mass engine |

## The deliberate design calls

- The seat stays OPTIONAL and the pointer stays DEFERRED: a session
  without a pointer-capable seat renders, plays, and clicks — it
  just cannot drag. The old eager bind was not only a CI bug; it
  was a protocol violation that could kill the owner's own session
  the day a seat arrives without a pointer.
- The harness fix lives in the harness, not in the player: the M2
  config law (the file is the only runtime state; the seed write is
  a hard requirement with a named refusal) stays intact. The
  battery's seat now owns the config home the way it always owned
  the runtime dir, and the engine's HOME is never trusted again.
- The second `on` refusal probe (sm_journey) still refuses at the
  foreign-player gate BEFORE the config load — the on.rs order was
  verified against the probe, so the row keeps its honest reason
  with no change.

## The second wave: the render rows, and one real bug behind them

The first fixes held (the players spawn on every seat now), and the
lanes' failures moved one layer deeper: the render rows. A throwaway
probe branch (probe/render-catch, four pushes, deleted after) replayed
the batteries' exact fixtures while KEEPING what the standing lanes
throw away - the screenshots, the player's own words, and finally the
reader's internal state, logged call by call. The findings:

| The failing claim | The named root | The fix |
| --- | --- | --- |
| "the bubble did not render - 0 px changed" (both arches) | The scene rendered all along (the probe's kept shots show the bubbles exactly at their proof coordinates, the press brightening). pr_window's A_REGION packed width/height into diff_region's documented (x0, y0, x1, y1) convention - every render row compared an EMPTY range | A_REGION packs the convention it was documented to carry; row 1 now measures 1804 px of real bubble |
| "the 'a' that must brighten its bubble never arrived" (both arches, 5 s silence while the pipe provably worked) | await_letter's logger caught it in the act: the letter WAS in the deque. Row 2 captured the await's clock AFTER the press plus the keyboard's UI_DEV_DESTROY (a slow sysfs teardown) while the player answers in under a millisecond - the already-arrived letter was discarded as stale | The clock starts BEFORE the stimulus (the contract every other caller already kept); await_letter's docstring names the contract |
| sm_bubble: "0/5 frames moved", "entropy flat" (runner + all E2E legs) | The battery sampled the retired M1 spike's top-left corner while the M2 scene plants its bubbles elsewhere - a flat empty window on every frame | The engine plants a known row after the journey (five tap bubbles, q..t, in the seat's config home - the proof fleet's own battery-owned-config discipline) and the battery samples that exact window with exactly those keys |
| E2E legs: every player spawn refused at the injector door | The micro-VM's hand-made /dev/uinput node is root-only (the init's chmod 600); the runner's workflow step makes its own node writable, which is why only the VM legs burned | The engine makes the uinput grant itself - the mode bit, named in the ledger, the CI shape of the owner's documented uinput group |
| "F8 flips the edit mode - 0 px on both diffs" (ONE REAL PRODUCT BUG) | set_edit wired only the state's flag; the style snapshot's flag - the one the pure renderer reads for the ring color - never flipped. The markers printed, the input region flipped, the ring never brightened. The pure tests could not see it (they set the style field by hand) | One setter, both flags (src/overlay/scene.rs), with the trap named in the comment |

## What was verified on this machine (the honest list)

- `cargo fmt --check` green; `cargo clippy --all-targets --
  -D warnings` green across the tree.
- 82/82 unit tests green (81 carried, 1 new: the device-name
  builder's content law — bytes in order, C-string tail zeroed).
- `cargo check --target aarch64-unknown-linux-gnu` green — the
  exact type the parity lane died on, walked locally with the same
  pinned toolchains (stable 1.98.1 + nightly-2026-09-18 +
  bpf-linker 0.11.1).
- codespell clean over the whole tree with the estate's config.
- gate-keepers 9/9 green (the staged-permission law, SPDX, the
  version mirror, the serde ban, the pin sweep) — and the commit
  gate hook self-installed for the series.
- The proof fleet's full import chain green locally (the exact
  ImportError the lane died on).
- The live verdicts, burned and green on the CI lanes at the close
  of this catch (13/13, every Dragon Guard lane): the full proof
  battery on x86 and arm64 (startup render 1804 px, the press
  feedback, the F8 flip, the click readback from the virtual
  pointer's own evdev node, the 60-key burst), the whole supermassive
  chaos on the runner, and the FULL battery on the 6.6 / 6.8 /
  latest guest kernels through the KVM E2E legs.
- NOT verifiable in this container (named, not hidden): the owner's
  KDE acceptance run — the compositor's consumption of the injected
  pointer, the drag against a real pointer-bearing seat, and the
  overlay over a live game. Those belong to the owner's desktop.

## The commits (the micro-commit ledger)

1. the dictionary's own word (codespell, config.rs + on.rs)
2. the name rides the kernel's own char width (inject.rs + the
   new unit pin)
3. the reader owns its own mouse ABI (pr_click.py)
4. the pointer rides the seat's advertised capability (scene.rs)
5. the seat owns the session's config home (sm_seat.py +
   supermassive-test.py)
6. the ledger records the catch (this file + the CHANGELOG)
7. the records stop quoting the misspelling (this file + the
   CHANGELOG - the gate caught the lane's own prose)
8. the window battery's detector learns its own convention
   (pr_window.py: A_REGION + the latency rows' releases)
9. the bubble metrics ride the planted row (supermassive-test.py +
   sm_bubble.py)
10. the row-2 ghost is named (pr_window.py: the await's clock)
11. the engine makes its own uinput grant (supermassive-test.py)
12. the edit ring's flag was wired only halfway (scene.rs)
13. the ledger closes (this file + the CHANGELOG, the 13/13 record)

## The close

13/13 Dragon Guard lanes green on the pushed head - the board the
first M2 push burned five lanes on, and the second wave burned
three more - and the probe branch deleted after it named its
ghosts. The method, for whoever meets the next one: when a lane
claims a failure, keep what the lane looked at (the shots, the
player's own words, the reader's own state) and replay the claim
with the evidence in hand - the honesty laws were written for
exactly this.
