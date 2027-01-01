<!--
  SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
-->
# Contributing to zenictra

Personal tool, not a product — but the gates are the gates, and
they are the same for everyone, the owner included.

## The one-command setup

    ./scripts/dev/bootstrap-ebpf.sh

Installs the dated nightly pin (read from
`ebpf/rust-toolchain.toml`) and bpf-linker 0.11.1 into
`~/.local/bin` (keep that on PATH). Idempotent; re-run any time.
The root build needs it too — `build.rs` stages the eBPF object into
the binary through a nested nightly build inside `ebpf/`.

## Build and verify

    cargo build                  # the stable lane (embeds the tap object)
    cargo pro-native-gnu        # the host-CPU dev tier (the named alias law)
    cd ebpf && cargo build --release   # the nightly lane, standalone
    ./scripts/build.sh check-all -q    # fmt, clippy, tests, audit, deny
    ./scripts/gate-keepers.sh          # the seventeen wholesale sections

Every check is a hard gate locally — same contract CI runs on every
push. Shipping shapes are the parity-checked pro- aliases only
(`.cargo/config.toml`; never a bare `cargo build --release` for
anything you intend to install).

## The proof battery (when you touch behavior)

    sudo python3 scripts/proof/nightproof.py --binary target/release/zenictra --user "$(id -un)"

Runs the real lifecycle against your live kernel (6.6+), injects a
real virtual keyboard, and — if a compositor session is available —
renders the bubble on a headless seat and compares pixels. CI runs
it on every push; a behavior change without the battery's green run
is a claim, not a change.

## The laws a contribution must keep

- **English-only tree** (comments, commit messages, docs); the
  language gate sweeps for non-Latin script and emoji.
- **No serde anywhere first-party** — the family is banned from the
  root resolve by name (deny.toml) and reachability-guarded in
  every lock (scripts/gates/check-dep-bans.sh). The ebpf lock's
  passengers ride upstream's aya-build chain only.
- **Kernel floor 6.6 LTS** — 6.5 and older are legacy; no
  compatibility lanes for it, ever.
- **Wayland only** — no X11, no legacy display paths.
- **One input path** — `fentry:input_event` into the ring buffer;
  no fallback chain, no secondary observation lane.
- **File modes**: files 644, shell scripts 755 with a shebang; no
  other executable bits.
- **SPDX headers** on every code/config/doc file.
- **Version bumps are owner-owned** — never bump a version in a
  contribution; versions move only by the Owner's hand through the
  single sanctioned tool (`scripts/dev/version-to.sh`), and a
  contribution that touches a version field is rejected by the
  commit gate.

## Commit discipline

Small, self-contained commits, English messages, honest
descriptions. Do not rebase over an open review; do not force-push
shared refs.

A commit's trailers are the author's own: the `Signed-off-by` line
and whatever co-author identity the author chose. A tool vendor's
attribution trailer (a `Co-Authored-By:` naming the vendor or an
address at its domain) never rides a commit — the `commit-msg` gate
(`.githooks/commit-msg` -> `scripts/gates/check-commit-trailers.sh`)
refuses it by name, the same `core.hooksPath` wiring the commit gate
rides.

Business inquiries are not contributions: the official channels and
the approaches this project declines by design live in
[PUBLICATION_POLICY.md](PUBLICATION_POLICY.md).
