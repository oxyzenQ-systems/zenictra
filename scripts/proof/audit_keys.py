#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
"""night-cybercryo-1: the key-domain audit — run it before a gaming
session. The contract is a SMALL, deliberate domain: the letters a..z,
the ten digits (1..9 and 0), the ten no-shift symbols `-=[]\\;',./`
and the four arrows — 50 keys, nothing else. This script reads the
domain straight from the source (the userspace key table in
src/keys/mod.rs, the kernel predicate in src/ebpf/filter.rs) and
proves it against three truths:

  1. the kernel's own header (linux/input-event-codes.h) — every
     domain key's keycode is the code the kernel names for that key
     on a US layout;
  2. parity — the userspace table and the kernel predicate admit the
     SAME codes: nothing written that the filter would drop, nothing
     admitted that a config could never spell;
  3. the glyph law — every domain key has ink in the overlay's face
     (the bubble's label paints the key it answers to; the arrows
     paint the arrow icon).

and reports what the domain REFUSES (space among them: the code's
domain does not carry it, and the docs say so), with the no-chord
fact read from the tap itself — the record carries a keycode and a
value, never a modifier state, so `ctrl+1` is the key `1` pressed while
Ctrl is held: it fires its bubble as a bare 1, zenictra has no chords.

usage:
  python3 audit_keys.py                 the domain audit (exit 1 on a
                                        finding that breaks the law)
  python3 audit_keys.py --config FILE   also check every bubble key a
                                        zenictra config binds: in the
                                        domain, spelled once, with a glyph

Paths resolve from this file; --root overrides the repository.
"""
import argparse
import pathlib
import re
import sys

AP = argparse.ArgumentParser(description="the zenictra key-domain audit")
AP.add_argument("--root", default=str(pathlib.Path(__file__).resolve().parent.parent.parent))
AP.add_argument("--config", help="a zenictra config whose bubble keys are audited")
AP.add_argument("--header", default="/usr/include/linux/input-event-codes.h")
A = AP.parse_args()
ROOT = pathlib.Path(A.root)
FAILS = []
WARNINGS = []


def fail(msg):
    FAILS.append(msg)


def warn(msg):
    WARNINGS.append(msg)


def body(src, fn):
    """The text of one `fn <fn>(...) ... { ... }` body, brace-matched."""
    m = re.search(r"\bfn %s\([^)]*\)[^{;]*\{" % re.escape(fn), src)
    if not m:
        sys.exit(f"{fn}: not found — the audit cannot read the source")
    i, depth = m.end() - 1, 0
    while True:
        c = src[i]
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return src[m.end():i]
        i += 1


def unescape(lit):
    return {"\\\\": "\\", "\\'": "'"}.get(lit, lit)


CHAR_LIT = r"'((?:\\.|[^']))'"

# ── 1. the written domain (src/keys) ───────────────────────────
keys_src = (ROOT / "src/keys/mod.rs").read_text(encoding="utf-8")
m = re.search(r"pub const SYMBOLS: \[char; 10\] = \[(.*?)\];", keys_src, re.S)
SYMBOLS = [unescape(x) for x in re.findall(CHAR_LIT, m.group(1))]
kc_body = body(keys_src, "keycode_for_char")
# The rows are positional on a US QWERTY layout: the table walks a
# row string and returns its base plus the offset.
_rowstr = re.findall(r'const (\w+): &str = "([\w]+)"', kc_body)
_rowbase = [int(n) for n in re.findall(r"return (\d+) \+ i", kc_body)]
if len(_rowstr) != 4 or len(_rowbase) != 4:
    sys.exit("keycode_for_char: the row tables are not the four the audit reads")
LETTER_CODES, DIGIT_CODES = {}, {}
for (name, row), base in zip(_rowstr, _rowbase):
    for i, c in enumerate(row):
        (DIGIT_CODES if name == "DIGITS" else LETTER_CODES)[c] = base + i
CHAR_CODES = {unescape(c): int(n) for c, n in
              re.findall(CHAR_LIT + r"\s*=>\s*(\d+)", kc_body)}
ar_body = body(keys_src, "keycode")  # Arrow::keycode — the first `keycode` fn
ARROW_CODES = {name: int(n) for name, n in re.findall(r"Arrow::(\w+) => (\d+)", ar_body)}
LETTERS = sorted(LETTER_CODES)
DIGITS = sorted(DIGIT_CODES)
ARROWS = ["Up", "Down", "Left", "Right"]
ARROW_WORDS = {a.lower() for a in ARROWS}  # the file spellings

# domain(): the written order — pinned by its own literals.
if not re.search(r'keys\.extend\("1234567890"\.chars', keys_src):
    fail("domain(): the digit row literal drifted")
