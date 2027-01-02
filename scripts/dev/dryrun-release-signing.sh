#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
# OS: Linux only — zenictra is a Linux eBPF tool; no other OS is supported.
#
# zenictra RELEASE-SIGNING DRY-RUN (night-critical-estate-12)
#
# The local proof of the release lane's GPG asset signing. The three
# signing steps of .github/workflows/release.yml — the build job's key
# import and archive signing, the release job's signature
# verification — are extracted from the workflow VERBATIM and run here
# against a throwaway signing subkey and a temporary archive, the way
# the admission dry-run proves its judges: every arm must behave as
# designed, the pass arms and the fail-closed arms alike.
#
# What it proves, case by case:
#   1. the import succeeds for the pinned subkey with the right
#      passphrase, and exports the signer id the next step reads;
#   2. the sign step writes one .asc per archive, over the archive;
#   3. the release job's verification accepts a good signature by the
#      pinned subkey, reading the PUBLIC key alone;
#   4. a consumer verifies the .asc with the public key and checks the
#      sha256sum sidecar beside the archive;
#   5. a WRONG passphrase: the import needs none (importing protected
#      material does not decrypt it), so the SIGN step is where the
#      refusal lands — no .asc is produced;
#   6. a MISSING secret fails the import by name;
#   7. a key that is not the pinned subkey fails the import by name;
#   8. a valid signature by a DIFFERENT signer is refused by the
#      release job's verification (the signer is pinned, not just the
#      signature's validity);
#   9. a tampered archive under a real signature fails verification;
#  10. a sign step with no archive to sign fails.
#
# The throwaway key stands in for the owner's SIGN-CI subkey: the
# pinned fingerprint constant is substituted in the extracted copies,
# and nothing else changes. The owner's real subkey never touches this
# script, and nothing it produces is a release: the key, the archive,
# and every signature are deleted on exit. Secret material is never
# printed.
#
# Usage: bash scripts/dev/dryrun-release-signing.sh
# Platform: Linux with gpg, tar, sha256sum (coreutils), awk, sed.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORKFLOW="${REPO_ROOT}/.github/workflows/release.yml"
PINNED_SIGNER="04A4E2E83F008DB5EDD3E3C8FE651912005874A7"
PUBLIC_KEY_FILE="assets/gpg/maintainer-9877FF11433117A3.asc"
PASSPHRASE="dry-run-passphrase"
ARCHIVE="zenictra-v99.0.0-linux-amd64-v3-musl.tar.gz"

for tool in gpg tar sha256sum awk sed; do
    command -v "${tool}" >/dev/null 2>&1 ||
        { echo "FAIL: ${tool} is not on PATH — the dry-run needs it" >&2; exit 1; }
done

WORK="$(mktemp -d)"
chmod 700 "${WORK}"
cleanup() {
    rm -rf "${WORK}"
}
trap cleanup EXIT

PASS=0
FAIL=0
check() { # check <name> <ok:0|1> <detail>
    if [ "$2" -eq 0 ]; then
        PASS=$((PASS + 1))
        echo "  [PASS] $1"
    else
        FAIL=$((FAIL + 1))
        echo "  [FAIL] $1${3:+ — $3}" >&2
    fi
}

# ── The steps under test, extracted verbatim from the workflow ────────────
extract_step() { # extract_step <step name> <output file>
    awk -v name="$1" '
        index($0, "      - name: " name) == 1 { armed = 1; next }
        armed && /^        run: \|$/ { body = 1; next }
        body && /^      - name:/ { exit }
        body { sub(/^ {10}/, ""); print }
    ' "${WORKFLOW}" > "$2"
    [ -s "$2" ] || { echo "FAIL: could not extract step '$1' from ${WORKFLOW}" >&2; exit 1; }
    sed -i '1i #!/usr/bin/env bash' "$2"
}
extract_step "Import GPG signing key" "${WORK}/import.step.sh"
extract_step "Sign artifacts (detached GPG signatures)" "${WORK}/sign.step.sh"
extract_step "Verify the archive signatures" "${WORK}/verify.step.sh"

# ── The throwaway signer: a primary key with one signing subkey ───────────
export GNUPGHOME="${WORK}/gnupg-owner"
mkdir -p "${GNUPGHOME}"
chmod 700 "${GNUPGHOME}"
# The key is generated WITH its passphrase (the batch Passphrase line):
# the owner's lane protects its subkey the same way, and importing
# protected material needs no passphrase while signing does - the
# asymmetry case 5 pins.
cat > "${WORK}/batch" <<EOF
Key-Type: eddsa
Key-Curve: ed25519
Key-Usage: cert
Name-Real: zenictra signing dry-run
Name-Email: dryrun@oxyzenQ-systems.private
Expire-Date: 1
Passphrase: ${PASSPHRASE}
Subkey-Type: eddsa
Subkey-Curve: ed25519
Subkey-Usage: sign
%commit
EOF
gpg --batch --pinentry-mode loopback --passphrase-fd 0 --gen-key "${WORK}/batch" \
    <<< "${PASSPHRASE}" >/dev/null 2>&1
