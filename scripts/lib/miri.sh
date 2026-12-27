#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# zenictra build module: miri (night-independent-2, the zylaxion
# runner shape ported to this estate).
#
# Miri (the undefined-behavior detector) integration: the stamp file
# contract, the status banner shown on every build.sh invocation, and
# the nightly-driven runner scoped to the pure-Rust test families
# that are rootless and side-effect-free by design.
#
# The compactness law (night-masterzen-2, the owner's own rule): no
# CI lane may run long past its budget until something cancels it.
# THE EIGHT-MINUTE OWNER LAW (night-decaf-1): no miri leg may RUN
# longer than eight minutes - not on a calm day, not on the loaded
# fleet's ~40-percent-slower days. The loaded-day measurements that
# forced the law: the scene lane 7m16s calm / 10m15s loaded BEFORE
# its seats seven through nine even existed (the comment's own
# numbers predate the estate's growth), the paint deep estate killed
# at the 16- and 24-minute walls twenty consecutive times, and the
# "instant" pure core green at 1241 s under fleet contention. A wall
# that kills healthy work is not a budget - the legs were re-cut so
# the budget holds before any wall is reached:
#
#   - `--bin zenictra`: the doc-test lane NEVER compiles under miri
#     - docs are prose, not UB surface (the interpreted run had
#     been building the doctest target after every unit family, a
#     lane the owner watched burn minutes "testing docs") - AND the
#     spike binary's duplicate copy never runs. `--bins` overrode
#     the overlay-spike's manifest `test = false` (night-caffeine-5,
#     the CI evidence: every scene family's leg ran its tests
#     TWICE - "running 9 tests" in both the main and the spike
#     harness - doubling every interpreted seat for bytes the main
#     harness had already verified). One bin, one home - the
#     manifest's own law, honored at last. The native `cargo test`
#     lanes still own the doctests.
#   - the fixtures' interpreted twins: the heavy paint pins run on
#     miri-sized canvases (the testkit law in src/overlay/scene.rs),
#   - THE LEG TABLE (below): the audited scope pre-cut at the weight
#     seams into eight legs, each <= four seats, the deep paint
#     estate alone on its leg. The table is the SINGLE SOURCE OF
#     TRUTH: the workflow's matrix is GENERATED from it (`--legs-json`
#     through a setup job), and a contributor runs one leg locally
#     with `--leg <slug>` - one implementation, two surfaces, zero
#     drift between what CI splits and what a contributor splits.
#   - THE COVERAGE NET (by construction): `--legs-json` fails loudly
#     if a leg's family filter reaches no audited family (a seat
#     drifted or renamed) or if an audited family is reached by no
#     leg (audited locally, never in CI). The lockstep law is no
#     longer a comment asking to be remembered - it is the gate that
#     turns red. It caught its first real drift on the day it
#     landed: overlay::font::field_tests rode the workflow's
#     pure-core leg while MIRI_AUDIT_MODULES had never heard of it.
#
# One implementation, two surfaces: the runner logic lives here (the
# audited-families list, the admission law, the stamp), dispatched by
# ./scripts/build.sh miri - so a contributor runs the same command
# locally that CI runs, and the stamp file contract (target/miri-stamp)
# means CI's verdict and the local banner read from the same source of
# truth. The workflow (.github/workflows/miri.yml) only installs the
# toolchain and calls the runner with --no-install.
#
# The admission law (what keeps the audited families honest): the
# families below are the pointer/alloc/UB surface, not the docs lane
# and not the kernel-object lane. A test that reads /proc, /sys, or
# the filesystem, spawns processes or threads, or calls the foreign
# libc ABI must never enter these families without
#   #[cfg_attr(miri, ignore = "<the reason>")]
# - it keeps running natively in every other lane (ci.yml's cargo
# test and the proof battery own the filesystem and kernel surface).
# The current families carry no ignores because they are pure by
# construction; this law is what keeps it true. A future burden test
# that slips in anyway dies loudly inside the workflow's fail-fast
# cap instead of hanging the runner.
#
# Scope (substring filters against the full test path; the filters
# mirror the src module paths):
#   - commands::             the verb decision core (the player's
#                            exit verdict ladder - pure math over
#                            the gate state)
#   - ebpf::args::tests      the input-event BTF-slot contract (the
#                            four-argument shim)
#   - ebpf::filter::tests    the observation-domain predicate (the
#                            single-sourced kernel filter)
#   - keys::tests            the evdev keycode table
#   - overlay::font::tests   the 5x7 glyph table
#   - overlay::scene::tests    the scene laws and the
#                            chrome pins (the console and pill
#                            geometry and ink - the compactness
#                            law's scene seam; the filter covers
#                            the family's split parts
#                            tests_2..tests_6, night-cybercryo-8)
#   - overlay::scene::paint_tests    the bubble renderer's paint
#                            pins (the heavy interpreted half - its
#                            own seam so CI runs it as its own job;
#                            the filter covers the family's split
#                            parts paint_tests_2..paint_tests_5,
#                            night-cybercryo-9)
#   The ebpf loader and pin families ride OUTSIDE the audited scope
#   (the kernel-object estate: their fixtures touch the filesystem
#   and the pin paths, shapes miri's isolated engine cannot run) -
#   the same boundary law the zylaxion estate carries.
#
# Miri flags: -Zmiri-disable-isolation is deliberately NOT set (the
# zylaxion contract, unchanged) - the audited families must stay
# deterministic; a test needing host isolation is a test bug, and
# miri failing loudly is the contract.
#
# Verification status is cached in target/miri-stamp (key=value
# format) so a build does not re-run miri; the banner at the start of
# every build.sh invocation reflects the stamp state:
#   - VERIFIED  - stamp commit == HEAD
#   - STALE     - stamp commit != HEAD (suggests a re-run)
#   - FAILED    - the last run had violations
#   - NEVER RUN - no stamp yet
#
# Sourced by scripts/build.sh - not a standalone executable (the
# shebang exists for the tree's 755-script permission law; the entry
# script owns argument parsing and dispatch).

