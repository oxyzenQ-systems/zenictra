#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# zenictra gate-keepers — the pre-commit / pre-push gate orchestrator.
#
# Every section is a hard gate: a non-zero exit anywhere fails the run.
# All warnings are failures; none are ignored. Run it before every
# commit; CI (oQs Guard) runs the cargo lane via build.sh
# check-all and this gate's full run on the eBPF lane of every push.
#
# Sections:
#   0. Commit hooks self-install (the wiring, not a check:
#      core.hooksPath=.githooks, so every commit runs the commit
#      gate and the commit-msg trailer gate even when the wholesale
#      gates are forgotten) + the trailer gate's own fixture matrix
#   1. Build prerequisites (rustup, the stable pin + components, the
#      ebpf nightly pin + components, bpf-linker — the tools
#      ./scripts/dev/bootstrap-ebpf.sh installs)
#   2. File permissions (the exact 644/755 contract, shebang parity)
#      + the tracked-names sweep (the wall behind .gitignore —
#      scripts/gates/check-tracked-names.sh: no tracked file carries
#      a secret name or a junk name, whatever put it there; the one
#      tracked object under ebpf-prebuilt/ excepted)
#   3. SPDX headers (the SPDX form on every code/config/doc file,
#      the two extensionless hook shims named by path)
#   4. Version mirror (root Cargo.toml version == ebpf/Cargo.toml
#      version, the provenance law; plus the MSRV pairing — the root
#      rust-version field must equal the stable toolchain channel)
#   5. Manifest hygiene (package names, the bin name, repository
#      URLs — the anti copy-paste-drift gate)
#   6. Name casing (lowercase zenictra in every context; the
#      ZENICTRA_* identifier family is the only exception)
#   7. Language discipline (English-only tree: non-Latin script sweep
#      + emoji sweep over every tracked file)
#   8. Dependency bans (the serde family law across every tracked
#      Cargo.lock — scripts/gates/check-dep-bans.sh; reachability-
#      guarded, no first-party serde anywhere)
#   9. Actions pins health (the remote freshness sweep over every
#      `uses:` SHA pin — scripts/gates/check-actions-pins.sh; warn
#      by default, honest skips offline, strict blocks only on a
#      known-stale verdict)
#  10. Evidence hashes (the asset-governance freeze's enforcement
#      seat — scripts/gates/check-evidence-hashes.sh: three
#      independent hash lanes over the IP-EVIDENCE provenance record
#      plus the frozen master's byte-identity with its active copy;
#      docs/MASTER-ASSET-GOVERNANCE.md names the standard)
#  11. Release parity (the alias/matrix optimization-tier contract —
#      scripts/gates/check-release-parity.sh: each release matrix
#      leg's -C codegen tokens in the .cargo/config.toml alias must
#      equal release.yml's matrix rustflags)
#  12. Version parity (the read-only CI arm of the bump —
#      scripts/gates/check-version-parity.sh: the root version vs
#      every own-version sibling manifest and lock, discovered the
#      way scripts/dev/version-to.sh discovers them)
#  13. Prebuilt eBPF parity (the registry lane's provenance pins —
#      scripts/gates/check-prebuilt-parity.sh: the ebpf-prebuilt/
#      object vs the ebpf/ tree it claims to carry)
#  14. Version-to batteries (the bump's regression tests —
#      scripts/dev/test-version-to-changelog.sh: the ledger
#      pre-flight lane (shape, semver gate, verified splice, the
#      no-carry law), thirteen fixtures; scripts/dev/test-version-to-sibling-scan.sh:
#      the adaptive discovery lane, eleven fixtures)
#  15. Rust source LOC cap + src root layout (night-cybercryo-3, the
#      zyntralium twin — scripts/gates/check-loc.sh: every .rs file
#      tree-wide under the hard 600-line cap, no exemptions; src/
#      root holds only main.rs) + the stdout writer law
#      (night-oQs-1 — scripts/gates/check-stdout-print.sh: no raw
#      stdout write inside the player's open-gate lane)
#  16. Scripts LOC cap (night-cybercryo-3, the zyntralium twin —
#      scripts/gates/check-scripts-loc.sh: every script under
#      scripts/ under the hard 1000-line cap, an over-cap script
#      passing only with its own # LOC_EXEMPT: marker and a
#      one-line justification)
#  17. Docs index completeness (night-cybermaster-6, the third read
#      — the zyntralium check-audits-index twin —
#      scripts/gates/check-docs-index.sh: every tracked docs/ page
#      linked from docs/README.md, every relative link resolving)
#
# Usage:
#   bash scripts/gate-keepers.sh
#
# Platform: UNIX-only (bash, git, python3). Not for Windows cmd.exe.

