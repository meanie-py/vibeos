"""resolve stops looping when a round makes under 1% progress (mshtml: 1413 -> 1378 -> 1372 ->
1369 was about three names per 20-minute cargo check)."""

from rustconv.port import round_stalled


def test_a_round_that_cuts_under_one_percent_is_stalled():
    # 1372 -> 1369: 3 names of 1372 is 0.2%.
    assert round_stalled(1372, 1369)


def test_a_round_that_cuts_one_percent_or_more_keeps_going():
    # 1413 -> 1378: 35 names of 1413 is about 2.5%.
    assert not round_stalled(1413, 1378)
    # Exactly 1% is not under the floor.
    assert not round_stalled(1000, 990)


def test_nothing_left_to_cut_is_stalled():
    assert round_stalled(0, 0)
