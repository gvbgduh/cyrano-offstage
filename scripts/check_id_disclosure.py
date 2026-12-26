#!/usr/bin/env python3
"""Check that IDs in repository markdown docs and trackers carry a short description."""

from __future__ import annotations

import pathlib
import re
import sys

ID_PATTERN = (
    r"(?<![A-Za-z0-9_/])"
    r"(M[0-9]+(?:-[0-9]+[a-z]?)?|TB-[0-9]+|D[0-9]+(?:\s*=\s*[A-Z])?|"
    r"V[0-9]+|O[0-9]+|E(?:0[1-9]|[1-9][0-9])[a-z]?|FX-[0-9]+|CI-[0-9]+|"
    r"ADR-[0-9]{4}|#[0-9]+)"
    r"(?![A-Za-z0-9_])"
)
ID_RE = re.compile(ID_PATTERN)
LINK_DEST_RE = re.compile(r"\]\((?:[^()\s]+|\([^()]*\))*\)")
FENCE_RE = re.compile(r"^\s*```([A-Za-z0-9_-]*)")
SEP_ROW_RE = re.compile(r"^\s*\|?(?:\s*:?-+:?\s*\|)+\s*:?-+:?\s*\|?\s*$")

# Matches optional formatting/version/link-close tokens right after an ID token.
AFTER_ID_SKIP_RE = re.compile(
    r"(?:[`*]*\]\(URL\)[`*]*|`|\*)*(?:\s+v[0-9]+(?:\.[0-9]+)?(?:[`*]*\]\(URL\)[`*]*|`|\*)*)?"
)
PAREN_DESC_RE = re.compile(r"\s*\(([^)]+)\)")
INLINE_DESC_RE = re.compile(r"\s*(?:·|—|:)\s*([^,;)|]+)")
WORD_RE = re.compile(r"[A-Za-z]{3,}")
LEADING_ID_RE = re.compile(rf"^\s*{ID_PATTERN}")


def has_descriptive_words(text: str) -> bool:
    """Return True if text contains at least one 3+ letter non-ID word."""
    stripped = ID_RE.sub(" ", text)
    return bool(WORD_RE.search(stripped))


def is_disclosed(line: str, match_end: int) -> bool:
    """Return True if the ID ending at match_end is paired with a description."""
    rest = line[match_end:]
    skip = AFTER_ID_SKIP_RE.match(rest)
    if skip:
        rest = rest[skip.end() :]

    paren = PAREN_DESC_RE.match(rest)
    if paren:
        inner = paren.group(1).strip()
        if not LEADING_ID_RE.match(inner) and has_descriptive_words(inner):
            return True

    inline = INLINE_DESC_RE.match(rest)
    if inline:
        desc = inline.group(1).strip()
        if not LEADING_ID_RE.match(desc) and has_descriptive_words(desc):
            return True

    return False


def mask_link_destinations(line: str) -> str:
    return LINK_DEST_RE.sub("](URL)", line)


def split_table_cells(line: str) -> list[str]:
    stripped = line.strip()
    if stripped.startswith("|"):
        stripped = stripped[1:]
    if stripped.endswith("|"):
        stripped = stripped[:-1]
    return [cell.strip() for cell in stripped.split("|")]


def normalize_header(cell: str) -> str:
    return re.sub(r"[`*_]", "", cell).strip().lower()