set -uo pipefail

# No interpreter this script spawns may leave bytecode beside it.
export PYTHONDONTWRITEBYTECODE=1

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT" || exit 1

if [ -t 1 ]; then
    GREEN=$'\033[0;32m'
    YELLOW=$'\033[1;33m'
    RED=$'\033[0;31m'
    NC=$'\033[0m'
else
    GREEN=""
    YELLOW=""
    RED=""
    NC=""
fi

ok() { echo -e "${GREEN}[gate-keepers]${NC} $1"; }
die() {
    echo -e "${RED}[gate-keepers]${NC} $1" >&2
    exit 1
}

fail=0
section_fail() {
    echo -e "${RED}[gate-keepers] FAIL ${1}${NC} $2" >&2
    fail=1
}

# ── [0/17] Commit hooks self-install (the wiring, not a check) ────────────
echo "==> [0/17] commit hooks self-install"

if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    hook_path="$(git config --local core.hooksPath 2>/dev/null || true)"
    if [ "$hook_path" = ".githooks" ]; then
        ok "[0] core.hooksPath already .githooks - the commit gate and the commit-msg gate are active"
    else
        git config --local core.hooksPath .githooks
        ok "[0] core.hooksPath=.githooks - every commit now runs the commit gate and the commit-msg gate"
    fi
else
    echo -e "${YELLOW}[gate-keepers]${NC} [0] not inside a git work tree - hook self-install skipped"
fi

# The commit-msg gate's own fixture matrix rides the wholesale run
# (night-cybermaster-2): a gate that refuses a vendor's attribution
# trailer is itself refused the day its matrix goes red.
if bash scripts/gates/check-commit-trailers.sh --self-test; then
    ok "[0] commit-msg trailer gate - the fixture matrix is green"
else
    section_fail 0 "the commit-msg trailer gate's fixture matrix is red"
fi

# ── [1/17] Build prerequisites ───────────────────────────────────────────────
echo "==> [1/17] build prerequisites"

STABLE_PIN="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' rust-toolchain.toml | head -n 1)"
EBPF_PIN="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' ebpf/rust-toolchain.toml | head -n 1)"
BPF_LINKER_VERSION="0.11.1"
LOCAL_BIN="${HOME}/.local/bin"

command -v rustup >/dev/null 2>&1 ||
    die "[1] rustup is not installed — get it from https://rustup.rs first."
[ -n "$STABLE_PIN" ] || die "[1] could not read the stable channel from rust-toolchain.toml."
[ -n "$EBPF_PIN" ] || die "[1] could not read the ebpf channel from ebpf/rust-toolchain.toml."

rustup toolchain list 2>/dev/null | grep -q "^${STABLE_PIN}-" ||
    section_fail 1 "stable pin ${STABLE_PIN} is not installed"
rustup toolchain list 2>/dev/null | grep -q "^${EBPF_PIN}-" ||
    section_fail 1 "ebpf nightly pin ${EBPF_PIN} is not installed"

for pin in "${STABLE_PIN}" "${EBPF_PIN}"; do
    listing="$(rustup component list --toolchain "${pin}" 2>/dev/null || true)"
    case "$pin" in
    "${STABLE_PIN}") want="rustfmt clippy" ;;
    *) want="rust-src rustfmt" ;;
    esac
    for component in $want; do
        grep -qE "^${component}(-[^ ]*)?[[:space:]]+\(installed\)" <<<"${listing}" ||
            section_fail 1 "${component} is missing on toolchain ${pin}"
    done