SUBKEY="$(gpg --list-secret-keys --with-colons | awk -F: '/^fpr:/ { print $10 }' | sed -n 2p)"
[ -n "${SUBKEY}" ] || { echo "FAIL: the throwaway signing subkey was not generated" >&2; exit 1; }
# The proof that the key IS protected: a signing attempt with a wrong
# passphrase must fail here, or case 5 below would prove nothing.
if gpg --batch --pinentry-mode loopback --passphrase-fd 0 --local-user "${SUBKEY}" \
    --armor --detach-sign --output "${WORK}/probe.asc" "${WORK}/batch" \
    <<< "definitely-wrong" >/dev/null 2>&1; then
    echo "FAIL: the throwaway subkey is not passphrase-protected; the dry-run cannot pin case 5" >&2
    exit 1
fi
rm -f "${WORK}/probe.asc"
gpg --batch --pinentry-mode loopback --passphrase-fd 0 --armor --export-secret-keys \
    "zenictra signing dry-run" <<< "${PASSPHRASE}" > "${WORK}/secret.asc" 2>/dev/null
gpg --armor --export "zenictra signing dry-run" > "${WORK}/public.asc" 2>/dev/null
if [ ! -s "${WORK}/secret.asc" ] || [ ! -s "${WORK}/public.asc" ]; then
    echo "FAIL: the throwaway key did not export" >&2
    exit 1
fi

# The import copy carries the throwaway fingerprint in place of the
# owner's pinned one; nothing else in it changes. The verify copy runs
# verbatim (its pin arrives through the environment, as in the workflow).
sed "s/${PINNED_SIGNER}/${SUBKEY}/g" "${WORK}/import.step.sh" > "${WORK}/import.sh"
cp "${WORK}/verify.step.sh" "${WORK}/verify.sh"
cp "${WORK}/sign.step.sh" "${WORK}/sign.sh"

# ── The release job's seat: the archive, the sidecar, the public key ──────
SEAT="${WORK}/seat"
mkdir -p "${SEAT}/dist" "${SEAT}/gh" "${SEAT}/runner" "${SEAT}/assets/gpg"
echo "dry-run payload" > "${SEAT}/payload.bin"
tar -czf "${SEAT}/dist/${ARCHIVE}" -C "${SEAT}" payload.bin
(cd "${SEAT}/dist" && sha256sum "${ARCHIVE}" > "${ARCHIVE}.sha256sum")
cp "${WORK}/public.asc" "${SEAT}/${PUBLIC_KEY_FILE}"
export GITHUB_ENV="${SEAT}/gh/env"
export RUNNER_TEMP="${SEAT}/runner"

# import_seat <passphrase> -> the import's exit code; exports the
# signer id the way Actions hands GITHUB_ENV to the next step.
import_seat() {
    rm -rf "${RUNNER_TEMP}/gnupg-sign"
    : > "${GITHUB_ENV}"
    local rc=0
    GPG_SUBKEY_SEC="$(cat "${WORK}/secret.asc")" GPG_SUBKEY_PW="$1" \
        bash "${WORK}/import.sh" >/dev/null 2>&1 || rc=$?
    set -a
    # shellcheck disable=SC1090
    . "${GITHUB_ENV}" 2>/dev/null || true
    set +a
    return "${rc}"
}
sign_seat() {
    local rc=0
    (cd "${SEAT}" && GPG_SUBKEY_PW="$1" bash "${WORK}/sign.sh" >/dev/null 2>&1) || rc=$?
    return "${rc}"
}
verify_seat() {
    local rc=0
    # The workflow hands the verify step its pinned signer through the
    # step's env block; the extracted body reads it from the environment.
    (cd "${SEAT}" && SIGNER_SUBKEY="${SUBKEY}" bash "${WORK}/verify.sh" >/dev/null 2>&1) || rc=$?
    return "${rc}"
}

echo "==> release signing: the step matrix (throwaway subkey ${SUBKEY:0:16}...)"

rc=0
import_seat "${PASSPHRASE}" || rc=1
[ "${GPG_KEY_ID:-}" = "${SUBKEY}" ] || rc=1
check "1. the import accepts the pinned subkey and exports the signer id" "${rc}"

