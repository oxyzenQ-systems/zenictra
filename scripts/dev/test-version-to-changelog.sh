#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux input-tap tool; no other OS is supported.
# =============================================================================
# VERSION-TO-.SH CHANGELOG LEDGER TEST BATTERY (night-infra-1, re-cut on the
# zyntralium shape at night-cybermaster-7)
# =============================================================================
# The changelog lane of scripts/dev/version-to.sh under test: the ledger
# functions are extracted VERBATIM from the shipped script at runtime —
# the battery runs the functions a bump will actually run, never a copy
# that can drift.
#
# The law under test (the owner's word: the bump writes the version
# under the release section and moves NOTHING else): the pre-flight
# shape checks, the semver gate, the verified splice, and the absence
# of any carry. Fixtures:
#   F1  the real ledger, a step-up bump — exactly ONE line added (the
#       version on top of ## [Released]); every other byte identical
#   F2  the running notes and the detail sections never move (the
#       carry is gone): a seeded ## [Unreleased] body stays put
#   F3  idempotence — a re-run at the recorded version writes nothing
#   F4  a fresh ledger (no ## [Released] yet) — created above
#       ## [Unreleased], verified, the body untouched
#   F5  no anchor at all — warn, write nothing
#   F6  foreign content inside ## [Released] — refuse, file untouched
#   F7  the blank spacer under the heading gone — refuse, untouched
#   F8  two ## [Released] headings — refuse, untouched
#   F9  ## [Released] below ## [Unreleased], pure shape (spacers
#       included) — relocated above, verified
#   F10 ## [Released] below ## [Unreleased] with foreign content —
#       refuse, untouched
#   F11 the semver gate — a downgrade refuses; the pre-release
#       promotion passes; --force records the reset at the top
#   F12 the ver_lt comparator — SemVer 2.0.0 section 11 precedence
#   F13 a version line stranded OUTSIDE the block — deleted, spliced
#       inside exactly once
# Usage: ./scripts/dev/test-version-to-changelog.sh   (exit 0 = all green)
# =============================================================================
set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "${SCRIPT_DIR}"

# The shell brand palette, the same lane version-to.sh runs on.
# shellcheck disable=SC1091 source=scripts/lib/ux_palette.sh
. "${SCRIPT_DIR}/scripts/lib/ux_palette.sh"

SCRIPT="${SCRIPT_DIR}/scripts/dev/version-to.sh"
WORK="$(mktemp -d)"
trap 'rm -rf "${WORK}"' EXIT

# Extract the ledger functions verbatim from the shipped script.
sed -n '/^ledger_versions() {/,/^}/p;/^ver_lt() {/,/^}/p;/^ledger_relocate_released_block() {/,/^}/p;/^git_release_history() {/,/^}/p;/^ledger_preflight() {/,/^}/p' \
    "${SCRIPT}" > "${WORK}/funcs.sh"
if [ ! -s "${WORK}/funcs.sh" ]; then
    echo "FATAL: the function extraction from ${SCRIPT} produced nothing" >&2
    exit 2
fi
for fn in ledger_versions ver_lt ledger_relocate_released_block git_release_history ledger_preflight; do
    grep -q "^${fn}() {" "${WORK}/funcs.sh" || { echo "FATAL: ${fn} not extracted from ${SCRIPT}" >&2; exit 2; }
done

PASS=0
FAIL=0
ok() { PASS=$((PASS+1)); echo "  PASS: $1"; }
bad() { FAIL=$((FAIL+1)); echo "  FAIL: $1"; printf '    expected: %s\n    actual:   %s\n' "$2" "$3"; }
check() { if [ "$2" = "$3" ]; then ok "$1"; else bad "$1" "$2" "$3"; fi; }

# run_preflight <version> [force] — the pre-flight in a subshell of the
# work dir (a refusal exits 1 there, never the battery).
run_preflight() {
    local ver="$1" force="${2:-false}"
    (cd "${WORK}" && FORCE="${force}" LEDGER_MUTATED=false && . "${WORK}/funcs.sh" && ledger_preflight "${ver}") > "${WORK}/out.txt" 2>&1
    echo $? > "${WORK}/rc.txt"
    return 0
}
rc_of() { cat "${WORK}/rc.txt"; }
top_line() { awk '/^## \[Released\]$/{getline; getline; print; exit}' "${WORK}/CHANGELOG.md"; }
unreleased_body() { awk '/^## \[Unreleased\]$/{f=1;next} f&&/^## /{exit} f{print}' "${WORK}/CHANGELOG.md"; }

