# SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The kill-matrix battery (night-frontier-Z19).

The fleet's guard dogs, drilled live on the product's own state.
The estate's every claim ships with an instrument that can fail —
the mutation-minimal image (sm_mutate), the pure judges the
dry-runs plant (every battery's fixture reds), the seal, the
plane, the floors. What no lane had drilled is the META-claim:
that the instruments bite the PRODUCT, not only their fixtures —
a guard dog that salutes fixtures but naps on the real thing is
theater, and theater is the one thing this estate refuses.

This battery plants REAL product-level mutations, one per law
family, on the standing estate (a live attach's own pins and
record), and each row demands the SHIPPING instrument refuse
what was planted:

  - The seal chain (the drift battery's agreement judge): an
    edited attestation record — one seal token rewritten by hand
    on the real log — is refused with both values named, and the
    restored log agrees again.
  - The pin plane (the floor certificate's plane judge): a
    foreign pin planted on the real plane — through bpf(2), the
    only lane bpffs accepts (a regular open(2) create is refused
    by the filesystem itself; the estate's own ABI law holds for
    writes the way it holds for reads) — is refused against the
    ELF's own declaration, and the restored plane holds.
  - The admission-image seal (the kernel's own digest): a
    one-instruction mutant of the REAL tap object — the inert
    64-bit constant the filter's arithmetic rides, its immediate
    bumped by one, a change the verifier still ACCEPTS — carries
    a prog_tag that is NOT the estate's. The digest over the
    admitted stream cannot be spoofed by a verifying image; any
    instruction change IS a different admitted image.

The rows outside this lane's reach are drilled where they live
and named in the ledger's matrix (the INNOVATIONS row): the
rebuild-class mutants (the product's own law constants — the
echo window's edge, the ring's construction number) are caught by
the unit pins and the Kani legs every push, and the pin-table
drift is planted by the dry-runs' judge controls. The matrix's
law: every claim family names its catcher, and every catcher is
drilled — live here, in its dry-run, or by its leg — with the
class named, never a bare assertion.

The battery owns its state honestly: it starts from an absent
plane (detaching any strays the seat batteries left), builds the
estate with a real attach, plants and restores one mutation per
row, and leaves the plane absent behind it (the drain's own
residue row follows and judges the same).
"""

from __future__ import annotations

import ctypes
import errno
import os
import subprocess
import sys

sys.dont_write_bytecode = True

_REPO_ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
)
_SUPERMASSIVE_DIR = os.path.dirname(os.path.abspath(__file__))
if _SUPERMASSIVE_DIR not in sys.path:
    sys.path.insert(0, _SUPERMASSIVE_DIR)

from sm_report import Ledger, Step  # noqa: E402
import sm_drift  # noqa: E402
import sm_floor  # noqa: E402
from sm_env import run  # noqa: E402
from sm_mutate import (  # noqa: E402
    _bpf,
    _btf_id_for_input_event,
    _create_drill_maps,
    elf_body_and_roles,
    _load_prog,
    _patch_maps,
)
from sm_tap import _bpf_obj_get  # noqa: E402

# BPF_OBJ_PIN's attr (the kernel's own union member): the pathname
# pointer, the fd, the flags. The plant rides the SAME lane every
# real pin lands through — bpf(2) — never open(2): bpffs refuses a
# regular create, and the estate's own ABI law (sm_tap's: a pin is
# read through bpf(2), never open(2)) holds for writes the same way.
_BPF_OBJ_PIN = 6


class _ObjPinAttr(ctypes.Structure):
    """BPF_OBJ_PIN's attr: { __aligned_u64 pathname; __u32 bpf_fd;
    __u32 file_flags; } — the 128-byte carrier rides _bpf's own
    zero-padding law."""

    _fields_ = [
        ("pathname", ctypes.c_uint64),
        ("bpf_fd", ctypes.c_uint32),
        ("file_flags", ctypes.c_uint32),
    ]


def _plant_foreign_pin(path: str) -> tuple[int, str]:
    """A REAL foreign pin on the live plane, planted the only way
    bpffs accepts one: BPF_OBJ_GET the estate's own control map
    (the reader lane), BPF_OBJ_PIN that fd under the stray name.
    No new object is created — the estate's own map pinned twice
    is the foreign pin the plane judge refuses. Returns (0, "") or
    (-1, the named reason)."""
    fd, why = _bpf_obj_get(os.path.join(sm_floor.PIN_DIR, "control"))
    if fd < 0:
        return -1, f"the control pin never opened for the plant: {why}"
    try:
        attr = _ObjPinAttr()
        attr.pathname = ctypes.cast(
            ctypes.create_string_buffer(path.encode()), ctypes.c_void_p
        ).value or 0
        attr.bpf_fd = fd
        attr.file_flags = 0
        rc, err = _bpf(_BPF_OBJ_PIN, attr)
        if rc != 0:
            if err == errno.EEXIST:
                return -1, (
                    f"the stray pin {path} already stands — a prior drill "
                    "never cleaned up; remove it by hand and re-run"
                )
            return -1, (
                f"BPF_OBJ_PIN of the stray refused (errno {err}): "
                f"{os.strerror(err)}"
            )
        return 0, ""
    finally:
        try:
            os.close(fd)
        except OSError:
            pass


def _fdinfo_tag(fd: int) -> tuple[str | None, str]:
    """The prog fd's own tag out of its fdinfo (the same lane the
    estate's seal reads — bpf_prog_show_fdinfo prints `prog_tag`
    for any program fd, pinned or not). Returns (tag, "") or
    (None, the named reason)."""
    try:
        with open(f"/proc/self/fdinfo/{fd}", encoding="utf-8") as fh:
            text = fh.read()
    except OSError as exc:
        return None, f"/proc/self/fdinfo/{fd} does not read: {exc}"
    for line in text.splitlines():
        key, sep, value = line.partition(":")
        if sep and key.strip() == "prog_tag":
            return value.strip(), ""
    return None, "the fdinfo carries no prog_tag for the loaded mutant"


def _first_inert_constant(words: list[int], roles: dict) -> tuple[int, str]:
    """The first NON-map ldimm64's word index — the inert 64-bit
    constant the filter's own arithmetic rides (the map loads are
    relocated and rewritten by the loader; this one is data, and
    bumping its immediate by one is a change the verifier ACCEPTS —
    a scalar constant is a scalar constant). Returns (index, "")
    or (-1, the named reason — an image with no inert constant
    cannot run this drill and is named, never forced)."""
    for index in range(len(words) - 1):
        if (words[index] & 0xFF) == 0x18 and index not in roles:
            return index, ""
    return -1, "the tap object carries no non-map ldimm64 to mutate"


def _tamper_last_seal(text: str, planted: str) -> str:
    """The log with its last record's seal token rewritten to the
    planted digest — a hand edit of the product's own evidence
    file, the tamper the seal chain exists to catch."""
    lines = text.splitlines()
    for i in range(len(lines) - 1, -1, -1):
        tokens = lines[i].split()
        # The seal token's seat by grammar (src/ebpf/attest/log.rs):
        # v3 (since night-critical-estate-2) carries it sixth, the
        # v2 lines an earlier binary wrote carry it seventh.
        seat = 5 if tokens and tokens[0] == "v3" and len(tokens) == 6 else (
            6 if tokens and tokens[0] == "v2" and len(tokens) == 9 else None
        )
        if seat is not None:
            tokens[seat] = f"{planted}:sha256"
            lines[i] = " ".join(tokens)
            return "\n".join(lines) + ("\n" if text.endswith("\n") else "")
    return text


def battery(led: Ledger, binary: str, user: str) -> None:
    """The kill-matrix's live rows, on a standing estate the
    battery builds and dismantles itself."""
    with Step(led, "the kill-matrix (night-frontier-Z19)"):
        # ── The state: an absent plane, then a real attach. ──────
        # The seat batteries' walk ends with a detach; any stray
        # the chaos left is reaped here so the attach below is the
        # load lane's own work, never the idempotent no-op.
        if sm_floor.plane_stands():
            rc, out = run([binary, "detach"])
            if rc != 0:
                led.fail_row(
                    "the kill matrix's own state builds",
                    f"a stray plane stood and the reap detach refused: {out}",
                )
                return
        env = dict(os.environ)
        env["SUDO_USER"] = user
        try:
            proc = subprocess.run(
                [binary, "attach"], capture_output=True, timeout=60, env=env
            )
        except subprocess.TimeoutExpired:
            led.fail_row(
                "the kill matrix's own state builds",
                "the attach never exited (60 s)",
            )
            return
        if proc.returncode != 0:
            led.fail_row(
                "the kill matrix's own state builds",
                f"the attach refused (rc={proc.returncode}): "
                f"{(proc.stdout + proc.stderr)[-200:]!r}",
            )
            return

        # The precondition: the standing state is HONEST before any
        # mutation is planted (the seal chain agrees on the real
        # record and the live pin).
        tag, why = sm_drift._read_prog_tag()
        if tag is None:
            led.fail_row(
                "the kill matrix's own state builds",
                f"{why} — the estate's live tag never read",
            )
            return
        record, why = sm_drift._last_attest_seal()
        ok, detail = sm_drift._judge_agreement(record, tag, why)
        if not ok:
            led.fail_row(
                "the kill matrix's own state builds",
                f"the standing estate is not honest: {detail}",
            )
            return
        led.pass_row(
            "the kill matrix's own state builds",
            f"a live attach's estate: the record's seal {record} and the "
            f"live pin's {tag} agree before anything is planted",
        )

        # ── Row 1: the tampered seal record. ─────────────────────
        # One hand edit of the product's own evidence file — the
        # last record's seal rewritten to a planted digest — and
        # the drift battery's agreement judge must refuse it, both
        # values named; the restored log must agree again.
        try:
            with open(sm_drift._ATTEST_LOG, "rb") as fh:
                backup = fh.read()
        except OSError as exc:
            led.fail_row(
                "the tampered seal record is refused",
                f"the log never read for the backup: {exc}",
            )
            return
        planted = "deadbeefdeadbeef"
        tampered = _tamper_last_seal(backup.decode("utf-8", "replace"), planted)
        try:
            with open(sm_drift._ATTEST_LOG, "w", encoding="utf-8") as fh:
                fh.write(tampered)
            edited, why = sm_drift._last_attest_seal()
            ok, detail = sm_drift._judge_agreement(edited, tag, why)
            caught = (
                not ok
                and edited == planted
                and "disagree" in detail
                and planted in detail
                and tag in detail
            )
            if caught:
                led.pass_row(
                    "the tampered seal record is refused",
                    f"the edited record sealed {planted} against the live "
                    f"pin's {tag} — the seal chain named both values and "
                    "refused the product's own tampered evidence",
                )
            else:
                led.fail_row(
                    "the tampered seal record is refused",
                    f"the agreement judge did NOT refuse the tampered "
                    f"record: {detail}",
                )
        finally:
            with open(sm_drift._ATTEST_LOG, "wb") as fh:
                fh.write(backup)
        restored, why = sm_drift._last_attest_seal()
        ok, detail = sm_drift._judge_agreement(restored, tag, why)
        if not ok:
            led.fail_row(
                "the tampered seal record is refused",
                f"the restored log does not agree: {detail} — the drill "
                "left the estate worse than it found it",
            )
            return

        # ── Row 2: the foreign pin on the real plane. ────────────
        # One stray pin planted on the estate's own pin plane —
        # through bpf(2) the only lane bpffs accepts, the estate's
        # own map re-pinned under a foreign name — and the floor
        # certificate's plane judge must refuse the plane against
        # the ELF's declaration; the restored plane must hold
        # exactly what the ELF names.
        shape, shape_why = sm_floor.elf_shape()
        if shape is None:
            led.fail_row(
                "the foreign pin on the plane is refused",
                f"the shape never derived: {shape_why}",
            )
            return
        stray = os.path.join(sm_floor.PIN_DIR, "kill-stray")
        why = _plant_foreign_pin(stray)
        if why[0] < 0:
            led.fail_row(
                "the foreign pin on the plane is refused", why[1]
            )
            return
        try:
            ok, detail = sm_floor.plane_holds(
                shape, os.listdir(sm_floor.PIN_DIR)
            )
            if not ok and "kill-stray" in detail:
                led.pass_row(
                    "the foreign pin on the plane is refused",
                    "a real stray pin planted through bpf(2) on the "
                    "estate's own plane — the plane judge refused it "
                    f"against the ELF's declaration: {detail}",
                )
            else:
                led.fail_row(
                    "the foreign pin on the plane is refused",
                    f"the plane judge did NOT name the stray: {detail}",
                )
        finally:
            try:
                os.remove(stray)
            except OSError:
                pass
        ok, detail = sm_floor.plane_holds(
            shape, os.listdir(sm_floor.PIN_DIR)
        )
        if not ok:
            led.fail_row(
                "the foreign pin on the plane is refused",
                f"the restored plane does not hold: {detail}",
            )
            return

        # ── Row 3: the mutated image's seal. ─────────────────────
        # A one-instruction mutant of the REAL tap object — the
        # inert constant's immediate bumped by one, a change the
        # verifier still accepts (a scalar constant is a scalar
        # constant) — loaded through the mutate lane's own protocol
        # with the drill's fresh maps; its prog_tag must NOT be the
        # estate's. The kernel's digest over the admitted stream
        # cannot be spoofed by a verifying image.
        words, roles, why = elf_body_and_roles()
        if not words:
            led.fail_row(
                "the mutated image carries a different seal",
                f"the tap object never read: {why}",
            )
            return
        index, why = _first_inert_constant(words, roles)
        if index < 0:
            led.fail_row(
                "the mutated image carries a different seal", why
            )
            return
        mutated = list(words)
        mutated[index] = mutated[index] | (1 << 32)  # the imm's low half + 1
        maps, why = _create_drill_maps()
        if not maps:
            led.fail_row(
                "the mutated image carries a different seal",
                f"the drill's own maps never formed: {why}",
            )
            return
        btf_id, why = _btf_id_for_input_event()
        if btf_id < 0:
            led.fail_row(
                "the mutated image carries a different seal",
                f"input_event's BTF id never read: {why}",
            )
            return
        try:
            patched, why = _patch_maps(mutated, roles, maps)
            if not patched:
                led.fail_row(
                    "the mutated image carries a different seal",
                    f"the mutant never patched: {why}",
                )
                return
            fd, why = _load_prog(patched, btf_id, name=b"zkill_probe")
            if fd < 0:
                led.fail_row(
                    "the mutated image carries a different seal",
                    f"the one-instruction mutant was REFUSED by the "
                    f"verifier — the drill needs an accepted image to read "
                    f"its seal: {why}",
                )
                return
            try:
                mutant_tag, why = _fdinfo_tag(fd)
            finally:
                try:
                    os.close(fd)
                except OSError:
                    pass
            if mutant_tag is None:
                led.fail_row(
                    "the mutated image carries a different seal",
                    f"the mutant's own tag never read: {why}",
                )
                return
            if mutant_tag == tag:
                led.fail_row(
                    "the mutated image carries a different seal",
                    f"the one-instruction mutant carries the SAME prog_tag "
                    f"{tag} as the estate's image — the digest over the "
                    "admitted stream accepted an identical reading for "
                    "different bytes; the seal is broken, not the drill",
                )
                return
            led.pass_row(
                "the mutated image carries a different seal",
                f"a one-instruction mutant of the real object (the inert "
                f"constant at word {index} bumped by one, accepted by "
                f"the verifier) carries prog_tag {mutant_tag} against the "
                f"estate's {tag} — the kernel's own digest names the "
                "admitted image, byte for byte",
            )
        finally:
            for fd in maps.values():
                try:
                    os.close(fd)
                except OSError:
                    pass

        # ── The residue: the state dismantled behind the drills. ─
        rc, out = run([binary, "detach"])
        residue = os.path.isdir(sm_floor.PIN_DIR) and os.listdir(
            sm_floor.PIN_DIR
        )
        if rc == 0 and not residue:
            led.pass_row(
                "the kill matrix leaves no residue",
                "the drills' estate is dismantled: the plane absent, the "
                "log restored byte for byte after its tamper, every "
                "drill fd closed",
            )
        else:
            led.fail_row(
                "the kill matrix leaves no residue",
                f"detach rc={rc}, surviving pins: {residue}",
            )