# The runner's own defaults (the entry script's parser fills these).
MIRI_FILTER="${MIRI_FILTER:-}"
MIRI_NO_INSTALL="${MIRI_NO_INSTALL:-0}"
MIRI_FULL="${MIRI_FULL:-0}"
MIRI_LEG="${MIRI_LEG:-}"
MIRI_LIST_LEGS="${MIRI_LIST_LEGS:-0}"
MIRI_LEGS_JSON="${MIRI_LEGS_JSON:-0}"

# The stamp and the log anchor to the REPO ROOT, not to the caller's
# cwd: build.sh's cargo steps are manifest-anchored and the runner can
# be dispatched from any directory, so a cwd-relative stamp would read
# and write the wrong file from a subdirectory - the CI verdict and
# the local banner must read the same file.
readonly MIRI_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
readonly MIRI_STAMP_FILE="${MIRI_ROOT}/target/miri-stamp"
readonly MIRI_LOG_FILE="${MIRI_ROOT}/target/miri-log.txt"

# resolve_nightly_name - the toolchain name the runner addresses.
# Plain `nightly` wins (what CI installs and what +nightly resolves);
# a dated nightly is the fallback so a machine that never installed
# the moving tag still runs. Empty means: nothing nightly-shaped, the
# caller installs.
resolve_nightly_name() {
    rustup toolchain list 2>/dev/null | awk '$1 == "nightly" {print $1; exit}'
}

# The audited scope: the pure families (the admission law above owns
# what may enter them). The scene and paint seams are the compactness
# law's micro-split: CI runs them as separate parallel jobs (the leg
# table below), and the default local run walks the union. The
# filters carry no trailing :: so one seat covers a family's split
# parts (tests_2..tests_9 under scene, night-cybercryo-8/21;
# paint_tests_2..paint_tests_5, night-cybercryo-9).
# overlay::font::field_tests rides here since night-decaf-1: the
# workflow's pure-core leg had carried it while this list did not -
# the coverage net's first catch, now fixed at the source of truth.
readonly MIRI_AUDIT_MODULES=(
    "commands::"
    "ebpf::args::tests"
    "ebpf::filter::tests"
    "keys::tests"
    "overlay::font::tests"
    "overlay::font::field_tests"
    "overlay::scene::tests"
    "overlay::scene::paint_tests"
)

