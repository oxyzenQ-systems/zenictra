#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux input-tap tool; no other OS is supported.
# =============================================================================
# THE VERSION MANAGER — ONE COMMAND, EVERY LANE (night-infra-1, the
# zylaxion version-to.sh ported; the changelog lane re-cut on the
# zyntralium shape at night-cybermaster-7)
# =============================================================================
# Centralized version management — update ALL files from a single command.
#
# Usage:
#   ./scripts/dev/version-to.sh v0.2.0          # Update to v0.2.0
#   ./scripts/dev/version-to.sh v0.2.0 --commit # Update and auto-commit
#   ./scripts/dev/version-to.sh v0.2.0 --force  # Record a deliberate
#                                               # release-line reset
#   ./scripts/dev/version-to.sh                 # Show current version
#
# Single source of truth: the root Cargo.toml [package] version.
# Files updated:
#   Cargo.toml                     (the source of truth itself)
#   Cargo.lock                     (the root package entry, cargo-synced)
#   CHANGELOG.md                   (the release ledger line — and nothing else)
#   any sibling Cargo.toml that carries its OWN version line
#                                  (the sibling_scan() law honors every
#                                  such manifest the find turns up; today
#                                  that is ebpf/ and fuzz/, both carrying
#                                  their own version = line, both mirrored
#                                  on every bump. The find turns up LANE
#                                  manifests only — any /target/, /vendor/
#                                  or /.git/ path segment is excluded
#                                  wherever it sits, so cargo-package
#                                  extractions and vendored upstream
#                                  manifests are never rewritten as if
#                                  they were a lane)
# Files auto-derived: scripts/build.sh (reads from Cargo.toml), the binary
# (env!("CARGO_PKG_VERSION")). README.md is probed for a version surface and
# reported honestly either way (the zelynic NIGHT-hunt-32 rule: never claim a
# rewrite that did not happen — the README carries the self-resolving
# download lanes and zero hardcoded versions, so the probe's honest
# no-surface verdict is the expected steady state here).
# The registry lane (night-independent-4): a git checkout builds the tap
# object from source; the ebpf-prebuilt/ pins serve the registry install
# and are re-verified after the manifest rewrite — regenerated through the
# one-writer script when the bump itself staled them, never when a lane
# was already stale before the bump.
# The changelog ledger (night-ledger-1, re-cut on the zyntralium shape at
# night-cybermaster-7 — the owner's word: the bump is SIMPLE, it writes the
# bumped version under the release section and moves nothing): a bump is a
# release event, and the ledger records it the same way the Cargo files do
# — the bare version line under the "## [Released]" heading, newest first,
# pre-release and stable alike. That is the WHOLE write. The running notes
# under "## [Unreleased]" stay where the owner wrote them; no section is
# carried, spliced, dated or titled by this tool (the detail carry it once
# performed is gone). The release-detail sections the ledger carries below
# the version lines are the owner's record and are never touched.
# The ledger work runs as a PRE-FLIGHT before any file is mutated (the
# zyntralium NIGHT-bump-1 law), under four laws — shape, semver, the
# verified splice, the release history — documented at ledger_preflight.
# The version mirror (gate-keepers section 4) and the version-parity gate
# (scripts/gates/check-version-parity.sh) hold the after-the-fact verdict;
# this script holds the write.
# =============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${SCRIPT_DIR}"

# Colors — the shell brand palette (the family night-cafe-1 palette):
# the RED/GREEN/YELLOW/NC usage sites map onto the tiers inside the
# palette, the same bytes the CLI renders, plain text when piped.
# shellcheck disable=SC1091 source=scripts/lib/ux_palette.sh
. "${SCRIPT_DIR}/scripts/lib/ux_palette.sh"

# Read current version from the root Cargo.toml (the package version).
current_version() {
    grep -m1 '^version = ' Cargo.toml | sed 's/.*"\(.*\)".*/\1/'
}

# Scan non-root manifests that carry their OWN version line. A
# workspace-inherit member (version.workspace = true) has none and is
# correctly absent here — its version moves with the root automatically.
# Discovery is the adaptive core of the bump — any manifest the repo
# authors, anywhere in the tree, rides every bump without this script
# ever naming it. But not every Cargo.toml a find turns up is a lane
# the repo authors. Two manifest classes are GENERATED or THIRD-PARTY,
# and rewriting them corrupts the tree:
#   - build artifacts: cargo package extracts target/package/<crate>/
#     with its own manifest (and a Cargo.toml.orig beside it), at any
#     depth — the root ./target/ exclusion never covers a nested
#     lane's target/, and a packaged lane planted a manifest the scan
#     would force-rewrite to the release version;
#   - vendored dependencies: vendor/<crate>/Cargo.toml pins the
#     upstream version behind .cargo-checksum.json — a rewrite ships
#     a checksum failure, not a lane.
# The exclusion is a path-SEGMENT law (any /target/, /vendor/ or
# /.git/ component, wherever it sits), not a root-prefix law: it holds
# for every lane the repo authors, so the scan stays adaptive and the
# generated trees stay invisible.
sibling_scan() {
    find . -name Cargo.toml -not -path '*/target/*' \
        -not -path '*/vendor/*' -not -path '*/.git/*' \
        -not -path './Cargo.toml' -print0 |
        while IFS= read -r -d '' f; do
            if grep -q '^version = ' "$f"; then
                local n v
                n="$(grep -m1 '^name = ' "$f" | sed 's/.*"\(.*\)".*/\1/')"
                v="$(grep -m1 '^version = ' "$f" | sed 's/.*"\(.*\)".*/\1/')"
                printf '%s\t%s\t%s\n' "$f" "$n" "$v"
            fi
        done
}

