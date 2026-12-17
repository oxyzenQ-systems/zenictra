# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The proof battery verdict ledger (night-independent-1).

One row per probe, one source of truth: every battery stage reports
through this ledger, the ledger prints the human row and the
PROOF-RESULT sentinel on the same line, and the final rollup emits
PROOF-VERDICT. The sentinel lines are the CI relay (the proof
workflow greps the log; the exit code carries the same verdict).

The house voice follows the zylaxion supermassive lineage: a row
states the FACT it proved, not a smiley.

Exit contract: the battery exits 0 only when every row passed. A row
that could not run prints an honest SKIP row (counts as neither pass
nor fail — the caller decides via `strict_skips` whether a skip is
acceptable for its lane; the CI proof lane runs strict, the owner's
desktop acceptance may not).
"""

from __future__ import annotations

import sys
import traceback

# The root-owned pycache guard (the zylaxion night-cafe-1 law, the
# same discipline the whole battery carries): a direct run of this
# module must never leave root-owned bytecode caches beside the
# scripts for the project-local modules it imports below.
sys.dont_write_bytecode = True

# ANSI only when stdout is a terminal; the CI logs stay clean text.
_USE_COLOR = hasattr(sys.stdout, "isatty") and sys.stdout.isatty()
_GREEN = "\033[32m" if _USE_COLOR else ""
_RED = "\033[31m" if _USE_COLOR else ""
_YELLOW = "\033[33m" if _USE_COLOR else ""
_NC = "\033[0m" if _USE_COLOR else ""


class Ledger:
    """The battery's single verdict surface."""

    def __init__(self, title: str) -> None:
        self.title = title
        self.rows: list[tuple[str, str, str]] = []  # (kind, name, detail)
        self.failures = 0
        self.skips = 0
        self.strict_skips = False
        # The rows a battery PROMISED to conclude (see `require`).
        self.required: list[str] = []

    def require(self, *names: str) -> None:
        """Promise that this battery concludes each named row.

        The guard against the silent skip: night-masterclass-1's edit
        battery had its whole row block indented past a `return`, so
        the CI run printed two residue rows, counted no failure and
        went green while NOT ONE edit law was ever proven. A battery
        that promises its rows and then never reaches them now fails
        at `finish()` — one missing row is one FAIL row, by name."""
        self.required.extend(names)

    def audit_required(self) -> None:
        """Fail every promised row that never concluded."""
        concluded = {name for (_kind, name, _detail) in self.rows}
        for name in self.required:
            if name not in concluded:
                self.fail_row(name, "the row never ran — the battery skipped it")

    def pass_row(self, name: str, detail: str = "") -> None:
        self._emit("PASS", name, detail)

    def fail_row(self, name: str, detail: str = "") -> None:
        self._emit("FAIL", name, detail)

    def skip_row(self, name: str, detail: str = "") -> None:
        self._emit("SKIP", name, detail)

    def info(self, name: str, detail: str = "") -> None:
        """A provenance row: printed, never counted either way."""
        self._emit("NOTE", name, detail)

    def _emit(self, kind: str, name: str, detail: str) -> None:
        self.rows.append((kind, name, detail))
        if kind == "FAIL":
            self.failures += 1
        elif kind == "SKIP":
            self.skips += 1
        tail = f" — {detail}" if detail else ""
        if kind == "PASS":
            color, kind_out = _GREEN, "PASS"
        elif kind == "FAIL":
            color, kind_out = _RED, "FAIL"
        elif kind == "SKIP":
            color, kind_out = _YELLOW, "SKIP"
        else:
            color, kind_out = "", "NOTE"
        print(f"[{kind_out}] {name}{tail}", flush=True)
        # The sentinel carries only PASS/FAIL/SKIP — a NOTE is
        # provenance for the log, never a verdict the grep sees.
        if kind in ("PASS", "FAIL", "SKIP"):
            print(f"PROOF-RESULT: {name} — {kind_out}", flush=True)

    def verdict_line(self) -> str:
        if self.failures:
            return (
                f"PROOF-VERDICT: FAIL ({self.failures} probe(s) failed, "
                f"{self.skips} skipped)"
            )
        if self.skips and self.strict_skips:
            return (
                f"PROOF-VERDICT: FAIL ({self.skips} probe(s) skipped and "
                f"this lane accepts no skips)"
            )
        return (
            f"PROOF-VERDICT: PASS ({len(self.rows)} probe(s), "
            f"{self.skips} skipped)"
        )

    def finish(self) -> int:
        """Print the verdict, return the process exit code."""
        self.audit_required()
        print(self.verdict_line(), flush=True)
        if self.failures:
            return 1
        if self.skips and self.strict_skips:
            return 1
        return 0


class Step:
    """A stage banner: one line, self-evident in the CI log."""

    def __init__(self, ledger: Ledger, name: str) -> None:
        self.ledger = ledger
        self.name = name

    def __enter__(self) -> "Step":
        print(f"── {self.name} " + "─" * max(1, 62 - len(self.name)), flush=True)
        return self

    def __exit__(self, exc_type, exc, tb) -> bool:
        if exc is not None:
            # The full traceback rides the crash row: a bare
            # "OSError: Invalid argument" hides WHICH call refused;
            # the stack names the exact line (the first live run's
            # lesson — the crash row is the diagnosis seat).
            detail = f"{exc_type.__name__}: {exc}"
            if exc.__traceback__ is not None:
                detail += "\n" + traceback.format_exc().strip()[:1200]
            self.ledger.fail_row(f"{self.name}: the stage crashed", detail)
            return True  # swallow: the ledger owns the verdict
        return False