done

LINKER_RESOLVED=""
if command -v bpf-linker >/dev/null 2>&1; then
    LINKER_RESOLVED="$(command -v bpf-linker)"
elif [ -x "${LOCAL_BIN}/bpf-linker" ]; then
    LINKER_RESOLVED="${LOCAL_BIN}/bpf-linker"
fi
if [ -n "$LINKER_RESOLVED" ]; then
    reported="$("${LINKER_RESOLVED}" --version 2>/dev/null || echo unknown)"
    [[ "${reported}" == *"${BPF_LINKER_VERSION}"* ]] ||
        section_fail 1 "bpf-linker at ${LINKER_RESOLVED} reports '${reported}', expected ${BPF_LINKER_VERSION}"
else
    section_fail 1 "bpf-linker ${BPF_LINKER_VERSION} is not on PATH"
fi

[ "$fail" -eq 0 ] && ok "[1] stable ${STABLE_PIN} (rustfmt, clippy), ebpf ${EBPF_PIN} (rust-src, rustfmt), bpf-linker ${BPF_LINKER_VERSION}: all present"
[ "$fail" -ne 0 ] && echo -e "${YELLOW}[gate-keepers]${NC} [1] run ./scripts/dev/bootstrap-ebpf.sh and re-run this gate." >&2

# ── [2/17] File permissions (644/755, shebang parity) + bytecode ─────────────
echo "==> [2/17] file permissions (644/755) + the tracked-names sweep"

while IFS= read -r line; do
    meta="${line%%$'\t'*}"
    path="${line#*$'\t'}"
    mode="${meta%% *}"
    case "$mode" in
    100644 | 100755) ;;
    *)
        section_fail 2 "${path}: unexpected git mode ${mode}"
        continue
        ;;
    esac
    case "$path" in
    *.sh)
        [ "$mode" = "100755" ] ||
            section_fail 2 "${path}: a shell script must carry mode 755"
        ;;
    .githooks/pre-commit | .githooks/commit-msg)
        # The named extension-less exceptions: git requires its hooks
        # at .githooks/<name> with no extension, executable
        # (night-independent-2, the zylaxion commit-gate shape; the
        # commit-msg shim joined at night-cybermaster-2).
        [ "$mode" = "100755" ] ||
            section_fail 2 "${path}: a git hook must carry mode 755"
        ;;
    *)
        [ "$mode" = "100644" ] ||
            section_fail 2 "${path}: only shell scripts may carry 755 (mode ${mode})"
        ;;
    esac
    if [ "$mode" = "100755" ]; then
        [ "$(head -c 2 "$path" 2>/dev/null)" = '#!' ] ||
            section_fail 2 "${path}: 755 without a shebang on the first line"
    fi
done < <(git ls-files -s)

# The tracked-names sweep (the zyntralium check-tracked-names
# twin, night-cybermaster-6's third read): .gitignore is the first
# wall against a careless `git add`; this sweep is the second
# against the path around it — `git add -f`, a rename, a tool
# writing into the tree. It refuses every SECRET name and every
# JUNK name on the tracked path itself (the bytecode class it
# grew from is the real failure mode: fourteen .pyc files rode the
# night-independent-3 ledger commit past every standing gate). The
# two lists mirror .gitignore by design; the one tracked object
# under ebpf-prebuilt/ is the exception.
if bash scripts/gates/check-tracked-names.sh 2>&1; then
    :
else
    section_fail 2 "a secret or junk name is tracked — untrack it: git rm --cached <path> (see the list above)"
fi