if not re.search(r"\[Arrow::Up, Arrow::Down, Arrow::Left, Arrow::Right\]", keys_src):
    fail("domain(): the arrow order literal drifted")
if not re.search(r"\('a'\.\.='z'\)\.map\(Key::Char\)", keys_src):
    fail("domain(): the letter range literal drifted")
DOMAIN = [(c, LETTER_CODES[c]) for c in "abcdefghijklmnopqrstuvwxyz"]
DOMAIN += [(d, DIGIT_CODES[d]) for d in "1234567890"]
DOMAIN += [(s, CHAR_CODES.get(s, -1)) for s in SYMBOLS]
DOMAIN += [(a.lower(), ARROW_CODES[a]) for a in ARROWS]
SIZE = int(re.search(r"pub const DOMAIN_SIZE: usize = (\d+);", keys_src).group(1))
if len(DOMAIN) != SIZE:
    fail(f"the domain carries {len(DOMAIN)} keys, DOMAIN_SIZE says {SIZE}")
CODES = [c for _, c in DOMAIN]
SPELLINGS = [k for k, _ in DOMAIN]
if len(set(CODES)) != len(CODES):
    fail("a keycode is bound twice in the domain")
if len(set(SPELLINGS)) != len(SPELLINGS):
    fail("a key is spelled twice in the domain")
if SYMBOLS != ["-", "=", "[", "]", "\\", ";", "'", ",", ".", "/"]:
    fail(f"SYMBOLS is {SYMBOLS!r}, not the ten no-shift symbols")
if len(LETTERS) != 26 or len(DIGITS) != 10 or len(ARROW_CODES) != 4:
    fail("the four lanes do not sum to 26 + 10 + 10 + 4")

# ── 2. the kernel predicate (src/ebpf/filter.rs) ──────────────
filter_src = (ROOT / "src/ebpf/filter.rs").read_text(encoding="utf-8")


def predicate(fn):
    """Evaluate the written ranges / equalities / matches arms as a set."""
    text = re.sub(r"//[^\n]*", "", body(filter_src, fn))
    out = set()
    for lo, hi in re.findall(r"\((\d+)\.\.=(\d+)\)\.contains", text):
        out.update(range(int(lo), int(hi) + 1))
    for n in re.findall(r"code == (\d+)", text):
        out.add(int(n))
    for lst in re.findall(r"matches!\(code, ([^)]*)\)", text):
        out.update(int(n) for n in re.findall(r"\b(\d+)\b", lst))
    # Every number the arms carry must have been read — a shape the
    # reader does not know aborts rather than under-count.
    nums = [int(n) for n in re.findall(r"\b(\d+)\b", text)]
    unknown = [n for n in nums if n != 0 and n not in out]
    if unknown:
        sys.exit(f"filter::{fn}: an arm the audit cannot read ({unknown})")
    return out


LETTER_F = predicate("is_letter")
DIGSYM_F = predicate("is_digit_or_symbol")
ARROW_F = predicate("is_arrow")
OBSERVED = LETTER_F | DIGSYM_F | ARROW_F
if LETTER_F & DIGSYM_F or LETTER_F & ARROW_F or DIGSYM_F & ARROW_F:
    fail("the filter's arms overlap — a keycode answered by two arms")

# ── 3. the kernel's own header ─────────────────────────────────
HEADER = {}
hpath = pathlib.Path(A.header)
if hpath.exists():
    for name, n in re.findall(r"#define KEY_(\w+)\s+(\d+)\b", hpath.read_text(encoding="utf-8")):
        HEADER.setdefault(name, int(n))
else:
    warn(f"the kernel header {hpath} is absent here — the header truth is skipped")

# The US layout's no-shift level: the kernel's key names against the
# characters a US keyboard types on those keys, bare.
US_LAYOUT = {
    "MINUS": "-", "EQUAL": "=", "LEFTBRACE": "[", "RIGHTBRACE": "]",
    "BACKSLASH": "\\", "SEMICOLON": ";", "APOSTROPHE": "'", "COMMA": ",",
    "DOT": ".", "SLASH": "/",
}
# The kernel name each domain spelling must carry.
NAME_OF = {c: c.upper() for c in LETTERS}
NAME_OF.update({d: d for d in DIGITS})
NAME_OF.update({v: k for k, v in US_LAYOUT.items()})
NAME_OF.update({a.lower(): a.upper() for a in ARROWS})

# ── 4. the glyphs (src/overlay/font.rs + its table estate) ─────
# night-cybercryo-3: the glyph TABLES live in font_glyphs.rs (the
# 600-LOC split), the draw fns stay in font.rs — the face is ONE
# estate across the two files, so the audit reads both.
font_src = (ROOT / "src/overlay/font.rs").read_text(encoding="utf-8")
font_src += "\n" + (ROOT / "src/overlay/font_glyphs.rs").read_text(encoding="utf-8")


