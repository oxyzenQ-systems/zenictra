# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""The proof batteries' reachability sweep (gate-keepers section 2).

A battery that never runs its rows still prints a green verdict when
nothing counts the rows it promised: night-masterclass-1's edit
battery shipped with its whole row block indented past a `return`,
so the CI run concluded two residue rows, counted no failure, and
went green while no edit law was ever proven.

This sweep parses every proof battery and fails on a statement that
Python can never execute: a statement that follows a `return`, a
`raise`, a `continue` or a `break` inside the same block. It is a
static fact about the source, so it needs no seat, no root and no
compositor, and it runs on every gate-keepers seat.

Usage: python3 scripts/proof/audit_reachability.py <file.py> [...]
"""

import ast
import sys

TERMINATORS = (ast.Return, ast.Raise, ast.Continue, ast.Break)


def unreachable_lines(source: str, path: str) -> list[str]:
    tree = ast.parse(source, filename=path)
    findings = []
    for node in ast.walk(tree):
        for field in ("body", "orelse", "finalbody"):
            block = getattr(node, field, None)
            if not isinstance(block, list):
                continue
            for index, statement in enumerate(block[:-1]):
                if isinstance(statement, TERMINATORS):
                    nxt = block[index + 1]
                    findings.append(
                        f"{path}:{nxt.lineno}: unreachable statement after "
                        f"{type(statement).__name__.lower()} on line {statement.lineno}: "
                        f"{ast.unparse(nxt)[:60]}"
                    )
    return findings


def main() -> int:
    findings = []
    for path in sys.argv[1:]:
        with open(path, encoding="utf-8") as handle:
            findings.extend(unreachable_lines(handle.read(), path))
    for finding in findings:
        print(f"FAIL [2] {finding}", file=sys.stderr)
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main())
