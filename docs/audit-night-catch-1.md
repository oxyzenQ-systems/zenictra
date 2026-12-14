<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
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
- NOT verifiable in this container (named, not hidden): no
  compositor, no /dev/uinput, no CAP_BPF — the live seat verdicts
  (player spawn on a pointerless seat, the click readback, the
  storm, the E2E legs) belong to the CI lanes this push re-burns,
  and to the owner's KDE desktop.

## The commits (the micro-commit ledger)

1. the dictionary's own word (codespell, config.rs + on.rs)
2. the name rides the kernel's own char width (inject.rs + the
   new unit pin)
3. the reader owns its own mouse ABI (pr_click.py)
4. the pointer rides the seat's advertised capability (scene.rs)
5. the seat owns the session's config home (sm_seat.py +
   supermassive-test.py)
6. the ledger records the catch (this file + the CHANGELOG)