# Validate semver format (pre-release labels allowed: v0.2.0-rc.1 is
# the family's shape; a MAJOR.MINOR.PATCH-only regex would reject the
# family's own beta/rc convention).
validate_version() {
    local ver="$1"
    if ! echo "${ver}" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.]+)?$'; then
        echo -e "${RED}Error: Invalid version '${ver}'. Expected format: X.Y.Z or X.Y.Z-label${NC}" >&2
        exit 1
    fi
}

# ── The changelog ledger (the zyntralium shape, night-cybermaster-7) ───────
#
# The ledger BLOCK: from the "## [Released]" heading down to the first
# "## " heading that follows it — the next entry is a release-detail
# section ("## [vX.Y.Z] — ...") or "## [Unreleased]". Inside the block
# the owner's shape is pure: blank spacers and bare version lines. The
# detail sections below the version lines are the owner's record: they
# sit outside the block and no law here reads or rewrites them.

# The block's bare version lines, in file order (parsed, never assumed).
ledger_versions() {
    awk '/^## \[Released\]$/{f=1;next} f&&/^## /{exit} f&&/^v[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.]+)?$/' CHANGELOG.md
}

# ver_lt A B — true when A < B in SemVer 2.0.0 precedence.
# The comparator is hand-rolled on purpose (the zyntralium
# night-bump-1 lesson): GNU sort -V orders a shorter string before its
# own extensions, so the FINAL release v80.5.0 sorted BEFORE its own
# pre-release v80.5.0-rc.3 and a legitimate promotion read as a
# stale-tree downgrade. SemVer section 11 is the law instead:
#   - major/minor/patch compare numerically (leading zeros tolerated
#     via the 10# base);
#   - at a tied core, a pre-release sorts BEFORE the release it
#     belongs to (1.0.0-rc.3 < 1.0.0) — the promotion case;
#   - pre-release identifiers compare numerically when numeric,
#     lexically when not, numeric < alphanumeric, and the longer
#     identifier list sorts after when every preceding pair ties
#     (1.0.0-alpha < 1.0.0-alpha.1).
# Both inputs are validate_version-shaped X.Y.Z[-label]; a leading v
# is tolerated defensively. The comparator has its own fixtures in
# scripts/dev/test-version-to-changelog.sh — the promotion, the
# identifier rules, and the equality case.
ver_lt() {
    local a="${1#v}" b="${2#v}"
    local acore bcore apre bpre
    acore="${a}"
    bcore="${b}"
    apre=""
    bpre=""
    [[ "${acore}" == *-* ]] && {
        apre="${acore#*-}"
        acore="${acore%%-*}"
    }
    [[ "${bcore}" == *-* ]] && {
        bpre="${bcore#*-}"
        bcore="${bcore%%-*}"
    }
    local -a A B
    IFS=. read -r -a A <<<"${acore}"
    IFS=. read -r -a B <<<"${bcore}"
    local i
    for i in 0 1 2; do
        if ((10#${A[i]:-0} < 10#${B[i]:-0})); then return 0; fi
        if ((10#${A[i]:-0} > 10#${B[i]:-0})); then return 1; fi
    done
    # Tied core: a pre-release sorts BEFORE the release it belongs to.
    if [ -z "${apre}" ] && [ -z "${bpre}" ]; then return 1; fi
    if [ -n "${apre}" ] && [ -z "${bpre}" ]; then return 0; fi
    if [ -z "${apre}" ] && [ -n "${bpre}" ]; then return 1; fi
    # Both pre-release: the dot-separated identifiers, one past the
    # other; the loop always terminates — an exhausted side returns
    # inside the first three branches.
    local -a PA PB
    IFS=. read -r -a PA <<<"${apre}"
    IFS=. read -r -a PB <<<"${bpre}"
    local na nb
    local idx=0
    while :; do
        na="${PA[idx]:-}"
        nb="${PB[idx]:-}"
        if [ -z "${na}" ] && [ -z "${nb}" ]; then return 1; fi
        if [ -z "${na}" ]; then return 0; fi
        if [ -z "${nb}" ]; then return 1; fi
        if [[ "${na}" =~ ^[0-9]+$ && "${nb}" =~ ^[0-9]+$ ]]; then
            if ((10#${na} < 10#${nb})); then return 0; fi
            if ((10#${na} > 10#${nb})); then return 1; fi
        elif [[ "${na}" =~ ^[0-9]+$ ]]; then
            return 0
        elif [[ "${nb}" =~ ^[0-9]+$ ]]; then
            return 1
        else
            if [[ "${na}" < "${nb}" ]]; then return 0; fi
            if [[ "${na}" > "${nb}" ]]; then return 1; fi
        fi
        idx=$((idx + 1))
    done
}

# Relocate a ## [Released] block that sits BELOW ## [Unreleased] (law
# 1b): only the owner's pure shape relocates — heading, blank
# spacers, bare version lines, down to the next heading. The block
# moves above Unreleased and the result is re-verified; anything
# less honest refuses. Blank lines are part of the pure shape: a
# filter that read them as foreign content would refuse every real
# ledger (the reference's relocation carries exactly that blind spot
# — the blank spacer under the heading trips it).
LEDGER_MUTATED=false
ledger_relocate_released_block() {
    local rline="$1" block bad tmp end rnew uline
    end="$(awk -v s="${rline}" 'NR > s && /^## / { print NR - 1; exit }' CHANGELOG.md)"
    [ -n "${end}" ] || end="$(wc -l < CHANGELOG.md)"
    block="$(sed -n "${rline},${end}p" CHANGELOG.md)"
    bad="$(printf '%s\n' "${block}" | grep -vE '^(## \[Released\]|v[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.]+)?)$' | grep -v '^$' | head -3 || true)"
    if [ -n "${bad}" ]; then
        echo -e "${RED}FAIL:${NC} CHANGELOG.md        -> ## [Released] sits below ## [Unreleased] AND carries foreign content:" >&2
        printf '%s\n' "${bad}" >&2
        echo -e "  a ledger this script did not create is not one it rewrites — repair the shape by hand, then re-run." >&2
        exit 1
    fi
    local rest_file tail_file
    rest_file="$(mktemp)"
    tail_file="$(mktemp)"
    sed -n "1,$((rline - 1))p" CHANGELOG.md >"${rest_file}"
    sed -n "$((end + 1)),\$p" CHANGELOG.md >"${tail_file}"
    # The seam where the block stood: one blank line at most.
    if [ -s "${rest_file}" ] && [ -z "$(tail -n 1 "${rest_file}")" ] &&
        [ -s "${tail_file}" ] && [ -z "$(head -n 1 "${tail_file}")" ]; then
        sed -i '1{/^$/d}' "${tail_file}"
    fi
    cat "${tail_file}" >>"${rest_file}"
    tmp="$(mktemp)"
    # The block is the pure shape (heading, versions, blanks — no
    # backslashes), so awk -v carries it literally.
    awk -v blk="${block}" '
        /^## \[Unreleased\]$/ && !done {
            printf "%s\n\n", blk
            done = 1
        }
        { print }
    ' "${rest_file}" >"${tmp}"
    rm -f "${rest_file}" "${tail_file}"
    mv "${tmp}" CHANGELOG.md
    rnew="$(grep -n '^## \[Released\]$' CHANGELOG.md | cut -d: -f1)"
    uline="$(grep -n '^## \[Unreleased\]$' CHANGELOG.md | cut -d: -f1)"
    if [ -z "${rnew}" ] || [ -z "${uline}" ] || [ "${rnew}" -gt "${uline}" ]; then
        echo -e "${RED}FAIL:${NC} CHANGELOG.md        -> the relocation did not verify (## [Released] not above ## [Unreleased]) — the file was left as found." >&2
        exit 1
    fi
    LEDGER_MUTATED=true
    echo -e "  ${GREEN}OK${NC} CHANGELOG.md        -> ## [Released] relocated above ## [Unreleased] (the owner shape restored)"
}

# The release's git history (law 4): the commits since the previous
# release commit, printed at bump time — the association between the
# ledger line and the work it releases is verifiable in the same
# breath. The release commit is found by the family's subject shape
# ("release: vX.Y.Z"); a shallow clone or a hand-made release prints
# the honest fallback, never a guess.
git_release_history() {
    local ver="$1" prev prev_esc rel_commit count
    prev="$(ledger_versions | sed -n '2p')"
    if [ -z "${prev}" ]; then
        echo -e "  ${YELLOW}!${NC} release history     -> no previous release line under ## [Released] — nothing to diff against"
        return 0
    fi
    prev_esc="${prev//./\\.}"
    rel_commit="$(git log -E --grep "^release: ${prev_esc}( |$)" --format=%H -n 1 2>/dev/null || true)"
    if [ -z "${rel_commit}" ]; then
        echo -e "  ${YELLOW}!${NC} release history     -> no 'release: ${prev}' commit found in git history — showing the last 10 commits instead:"
        git log --oneline -10 2>/dev/null | sed 's/^/    /' || true
        return 0
    fi
    count="$(git log --oneline "${rel_commit}..HEAD" 2>/dev/null | wc -l)"
    echo -e "  ${GREEN}OK${NC} release history     -> ${count} commit(s) since ${prev} (${rel_commit:0:8}):"
    git log --oneline "${rel_commit}..HEAD" 2>/dev/null | head -15 | sed 's/^/    /' || true
    if [ "${count}" -gt 15 ]; then
        echo -e "    ... and $((count - 15)) more"
    fi
    return 0
}

# The whole ledger work, run as a PRE-FLIGHT before any file is
# mutated: the shape checks, the one healable repair, the semver
# gate, the verified splice, and the history summary. A re-run at a
# version the ledger already records is the idempotent recovery door:
# it heals the shape if it can and writes nothing.
#
#   Law 1 — shape: exactly one "## [Released]" and one
#   "## [Unreleased]" heading; Released FIRST (the pure block below
#   Unreleased relocates, loudly); inside the Released block nothing
#   but blank spacers and bare version lines, and the blank spacer
#   under the heading present. Foreign content inside the block
#   refuses — a ledger this script did not create is not one it
#   rewrites.
#
#   Law 2 — semver: a bump that is NOT a step up from the ledger's
#   top refuses (the stale-tree downgrade) unless --force records the
#   deliberate release-line reset. The gate runs ALWAYS, recorded or
#   not: an already-recorded version below the top is still a
#   downgrade of every manifest the bump would rewrite.
#
#   Law 3 — the verified splice: write, then VERIFY — the version
#   line must sit inside the Released block exactly once afterwards
#   with Released above Unreleased; any other outcome restores the
#   backup and fails the run. A version line never repeats; one
#   stranded OUTSIDE the block (the broken state) is deleted and the
#   splice records it where it belongs.
#
#   Law 4 — the release's git history, printed while it is made.
ledger_preflight() {
    local ver="v$1"
    if [ ! -f CHANGELOG.md ]; then
        echo -e "  ${YELLOW}!${NC} CHANGELOG.md        -> file absent, nothing to write"
        return 0
    fi

    # Law 1a: exactly one of each heading.
    local rcount ucount
    rcount="$(grep -c '^## \[Released\]$' CHANGELOG.md || true)"
    ucount="$(grep -c '^## \[Unreleased\]$' CHANGELOG.md || true)"
    if [ "${rcount}" -gt 1 ] || [ "${ucount}" -gt 1 ]; then
        echo -e "${RED}FAIL:${NC} CHANGELOG.md        -> ${rcount} '## [Released]' heading(s) and ${ucount} '## [Unreleased]' heading(s); expected exactly one of each. Repair the headings by hand, then re-run." >&2
        exit 1
    fi

    # Law 1b: Released must PRECEDE Unreleased.
    if [ "${rcount}" -eq 1 ] && [ "${ucount}" -eq 1 ]; then
        local rline uline
        rline="$(grep -n '^## \[Released\]$' CHANGELOG.md | cut -d: -f1)"
        uline="$(grep -n '^## \[Unreleased\]$' CHANGELOG.md | cut -d: -f1)"
        if [ "${rline}" -gt "${uline}" ]; then
            ledger_relocate_released_block "${rline}"
        fi
    fi

    # Law 1c: the owner's pure shape inside the Released block, and
    # the spacer under its heading (the shape the splice relies on).
    if [ "${rcount}" -eq 1 ]; then
        local junk
        junk="$(awk '/^## \[Released\]$/{f=1;next} f&&/^## /{exit} f&&!/^v[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9.]+)?$/&&!/^$/' CHANGELOG.md | head -3 || true)"
        if [ -n "${junk}" ]; then
            echo -e "${RED}FAIL:${NC} CHANGELOG.md        -> foreign content inside ## [Released] (the owner's shape is blank spacers + bare version lines):" >&2
            printf '%s\n' "${junk}" >&2
            echo -e "  a ledger this script did not create is not one it rewrites — repair the shape by hand, then re-run." >&2
            exit 1
        fi
        if [ -n "$(sed -n '/^## \[Released\]$/{n;p;}' CHANGELOG.md)" ]; then
            echo -e "${RED}FAIL:${NC} CHANGELOG.md        -> the blank spacer under ## [Released] is gone (the owner shape is heading, blank line, version lines). Restore the blank line, then re-run." >&2
            exit 1
        fi
    fi

    # Law 2: the semver gate.
    local top
    top="$(ledger_versions | head -1)"
    if [ -n "${top}" ] && ver_lt "${ver}" "${top}" && [ "${FORCE}" != true ]; then
        echo -e "${RED}FAIL:${NC} ${ver} is not a step up from the ledger's top (${top}) — a stale-tree downgrade, refused. A deliberate release-line reset is recorded with: ./scripts/dev/version-to.sh ${ver#v} --force" >&2
        exit 1
    fi
    if [ -n "${top}" ] && ver_lt "${ver}" "${top}" && [ "${FORCE}" = true ]; then
        echo -e "  ${YELLOW}!${NC} CHANGELOG.md        -> release-line reset recorded (--force): ${ver} takes the ledger's top position while sorting below ${top}"
    fi

    # The version line never repeats — and a line stranded OUTSIDE the
    # block heals in place: the strays go now, the splice below writes
    # the line where it belongs.
    local total inside tmp backup
    total="$(grep -cxF "${ver}" CHANGELOG.md || true)"
    inside="$(awk '/^## \[Released\]$/{f=1;next} f&&/^## /{exit} f' CHANGELOG.md | grep -cxF "${ver}" || true)"
    if [ "${total}" -gt 0 ] && [ "${inside}" -eq "${total}" ]; then
        echo -e "  ${GREEN}OK${NC} CHANGELOG.md        -> ${ver} already recorded in ## [Released]"
        return 0
    fi
    if [ "${total}" -gt 0 ]; then
        tmp="$(mktemp)"
        grep -vxF "${ver}" CHANGELOG.md >"${tmp}"
        mv "${tmp}" CHANGELOG.md
        LEDGER_MUTATED=true
        echo -e "  ${YELLOW}!${NC} CHANGELOG.md        -> ${ver} recorded OUTSIDE ## [Released] (${total} line(s), ${inside} inside) — deleted; the verified splice below records it properly"
    fi

    # Law 3: the splice, verified.
    tmp="$(mktemp)"
    backup="$(mktemp)"
    cp CHANGELOG.md "${backup}"
    if [ "${rcount}" -eq 1 ]; then
        # The block exists with its verified spacer — the new version
        # splices in under it, above the current top line.
        awk -v ver="${ver}" '
            /^## \[Released\]$/ && !done {
                print
                getline spacer
                print spacer
                print ver
                done = 1
                next
            }
            { print }
        ' CHANGELOG.md >"${tmp}"
        mv "${tmp}" CHANGELOG.md
    elif [ "${ucount}" -eq 1 ]; then
        # No block yet — create it above "## [Unreleased]".
        awk -v ver="${ver}" '
            /^## \[Unreleased\]$/ && !done {
                print "## [Released]"
                print ""
                print ver
                print ""
                done = 1
            }
            { print }
        ' CHANGELOG.md >"${tmp}"
        mv "${tmp}" CHANGELOG.md
    else
        rm -f "${tmp}" "${backup}"
        echo -e "  ${YELLOW}!${NC} CHANGELOG.md        -> no ## [Unreleased] anchor found — nothing to write"
        return 0
    fi
    LEDGER_MUTATED=true
    total="$(grep -cxF "${ver}" CHANGELOG.md || true)"
    inside="$(awk '/^## \[Released\]$/{f=1;next} f&&/^## /{exit} f' CHANGELOG.md | grep -cxF "${ver}" || true)"
    local order_ok=true rnow unow
    if [ "$(grep -c '^## \[Released\]$' CHANGELOG.md || true)" -eq 1 ] && [ "$(grep -c '^## \[Unreleased\]$' CHANGELOG.md || true)" -eq 1 ]; then
        rnow="$(grep -n '^## \[Released\]$' CHANGELOG.md | cut -d: -f1)"
        unow="$(grep -n '^## \[Unreleased\]$' CHANGELOG.md | cut -d: -f1)"
        [ "${rnow}" -lt "${unow}" ] || order_ok=false
    else
        order_ok=false
    fi
    if [ "${total}" -ne 1 ] || [ "${inside}" -ne 1 ] || [ "${order_ok}" != true ]; then
        mv "${backup}" CHANGELOG.md
        echo -e "${RED}FAIL:${NC} CHANGELOG.md        -> the ledger write did not verify (the version line must sit inside ## [Released] exactly once, with Released above Unreleased) — the file was restored, nothing kept." >&2
        exit 1
    fi
    rm -f "${tmp}" "${backup}"
    if [ "${rcount}" -eq 1 ]; then
        echo -e "  ${GREEN}OK${NC} CHANGELOG.md        -> ${ver} (## [Released], verified in place)"
    else
        echo -e "  ${GREEN}OK${NC} CHANGELOG.md        -> ${ver} (section created above ## [Unreleased], verified in place)"
    fi

    # Law 4: the release's git history, printed while it is being made.
    git_release_history "${ver}"
    return 0
}

# Sync Cargo.lock to the bumped package. cargo is the authority on
# its own lock format: `cargo update --workspace` moves the package
# version and stays frozen on third-party deps. Verified per entry
# name afterwards; a verification miss fails the bump at the honest
# wall (the caller owns the FAIL line) instead of letting a stale
# lock ambush the --locked builds downstream.
#
# The resync runs at two speeds. The weekly dep update rides CI —
# its Cargo.lock-only commit carries versions the pulling machine's
# registry index has never fetched, so the offline resync can die on
# resolution ("location searched: crates.io index") and the stale
# lock then ambushes both the lane refresh and install-on-my-machine
# with "cannot update the lock file ... because --locked was
# passed". The heal: offline first (the reproducibility door), then
# one named online pass — the registry is the source of truth for a
# version the lock already pins. Both speeds failing returns
# non-zero; the callers stop the bump with the tree's recovery
# named, before any --locked build can die.
cargo_resync_heal() {
    local where="${1:-root}"
    if cargo update --workspace --offline > /dev/null 2>&1; then
        return 0
    fi
    echo -e "  ${YELLOW}..${NC} Cargo.lock (${where})  -> offline resync blocked (a cold index entry behind a lock-only dep bump) — one online pass warms the registry cache"
    if cargo update --workspace > /dev/null 2>&1; then
        return 0
    fi
    return 1
}

lock_sync_and_verify() {
    local target="$1"
    if ! command -v cargo > /dev/null 2>&1; then
        echo -e "  ${YELLOW}!${NC} Cargo.lock          -> cargo not on PATH — run 'cargo update --workspace' manually"
        return 0
    fi
    cargo_resync_heal "root" || return 1
    local member entry_ver all_ok=1
    while IFS= read -r member; do
        entry_ver="$(grep -A1 "^name = \"${member}\"$" Cargo.lock | grep '^version = "' | head -1 | sed 's/^version = "\(.*\)"/\1/')"
        if [ "${entry_ver}" = "${target}" ]; then
            echo -e "  ${GREEN}OK${NC} Cargo.lock          -> ${member} version = ${target}"
        else
            echo -e "  ${YELLOW}!${NC} Cargo.lock          -> ${member}: expected ${target}, got ${entry_ver:-absent}"
            all_ok=0
        fi
    done < <(if [ -d crates ]; then
        find crates -maxdepth 2 -name Cargo.toml -print0 |
            xargs -0 -I{} sh -c 'grep -m1 "^name = " "{}" | sed "s/.*\"\(.*\)\".*/\1/"'
    else
        # No member manifests — verify the root entry through the
        # same manifest-path pipeline.
        printf './Cargo.toml\0'
    fi |
        xargs -0 -r grep -h -m1 '^name = ' |
        sed 's/name = "\(.*\)"/\1/')
    [ "${all_ok}" = "1" ]
}

# --- Sync each touched sibling's OWN Cargo.lock ---
# A sibling that carries its own version line can also carry its own
# DETACHED workspace lock (the ebpf lane does; the fuzz lane too). A
# stale sibling lock fails every --locked build of that lane — the
# nested eBPF build refuses to rewrite the lock, which is exactly the
# death shape a stale lane lock ships. cargo stays the authority on
# its own lock format, per lane; the rust-toolchain.toml beside the
# lock resolves the toolchain. A sibling that cannot resync at either
# speed stops the bump at the honest wall — a stale lane lock ships a
# CI failure, never a release.
sibling_lock_sync() {
    local manifest="$1"
    local dir name entry_ver
    dir="$(dirname "${manifest}")"
    [ -f "${dir}/Cargo.lock" ] || { echo -e "  ${YELLOW}!${NC} ${dir}/Cargo.lock  -> absent, nothing to sync"; return 0; }
    name="$(grep -m1 '^name = ' "${manifest}" | sed 's/.*"\(.*\)".*/\1/')"
    if (cd "${dir}" && cargo_resync_heal "${dir}"); then
        entry_ver="$(grep -A1 "^name = \"${name}\"$" "${dir}/Cargo.lock" | grep '^version = "' | head -1 | sed 's/^version = "\(.*\)"/\1/')"
        if [ "${entry_ver}" = "${NEW_VERSION}" ]; then
            echo -e "  ${GREEN}OK${NC} ${dir}/Cargo.lock  -> ${name} version = ${NEW_VERSION}"
        else
            echo -e "  ${YELLOW}!${NC} ${dir}/Cargo.lock  -> ${name}: expected ${NEW_VERSION}, got ${entry_ver:-absent}"
        fi
    else
        echo -e "  ${RED}FAIL${NC} ${dir}/Cargo.lock  -> resync impossible in ${dir}/ offline and online — the bump stops here ('git checkout -- .' discards the half-bump)"
        exit 1
    fi
}

# Show current version and exit
if [ $# -eq 0 ]; then
    echo -e "Current version: ${GREEN}v$(current_version)${NC}"
    echo ""
    echo "Usage: ./scripts/dev/version-to.sh v<VERSION> [--commit] [--force]"
    exit 0
fi

NEW_VERSION="${1#v}"
shift

COMMIT=false
FORCE=false
while [ $# -gt 0 ]; do
    case "${1}" in
    --commit | -c) COMMIT=true ;;
    --force | -f) FORCE=true ;;
    *)
        echo -e "${RED}Unknown option: ${1}${NC}" >&2
        exit 1
        ;;
    esac
    shift
done

validate_version "${NEW_VERSION}"
CURRENT=$(current_version)

# Sibling manifests with their own versions (the ebpf and fuzz
# lanes, discovered — never named). Empty is a legal state; the
# report line proves the scan ran.
SIBLINGS="$(sibling_scan)"
ALREADY=true
if [ "${CURRENT}" != "${NEW_VERSION}" ]; then
    ALREADY=false
else
    while IFS=$'\t' read -r f n v; do
        [ -z "$f" ] && continue
        if [ "${v}" != "${NEW_VERSION}" ]; then
            ALREADY=false
            break
        fi
    done <<< "${SIBLINGS}"
fi

# --- The changelog ledger, as a PRE-FLIGHT (before any file is mutated;
#     the zyntralium NIGHT-bump-1 law): the shape checks, the semver
#     gate and the verified splice all answer BEFORE a manifest moves.
#     A refused ledger (a broken shape, a downgrade without --force)
#     leaves the tree exactly as found. The ledger write is the bare
#     version line under ## [Released] — nothing is carried. ---
ledger_preflight "${NEW_VERSION}"

if [ "${ALREADY}" = "true" ]; then
    # The re-run is a recovery door, not a shrug. A bump that died at
    # the resync leaves a half-bumped tree — manifests at target,
    # locks stale — the exact wreckage the recovery must heal. A
    # re-run now runs the same healing legs the fresh bump runs:
    # the ledger pre-flight above (idempotent — a recorded version
    # writes nothing, a broken shape heals or refuses), then the
    # locks resync at two speeds. An honest completed bump re-runs
    # to a quiet no-op. The registry lane keeps this door honest: a
    # lane already in parity regenerates nothing.
    echo -e "${YELLOW}Already at v${NEW_VERSION} (root + all own-version siblings) — healing any half-bumped tree, not just reporting.${NC}"
    if [ -f Cargo.lock ]; then
        lock_sync_and_verify "${NEW_VERSION}" || {
            echo -e "  ${RED}FAIL${NC} Cargo.lock          -> could not be synced to v${NEW_VERSION} offline and online — the bump stops here ('git checkout -- .' discards the half-bump)"
            exit 1
        }
    fi
    while IFS=$'\t' read -r f n v; do
        [ -z "${f}" ] && continue
        sibling_lock_sync "${f}"
    done <<< "${SIBLINGS}"

    exit 0
fi

echo -e "Updating version: ${YELLOW}v${CURRENT}${NC} -> ${GREEN}v${NEW_VERSION}${NC}"
echo ""

# --- Update root Cargo.toml (source of truth) ---
# Only the [package] version line, never dependency versions.
if [ "${CURRENT}" = "${NEW_VERSION}" ]; then
    echo -e "  ${YELLOW}!${NC} Cargo.toml          -> already at v${NEW_VERSION} (a sibling lane alone drifted)"
else
    sed -i "0,/^version = \".*\"/s//version = \"${NEW_VERSION}\"/" Cargo.toml
    echo -e "  ${GREEN}OK${NC} Cargo.toml          -> ${NEW_VERSION}"
fi

# --- Sibling manifests that carry their own version ---
# The scan honors any manifest with its own version line, wherever a
# future lane appears (today: ebpf/, fuzz/). Members inheriting
# version.workspace = true need (and get) nothing here.
SIBLING_TOUCHED=()
if [ -z "${SIBLINGS}" ]; then
    echo -e "  ${GREEN}OK${NC} sibling manifests   -> none carry own versions (members inherit the root package)"
else
    while IFS=$'\t' read -r f n v; do
        [ -z "$f" ] && continue
        if [ "${v}" != "${NEW_VERSION}" ]; then
            sed -i "0,/^version = \".*\"/s//version = \"${NEW_VERSION}\"/" "$f"
            echo -e "  ${GREEN}OK${NC} ${f} -> ${NEW_VERSION}"
            SIBLING_TOUCHED+=("${f}")
        else
            echo -e "  ${YELLOW}!${NC} ${f} -> already at v${NEW_VERSION}"
        fi
    done <<< "${SIBLINGS}"
fi

# --- Sync + verify Cargo.lock (the root package entry) ---
# A failed sync is a stop, not a warning — the stale lock's real
# death comes later (the --locked lane refresh and
# install-on-my-machine), which is the ambush the bump now refuses
# to arrange.
if [ -f Cargo.lock ]; then
    lock_sync_and_verify "${NEW_VERSION}" || {
        echo -e "  ${RED}FAIL${NC} Cargo.lock          -> could not be synced to v${NEW_VERSION} offline and online — the bump stops here ('git checkout -- .' discards the half-bump, fix the registry cause, re-run)"
        exit 1
    }
fi

# --- Sync each touched sibling's OWN Cargo.lock ---
# (the sibling_lock_sync implementation lives beside
# lock_sync_and_verify, where the ALREADY-branch recovery door calls
# it too; the per-touched-sibling walk stays with the bump flow)
SIBLING_LOCKS=()
if [ "${#SIBLING_TOUCHED[@]}" -gt 0 ]; then
    for f in "${SIBLING_TOUCHED[@]}"; do
        [ -n "$f" ] || continue
        sibling_lock_sync "$f"
        dir="$(dirname "$f")"
        if [ -f "${dir}/Cargo.lock" ]; then
            SIBLING_LOCKS+=("${dir}/Cargo.lock")
        fi
    done
fi

# --- Update README.md (probed first — the zelynic NIGHT-hunt-32 rule) ---
README_HITS="$(grep -cE 'releases/download/v[0-9]|zenictra-v[0-9]+\.[0-9]+|^Version: v[0-9]' README.md 2>/dev/null || true)"
if [ "${README_HITS:-0}" -gt 0 ]; then
    # The literal-version law: swap the exact OLD version string for
    # the NEW one — no regex guesses at suffix shapes. A literal swap
    # handles ANY suffix — beta.1, rc.9, example.1 — because the
    # version is KNOWN at bump time, not patterned, and URLs pinned
    # to OLDER releases keep their own history.
    sed -i "s|releases/download/v${CURRENT}|releases/download/v${NEW_VERSION}|g" README.md
    sed -i "s|zenictra-v${CURRENT}-|zenictra-v${NEW_VERSION}-|g" README.md
    sed -i "s|Version: v.*|Version: v${NEW_VERSION}|" README.md
    echo -e "  ${GREEN}OK${NC} README.md           -> v${NEW_VERSION} (release URLs + versioned examples)"
else
    echo -e "  ${YELLOW}!${NC} README.md           -> no version surface found (no release URL / versioned example / Version line) — nothing to rewrite"
fi


# --- CHANGELOG.md: written by the ledger pre-flight above ---
# The version line under ## [Released] is the whole changelog write
# (night-cybermaster-7, the zyntralium shape); the running notes and
# the release-detail sections are the owner's and never move.
echo -e "  ${GREEN}OK${NC} CHANGELOG.md       -> the version line under ## [Released] (written by the ledger pre-flight; nothing carried)"

# --- scripts/build.sh reads dynamically from Cargo.toml, no update needed ---
echo -e "  ${GREEN}OK${NC} scripts/build.sh    -> auto (reads from Cargo.toml)"

# --- Binary reads from Cargo.toml via env!("CARGO_PKG_VERSION"), no update needed ---
echo -e "  ${GREEN}OK${NC} Binary (zenictra)   -> auto (reads from Cargo.toml)"

# --- The registry lane rides the bump (night-independent-4, the
#     zylaxion night-dinner-8 shape ported): the manifest rewrite
#     this run performed changed ebpf/Cargo.toml, and
#     ebpf-prebuilt/manifest.toml pins that tree (the tree hash AND
#     the [contract] version) — the lane regenerates through the
#     one-writer script and the parity gate re-verifies the fresh
#     pins, so the object a registry install embeds can never lag
#     the sources it claims to carry.
PREBUILT_TOUCHED=0
if bash scripts/gates/check-prebuilt-parity.sh >/dev/null 2>&1; then
    echo -e "  ${GREEN}OK${NC} ebpf-prebuilt/     -> lane pins still in parity"
else
    echo -e "  ${YELLOW}..${NC} ebpf-prebuilt/     -> lane pin stale on the bumped tree — auto-refreshing through the one-writer regenerate"
    if ./scripts/dev/regenerate-ebpf-prebuilt.sh >/dev/null 2>&1 \
        && bash scripts/gates/check-prebuilt-parity.sh >/dev/null 2>&1; then
        echo -e "  ${GREEN}OK${NC} ebpf-prebuilt/     -> lane regenerated in parity (commit ./ebpf/ + ./ebpf-prebuilt/ together)"
        PREBUILT_TOUCHED=1
    else
        echo -e "  ${YELLOW}!${NC} ebpf-prebuilt/     -> the refresh did not complete — finish by hand and commit the lane with its sources:"
        echo "    ./scripts/dev/bootstrap-ebpf.sh && ./scripts/dev/regenerate-ebpf-prebuilt.sh"
    fi
fi

echo ""
echo -e "${GREEN}Version updated to v${NEW_VERSION}${NC}"
# The staging hint names every file the run actually touched: a
# version bump that touches a detached sibling's manifest AND lock
# must never hint a partial `git add`.
STAGE_FILES=(Cargo.toml Cargo.lock CHANGELOG.md)
[ "${README_HITS:-0}" -gt 0 ] && STAGE_FILES+=(README.md)
[ "${PREBUILT_TOUCHED:-0}" -eq 1 ] && STAGE_FILES+=(ebpf-prebuilt/manifest.toml ebpf-prebuilt/zenictra-tap.o)
for f in "${SIBLING_TOUCHED[@]:-}"; do
    [ -n "$f" ] && STAGE_FILES+=("$f")
done
for f in "${SIBLING_LOCKS[@]:-}"; do
    [ -n "$f" ] && STAGE_FILES+=("$f")
done
echo "next: git add ${STAGE_FILES[*]} && git commit"


if [ "${COMMIT}" = "true" ]; then
    for f in "${STAGE_FILES[@]}"; do
        [ -e "$f" ] && git add "$f"
    done
    # The release commit carries the version alone (the family's
    # release shape); the ledger line and the commit name the same
    # version, so the history lane finds it by its subject.
    git commit -m "release: v${NEW_VERSION}"
    echo -e "${GREEN}OK Committed: release: v${NEW_VERSION}${NC}"
fi
