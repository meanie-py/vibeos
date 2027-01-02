"""Text setup's Rust tables hold what base/setup/usetup/lang/*.h says.

The headers are only the input of `rustconv port data usetup mui_tables.c`. A text added to them
without running it is missing in the program, which then shows "failed find string id".
"""

from __future__ import annotations

import re
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[3]
LANG = REPO / "base" / "setup" / "usetup" / "lang"
TABLES = REPO / "sdk" / "lib" / "rust" / "usetup-rust" / "src" / "usetup" / "mui_tables"
_COMMENT_OR_TEXT = re.compile(r'//[^\n]*|/\*.*?\*/|("(?:[^"\\\n]|\\.)*")', re.S)


def _header(name: str) -> tuple[list[str], list[str]]:
    """The ids of a header's strings in order, and its texts that need no escape."""
    text = (LANG / name).read_text("latin-1")
    code = _COMMENT_OR_TEXT.sub(lambda m: m.group(1) or "", text)
    texts = re.findall(r'"((?:[^"\\\n]|\\.)*)"', code)
    plain = [t for t in texts if re.fullmatch(r"[ -~]+", t) and "\\" not in t]
    return re.findall(r"\{\s*(STRING_\w+)", code), plain


@pytest.mark.parametrize("table", sorted(p.name for p in TABLES.glob("??_??.rs")))
def test_a_table_is_as_new_as_its_header(table: str) -> None:
    language, country = table[:-3].split("_")
    ids, texts = _header(f"{language}-{country.upper()}.h")
    rust = (TABLES / table).read_text()
    stale = f"{table} is stale: python -m rustconv port data usetup mui_tables.c"
    assert re.findall(r"Number: (STRING_\w+)", rust) == ids, stale
    missing = [t for t in texts if t not in rust]
    assert not missing, f"{stale}\n{missing[:5]}"


_ENTRY = re.compile(
    r'\{\s*-?\d+\s*,\s*(-?\d+)\s*,\s*((?:(?:"(?:[^"\\\n]|\\.)*"|KERNEL_VERSION_STR)\s*)+),'
    r"\s*([\w| ]+?)(?:,\s*(\w+))?\s*,?\s*\}"
)
# The rows where setup names the partition and its disk, by page
_NAMES = {
    "FORMAT_PARTITION_PAGE": (10, 12),
    "CHECK_FILE_SYSTEM_PAGE": (10, 12),
    "DELETE_PARTITION_PAGE": (10, 12),
    "SELECT_FILE_SYSTEM_PAGE": (10, 12),
    "CHANGE_SYSTEM_PARTITION": (10, 14, 23),
}


@pytest.mark.parametrize("header", sorted(p.name for p in LANG.glob("??-??.h")))
def test_no_text_sits_where_a_page_names_the_disk(header: str) -> None:
    text = (LANG / header).read_text("latin-1")
    code = _COMMENT_OR_TEXT.sub(lambda m: m.group(1) or "", text)
    arrays = dict(re.findall(r"MUI_ENTRY\s+(\w+)\[\]\s*=\s*\{(.*?)\n\s*\};", code, re.S))
    pages = dict(re.findall(r"\{\s*([A-Z_]+)\s*,\s*(\w+Entries)\s*\}", code))
    # Hungarian has no page for another system partition (roadmap).
    assert _NAMES.keys() - pages.keys() <= {"CHANGE_SYSTEM_PARTITION"}
    for page, names in _NAMES.items():
        for row, lines, style, name in _ENTRY.findall(arrays.get(pages.get(page, ""), "")):
            if "STATUS" in style:
                continue
            rows = range(int(row), int(row) + lines.count("\\n") + 1)
            assert not set(rows) & set(names), f"{page}: {lines.strip()}"
            # Cleared for the warning, and below the names
            assert name != "TEXT_ID_FORMAT_PROMPT" or int(row) in (16, 17), lines.strip()
