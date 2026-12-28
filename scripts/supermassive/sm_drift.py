# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The drift battery (night-frontier-Z5).

The verifier-internals depth, the sharp skill's first row: the
Z2 tap battery PUBLISHED the admission cost per kernel leg (65
on the 7.0 seats against 70 on the 6.6/6.8 LTS legs) but its one
fail line — the labeled band of 1000 — is an engineering ceiling,
far too wide to name the drift it publishes. A bump that moves
65 to 70 between pushes, or a new LTS that lands unpinned, rides
today under the same green row. This battery turns the signal
into a FAIL-able instrument:

  - A uname-keyed PIN TABLE, one entry per kernel line, each a
    TIGHT band around the measured admission cost ([pin-4,
    pin+4]): a bump that moves the same kernel's cost between
    pushes is RED the push it moves.
  - An UNPINNED KERNEL is RED as a row of its own (the forcing
    row): a new LTS cannot land silently — the battery refuses
    the run until the table names it, so the LTS bump is named
    in the ledger BEFORE a user meets it, the row's whole
    purpose. The fix discipline is the Z4 calibration law: pin
    from the measured reading, never by widening the band.
  - The pin table is major.minor-keyed (5.6, 6.1, 6.6, 6.8,
    7.0), so the same line's point releases (6.8.0-155 today,
    6.8.0-201 next quarter) ride the SAME entry — the drift that
    matters is between LINES (a new table row), not within one.

The reading is the Z2 instrument's own: bpf(BPF_OBJ_GET) on the
estate's pin (a pinned program cannot be open(2)ed — the pin's
fops answer -EIO), verified_insns from the fd's own fdinfo
(v5.16's field, commit aba64c7da983), the fd closed the moment
the read is done. The tap battery keeps its own verifier row
(the contract checks: type, id, walk, the ceiling); this battery
adds the per-kernel TABLE over the same pin — no second program
is ever loaded, no product line moves.

The below-floor legs never run this battery (their kernels
refuse the attach before any pin exists); the guest legs and
the runner do, each with its own table row. The published detail
carries the reading, the table's band, and the kernel's own
uname, so the ledger between pushes is a one-line diff.

night-frontier-Z13 deepens the same lane with the ADMISSION-IMAGE
SEAL: the program tag the kernel computes over the admitted
instruction stream (bpf_prog_info's tag, the pin's own fdinfo
`prog_tag`), sealed into the transparency record at attach
(src/ebpf/attest/log.rs's v2 grammar) and pinned here per kernel
line. Three rows ride it:

  - The live tag reads off the pin's own fdinfo (`prog_tag`, the
    kernel's spelling in bpf_prog_show_fdinfo — the kernel's own
    digest over the admitted image, not a claim about it).
  - The attestation record carries the SAME tag (the log and the
    kernel agree; the kernel is the truth, the log is evidence — a
    record that disagrees with the live pin names itself).
  - The tag holds its pin on this line (exact by nature: a hash
    admits no band, so any difference IS the drift — the verifier's
    rewrite of the image moving under the same object). An
    unpinned line is the forcing row's red, publishing its reading.

The table is CALIBRATION-OPEN by law: it starts empty, every line
lands the forcing row on the first run, and the pins are baked
from those readings with their provenance here — never guessed.

night-frontier-Z15 turns the first harvest's own observation (the
tag follows the VERIFIER FAMILY, not the build) into the FAMILY
LAW — a predictive invariant, not a history. The families are
DERIVED from the seal table (one source: the table grouped by its
digests, each family's span the lowest-to-highest line it was
measured on), and the prediction for ANY kernel line follows from
the families alone:

  - inside a family's measured span: that family's digest alone
    (CONFIRMED — the lines the table measured);
  - inside the BOUNDARY WINDOW between two families (after the
    earlier family's last line, before the later family's first):
    either digest — the window is honestly two-valued, because
    the switch happened somewhere in it and the table cannot say
    where; a reading inside it NARROWS the window the moment its
    pin is baked (the spans recompute; nobody retypes a boundary);
  - after the last family's last line: the last family's digest
    (PREDICTED — the law's forward reach, the shape the next LTS
    tests on its first run, before its pin exists);
  - before the first family's first line, or on a range no family
    was measured on: NO prediction (UNOBSERVED — the law refuses
    to guess backwards; the reading is the table's first evidence
    there and the family follows from the bake).