# ── F1: the real ledger, one line added ───────────────────────────────────
cp "${SCRIPT_DIR}/CHANGELOG.md" "${WORK}/CHANGELOG.md"
cp "${SCRIPT_DIR}/CHANGELOG.md" "${WORK}/before.md"
run_preflight "99.0.0"
check "F1 exit" "0" "$(rc_of)"
check "F1 the version on top" "v99.0.0" "$(top_line)"
# Exactly one added line, nothing removed or moved: diff counts.
check "F1 added lines" "1" "$(diff "${WORK}/before.md" "${WORK}/CHANGELOG.md" | grep -c '^>' )"
check "F1 removed lines" "0" "$(diff "${WORK}/before.md" "${WORK}/CHANGELOG.md" | grep -c '^<')"
check "F1 the old top is now second" "$(awk '/^## \[Released\]$/{getline; getline; print; exit}' "${WORK}/before.md")" "$(awk '/^## \[Released\]$/{getline; getline; getline; print; exit}' "${WORK}/CHANGELOG.md")"
grep -q 'verified in place' "${WORK}/out.txt" && ok "F1 the verified-splice verdict printed" || bad "F1 the verified-splice verdict printed" "verified in place" "$(cat "${WORK}/out.txt")"
check "F1 Released above Unreleased" "yes" \
    "$([ "$(grep -n '^## \[Released\]$' "${WORK}/CHANGELOG.md" | cut -d: -f1)" -lt "$(grep -n '^## \[Unreleased\]$' "${WORK}/CHANGELOG.md" | cut -d: -f1)" ] && echo yes || echo no)"
cp "${WORK}/CHANGELOG.md" "${WORK}/f1.result"

# ── F2: the carry is gone — notes and detail sections never move ─────────
cp "${SCRIPT_DIR}/CHANGELOG.md" "${WORK}/CHANGELOG.md"
# Seed a running body under the live ## [Unreleased] heading (the live
# section is empty between cycles) and a detail section of the owner's.
awk '
    /^## \[Unreleased\]$/ && !done {
        print
        print ""
        print "### Changed"
        print ""
        print "- seed-alpha the running notes the owner wrote"
        print "- seed-beta the second line"
        done = 1
        next
    }
    { print }
' "${WORK}/CHANGELOG.md" > "${WORK}/f2.seed"
cp "${WORK}/f2.seed" "${WORK}/CHANGELOG.md"
cp "${WORK}/f2.seed" "${WORK}/f2.before"
run_preflight "99.0.1"
check "F2 exit" "0" "$(rc_of)"
check "F2 the running body is byte-identical" "$(awk '/^## \[Unreleased\]$/{f=1;next} f&&/^## /{exit} f{print}' "${WORK}/f2.before")" "$(unreleased_body)"
check "F2 no versioned section was created" "0" "$(grep -c '^## \[v99\.0\.1\]' "${WORK}/CHANGELOG.md")"
check "F2 only one line added" "1" "$(diff "${WORK}/f2.before" "${WORK}/CHANGELOG.md" | grep -c '^>')"
check "F2 the owner's detail sections intact" "$(grep -c '^## \[v' "${WORK}/f2.before")" "$(grep -c '^## \[v' "${WORK}/CHANGELOG.md")"

# ── F3: idempotence ───────────────────────────────────────────────────────
cp "${WORK}/f1.result" "${WORK}/CHANGELOG.md"
cp "${WORK}/f1.result" "${WORK}/f3.before"
run_preflight "99.0.0"
if diff -q "${WORK}/f3.before" "${WORK}/CHANGELOG.md" > /dev/null; then ok "F3 no change on a re-run"; else bad "F3 no change on a re-run" "identical" "changed"; fi
grep -q 'already recorded' "${WORK}/out.txt" && ok "F3 the recorded verdict printed" || bad "F3 the recorded verdict printed" "already recorded" "$(cat "${WORK}/out.txt")"

# ── F4: a fresh ledger ────────────────────────────────────────────────────
printf '# Changelog\n\n## [Unreleased]\n\n### Added\n\n- first cycle\n' > "${WORK}/f4.seed"
cp "${WORK}/f4.seed" "${WORK}/CHANGELOG.md"
run_preflight "1.0.0"
check "F4 exit" "0" "$(rc_of)"
check "F4 created with the version on top" "v1.0.0" "$(top_line)"
check "F4 shape" "## [Released]|v1.0.0|## [Unreleased]" "$(grep -v '^$' "${WORK}/CHANGELOG.md" | sed -n '2,4p' | paste -sd'|')"
check "F4 the body untouched" "$(awk '/^## \[Unreleased\]$/{f=1;next} f{print}' "${WORK}/f4.seed")" "$(unreleased_body)"