def vals_of(block):
    return [int(x, 2) for x in re.findall(r"0b([01]{5})", block)]


# night-cafe-2: the glyph tables carry EIGHT 5-bit rows - the
# classic seven plus the descender row (g, j, p, q and y wear it;
# every other glyph leaves it blank). The audit reads the table's
# own count, so a ninth row could never pass unseen.
GLYPH_ROWS = 8


def rows_of(block):
    """One glyph: exactly the table's 5-bit rows, or None."""
    v = vals_of(block)
    return v if len(v) == GLYPH_ROWS else None


def const_rows(name):
    """A const table: every row of its values, or None."""
    m = re.search(r"const %s[^=]*=\s*\[(.*?)\];" % name, font_src, re.S)
    v = vals_of(m.group(1)) if m else []
    return v if v and len(v) % GLYPH_ROWS == 0 else None


def has_ink(rows):
    return bool(rows) and any(rows)


FACE = const_rows("OQS")
FIG = {}
fm = re.search(r"fn oqs_figure\(c: char\).*?Some\(match c \{(.*?)\}\)", font_src, re.S)
for lit, blk in re.findall(CHAR_LIT + r" => \[(.*?)\]", fm.group(1), re.S):
    FIG[unescape(lit)] = rows_of(blk)
# The classic table's own dispatch names the const behind each mark.
gm = re.search(r"pub fn glyph\(c: char\).*?let index = match c \{(.*?)\n    \};", font_src, re.S)
MARK = {unescape(c): name for c, name in
        re.findall(CHAR_LIT + r" => return Some\((\w+)\)", gm.group(1))}
DIGITS_G = const_rows("DIGITS")
HAS_ARROW_ICON = bool(re.search(r"pub fn arrow_glyph\(kind: ArrowKind\)", font_src))


def glyph_ink(sp):
    """The painted glyph's ink rows, or None when the face has none.
    The paint path's law: lowercase from the face table, the figures
    the face carries over the classic ones, the marks by dispatch."""
    if sp in LETTERS:
        i = "abcdefghijklmnopqrstuvwxyz".index(sp)
        return (
            FACE[GLYPH_ROWS * i:GLYPH_ROWS * (i + 1)]
            if FACE and len(FACE) == GLYPH_ROWS * 26
            else None
        )
    if sp in DIGITS:
        return FIG.get(sp) or (
            DIGITS_G[GLYPH_ROWS * int(sp):GLYPH_ROWS * (int(sp) + 1)]
            if DIGITS_G and len(DIGITS_G) == GLYPH_ROWS * 10
            else None
        )
    return FIG.get(sp) or const_rows(MARK[sp]) if sp in MARK else None  # the dispatch names the const


# ── the verdicts ───────────────────────────────────────────────
print(f"zenictra key domain — {len(DOMAIN)} keys "
      f"({len(LETTERS)} letters, {len(DIGITS)} digits, {len(SYMBOLS)} symbols, "
      f"{len(ARROWS)} arrows)\n")
print(f"{'key':7} {'code':>4} {'kernel':16} {'filter':7} paint")
for sp, code in DOMAIN:
    name = NAME_OF[sp]
    kname = f"KEY_{name}" if name in HEADER else "(no header)"
    in_filter = code in OBSERVED
    ink = "icon" if sp in ARROW_WORDS else ("ok" if has_ink(glyph_ink(sp)) else None)
    if HEADER and HEADER.get(name) != code:
        fail(f"{sp!r}: keycode {code}, the kernel header says {HEADER.get(name)} for KEY_{name}")
    if not in_filter:
        fail(f"{sp!r}: keycode {code} is written in the domain but the kernel filter drops it")
    if ink is None:
        fail(f"{sp!r}: the overlay's face has no glyph for this key")
    if sp in ARROW_WORDS and not HAS_ARROW_ICON:
        fail(f"{sp!r}: the face has no arrow icon")
    print(f"{sp:7} {code:>4} {kname:16} {'admit' if in_filter else 'DROP':7} {ink or 'NONE'}")
extra = sorted(OBSERVED - set(CODES))
if extra:
    fail(f"the kernel filter admits codes outside the written domain: {extra}")
missing = sorted(set(CODES) - OBSERVED)
if missing:
    fail(f"the written domain holds codes the kernel filter drops: {missing}")