A line answering a digest OUTSIDE its predicted set REFUTES the
law: red with the digest named, and the pin must not be baked
until the families are re-derived from that reading. The row is
the ledger's falsifier — a table that only records what each line
answered can never be wrong; a law that predicts what the next
line will answer can be, and that is the whole point.
"""

from __future__ import annotations

import os
import sys

sys.dont_write_bytecode = True

_REPO_ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
)
_PROOF_DIR = os.path.join(_REPO_ROOT, "scripts", "proof")
if _PROOF_DIR not in sys.path:
    sys.path.insert(0, _PROOF_DIR)

from sm_env import run  # noqa: E402
from sm_report import Ledger, Step  # noqa: E402
from sm_tap import _bpf_obj_get, _PROG_PIN  # noqa: E402

# The pin table, uname-keyed by major.minor: the measured
# admission cost of THIS tap image on that kernel LINE, with a
# tight band of +-4 around the pin. Day-one calibration is the
# Z2 published signal itself (the green runs' logs): 65 on the
# 7.0 seats (runner and the archive head leg), 70 on the 6.6
# floor leg and the 6.8 noble leg. Each entry's comment names
# its provenance; every future entry must name its own (a
# measured reading from a green run, never a guess).
#
# night-cybergym-3 re-bake (2026-12-23): the 50-key domain
# regenerated the tap object (the four arrows joined the filter's
# key set and the echo lane landed), and the verifier's walk on
# the SAME kernel lines moved with the image: 107 processed
# instructions on the 7.0/7.4 lines (was 65), 114 on the
# 6.6/6.8/RT lines (was 70) - measured on every leg of the
# 2026-12-23 push (the readings lines in its logs; the image
# moved the walk, the pin follows the image). The band stays
# +-4: verified_insns is a deterministic property of
# (image, kernel line), not a load reading - the tight band is
# the row's own point.
#
# The band is +-4, not +-0: a single reading is exact, but the
# same LINE may breathe a couple of instructions across its
# point releases (the verifier's own processing state walks the
# same image; the floor's 6.6.162 and a future 6.6.x carry the
# same verifier). A drift WORTH naming moves past the band; the
# band's width is the row's own stated judgment, named here.
_DRIFT_TABLE: dict[str, int] = {
    # 7.0.0-1020-azure (the runner) and 7.0.0-44 (the archive head
    # leg): the 50-key image's own reading (2026-12-23), 107
    # processed instructions - the Z2 day-one reading was 65 on
    # the pre-domain image.
    "7.0": 107,
    # 6.6.162 (the floor's own seat, mainline): the 50-key image's
    # reading (2026-12-23), 114.
    "6.6": 114,
    # 6.8.0-155 (the noble LTS span leg): the 50-key image's
    # reading (2026-12-23), 114.
    "6.8": 114,
    # 7.4.0-070400-generic (the current mainline witness leg):
    # the 50-key image's reading (2026-12-23), 107 — the 7.x
    # verifier family walks the image for the same count the 7.0
    # line carries.
    "7.4": 107,
    # 6.12.117+deb13-rt-amd64 (the PREEMPT_RT witness leg,
    # night-frontier-Z10 row B): the 50-key image's reading
    # (2026-12-23), 114 — the RT scheduler changes the latency
    # physics, never the verifier's walk (the 6.6/6.8 LTS legs'
    # cost).
    "6.12-rt": 114,
}

# The band half-width around each pin (see the table's comment).
_DRIFT_BAND = 4

# The admission-image seal's pin table (night-frontier-Z13),
# uname-keyed by kernel line: the program tag the kernel computes
# over the admitted instruction stream of THIS image on that line.
# A tag admits no band — any difference is the drift — so the pin is
# the exact 16-hex reading. The first live harvest (2026-12-28, the
# supermassive-e2e full legs and the chaos lane's own run) taught the
# table its own law: the tag follows the VERIFIER FAMILY, not the
# build — the 6.x LTS lines (6.6.162, 6.8.0-155, the Debian 6.12 RT)
# all answer one digest, the 7.x lines (7.0.0-56-generic AND
# 7.0.0-1020-azure — two builds, one line) all answer another; the
# verifier's own rewrite of the same object is the family property the
# table publishes. Every pin below is that line's own measured reading,
# its provenance named (the Z4 calibration law).
_SEAL_TABLE: dict[str, str] = {
    # The supermassive-e2e full leg, 2026-12-28 (the 6.6.162 guest's
    # own reading — the forcing row's published value, baked verbatim).
    "6.6": "67deda2234a6afd1",
    # The supermassive-e2e full leg, 2026-12-28 (the 6.8.0-155 noble
    # guest's own reading).
    "6.8": "67deda2234a6afd1",
    # The supermassive-e2e full leg, 2026-12-28 (the 6.12.117+deb13-rt
    # guest's own reading — the RT line keyed as its own line, the
    # same digest the 6.x LTS family carries).
    "6.12-rt": "67deda2234a6afd1",
    # The supermassive-e2e full leg, 2026-12-28 (the 7.0.0-56-generic
    # head guest's own reading) AND the chaos lane's own run the same
    # day (the 7.0.0-1020-azure runner) — two builds, one line, the
    # SAME tag: the family law's own proof.
    "7.0": "2ac4fab20a3f9c9d",
    # The supermassive-e2e full leg, 2026-12-28 (the 7.4.0-070400
    # mainline witness's own reading).
    "7.4": "2ac4fab20a3f9c9d",
}

# The attestation log's path (src/ebpf/attest/log.rs's own).
_ATTEST_LOG = "/var/lib/zenictra/attestation.log"

# The floor's minimum: kernels below 5.6 carry no verified_insns
# field at all (v5.16's aba64c7da983); the refusal legs name that
# themselves. A pinned-table kernel whose fdinfo lacks the field
# is a red row here — the table refuses to judge what it cannot
# read.
_KNOWN_FLOOR = "5.6"


# ── The family law (night-frontier-Z15) ─────────────────────────────
#
# The families are not a second table to keep in step: they are the
# seal table's own compression, derived below at import and never
# typed by hand. One source (the Z4 law), one derivation, and the
# dry-run pins the derivation against the live table every time.
_Version = tuple[int, int]
_Family = tuple[str, tuple[_Version, _Version]]


def _release_version(release: str) -> _Version | None:
    """The (major, minor) of a uname release — the family law's own
    key: '6.8.0-155-generic' -> (6, 8); '6.12.117+deb13-rt-amd64' ->
    (6, 12) (the RT marker is a LINE key for the cost tables, never a
    family key: the RT build answered the plain line's digest, which
    is part of the law's own evidence); None if the shape is not a
    kernel version string."""
    parts = release.split(".")
    if len(parts) < 2 or not parts[0].isdigit() or not parts[1].isdigit():
        return None
    return int(parts[0]), int(parts[1])


def _line_version(line: str) -> _Version | None:
    """A seal-table line key back to its version: '6.8' -> (6, 8);
    '6.12-rt' -> (6, 12); None if the key is not a line."""
    base = line.removesuffix("-rt")
    parts = base.split(".")
    if len(parts) != 2 or not parts[0].isdigit() or not parts[1].isdigit():
        return None
    return int(parts[0]), int(parts[1])


def _derive_families(seal: dict[str, str]) -> list[_Family] | None:
    """The seal table grouped by digest, each family its measured span
    (the lowest and the highest line the digest answered), ordered by
    the span's low end. None if a line key does not parse — a table
    the law cannot read is named, never guessed at."""
    members: dict[str, list[_Version]] = {}
    for line, digest in seal.items():
        version = _line_version(line)
        if version is None:
            return None
        members.setdefault(digest, []).append(version)
    families = [(d, (min(v), max(v))) for d, v in members.items()]
    families.sort(key=lambda family: family[1][0])
    return families


def _families_are_ordered(families: list[_Family]) -> bool:
    """Consecutive families must not interleave: every family's first
    line is strictly after the previous family's last. A table whose
    digests interleave (a tag that flipped back) is a law the table
    itself refutes — named red by the dry-run, never derived from."""
    return all(earlier[1][1] < later[1][0]
               for earlier, later in zip(families, families[1:]))


# The live derivation, once, at import: the families ARE the table.
_FAMILIES = _derive_families(_SEAL_TABLE)


def _predict_family(version: _Version,
                    families: list[_Family]) -> tuple[frozenset[str] | None, str]:
    """The family law's prediction for a kernel line: (the digests the
    line may answer, the scope's name). The empty prediction (None)
    is the UNOBSERVED scope — the law makes no claim there."""
    for digest, (low, high) in families:
        if low <= version <= high:
            return frozenset({digest}), "confirmed"
    if version < families[0][1][0]:
        return None, "unobserved"
    for index in range(len(families) - 1):
        earlier_digest, (_, earlier_high) = families[index]
        later_digest, (later_low, _) = families[index + 1]
        if earlier_high < version < later_low:
            return frozenset({earlier_digest, later_digest}), "boundary"
    return frozenset({families[-1][0]}), "predicted"


def _read_admission(led: Ledger) -> tuple[int | None, str]:
    """The tap's admission cost on THIS kernel, through the Z2
    instrument's own lane: BPF_OBJ_GET the pin, read verified_insns
    from the fd's fdinfo, close the fd. Returns (cost, uname) or
    (None, the named reason)."""
    fd, why = _bpf_obj_get(_PROG_PIN)
    if fd < 0:
        return None, f"{why} — the pin's own fd never opened"
    try:
        try:
            with open(f"/proc/self/fdinfo/{fd}", encoding="utf-8") as fh:
                text = fh.read()
        except OSError as exc:
            return None, f"/proc/self/fdinfo/{fd} does not read: {exc}"
        facts: dict[str, str] = {}
        for line in text.splitlines():
            key, sep, value = line.partition(":")
            if sep:
                facts[key.strip()] = value.strip()
        if "verified_insns" not in facts:
            return None, (
                "the fdinfo carries no verified_insns — a kernel "
                "older than the v5.16 field, or an unexpected shape"
            )
        try:
            return int(facts["verified_insns"]), facts.get("prog_id", "?")
        except ValueError as exc:
            return None, f"verified_insns does not parse: {exc}"
    finally:
        # The leave-no-residue law: the battery's own fd closes
        # the moment the read is done.
        try:
            os.close(fd)
        except OSError:
            pass


def _major_minor(release: str) -> str | None:
    """'6.8.0-155-generic' -> '6.8'; '6.1.0-50-amd64' -> '6.1';
    '6.12.117+deb13-rt-amd64' -> '6.12-rt'; None if the shape is
    not a kernel version string.

    An RT kernel is its OWN line (night-frontier-Z10 row B): the
    scheduler it carries changes the latency physics a plain
    line's pins must never judge, so the rt marker (Debian's
    '-rt', Ubuntu's 'realtime') keys a distinct line and every
    uname-keyed table — this one source, the single keying the
    drift, latency, storm, witness, clocksource, and daemon
    tables all ride — refuses to let plain-line pins judge an
    RT seat or an RT pin judge a plain one.
    """
    parts = release.split(".")
    if len(parts) < 2 or not parts[0].isdigit() or not parts[1].isdigit():
        return None
    line = f"{parts[0]}.{parts[1]}"
    if "-rt" in release or "realtime" in release:
        line += "-rt"
    return line


def _read_prog_tag() -> tuple[str | None, str]:
    """The live program's own tag through the same lane the cost
    row rides: BPF_OBJ_GET the pin, read `prog_tag` from the fd's
    own fdinfo (the kernel's digest over the admitted instruction
    stream, printed as 16 hex), close the fd. Returns (tag, "") or
    (None, the named reason)."""
    fd, why = _bpf_obj_get(_PROG_PIN)
    if fd < 0:
        return None, f"{why} — the pin's own fd never opened"
    try:
        try:
            with open(f"/proc/self/fdinfo/{fd}", encoding="utf-8") as fh:
                text = fh.read()
        except OSError as exc:
            return None, f"/proc/self/fdinfo/{fd} does not read: {exc}"
        facts: dict[str, str] = {}
        for line in text.splitlines():
            key, sep, value = line.partition(":")
            if sep:
                facts[key.strip()] = value.strip()
        # The kernel's own spelling (bpf_prog_show_fdinfo,
        # kernel/bpf/syscall.c): `prog_tag` — bin2hex of the eight
        # tag bytes, the same order aya's from_be_bytes reads and the
        # seal serializes.
        tag = facts.get("prog_tag")
        if tag is None:
            return None, (
                "the fdinfo carries no prog_tag — a kernel older than "
                "the field's own commit, or an unexpected shape"
            )
        return tag, ""
    finally:
        try:
            os.close(fd)
        except OSError:
            pass


def _last_attest_seal(path: str = _ATTEST_LOG) -> tuple[str | None, str]:
    """The attestation log's last record's seal tag, or (None, the
    named reason). The record is the attach lane's own sealed
    verdict (src/ebpf/attest/log.rs's v2 grammar); root reads the
    0644 file the attach wrote."""
    try:
        with open(path, encoding="utf-8") as fh:
            text = fh.read()
    except OSError as exc:
        return None, f"{path} does not read: {exc}"
    last = next((l for l in reversed(text.splitlines()) if l.strip()), None)
    if last is None:
        return None, "the attestation log is empty — attach has not run on this host"
    tokens = last.split()
    if tokens[0] == "v1":
        return None, (
            "the last record is a v1 line (the pre-seal grammar) — the seal "
            "landed with night-frontier-Z13 and this record predates it"
        )
    if tokens[0] != "v2" or len(tokens) != 9:
        return None, (
            f"the last attestation line is not a well-shaped v2 record: "
            f"{last[:120]!r}"
        )
    if tokens[6] == "none":
        return None, (
            "the last attestation record carries 'none' for its seal — the "
            "seat did not answer the admission query at attach"
        )
    return tokens[6].split(":", 1)[0], ""


def _judge_agreement(record_tag: str | None, live_tag: str,
                     why: str = "") -> tuple[bool, str]:
    """The record-vs-kernel agreement verdict: (ok, detail). Pure
    over the two readings so the dry-run plants every shape."""
    if record_tag is None:
        return False, why
    if record_tag != live_tag:
        return False, (
            f"the record's seal reads {record_tag} against the live pin's "
            f"{live_tag} — the log and the kernel disagree; the kernel is "
            "the truth, the log is the evidence"
        )
    return True, (
        f"the last attach's record sealed {record_tag}; the live pin answers "
        "the same — the sealed verdict and the running object agree"
    )


def _judge_tag_pin(pin: str | None, tag: str, line: str, release: str) -> tuple[bool, str]:
    """The per-line seal table's verdict: (ok, detail). An unpinned
    line is the forcing row (the reading published for the bake);
    a moved tag is the drift; the exact match is the only green."""
    if pin is None:
        return False, (
            f"kernel {release} (line {line}) is NOT in the seal table "
            f"— the reading today is {tag}; pin it from a measured "
            "green run with its provenance in the comment, so an "
            "LTS's verifier change is named in the ledger before a "
            "user meets it"
        )
    if pin != tag:
        return False, (
            f"kernel {release} (line {line}): the tag reads {tag} "
            f"against the pin {pin} — the admitted image MOVED on the "
            "same line (a verifier rewrite, a JIT change, a BTF "
            "difference); the drift is named here the push it moved"
        )
    return True, (
        f"kernel {release} (line {line}): the admitted image's tag "
        f"reads {tag}, the pin's exact value — the verifier's "
        "verdict over this image is unchanged on this line"
    )


def _judge_family(predicted: frozenset[str] | None, scope: str, tag: str,
                  line: str, release: str) -> tuple[bool, str]:
    """The family law's verdict over one live reading: (ok, detail).
    Pure over the prediction and the tag so the dry-run plants every
    scope: the three green shapes each naming its scope, the
    unobserved range's honest refusal, and the refutation (a digest
    outside the predicted set) with the set and the digest named."""
    if predicted is None:
        return False, (
            f"kernel {release} (line {line}) answers {tag}, but the family "
            "law makes NO prediction for this range (unobserved: before "
            "the first measured family) — this reading is the family "
            "table's first evidence here; bake the pin and the family "
            "follows from it"
        )
    digests = "{%s}" % ", ".join(sorted(predicted))
    if tag not in predicted:
        return False, (
            f"kernel {release} (line {line}): the tag reads {tag} — OUTSIDE "
            f"its predicted set {digests} (the {scope} scope) — the family "
            "law is REFUTED on this line: a verifier rewrite the table "
            "does not know, or a boundary the table draws wrong; do NOT "
            "bake the pin until the families are re-derived from this "
            "reading"
        )
    if scope == "boundary":
        return True, (
            f"kernel {release} (line {line}): the tag reads {tag} inside "
            f"the boundary window's two digests {digests} — the reading "
            "NARROWS the window to this family's side; bake the pin and "
            "the window recomputes from the table"
        )
    if scope == "predicted":
        return True, (
            f"kernel {release} (line {line}): the tag reads {tag} — "
            "PREDICTED: the line lies past the family's last measured "
            "line, and the law's forward reach held"
        )
    return True, (
        f"kernel {release} (line {line}): the tag reads {tag}, its "
        "verifier family's digest — CONFIRMED: the line lies inside the "
        "span the family was measured on"
    )


def _family_row(tag: str, release: str, line: str) -> tuple[bool, str]:
    """The live family row: the release's version through the derived
    families into the pure judge. A release that does not parse as a
    version, or a table the derivation refused, is the row's own red
    (the dry-run names both first; this is the backstop)."""
    version = _release_version(release)
    if version is None:
        return False, (
            f"the osrelease {release!r} does not parse as a kernel "
            "version — the family law cannot key it"
        )
    if _FAMILIES is None:
        return False, (
            "the seal table carries a line key that does not parse — the "
            "families cannot be derived; the table itself is the drift"
        )
    if not _families_are_ordered(_FAMILIES):
        return False, (
            "the seal table's families interleave (one digest's span "
            "crosses another's) — the table refutes the law it is "
            "derived from; re-read the pins against their provenance"
        )
    predicted, scope = _predict_family(version, _FAMILIES)
    return _judge_family(predicted, scope, tag, line, release)


def _judge_chain_line(report: str) -> tuple[str | None, str]:
    """The attest-log line off a sig report — the pure half of the
    chain row, pinned by the dry-run: (the line, "") or (None, the
    named reason)."""
    line = next((l for l in report.splitlines() if "attest-log" in l), None)
    if line is None:
        return None, (
            f"the sig report carries no attest-log line: {report[-160:]}"
        )
    return line.strip(), ""


def _attest_chain_verdict(binary: str, user: str) -> tuple[str | None, str]:
    """The transparency chain's replay verdict through the product's
    OWN verifier (the sig verb, run unprivileged against the 0644
    log): (the report's attest-log line, "") or (None, the named
    reason). The chain is proven live by the code that ships it."""
    rc, out = run(["sudo", "-n", "-u", user, binary, "sig"], timeout=30)
    line, why = _judge_chain_line(out)
    if line is None:
        return None, f"{why} (rc={rc})"
    return line, ""


def _seal_rows(led: Ledger, binary: str, user: str, release: str, line: str) -> None:
    """The admission-image seal's rows (night-frontier-Z13): the live
    tag off the pin, the attestation record's copy of it, the chain's
    live replay, the per-line pin, and (night-frontier-Z15) the family
    law's verdict over the same tag."""
    with Step(led, "the admission-image seal (night-frontier-Z13)"):
        tag, why = _read_prog_tag()
        if tag is None:
            led.fail_row("the live program's tag reads", why)
            return
        led.pass_row(
            "the live program's tag reads",
            f"prog_tag {tag} on {release} — the kernel's own digest over "
            "the admitted image, read live off the pin's fdinfo",
        )

        record_tag, why = _last_attest_seal()
        ok, detail = _judge_agreement(record_tag, tag, why)
        if ok:
            led.pass_row("the attestation record carries the same seal", detail)
        else:
            led.fail_row("the attestation record carries the same seal", detail)

        verdict, why = _attest_chain_verdict(binary, user)
        if verdict is None:
            led.fail_row("the attestation chain verifies on this seat", why)
        elif "chain intact" in verdict:
            led.pass_row("the attestation chain verifies on this seat", verdict)
        else:
            led.fail_row("the attestation chain verifies on this seat", verdict)

        ok, detail = _judge_tag_pin(_SEAL_TABLE.get(line), tag, line, release)
        if ok:
            led.pass_row(
                "the admission-image seal holds its pin on this kernel line", detail
            )
        else:
            led.fail_row(
                "the admission-image seal holds its pin on this kernel line", detail
            )

        # The family law's row (night-frontier-Z15): the same live tag
        # judged against the family the line belongs to — the
        # prediction a new line tests before its pin exists.
        ok, detail = _family_row(tag, release, line)
        if ok:
            led.pass_row(
                "the admitted image answers its verifier family's digest", detail
            )
        else:
            led.fail_row(
                "the admitted image answers its verifier family's digest", detail
            )


def battery(led: Ledger, binary: str, user: str) -> None:
    """The verifier-admission drift table, one row per kernel
    seat. Row 1: the pin table names this kernel and the reading
    rides its band. Row 2 (the forcing row): an unpinned kernel
    is RED — the table refuses to let a new LTS land silently."""
    with Step(led, "the verifier-admission drift table"):
        # The battery's own gate: the pin plane must be live (the
        # below-floor legs never reach here — their kernels refuse
        # the attach before any pin exists — and a full leg whose
        # pin plane died mid-run is an assembly failure, red by
        # name).
        if not os.path.exists(_PROG_PIN):
            led.fail_row(
                "the drift table's pin plane is live",
                f"the pin {_PROG_PIN} does not exist — this battery "
                "runs on the full legs only, and a full leg without "
                "its pin plane is an assembly failure",
            )
            return

        try:
            with open("/proc/sys/kernel/osrelease", encoding="utf-8") as fh:
                release = fh.read().strip()
        except OSError as exc:
            led.fail_row(
                "the drift table reads the kernel's own uname",
                f"/proc/sys/kernel/osrelease does not read: {exc}",
            )
            return

        line = _major_minor(release)
        if line is None:
            led.fail_row(
                "the drift table reads the kernel's own uname",
                f"the osrelease {release!r} does not parse as a "
                "kernel version",
            )
            return

        # The admission-image seal's rows ride the same seat reading,
        # published BEFORE the cost table's judgment so a new line's
        # seal reading publishes even on the forcing row's red.
        _seal_rows(led, binary, user, release, line)

        reading, why = _read_admission(led)
        if reading is None:
            led.fail_row(
                "the drift table reads the admission cost",
                why,
            )
            return

        pin = _DRIFT_TABLE.get(line)
        if pin is None:
            # The forcing row: the table refuses an unnamed kernel
            # line. The fix is the Z4 calibration law — pin from
            # the measured reading with the provenance in the
            # comment, never by widening anything.
            led.fail_row(
                "the drift table names this kernel line",
                f"kernel {release} (line {line}) is NOT in the pin "
                f"table — the reading today is {reading}; pin it "
                "from a measured green run with its provenance in "
                "the comment, so the LTS bump is named in the "
                "ledger before a user meets it",
            )
            return

        low, high = pin - _DRIFT_BAND, pin + _DRIFT_BAND
        if not (low <= reading <= high):
            led.fail_row(
                "the verifier's admission cost holds its band on this kernel line",
                f"kernel {release} (line {line}): the reading is "
                f"{reading} against the pin {pin} (band {low}..{high}) "
                "— the admission cost MOVED between pushes on the "
                "same line; the drift is named here the push it "
                "moved",
            )
            return

        led.pass_row(
            "the verifier's admission cost holds its band on this kernel line",
            f"kernel {release} (line {line}): the admission cost "
            f"reads {reading} against the pin {pin} "
            f"(band {low}..{high}) — the drift signal, published "
            "every push on this leg; a move past the band is red "
            "the push it moves",
        )