rm -f "${SEAT}/dist/${ARCHIVE}.asc"
rc=0
sign_seat "${PASSPHRASE}" || rc=1
[ -s "${SEAT}/dist/${ARCHIVE}.asc" ] || rc=1
check "2. the sign step writes one .asc over the archive" "${rc}"

rc=0
verify_seat || rc=1
check "3. the release job verifies a good signature by the pinned subkey" "${rc}"

mkdir -p "${WORK}/consumer"
chmod 700 "${WORK}/consumer"
rc=0
GNUPGHOME="${WORK}/consumer" gpg --batch --quiet --import "${WORK}/public.asc" 2>/dev/null || rc=1
GNUPGHOME="${WORK}/consumer" gpg --verify "${SEAT}/dist/${ARCHIVE}.asc" "${SEAT}/dist/${ARCHIVE}" >/dev/null 2>&1 || rc=1
(cd "${SEAT}/dist" && sha256sum --check "${ARCHIVE}.sha256sum" >/dev/null 2>&1) || rc=1
check "4. a consumer verifies the .asc with the public key and checks the sidecar" "${rc}"

rm -f "${SEAT}/dist/${ARCHIVE}.asc"
import_seat "wrong-passphrase"
rc=0
sign_seat "wrong-passphrase" && rc=1
[ -e "${SEAT}/dist/${ARCHIVE}.asc" ] && rc=1
check "5. a wrong passphrase fails the sign step and writes no .asc" "${rc}"

rc=0
GPG_SUBKEY_SEC="" GPG_SUBKEY_PW="" bash "${WORK}/import.sh" >/dev/null 2>&1 && rc=1
check "6. a missing secret fails the import" "${rc}"

export GNUPGHOME="${WORK}/gnupg-foreign"
mkdir -p "${GNUPGHOME}"
chmod 700 "${GNUPGHOME}"
cat > "${WORK}/foreign-batch" <<EOF
%no-protection
Key-Type: eddsa
Key-Curve: ed25519
Key-Usage: sign
Name-Real: dry-run foreign signer
Name-Email: foreign@oxyzenQ-systems.private
Expire-Date: 1
%commit
EOF
gpg --batch --gen-key "${WORK}/foreign-batch" >/dev/null 2>&1
gpg --armor --export-secret-keys "dry-run foreign signer" > "${WORK}/foreign.asc" 2>/dev/null
export GNUPGHOME="${WORK}/gnupg-owner"
rc=0
GPG_SUBKEY_SEC="$(cat "${WORK}/foreign.asc")" GPG_SUBKEY_PW="" \
    bash "${WORK}/import.sh" >/dev/null 2>&1 && rc=1
check "7. a key that is not the pinned subkey fails the import" "${rc}"

# A valid signature by a different key: the seat's public key file is
# swapped for the foreign public key so the signature itself is GOOD,
# and the verification must still refuse the signer.
GNUPGHOME="${WORK}/gnupg-foreign" gpg --armor --export "dry-run foreign signer" \
    > "${SEAT}/${PUBLIC_KEY_FILE}" 2>/dev/null
rm -f "${SEAT}/dist/${ARCHIVE}.asc"
GNUPGHOME="${WORK}/gnupg-foreign" gpg --batch --pinentry-mode loopback \
    --armor --detach-sign --output "${SEAT}/dist/${ARCHIVE}.asc" "${SEAT}/dist/${ARCHIVE}" >/dev/null 2>&1
rc=0
verify_seat && rc=1
check "8. a valid signature by a different signer is refused" "${rc}"
cp "${WORK}/public.asc" "${SEAT}/${PUBLIC_KEY_FILE}"

import_seat "${PASSPHRASE}"
rm -f "${SEAT}/dist/${ARCHIVE}.asc"
sign_seat "${PASSPHRASE}"
echo "tampered payload" > "${SEAT}/payload.bin"
tar -czf "${SEAT}/dist/${ARCHIVE}" -C "${SEAT}" payload.bin
rc=0
verify_seat && rc=1
check "9. a tampered archive under a real signature fails verification" "${rc}"

mkdir -p "${SEAT}/empty/dist"
rc=0
(cd "${SEAT}/empty" && GPG_SUBKEY_PW="${PASSPHRASE}" bash "${WORK}/sign.sh" >/dev/null 2>&1) && rc=1
check "10. a sign step with no archive fails" "${rc}"

unset GNUPGHOME
echo "release signing: ${PASS} passed, ${FAIL} failed"
[ "${FAIL}" -eq 0 ]