# THE LEG TABLE (night-decaf-1) - the single source of truth for the
# CI matrix AND the local --leg surface. One row per leg:
#   "slug|title|families"
# The families field is the runner's own --filter comma list. Cut at
# the weight seams so every leg's interpreted payload stays inside
# the eight-minute owner law on a loaded day:
#   - the verb core and the tables split (the pure families are
#     instant, but the fleet's contention floor is per-job - two
#     small legs read the loaded day better than one fat one),
#   - the scene family's TEN seats (tests, tests_2..tests_9) cut
#     one-per-seat where the evening fleet proved the fat seats
#     over the wall (night-caffeine-5's CI evidence: seats 4-6
#     read 603 s for the main harness ALONE on the loaded evening,
#     and the spike's duplicate copy pushed the same seats past
#     the ten-minute wall; tests_4's own window-size walk measured
#     287 s inside it) - the old one-leg shape measured 7m16s calm
#     / 10m15s loaded BEFORE seats seven through nine existed,
#   - the paint family's five seats: the early pins split per seat
#     (the second seat's window renders measured past 7 min on the
#     loaded evening), the mid estate together (the birth walk is
#     fast; its one close-fade monster is priced to the native
#     lanes), the deep estate ALONE,
#   - the glyph fields on their own leg: the curve-coverage walk
#     measured past 8 min under the interpreter and the mixed table
#     seat could never hold it.
# The trailing :: on a base seat (tests::, paint_tests::) is
# LOAD-BEARING: the bare family name is a substring of its numbered
# siblings, and a bare base seat would run the whole family on that
# leg while the sibling legs ran their halves - the family burned
# twice (the night-cybercryo-18 lesson, kept as law).
# Keep the grammar: a family is a name, its numbered seats are the
# name + _N; the coverage net parses exactly that grammar.
readonly MIRI_LEGS=(
    "pure-verbs|Miri UB verification - the verb core|commands::,ebpf::args::tests,ebpf::filter::tests"
    "pure-tables|Miri UB verification - the tables and the glyph faces|keys::tests,overlay::font::tests"
    "pure-fields|Miri UB verification - the glyph fields|overlay::font::field_tests"
    "scene-1-2|Miri UB verification - the scene seats one and two|overlay::scene::tests::,overlay::scene::tests_2::"
    "scene-3|Miri UB verification - the scene seat three|overlay::scene::tests_3::"
    "scene-4|Miri UB verification - the scene seat four|overlay::scene::tests_4"
    "scene-5-6|Miri UB verification - the scene seats five and six|overlay::scene::tests_5,overlay::scene::tests_6"
    "scene-7-8|Miri UB verification - the scene seats seven and eight|overlay::scene::tests_7,overlay::scene::tests_8"
    "scene-9|Miri UB verification - the scene seat nine|overlay::scene::tests_9"
    "paint-early|Miri UB verification - the paint lane (the early pins)|overlay::scene::paint_tests::"
    "paint-early-2|Miri UB verification - the paint lane (the early pins, second seat)|overlay::scene::paint_tests_2::"
    "paint-mid|Miri UB verification - the paint lane (the mid estate)|overlay::scene::paint_tests_3,overlay::scene::paint_tests_4"
    "paint-deep|Miri UB verification - the paint lane (the deep estate)|overlay::scene::paint_tests_5"
)

# miri_filter_covers - does a leg's family filter token reach an
# audited family's tests? Two token shapes, two laws (the harness
# matches the filter as a SUBSTRING of the full test path, so the
# laws below mirror it exactly - the estate's grammar: a family is a
# name, its numbered seats are name_N, and a family entry may carry
# its own trailing ::):
#   - exact-seat tokens (trailing ::): reach the named family and its
#     numbered seats - "fam::" matches fam's own test paths, and
#     "fam_N::" matches the paths of the seat fam_N, which is a
#     member of fam's estate. They must NOT leak into a SIBLING
#     family: "paint_tests::" never reaches "paint_tests_2" read as
#     its own family (the load-bearing lesson, night-cybercryo-18).
#   - bare tokens: the substring law, both directions - fam is
#     reached when the token equals it, names one of its numbered
#     seats (token = fam_N), or names the umbrella fam lives under
#     (fam = token_N).
miri_filter_covers() {
    local token="$1" fam="${2%::}" seat
    case "${token}" in
    *::)
        # Exact seat: the seat itself, or a numbered member of fam's
        # estate - never a sibling family.
        seat="${token%::}"
        if [ "${seat}" = "${fam}" ]; then return 0; fi
        case "${seat}" in "${fam}"_*) return 0 ;; esac
        return 1
        ;;
    *)
        # Bare token: the substring law, both directions, numbered
        # seats included (the family grammar: fam, fam_N).
        if [ "${token}" = "${fam}" ]; then return 0; fi
        case "${token}" in "${fam}"_*) return 0 ;; esac
        case "${fam}" in "${token}"_*) return 0 ;; esac
        return 1
        ;;
    esac
}

