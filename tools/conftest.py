"""Shared pytest hooks for the tools/ test files."""

from pathlib import Path

REPO = Path(__file__).resolve().parent.parent


def pytest_collection_finish(session):
    """Build the linter before any test's timeout starts (rustlints.prebuild): the scanner
    controls and lint-facts tests otherwise bill the first test with the whole bootstrap."""
    import sys

    if str(REPO) not in sys.path:
        sys.path.insert(0, str(REPO))
    from tests.qemu.cli import rustlints

    rustlints.prebuild([Path(str(item.path)) for item in session.items], REPO)