def check_text(text: str, label: str = "<string>") -> list[str]:
    errors: list[str] = []
    in_fence = False
    fence_is_mermaid = False
    in_table = False
    table_allows_bare_col0 = False

    lines = text.splitlines()
    for idx, raw_line in enumerate(lines, start=1):
        fence_match = FENCE_RE.match(raw_line)
        if fence_match:
            if not in_fence:
                in_fence = True
                fence_is_mermaid = fence_match.group(1).lower() == "mermaid"
            else:
                in_fence = False
                fence_is_mermaid = False
            in_table = False
            table_allows_bare_col0 = False
            continue

        if in_fence and not fence_is_mermaid:
            continue

        if "<!-- id-check:ignore -->" in raw_line:
            continue

        stripped = raw_line.lstrip()
        is_table_row = not in_fence and stripped.startswith("|")
        if is_table_row:
            if SEP_ROW_RE.match(raw_line):
                continue
            cells = split_table_cells(raw_line)
            if not in_table:
                in_table = True
                table_allows_bare_col0 = (
                    len(cells) >= 2 and normalize_header(cells[0]) == "id"
                )
                # Still check header cells (skip col 0 if it's "ID").
                for col_i, cell in enumerate(cells):
                    masked = mask_link_destinations(cell)
                    for m in ID_RE.finditer(masked):
                        if not is_disclosed(masked, m.end()):
                            errors.append(
                                f"{label}:{idx}: bare ID '{m.group(0)}' in header col {col_i}"
                            )
                continue

            for col_i, cell in enumerate(cells):
                if table_allows_bare_col0 and col_i == 0:
                    continue
                masked = mask_link_destinations(cell)
                for m in ID_RE.finditer(masked):
                    if not is_disclosed(masked, m.end()):
                        errors.append(
                            f"{label}:{idx}: bare ID '{m.group(0)}' in table col {col_i}"
                        )
            continue

        in_table = False
        table_allows_bare_col0 = False

        masked = mask_link_destinations(raw_line)
        for m in ID_RE.finditer(masked):
            if not is_disclosed(masked, m.end()):
                errors.append(
                    f"{label}:{idx}: bare ID '{m.group(0)}' -> {raw_line.strip()[:120]}"
                )

    return errors


def collect_target_files(root: pathlib.Path) -> list[pathlib.Path]:
    targets: list[pathlib.Path] = []
    for rel in ("AGENTS.md", "README.md", "design/README.md", "design/comparison.md"):
        p = root / rel
        if p.exists():
            targets.append(p)
    for folder in ("docs", "trackers"):
        base = root / folder
        if base.exists():
            targets.extend(sorted(base.rglob("*.md")))
    # Guard: never scan immutable drafts under design/drafts/.
    return [
        p
        for p in targets
        if "drafts" not in p.relative_to(root).parts
    ]


def run_self_test() -> int:
    must_fail = [
        "See D0–D8 for direction.",
        "Range M1–M4 stays Rust.",
        "Check proposals (E14, E21).",
        "See M1-2 next.",
        "Tracked in Issue #7.",
        "Natural routine speech under D1 = B.",
        "TB-1 (M1-1) working offline.",
        "Run E01 v2 suite.",
        "```mermaid\nflowchart TD\nA[\"Fence (E22)\"]\n```",
    ]
    for sample in must_fail:
        errs = check_text(sample, "<must_fail>")
        if not errs:
            print(f"SELF-TEST FAIL: expected error for {sample!r}", file=sys.stderr)
            return 1

    must_pass = [
        "D0 (Deterministic policy kernel) is locked.",
        "Check proposals (E14: provenance taint; E21: stale proposals).",
        "M1-1 · Replay runner passes offline.",
        "E01 v2 (Paired offer isolation) passes.",
        "[#1](https://github.com/gvbgduh/cyrano-offstage/issues/1) (Architecture & ADRs)",
        "| ID | Direction |\n| --- | --- |\n| D0 | Deterministic policy |\n",
        "```bash\n# E01 v2 D0-D8 M1-2\n```",
        "See M1-1 <!-- id-check:ignore -->",
        "```mermaid\nflowchart TD\nA[\"Fence (E22: split-brain fencing)\"]\n```",
        "Link to [ADR-0001 · Information isolation](docs/adr/0001-information-isolation.md).",
    ]
    for sample in must_pass:
        errs = check_text(sample, "<must_pass>")
        if errs:
            print(
                f"SELF-TEST FAIL: unexpected errors for {sample!r}: {errs}",
                file=sys.stderr,
            )
            return 1

    print("ID disclosure checker self-test OK")
    return 0


def main(argv: list[str]) -> int:
    if "--self-test" in argv:
        return run_self_test()

    root = pathlib.Path(__file__).resolve().parent.parent
    if "--root" in argv:
        idx = argv.index("--root")
        root = pathlib.Path(argv[idx + 1]).resolve()

    paths = collect_target_files(root)
    all_errors: list[str] = []
    for p in paths:
        rel = p.relative_to(root)
        all_errors.extend(check_text(p.read_text(encoding="utf-8"), str(rel)))

    if all_errors:
        print("\n".join(all_errors), file=sys.stderr)
        print(f"\nFound {len(all_errors)} bare ID violation(s) across {len(paths)} files.", file=sys.stderr)
        return 1

    print(f"ID disclosure OK ({len(paths)} markdown files)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