# The proof-reachability sweep (night-masterclass-2): a proof
# battery's rows must be statements Python can reach. The failure
# mode is real, not theoretical: the edit battery's whole row block
# shipped indented past a `return`, the CI run printed two residue
# rows, counted no failure and went green while no edit law ran. The
# sweep is static (no seat, no root), so it runs on every seat.
if python3 scripts/proof/audit_reachability.py scripts/proof/*.py; then
    :
else
    section_fail 2 "a proof battery carries statements Python can never reach — see the findings above"
fi

# The key-domain audit (night-cybercryo-1): the 50-key law read
# from the source — the userspace table against the kernel
# predicate (parity), the kernel's own header (every keycode is
# the one linux/input-event-codes.h names), and the overlay's face
# (every key paints). The domain is the product's documented limit
# (no chords, no space, no F-keys); this pins that the code, the
# header and the face still say the same thing. Static: no seat, no
# root — it runs on every seat.
if python3 scripts/proof/audit_keys.py > /dev/null; then
    :
else
    section_fail 2 "the key domain drifted — the key table, the kernel filter, the kernel header or the face disagree; see the findings above"
fi

# The proof pointer's codec (night-masterclass-2): the edit battery's
# pointer speaks the Wayland wire format by hand against the virtual
# pointer protocol, and a wrong word would surface only on a CI
# seat, ten minutes in. The selftest runs the codec against a fake
# compositor on a socket (no seat, no root), so it runs here too.
pointer_selftest="$(python3 scripts/proof/pr_pointer.py --selftest)"
printf '%s\n' "$pointer_selftest" | grep -v '^PASS: '
if printf '%s\n' "$pointer_selftest" | grep -q '^SELFTEST-VERDICT: PASS$'; then
    :
else
    section_fail 2 "the proof pointer's codec failed its selftest — see the findings above"
fi

[ "$fail" -eq 0 ] && ok "[2] permissions: every tracked file 644, every script 755 with shebang, the two git hooks excepted by name; no secret or junk name tracked; every proof battery's rows reachable; the proof pointer's codec proves itself"

# ── [3/17] SPDX headers ──────────────────────────────────────────────────────
echo "==> [3/17] SPDX headers"

# The value checks the presence-only arm could not make (the
# cleanup sweep's find: headers merely PRESENT rode the bare
# `OR Commercial` expression and the legacy copyright form, and
# the unit files sat outside the file-type case entirely). The
# law is the reference estate's check-headers shape, inlined:
# one expression, one copyright form, exactly one identifier
# line per file. The two hook shims carry no extension (git's own
# requirement), so the extension scan cannot see them; they are
# named by path instead (night-cleaning: their header had drifted
# to the legacy copyright form and a second year range, unseen).
EXPECTED_COPYRIGHT="SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)"
EXPECTED_LICENSE="SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial"

while IFS= read -r -d '' path; do
    case "$path" in
    *.rs | *.toml | *.sh | *.yml | *.yaml | *.md | *.py | *.service | *.path | *.rules | *.conf) ;;
    .githooks/commit-msg | .githooks/pre-commit) ;;
    *) continue ;;
    esac
    case "$path" in
    LICENSE | Cargo.lock | */Cargo.lock) continue ;;
    esac
    header="$(head -n 5 "$path")"
    if ! grep -q 'SPDX-FileCopyrightText:' <<<"${header}"; then
        section_fail 3 "${path}: no SPDX-FileCopyrightText line in the first 5 lines"
    fi
    if ! grep -q "${EXPECTED_COPYRIGHT}" <<<"${header}"; then
        section_fail 3 "${path}: the copyright line is not the canonical SPDX form (${EXPECTED_COPYRIGHT})"
    fi
    if ! grep -q "${EXPECTED_LICENSE}" <<<"${header}"; then
        section_fail 3 "${path}: the license expression is not the tree-wide ${EXPECTED_LICENSE}"
    fi
    if [ "$(grep -c 'SPDX-License-Identifier' <<<"${header}")" -gt 1 ]; then
        section_fail 3 "${path}: more than one SPDX-License-Identifier line (parse ambiguity to every compliance scanner)"
    fi
    if [[ "$path" == *.sh || "$path" == .githooks/* ]] && ! grep -q '^# OS: Linux only' <<<"$(head -n 10 "$path")"; then
        section_fail 3 "${path}: a shell script carries no OS line (the owner's header rule)"
    fi
done < <(git ls-files -z)

[ "$fail" -eq 0 ] && ok "[3] SPDX headers: one expression, one copyright form, on every code/config/doc file and the two hook shims"

# ── [4/17] Version mirror + MSRV pairing ─────────────────────────────────────
echo "==> [4/17] version mirror"

ROOT_VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"
EBPF_VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' ebpf/Cargo.toml | head -n 1)"
RUST_VERSION="$(sed -n 's/^rust-version = "\([^"]*\)".*/\1/p' Cargo.toml | head -n 1)"

[ -n "$ROOT_VERSION" ] || die "[4] could not read the root version."
if [ "$ROOT_VERSION" != "$EBPF_VERSION" ]; then
    section_fail 4 "version mirror broken: root ${ROOT_VERSION} vs ebpf ${EBPF_VERSION} — the object ships inside the binary, a drifting label is a provenance hole"
fi
if [ "$RUST_VERSION" != "$STABLE_PIN" ]; then
    section_fail 4 "MSRV pairing broken: rust-version ${RUST_VERSION} vs toolchain channel ${STABLE_PIN} — bump both in one change"
fi

[ "$fail" -eq 0 ] && ok "[4] version mirror intact (${ROOT_VERSION}) and MSRV pairing intact (${RUST_VERSION})"

# ── [5/17] Manifest hygiene ───────────────────────────────────────────────────
echo "==> [5/17] manifest hygiene"

expect() {
    # expect <file> <key> <expected value>
    local value
    value="$(sed -n "s/^$2 = \"\([^\"]*\)\".*/\1/p" "$1" | head -n 1)"
    if [ "$value" != "$3" ]; then
        section_fail 5 "$1: $2 is '${value}', expected '$3'"
    fi
}

expect Cargo.toml name zenictra
expect Cargo.toml repository https://github.com/oxyzenQ-systems/zenictra
expect ebpf/Cargo.toml name zenictra-ebpf
expect ebpf/Cargo.toml repository https://github.com/oxyzenQ-systems/zenictra

BIN_NAME="$(grep -A3 '^\[\[bin\]\]' ebpf/Cargo.toml | sed -n 's/^name = "\([^"]*\)".*/\1/p' | head -n 1)"
if [ "$BIN_NAME" != "zenictra-tap" ]; then
    section_fail 5 "ebpf/Cargo.toml: [[bin]] name is '${BIN_NAME}', expected 'zenictra-tap'"
fi

[ "$fail" -eq 0 ] && ok "[5] manifests: package names, bin name, and repository URLs all name this tree"

# ── [6/17] Name casing ───────────────────────────────────────────────────────
echo "==> [6/17] name casing"

# The patterns are assembled from halves so this gate's own source
# never matches itself.
BAD_MIXED='Zeni''ctra'
BAD_UPPER='ZENI''CTRA'

if git grep -nI -e "${BAD_MIXED}" -- . >/dev/null 2>&1; then
    git grep -nI -e "${BAD_MIXED}" -- . | while IFS= read -r hit; do
        section_fail 6 "mixed-case project name: ${hit}"
    done
    fail=1
fi
if git grep -nIE -e "${BAD_UPPER}([^_]|$)" -- . >/dev/null 2>&1; then
    git grep -nIE -e "${BAD_UPPER}([^_]|$)" -- . | while IFS= read -r hit; do
        section_fail 6 "uppercase project name outside the identifier family: ${hit}"
    done
    fail=1
fi

[ "$fail" -eq 0 ] && ok "[6] the project name is lowercase in every context"

# ── [7/17] Language discipline ───────────────────────────────────────────────
echo "==> [7/17] language discipline (English-only tree)"

python3 - <<'PYEOF'
import subprocess
import sys

# Allowed: ASCII, Latin-1 Supplement, Latin Extended-A/B, the
# General Punctuation block minus the zero-width characters, and
# the box-drawing block the estate's comment banners use. Blocked:
# every other script (Indonesian text, CJK, Cyrillic, Greek, ...),
# arrows, dingbats, and every emoji family.
def allowed(cp):
    if cp <= 0x24F:
        return True
    if 0x2000 <= cp <= 0x206F and not (0x200B <= cp <= 0x200F):
        return True
    if 0x2500 <= cp <= 0x257F:
        return True
    return False

out = subprocess.check_output(["git", "ls-files", "-z"])
violations = []
for raw in out.split(b"\0"):
    if not raw:
        continue
    path = raw.decode("utf-8", "replace")
    # The binary-fixture exception (night-independent-2): the fuzz
    # lane's seed anchors are deliberately raw byte shapes (the
    # wire's little-endian u32s), not text - the wire bytes are the
    # contract there, the English-palette law does not apply. Their
    # directory is the declared boundary; the targets and manifests
    # around them stay fully policed.
    if path.startswith("fuzz/seeds/"):
        continue
    try:
        with open(path, "rb") as handle:
            data = handle.read()
    except OSError:
        continue
    if b"\0" in data:
        continue  # binary artifact, not language
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        violations.append((path, 0, "not valid UTF-8"))
        continue
    for lineno, line in enumerate(text.splitlines(), 1):
        for ch in line:
            if not allowed(ord(ch)):
                violations.append(
                    (path, lineno, "U+{0:04X} {1!r} is outside the Latin+English palette".format(ord(ch), ch))
                )

if violations:
    for path, lineno, msg in violations:
        print("FAIL [7] {0}:{1}: {2}".format(path, lineno, msg), file=sys.stderr)
    sys.exit(1)
PYEOF
[ $? -ne 0 ] && fail=1

[ "$fail" -eq 0 ] && ok "[7] language: every tracked file stays inside the English/Latin palette, no emoji"

# ── [8/17] Dependency bans (the serde family law) ─────────────────────────────
echo "==> [8/17] dependency bans (the serde family law)"

# night-independent-1: the owner's family law, enforced. Root lock
# banned outright, ebpf lock admitted only through the guarded
# upstream chain (aya-ebpf -> aya-build -> cargo_metadata) — the
# reachability discipline lives inside the gate script.
if bash scripts/gates/check-dep-bans.sh; then
    ok "[8] dependency bans: no first-party serde anywhere in the lock estate"
else
    section_fail 8 "the serde family law was violated — see the findings above"
fi

# ── [9/17] Actions pins health (the remote freshness sweep) ─────────────────
echo "==> [9/17] actions pins health (honest skips offline; warn by default)"

# night-independent-2: the SHA-pins law's automatic seat. The engine
# classifies every `uses:` SHA pin against upstream releases; the
# default warn mode never blocks, an unreachable verdict is an honest
# skip (never a fake "current"), and strict mode blocks only on a
# KNOWN-stale verdict - a remote fact cannot fail-close a wholesale
# run it cannot see.
if bash scripts/gates/check-actions-pins.sh; then
    ok "[9] actions pins health: the sweep reported (see above)"
else
    section_fail 9 "the actions-pin health sweep blocked (strict mode on a known-stale pin)"
fi

# ── [10/17] Evidence hashes (IP-EVIDENCE) ────────────────────────────────────
echo "==> [10/17] evidence hashes (the master identity's integrity lanes)"

# night-art-master-1: the asset-governance standard's enforcement
# seat (docs/MASTER-ASSET-GOVERNANCE.md). Three independent hash
# lanes over the IP-EVIDENCE provenance record plus the frozen
# master's byte-identity with its active copy — one recipe writes
# the manifests (scripts/dev/generate-evidence-manifests.sh), so a
# hand-edited manifest or an edited master byte fails here before it
# can reach main. The skip contract matches the estate's wholesale
# rule (the zylaxion section-15 shape): b3sum or python3 absent
# locally warns and skips, the CI seat installs the pinned 1.8.7
# tool so the lane never sleeps on a push.
if command -v b3sum >/dev/null 2>&1 && command -v python3 >/dev/null 2>&1; then
    if bash scripts/gates/check-evidence-hashes.sh; then
        ok "[10] evidence hashes: three lanes verify, the frozen master is intact"
    else
        section_fail 10 "the evidence hash gate failed — see the findings above"
    fi
else
    echo -e "${YELLOW}[gate-keepers]${NC} [10] SKIP: b3sum or python3 not installed — the CI seat installs the pinned 1.8.7 tool so this lane never sleeps on a push (locally: cargo install b3sum)." >&2
fi

# ── [11/17] Release parity (the alias/matrix optimization-tier contract) ────
echo "==> [11/17] release parity (the alias/matrix optimization-tier contract)"

# night-infra-1: the build-from-source law's enforcement seat. Every
# release matrix leg in .github/workflows/release.yml must ride a
# named .cargo/config.toml alias carrying the SAME -C codegen tokens
# (the target-cpu tier AND the -Wl,-z,now full-RELRO hardening) — a
# local alias build is then the same optimization tier the release
# ships, and no script lane ever invents ad-hoc RUSTFLAGS. Since
# night-cybermaster-7 the same gate holds the label-stamp law: each
# alias stamps env.ZENICTRA_BUILD="local-pro-<platform>", the value
# -V's Build: line reports — an alias without it compiles the tier
# and then reports the plain-build fallback.
if bash scripts/gates/check-release-parity.sh; then
    ok "[11] release parity: every live matrix leg's -C tokens equal its alias's, and every alias stamps its local-pro build label"
else
    section_fail 11 "the alias/matrix parity gate or the label-stamp law failed — see the findings above"
fi

# ── [12/17] Version parity (the read-only CI arm of the bump) ────────────────
echo "==> [12/17] version parity (the read-only CI arm of the bump)"

# night-infra-1: between bumps, the root version must equal every
# own-version sibling manifest the bump's scan discovers, every
# sibling lock its manifest, and the root lock the root package —
# the gate imports the bump's own scan functions, so the two can
# never disagree about what a lane is.
if bash scripts/gates/check-version-parity.sh; then
    ok "[12] version parity: root, every sibling manifest, and every lock agree"
else
    section_fail 12 "the version parity gate failed — see the findings above"
fi

# ── [13/17] Prebuilt eBPF parity (the registry lane's provenance pins) ──────
echo "==> [13/17] prebuilt eBPF parity (the registry lane's provenance pins)"

# night-independent-4: the ebpf-prebuilt/ lane carries the
# maintainer-built tap object a registry extract stages (cargo's
# package walk cannot carry the nested ebpf/ package). Its pins —
# the tree hash, the object blake3 + size, the toolchain pin, the
# version mirror, the BTF-free posture — are enforced here on every
# push, so the shipped object can never silently fall behind the
# sources it claims to carry.
if bash scripts/gates/check-prebuilt-parity.sh; then
    ok "[13] prebuilt parity: the registry lane matches the ebpf/ tree and the pins hold"
else
    section_fail 13 "the prebuilt parity gate failed — regenerate the lane: ./scripts/dev/regenerate-ebpf-prebuilt.sh"
fi

# ── [14/17] Version-to batteries (the bump's regression tests) ───────────────
echo "==> [14/17] version-to batteries (the bump's regression tests)"

# night-infra-1: the bump lane is code, and code regresses — the
# ledger battery (thirteen fixtures over the changelog pre-flight:
# the one-line write, the no-carry law, idempotence, the refusal
# shapes, the relocation, the semver gate, the comparator, the
# stranded-line heal) and the discovery battery (eleven fixtures
# over the sibling scan: deep lanes, /target//vendor//.git
# invisibility, deterministic rewrites). Both green means the one
# sanctioned bump tool still moves every lane it claims to move —
# and nothing it does not. The batteries print their own fixture
# verdicts; the orchestrator shows them through.
if bash scripts/dev/test-version-to-changelog.sh; then
    ok "[14] version-to changelog battery: green"
else
    section_fail 14 "the changelog ledger battery failed — run scripts/dev/test-version-to-changelog.sh for the findings"
fi
if bash scripts/dev/test-version-to-sibling-scan.sh; then
    ok "[14] version-to sibling-scan battery: green"
else
    section_fail 14 "the sibling-scan battery failed — run scripts/dev/test-version-to-sibling-scan.sh for the findings"
fi
# night-oQs-1: the CLA/DCO gate's own fixture matrix (the author's
# sign-off, the third-party sign-off, the missing identity, the
# exemptions) rode no lane before — the gate could regress unnoticed.
if bash scripts/ci/cla-dco-gate.sh --self-test | tail -1 | grep -q ' 0 failed'; then
    ok "[14] cla-dco gate battery: green"
else
    section_fail 14 "the CLA/DCO gate self-test failed — run scripts/ci/cla-dco-gate.sh --self-test for the findings"
fi

# ── [15/17] Rust source LOC cap + src root layout (night-cybercryo-3) ───────
echo "==> [15/17] Rust source LOC cap + src root layout (check-loc.sh)"

# night-cybercryo-3 (the zyntralium twin, NIGHT-improve-44's law
# carried over): every .rs file in the tree stays under the hard
# 600-line cap — no exemptions, no markers; over the cap means
# SPLIT, the same hour, precision kept. The same walk enforces the
# src/ root single-file policy (src/ root holds only main.rs).
# HARD (night-cybercryo-10, the burn-down window closed): the law's
# TEMP-WARN retired. Eleven pre-split files sat over the cap from
# before the law landed; nine split across the earlier waves
# (settings, player, config, loader, kani_proofs, font, inject,
# settings_tests, config_tests) and the last two split here —
# scene_tests into six parts (night-cybercryo-8) and
# scene_paint_tests into five (night-cybercryo-9), each a pure move
# at the #[test] boundaries with the gates green in between. The
# tree is green: the section fails the run again, the way the law
# always meant to.
if bash scripts/gates/check-loc.sh 2>&1 | tail -25; then
    ok "[15] LOC cap + src root layout: all Rust files within the 600-line law"
else
    section_fail 15 "LOC cap + src root layout: over-cap file(s) named above (the no-mercy law is hard: SPLIT before pushing)"
fi

# night-oQs-1: the stdout writer law — every stdout write that can run
# while the gate is OPEN rides the broken-pipe-safe writer. A raw
# println! there panics on a dead reader, unwinds through the player
# loop, and skips the gate cleanup; the gate names the line.
if bash scripts/gates/check-stdout-print.sh; then
    ok "[15] stdout writer: every open-gate stdout write is broken-pipe-safe"
else
    section_fail 15 "raw stdout writes inside the player's open-gate lane (named above) — a dead reader would panic past the gate cleanup"
fi

# ── [16/17] Scripts LOC cap (night-cybercryo-3) ──────────────────────────────
echo "==> [16/17] Scripts LOC cap (check-scripts-loc.sh, limit 1000)"

# night-cybercryo-3 (the zyntralium twin, NIGHT-lts-2's law carried
# over): every script under scripts/ stays under the hard 1000-line
# cap; a script over it passes ONLY with a self-declared
# `# LOC_EXEMPT:` marker plus a one-line justification (tracked
# migration debt, not silent rot).
if bash scripts/gates/check-scripts-loc.sh 2>&1 | tail -25; then
    ok "[16] scripts LOC cap: every script within 1000 lines or declared exempt"
else
    section_fail 16 "scripts LOC cap: script(s) over 1000 lines without a valid exemption marker"
fi

# ── [17/17] Docs index completeness (night-cybermaster-6) ───────────────────
echo "==> [17/17] Docs index completeness (check-docs-index.sh)"

# The index is the map, the files are the territory. The failure
# mode is real: nine dated records and the dependency ledger sat
# unindexed because nothing read the directory against the index.
if bash scripts/gates/check-docs-index.sh 2>&1; then
    :
else
    section_fail 17 "docs index: a docs/ page unindexed or a relative link dangling — see the findings above"
fi

# ── Verdict ─────────────────────────────────────────────────────────────────
if [ "$fail" -ne 0 ]; then
    die "one or more gates failed — fix them before committing."
fi

ok "all gates passed."