# check_miri_leg_coverage - THE DRIFT NET, by construction. Fails
# loudly (non-zero, a named reason per line) when:
#   - a leg row carries no families at all (a leg that promises a run
#     and audits nothing),
#   - a leg's family token reaches no audited family under the
#     grammar above (a family renamed out of its estate, or moved -
#     caught in the setup job, before any toolchain download),
#   - an audited family is reached by no leg (audited by the local
#     default run, never by CI - the exact gap that hid
#     overlay::font::field_tests from this file's own list).
# THE TWO-LAYER SPLIT, named so nobody expects the wrong layer: this
# net owns GRAMMAR and LIST lockstep and refuses to duplicate the
# Rust seat inventory into a second source of truth - a seat renamed
# INSIDE the family grammar (tests_9 -> tests_99) passes here by
# design and dies loudly at the harness's own zero-match law (a
# filtered run that matches zero tests is red, locally and in CI).
check_miri_leg_coverage() {
    local rc=0 row slug title families token fam found
    for row in "${MIRI_LEGS[@]}"; do
        IFS='|' read -r slug title families <<<"${row}"
        if [ -z "${families}" ]; then
            echo "error: leg '${slug}' carries no families - a leg that audits nothing. Fill its families field or delete the leg." >&2
            rc=1
            continue
        fi
        IFS=',' read -r -a families <<<"${families}"
        for token in "${families[@]}"; do
            found=0
            for fam in "${MIRI_AUDIT_MODULES[@]}"; do
                if miri_filter_covers "${token}" "${fam}"; then
                    found=1
                    break
                fi
            done
            if [ "${found}" -ne 1 ]; then
                echo "error: leg '${slug}' family '${token}' reaches no audited family - a seat drifted (renamed or moved). Fix the leg table or MIRI_AUDIT_MODULES." >&2
                rc=1
            fi
        done
    done
    for fam in "${MIRI_AUDIT_MODULES[@]}"; do
        found=0
        for row in "${MIRI_LEGS[@]}"; do
            IFS='|' read -r slug title families <<<"${row}"
            if [ -z "${families}" ]; then
                continue
            fi
            IFS=',' read -r -a families <<<"${families}"
            for token in "${families[@]}"; do
                if miri_filter_covers "${token}" "${fam}"; then
                    found=1
                    break 2
                fi
            done
        done
        if [ "${found}" -ne 1 ]; then
            echo "error: audited family '${fam}' is reached by no leg - audited locally, never in CI. Add a leg (or a token) for it." >&2
            rc=1
        fi
    done
    return "${rc}"
}

# list_miri_legs - the human-readable table (the --legs surface).
list_miri_legs() {
    local row slug title families
    for row in "${MIRI_LEGS[@]}"; do
        IFS='|' read -r slug title families <<<"${row}"
        printf '%-12s %s\n' "${slug}:" "${families}"
    done
}

# resolve_miri_leg - map a leg slug to its families comma list, into
# MIRI_FILTER (the --leg surface rides the filtered partial-run path:
# no stamp update, the zero-match drift law armed). An unknown slug
# is a usage error that prints the table.
resolve_miri_leg() {
    local want="$1" row slug title families
    for row in "${MIRI_LEGS[@]}"; do
        IFS='|' read -r slug title families <<<"${row}"
        if [ "${slug}" = "${want}" ]; then
            MIRI_FILTER="${families}"
            return 0
        fi
    done
    echo "error: unknown miri leg '${want}'. Known legs:" >&2
    list_miri_legs >&2
    return 2
}

