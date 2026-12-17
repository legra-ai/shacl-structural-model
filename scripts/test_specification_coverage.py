"""Recompute the specification coverage summary and fail on drift.

The report's feature tables are the source of truth. This script counts each
table's status column, compares the result with the summary block, and checks
that every identifier or repository path cited as evidence exists, so the
report cannot claim a type or test that is gone.

Run with ``--write`` to regenerate the summary block after editing tables.
"""

import argparse
from pathlib import Path
import re
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
REPORT = ROOT / "docs/guides/specification-coverage.md"
SOURCES = ("src", "tests")
START = "<!-- specification-coverage:start -->"
END = "<!-- specification-coverage:end -->"
HEADER = "| Feature | Section | Status | Evidence | Note |"
STATUSES = ("Represented", "Boundary", "Not represented")
IDENTIFIER = re.compile(r"^[A-Za-z_]\w*(?:::\w+)*$")


def cells(line):
    """Split one Markdown table row into stripped cells."""
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def feature_rows(text):
    """Yield (specification, row cells) for every feature-table row."""
    heading = None
    in_table = False
    for line in text.splitlines():
        if line.startswith("## "):
            heading = line[3:].strip()
            in_table = False
        elif line.strip() == HEADER:
            in_table = True
        elif in_table and line.startswith("| ---"):
            continue
        elif in_table and line.startswith("|"):
            yield heading, cells(line)
        else:
            in_table = False


def counts(text):
    """Return {specification: {status: count}} in report order."""
    result = {}
    for spec, row in feature_rows(text):
        if len(row) != 5:
            raise ValueError(f"{spec}: row needs five cells: {row}")
        status = row[2]
        if status not in STATUSES:
            raise ValueError(f"{spec}: unknown status {status!r} in {row[0]}")
        result.setdefault(spec, dict.fromkeys(STATUSES, 0))[status] += 1
    return result


def share(represented, total):
    return f"{100 * represented / total:.1f}%" if total else "n/a"


def summary(text):
    """Render the summary block recomputed from the feature tables."""
    lines = [START, "## Summary", "",
             "| Specification | Represented | Boundary | Not represented | Total | Represented share |",
             "| --- | ---: | ---: | ---: | ---: | ---: |"]
    totals = dict.fromkeys(STATUSES, 0)
    for spec, by_status in counts(text).items():
        total = sum(by_status.values())
        for status in STATUSES:
            totals[status] += by_status[status]
        lines.append(f"| {spec} | " + " | ".join(str(by_status[s]) for s in STATUSES)
                     + f" | {total} | {share(by_status['Represented'], total)} |")
    total = sum(totals.values())
    lines.append("| All specifications | " + " | ".join(str(totals[s]) for s in STATUSES)
                 + f" | {total} | {share(totals['Represented'], total)} |")
    lines.append(END)
    return "\n".join(lines)


def current_block(text):
    start, end = text.index(START), text.index(END) + len(END)
    return text[start:end]


def source_words():
    words = set()
    for folder in SOURCES:
        for path in (ROOT / folder).rglob("*.rs"):
            words.update(re.findall(r"\w+", path.read_text()))
    return words


def missing_evidence(text):
    """Return cited identifiers or paths that do not exist in the repository."""
    words = source_words()
    missing = []
    for spec, row in feature_rows(text):
        tokens = re.findall(r"`([^`]+)`", row[3])
        checked = 0
        for token in tokens:
            if "/" in token:
                checked += 1
                if not (ROOT / token).exists():
                    missing.append(f"{spec} / {row[0]}: {token}")
            elif IDENTIFIER.match(token):
                checked += 1
                if not all(part in words for part in token.split("::")):
                    missing.append(f"{spec} / {row[0]}: {token}")
        if checked == 0:
            missing.append(f"{spec} / {row[0]}: no checkable evidence")
    return missing


class SpecificationCoverageTests(unittest.TestCase):
    def setUp(self):
        self.text = REPORT.read_text()

    def test_summary_matches_feature_tables(self):
        self.assertEqual(current_block(self.text), summary(self.text),
                         "summary drifted; run scripts/test_specification_coverage.py --write")

    def test_cited_evidence_exists(self):
        self.assertEqual(missing_evidence(self.text), [])

    def test_unknown_status_is_rejected(self):
        bad = "## X\n\n" + HEADER + "\n| --- | --- | --- | --- | --- |\n| f | 1 | Partial | `a` | |\n"
        with self.assertRaisesRegex(ValueError, "unknown status"):
            counts(bad)

    def test_share_counts_every_status_in_denominator(self):
        text = ("## Spec\n\n" + HEADER + "\n| --- | --- | --- | --- | --- |\n"
                "| a | 1 | Represented | `a` | |\n| b | 2 | Boundary | `b` | |\n"
                "| c | 3 | Not represented | `c` | |\n| d | 4 | Not represented | `d` | |\n")
        self.assertIn("| Spec | 1 | 1 | 2 | 4 | 25.0% |", summary(text))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true", help="regenerate the summary block")
    options, remainder = parser.parse_known_args()
    if options.write:
        text = REPORT.read_text()
        REPORT.write_text(text.replace(current_block(text), summary(text)))
        sys.exit(0)
    unittest.main(argv=[sys.argv[0], *remainder])
