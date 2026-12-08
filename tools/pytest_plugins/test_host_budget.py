"""host_budget extends an expired timeout once, only on an oversubscribed host."""

import host_budget
import pytest

pytest_plugins = "pytester"


def test_an_idle_host_gets_no_extension():
    assert host_budget.extension(300, 0.5) == 0
    assert host_budget.extension(300, 1.0) == 0


def test_an_oversubscribed_host_gets_its_factor_capped():
    assert host_budget.extension(300, 2.0) == 300
    assert host_budget.extension(300, 100.0) == 300 * (host_budget.MAX_FACTOR - 1)


@pytest.mark.parametrize("method", ["signal", "thread"])
def test_a_hang_still_fails_after_the_one_extension(pytester, method):
    pytester.makepyfile(
        """
        import time
        def test_hang():
            time.sleep(30)
        """
    )
    pytester.makeconftest(
        "import host_budget\nhost_budget.oversubscription = lambda: 2.0\n"
    )
    result = pytester.runpytest_subprocess(
        "-p", "host_budget", "--timeout", "1", "--timeout-method", method
    )
    result.stdout.fnmatch_lines(["*extending 1s once*"])
    assert result.ret != 0