# emit_miri_legs_json - the workflow's matrix, GENERATED from the
# table. Shape: {"leg":[{"title":...,"families":...,"slug":...}]} -
# fromJSON in .github/workflows/miri.yml feeds strategy.matrix
# directly, and the coverage net runs FIRST: a drifted seat turns
# the setup job red before any toolchain download. No cargo, no git,
# no rustup - the emitter is pure table arithmetic, so the setup job
# needs nothing but the checkout. The estate's titles carry no
# quotes or backslashes (the JSON law this emitter assumes).
emit_miri_legs_json() {
    if ! check_miri_leg_coverage; then
        echo "error: the leg table fails the coverage net - the matrix is not emitted. Fix the drift above." >&2
        return 1
    fi
    local row slug title families json='{"leg":[' first=1
    for row in "${MIRI_LEGS[@]}"; do
        IFS='|' read -r slug title families <<<"${row}"
        if [ "${first}" -eq 1 ]; then
            first=0
        else
            json+=","
        fi
        json+="{\"title\":\"${title}\",\"families\":\"${families}\",\"slug\":\"${slug}\"}"
    done
    json+="]}"
    printf '%s\n' "${json}"
}

# show_miri_status - print the one-line stamp banner. Called from
# build.sh on every invocation; quiet under -q.
show_miri_status() {
    [ "${QUIET:-0}" -eq 1 ] && return 0

    local head head_short
    head=$(git -C "${MIRI_ROOT}" rev-parse HEAD 2>/dev/null || echo "")
    head_short=$(git -C "${MIRI_ROOT}" rev-parse --short HEAD 2>/dev/null || echo "")

    if [ ! -f "${MIRI_STAMP_FILE}" ]; then
        echo "Miri: never run on this workspace. Run './scripts/build.sh miri' to verify (needs nightly, ~5 min)."
        return 0
    fi

    local stamp_commit stamp_short stamp_ts_iso stamp_status stamp_dur stamp_run stamp_fail
    stamp_commit=$(grep '^commit=' "${MIRI_STAMP_FILE}" | cut -d= -f2- || true)
    stamp_short=$(grep '^commit_short=' "${MIRI_STAMP_FILE}" | cut -d= -f2- || true)
    stamp_ts_iso=$(grep '^timestamp_iso=' "${MIRI_STAMP_FILE}" | cut -d= -f2- || true)
    stamp_status=$(grep '^status=' "${MIRI_STAMP_FILE}" | cut -d= -f2- || true)
    stamp_dur=$(grep '^duration_ms=' "${MIRI_STAMP_FILE}" | cut -d= -f2- || true)
    stamp_run=$(grep '^tests_run=' "${MIRI_STAMP_FILE}" | cut -d= -f2- || true)
    stamp_fail=$(grep '^tests_failed=' "${MIRI_STAMP_FILE}" | cut -d= -f2- || true)

    local dur_sec=""
    if [ -n "${stamp_dur}" ]; then
        dur_sec=$(awk -v ms="${stamp_dur}" 'BEGIN { printf "%.1f", ms/1000 }')
    fi

    case "${stamp_status}" in
    verified)
        if [ "${stamp_commit}" = "${head}" ]; then
            echo "Miri VERIFIED at ${stamp_short} - ${stamp_ts_iso} - ${stamp_run} tests (${stamp_fail} fail) - ${dur_sec}s"
        else
            echo "Miri STALE - verified at ${stamp_short}, HEAD is ${head_short}. Run './scripts/build.sh miri' to refresh."
        fi
        ;;
    failed)
        echo "Miri FAILED at ${stamp_short} - ${stamp_ts_iso} - ${stamp_fail} violations. See ${MIRI_LOG_FILE}."
        ;;
    skipped:*)
        local reason="${stamp_status#skipped:}"
        echo "Miri SKIPPED (${reason}) at ${stamp_short}. Run './scripts/build.sh miri' to verify."
        ;;
    *)
        echo "Miri: unknown status '${stamp_status}' at ${stamp_short}."
        ;;
    esac
}