# ── F5: no anchor at all ──────────────────────────────────────────────────
printf '# Changelog\n\nJust prose.\n' > "${WORK}/f5.seed"
cp "${WORK}/f5.seed" "${WORK}/CHANGELOG.md"
run_preflight "99.0.0"
check "F5 exit" "0" "$(rc_of)"
if diff -q "${WORK}/f5.seed" "${WORK}/CHANGELOG.md" > /dev/null; then ok "F5 untouched"; else bad "F5 untouched" "identical" "changed"; fi

# ── F6: foreign content inside the block ──────────────────────────────────
printf '# Changelog\n\n## [Released]\n\nv0.1.0\nsome stray prose\n\n## [Unreleased]\n' > "${WORK}/f6.seed"
cp "${WORK}/f6.seed" "${WORK}/CHANGELOG.md"
run_preflight "0.2.0"
check "F6 exit" "1" "$(rc_of)"
if diff -q "${WORK}/f6.seed" "${WORK}/CHANGELOG.md" > /dev/null; then ok "F6 untouched"; else bad "F6 untouched" "identical" "changed"; fi
grep -q 'foreign content' "${WORK}/out.txt" && ok "F6 names the law" || bad "F6 names the law" "foreign content" "$(cat "${WORK}/out.txt")"

# ── F7: the spacer under the heading gone ─────────────────────────────────
printf '# Changelog\n\n## [Released]\nv0.1.0\n\n## [Unreleased]\n' > "${WORK}/f7.seed"
cp "${WORK}/f7.seed" "${WORK}/CHANGELOG.md"
run_preflight "0.2.0"
check "F7 exit" "1" "$(rc_of)"
if diff -q "${WORK}/f7.seed" "${WORK}/CHANGELOG.md" > /dev/null; then ok "F7 untouched"; else bad "F7 untouched" "identical" "changed"; fi
grep -q 'spacer' "${WORK}/out.txt" && ok "F7 names the law" || bad "F7 names the law" "spacer" "$(cat "${WORK}/out.txt")"

# ── F8: two Released headings ─────────────────────────────────────────────
printf '# Changelog\n\n## [Released]\n\nv0.1.0\n\n## [Unreleased]\n\n## [Released]\n\nv0.0.9\n' > "${WORK}/f8.seed"
cp "${WORK}/f8.seed" "${WORK}/CHANGELOG.md"
run_preflight "0.2.0"
check "F8 exit" "1" "$(rc_of)"
if diff -q "${WORK}/f8.seed" "${WORK}/CHANGELOG.md" > /dev/null; then ok "F8 untouched"; else bad "F8 untouched" "identical" "changed"; fi
grep -q 'exactly one of each' "${WORK}/out.txt" && ok "F8 names the law" || bad "F8 names the law" "exactly one of each" "$(cat "${WORK}/out.txt")"

# ── F9: Released below Unreleased, pure shape — relocates ─────────────────
# The blank spacers inside the block are the owner's shape, not foreign
# content: a filter that read them as junk would refuse every real ledger.
printf '# Changelog\n\n## [Unreleased]\n\n### Added\n\n- running note\n\n## [Released]\n\nv0.1.0\n\nv0.0.9\n' > "${WORK}/f9.seed"
cp "${WORK}/f9.seed" "${WORK}/CHANGELOG.md"
run_preflight "0.2.0"
check "F9 exit" "0" "$(rc_of)"
check "F9 order after the relocation + splice" "## [Released]|## [Unreleased]" "$(grep '^## \[[RU]' "${WORK}/CHANGELOG.md" | paste -sd'|')"
check "F9 the version on top" "v0.2.0" "$(top_line)"
check "F9 the ledger's lines in order" "v0.2.0|v0.1.0|v0.0.9" "$(grep -E '^v[0-9]' "${WORK}/CHANGELOG.md" | paste -sd'|')"
check "F9 the running note stayed" "1" "$(grep -c 'running note' "${WORK}/CHANGELOG.md")"
grep -q 'relocated above' "${WORK}/out.txt" && ok "F9 the relocation announced itself" || bad "F9 the relocation announced itself" "relocated above" "$(cat "${WORK}/out.txt")"