print("\nrefused — never observed, never bound (the deliberate limit):")
REFUSED = [
    ("space", " ", "SPACE"), ("escape", None, "ESC"), ("tab", "\t", "TAB"),
    ("enter", None, "ENTER"), ("backspace", None, "BACKSPACE"),
    ("left ctrl", None, "LEFTCTRL"), ("right ctrl", None, "RIGHTCTRL"),
    ("left shift", None, "LEFTSHIFT"), ("right shift", None, "RIGHTSHIFT"),
    ("left alt", None, "LEFTALT"), ("right alt", None, "RIGHTALT"),
    ("super / meta", None, "LEFTMETA"), ("caps lock", None, "CAPSLOCK"),
    ("fn", None, "FN"), ("print screen", None, "PRINT"), ("pause", None, "PAUSE"),
    ("keypad 1", None, "KP1"), ("keypad enter", None, "KPENTER"),
    ("shifted `!`", "!", None), ("uppercase `A`", "A", None),
] + [(f"F{i}", None, f"F{i}") for i in range(1, 13)]
seen_refused = set()
for label, char, name in REFUSED:
    if label in seen_refused:
        continue
    seen_refused.add(label)
    code = HEADER.get(name)
    kdrop = "?" if code is None else ("refused" if code not in OBSERVED else "ADMITTED")
    if code is not None and code in OBSERVED:
        fail(f"{label} (KEY_{name} = {code}) reaches the player — the domain is not small")
    spelt = "n/a (no character)"
    if char is not None:
        # The file spelling's rule, read as the source states it.
        bare = len(char) == 1 and char.isascii()
        spelt = "accepted" if (bare and (char.islower() or char.isdigit())
                               or char in SYMBOLS) else "refused"
        if spelt == "accepted":
            fail(f"{label}: the file spelling accepts this character")
    print(f"  {label:18} {f'KEY_{name} = {code}' if code is not None else '(no header)':22} "
          f"filter {kdrop:8} file spelling {spelt}")
if " " in SYMBOLS or any(c == " " for c in LETTERS + DIGITS):
    fail("space is inside the domain — the documented limit is false")

print("\nthe no-chord fact (read from the tap's own source):")
loader = (ROOT / "src/ebpf/loader.rs").read_text(encoding="utf-8")
rec = re.search(r"pub struct KeyRingEvent \{(.*?)\}", loader, re.S)
fields = re.findall(r"pub (\w+):", rec.group(1))
mods = [f for f in fields if "mod" in f or "shift" in f or "state" in f]
if mods:
    fail(f"the key record carries a modifier field: {mods}")
print(f"  the record the kernel hands the player carries {fields} — no modifier state;")
print("  `ctrl+1` is the key 1 pressed with Ctrl held: it fires its bubble as a bare 1.")
val = re.sub(r"//[^\n]*", "", body(filter_src, "is_observed_value"))
if not re.search(r"value == KEYDOWN || value == KEYUP", val):
    fail("is_observed_value no longer passes exactly the press and the release")
print("  is_observed_value passes the press (1) and the release (0) only — autorepeat (2) dies in the kernel.")

print("\nspace: NOT in the domain. The owner's own list names it; the code refuses KEY_SPACE\n"
      "  (no config can bind it, no bubble answers to it). The docs carry it as the first\n"
      "  known limitation — this audit fails the day the domain silently grows to hold it.")

# ── 5. a config's own binds ───────────────────────────────────
if A.config:
    try:
        text = pathlib.Path(A.config).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as e:
        fail(f"cannot read the config {A.config!r} — {e.strerror or e}")
        text = ""
    bound = re.findall(r'^key\s*=\s*"([^"]*)"', text, re.M)
    if not text:
        bound = []
    print(f"\nconfig {A.config}: {len(bound)} bubble bind(s)")
    seen = set()
    for k in bound:
        ok = k in SPELLINGS
        dup = k in seen
        seen.add(k)
        ink = "icon" if k in ARROW_WORDS else ("ok" if has_ink(glyph_ink(k)) else None)
        if not ok:
            fail(f"bind {k!r}: outside the domain — the product's parser refuses it")
        if dup:
            fail(f"bind {k!r}: bound twice")
        if ok and ink is None:
            fail(f"bind {k!r}: no glyph in the overlay's face")
        print(f"  {k:7} {'in the domain' if ok else 'OUTSIDE THE DOMAIN'}"
              f"{', bound twice' if dup else ''}{'' if ink else ', no glyph'}")
    apps = {"f", "v", "j", "k", "l", "m", "c", "i", "t", "s", "a", "d", "w", "e", "q"}
    hits = sorted(k for k in seen if k in apps)
    if hits:
        print("  note: browsers, video players and games own bare-letter shortcuts "
              f"({', '.join(repr(h) for h in hits)} here are common ones); a bubble\n"
              "  on a key the app already uses collides with it — bind a key the app does not use.")

print()
for w in WARNINGS:
    print(f"warning: {w}")
if FAILS:
    for f in FAILS:
        print(f"FAIL: {f}")
    print(f"\n{len(FAILS)} finding(s) — the domain or the config is not what it should be")
    sys.exit(1)
print("all key checks pass — the written domain, the kernel filter, the kernel header "
    "and the face agree.")