# run_miri - run Miri verification on the pure-Rust test families and
# update the stamp file. Args (parsed by build.sh before dispatch):
#   --filter <pat>  narrow the scope to one substring (a partial run;
#                   the stamp is NOT updated)
#   --no-install    never auto-install nightly/miri (CI's contract -
#                   the workflow installs its own toolchain, so a
#                   missing component must fail loudly, not download)
#   --full          run the ENTIRE test suite (slow; the loader and
#                   pin families that touch the filesystem will fail
#                   under miri's isolation)
run_miri() {
    local filter="${MIRI_FILTER}"
    local full="${MIRI_FULL}"

    # 1. rustup is required (nightly management is its job).
    if ! command -v rustup &>/dev/null; then
        echo "error: rustup not installed. Miri requires nightly. Install from https://rustup.rs" >&2
        exit 1
    fi

    # 2. Resolve (or install) the nightly toolchain the runner rides.
    local nightly_name
    nightly_name=$(resolve_nightly_name)
    if [ -z "${nightly_name}" ]; then
        nightly_name=$(rustup toolchain list 2>/dev/null | awk '$1 ~ /^nightly-/ {print $1; exit}')
    fi
    if [ -z "${nightly_name}" ]; then
        if [ "${MIRI_NO_INSTALL}" = "1" ]; then
            echo "error: nightly toolchain not installed and --no-install given. Aborting." >&2
            exit 1
        fi
        echo "+ rustup toolchain install nightly --profile minimal --component miri"
        rustup toolchain install nightly --profile minimal --component miri || {
            echo "error: failed to install nightly + miri. Try manually: rustup toolchain install nightly --component miri" >&2
            exit 1
        }
        nightly_name="nightly"
    else
        # 3. Ensure the miri component is installed on that nightly.
        if ! rustup component list --toolchain "${nightly_name}" 2>/dev/null | grep -q '^miri[-[:space:]].*installed'; then
            if [ "${MIRI_NO_INSTALL}" = "1" ]; then
                echo "error: miri component not installed on ${nightly_name} and --no-install given. Aborting." >&2
                exit 1
            fi
            echo "+ rustup component add miri --toolchain ${nightly_name}"
            rustup component add miri --toolchain "${nightly_name}" || {
                echo "error: failed to install miri component." >&2
                exit 1
            }
        fi
    fi

    local nightly_ver miri_ver
    nightly_ver=$(rustc "+${nightly_name}" --version 2>/dev/null | head -1)
    miri_ver=$(cargo "+${nightly_name}" miri --version 2>/dev/null | head -1)
    echo "Miri: ${miri_ver}"
    echo "Nightly: ${nightly_ver}"

    # 4. One-time libstd setup, non-interactive (a prompt mid-run would
    #    hang CI and a piped local run alike).
    echo "+ cargo ${nightly_name} miri setup"
    cargo "+${nightly_name}" miri setup 2>&1 | tail -3 || true

    # 5. Build the filter list. An explicit --filter rides as a partial
    #    probe (no stamp update); the default scope walks the audited
    #    families; --full walks everything (no stamp). A comma list
    #    inside --filter is the micro-split contract: the harness
    #    OR-matches every listed family (the CI jobs audit several
    #    families in one runner).
    local -a harness_args=()
    if [ -n "${filter}" ]; then
        IFS=',' read -r -a harness_args <<<"${filter}"
        echo "Running Miri with filter: ${filter} (${#harness_args[@]} families)"
    elif [ "${full}" = "1" ]; then
        echo "Running Miri on the FULL test suite (slow; the filesystem and pin families will fail under miri)..."
    else
        read -r -a harness_args <<<"${MIRI_AUDIT_MODULES[*]}"
        echo "Scope: ${#harness_args[@]} families (${harness_args[*]})"
    fi

    # 6. Run Miri. --bin zenictra: the compactness law - the MAIN
    #    binary's unit-test families ONLY; the doc-test lane never
    #    compiles under the interpreter (docs are prose, not UB
    #    surface; the native lanes own them), and the spike binary's
    #    #[path]-resolved duplicate families never build - the
    #    manifest's test=false, honored at last (--bins overrode it
    #    and every scene family paid its interpreted price twice;
    #    night-caffeine-5's CI evidence). --locked: the lockfile-freeze contract
    #    (Cargo.lock is committed; an interpreter build must not
    #    silently re-resolve the dependency graph). Miri flags stay
    #    empty by default - see the isolation contract in the
    #    header. The audited families remain the
    #    feature-independent pure-Rust core - the eBPF loader is not
    #    miri's subject.
    #    tee opens its output the moment the pipeline starts, before
    #    cargo has materialized target/ on a cold cache - so on a
    #    cache miss tee cannot open the log, streams to stdout only,
    #    and exits 1 at EOF owning the pipeline status (the red run
    #    pattern). The mkdir closes that race before the pipeline
    #    exists.
    local start_ms end_ms duration_ms
    start_ms=$(date +%s%3N 2>/dev/null || date +%s)

    mkdir -p "${MIRI_ROOT}/target"
    rm -f "${MIRI_LOG_FILE}"
    local miri_exit=0
    MIRIFLAGS="${MIRIFLAGS:-}" \
        cargo "+${nightly_name}" miri test --bin zenictra --locked -- "${harness_args[@]+"${harness_args[@]}"}" 2>&1 | tee "${MIRI_LOG_FILE}" || miri_exit=1

    end_ms=$(date +%s%3N 2>/dev/null || date +%s)
    duration_ms=$((end_ms - start_ms))

    # 7. Parse the result counts (|| true guards a compile-failure log
    #    that holds no summary).
    local tests_run=0 tests_failed=0
    tests_run=$(grep -oE '[0-9]+ passed' "${MIRI_LOG_FILE}" 2>/dev/null | awk '{s+=$1} END {print s+0}' || true)
    tests_failed=$(grep -oE '[0-9]+ failed' "${MIRI_LOG_FILE}" 2>/dev/null | awk '{s+=$1} END {print s+0}' || true)

    # 8. The verdict. A verified run that matched ZERO tests is a drift
    #    smell, not a pass - the scope list names module paths, and a
    #    rename would otherwise turn the gate green while checking
    #    nothing. A FILTERED run (the CI matrix jobs) turns the smell
    #    into a FAILURE: the filter names its families, so an empty
    #    match means the family drifted (module renamed or moved) and
    #    the lane must go red, not silently green.
    local status
    if [ "${miri_exit}" = "0" ] && [ "${tests_failed}" = "0" ]; then
        status="verified"
        if [ "${tests_run}" = "0" ] && [ "${full}" != "1" ]; then
            if [ -n "${filter}" ]; then
                echo "error: Miri matched 0 tests for filter '${filter}' - a family drifted (module renamed or moved). Fix the filter or the module wiring." >&2
                exit 1
            fi
            echo "warning: Miri matched 0 tests - a scope family may have drifted. Check MIRI_AUDIT_MODULES against the module wiring." >&2
        fi
        echo "Miri verification PASSED (${tests_run} tests, 0 fail, ${duration_ms}ms)"
    else
        status="failed"
        echo "Miri verification FAILED (${tests_failed} failures, ${duration_ms}ms). See ${MIRI_LOG_FILE}." >&2
    fi

    # 9. Stamp file. Partial runs (--filter/--full) do not update it -
    #    they do not represent the audited scope.
    if [ -n "${filter}" ] || [ "${full}" = "1" ]; then
        echo "Partial run - stamp file not updated. Run './scripts/build.sh miri' (no flags) to refresh."
    else
        local head head_short ts_iso ts_unix
        head=$(git -C "${MIRI_ROOT}" rev-parse HEAD 2>/dev/null || echo "unknown")
        head_short=$(git -C "${MIRI_ROOT}" rev-parse --short HEAD 2>/dev/null || echo "unknown")
        ts_unix=$(date +%s)
        ts_iso=$(date -u +%Y-%m-%dT%H:%M:%SZ)

        local modules
        modules=$(IFS=',' && echo "${MIRI_AUDIT_MODULES[*]}")

        cat >"${MIRI_STAMP_FILE}" <<STAMP_EOF
# zenictra Miri verification stamp (generated by scripts/build.sh miri)
# Format: key=value. Parse with grep '^key=' | cut -d= -f2-
commit=${head}
commit_short=${head_short}
timestamp_unix=${ts_unix}
timestamp_iso=${ts_iso}
status=${status}
duration_ms=${duration_ms}
tests_run=${tests_run}
tests_failed=${tests_failed}
modules=${modules}
miri_version=${miri_ver}
nightly_version=${nightly_ver}
STAMP_EOF
        echo "Stamp written to ${MIRI_STAMP_FILE}"
        echo "Log saved to ${MIRI_LOG_FILE}"
    fi

    if [ "${miri_exit}" != "0" ] || [ "${tests_failed}" != "0" ]; then
        exit 1
    fi
}