# ── F10: Released below Unreleased with foreign content ───────────────────
printf '# Changelog\n\n## [Unreleased]\n\n## [Released]\n\nv0.1.0\nstray prose\n' > "${WORK}/f10.seed"
cp "${WORK}/f10.seed" "${WORK}/CHANGELOG.md"
run_preflight "0.2.0"
check "F10 exit" "1" "$(rc_of)"
if diff -q "${WORK}/f10.seed" "${WORK}/CHANGELOG.md" > /dev/null; then ok "F10 untouched"; else bad "F10 untouched" "identical" "changed"; fi

# ── F11: the semver gate ──────────────────────────────────────────────────
printf '# Changelog\n\n## [Released]\n\nv1.0.0-rc.1\n\n## [Unreleased]\n' > "${WORK}/gate.seed"
cp "${WORK}/gate.seed" "${WORK}/CHANGELOG.md"
run_preflight "0.9.0"
check "F11 a downgrade refuses" "1" "$(rc_of)"
if diff -q "${WORK}/gate.seed" "${WORK}/CHANGELOG.md" > /dev/null; then ok "F11 the downgrade wrote nothing"; else bad "F11 the downgrade wrote nothing" "identical" "changed"; fi
grep -q 'not a step up' "${WORK}/out.txt" && ok "F11 the refusal names the law and the --force door" || bad "F11 the refusal names the law and the --force door" "not a step up" "$(cat "${WORK}/out.txt")"
cp "${WORK}/gate.seed" "${WORK}/CHANGELOG.md"
run_preflight "1.0.0"
check "F11 the pre-release promotion passes" "0" "$(rc_of)"
check "F11 the promotion lands on top" "v1.0.0" "$(top_line)"
cp "${WORK}/gate.seed" "${WORK}/CHANGELOG.md"
run_preflight "1.0.0-rc.1"
check "F11 a re-run at the recorded top is idempotent" "0" "$(rc_of)"
grep -q 'already recorded' "${WORK}/out.txt" && ok "F11 the recorded top re-run writes nothing" || bad "F11 the recorded top re-run writes nothing" "already recorded" "$(cat "${WORK}/out.txt")"
cp "${WORK}/gate.seed" "${WORK}/CHANGELOG.md"
run_preflight "0.9.0" true
check "F11 --force records the reset" "0" "$(rc_of)"
check "F11 the reset takes the top position" "v0.9.0" "$(top_line)"
grep -q 'release-line reset recorded' "${WORK}/out.txt" && ok "F11 the reset is named as such" || bad "F11 the reset is named as such" "release-line reset recorded" "$(cat "${WORK}/out.txt")"

# ── F12: the ver_lt comparator (SemVer 2.0.0 section 11) ──────────────────
(cd "${WORK}" && . "${WORK}/funcs.sh"
    lt() { if ver_lt "$1" "$2"; then echo lt; else echo ge; fi; }
    printf '%s\n' \
        "$(lt 1.0.0-rc.1 1.0.0)" \
        "$(lt 1.0.0 1.0.0-rc.1)" \
        "$(lt 1.0.0-rc.3 1.0.0-rc.2)" \
        "$(lt 1.0.0-rc.2 1.0.0-rc.10)" \
        "$(lt 1.0.0-alpha 1.0.0-alpha.1)" \
        "$(lt 1.0.0-alpha 1.0.0-beta)" \
        "$(lt 1.0.0-1 1.0.0-alpha)" \
        "$(lt 1.0.0 1.0.0)" \
        "$(lt 1.9.9 1.10.0)" \
        "$(lt 80.5.0 80.5.0-rc.3)"
) > "${WORK}/f12.txt"
check "F12 comparator verdicts" "lt|ge|ge|lt|lt|lt|lt|ge|lt|ge" "$(paste -sd'|' "${WORK}/f12.txt")"

# ── F13: a version line stranded outside the block ────────────────────────
printf '# Changelog\n\nv0.2.0\n\n## [Released]\n\nv0.1.0\n\n## [Unreleased]\n' > "${WORK}/f13.seed"
cp "${WORK}/f13.seed" "${WORK}/CHANGELOG.md"
run_preflight "0.2.0"
check "F13 exit" "0" "$(rc_of)"
check "F13 the version on top of the block" "v0.2.0" "$(top_line)"
check "F13 the line exists exactly once in the file" "1" "$(grep -cxF 'v0.2.0' "${WORK}/CHANGELOG.md")"
check "F13 the stray above the heading is gone" "0" "$(awk '/^## \[Released\]$/{exit} /^v0\.2\.0$/{c++} END{print c+0}' "${WORK}/CHANGELOG.md")"

echo ""
echo "RESULT: ${PASS} passed, ${FAIL} failed"
[ "${FAIL}" -eq 0 ]
