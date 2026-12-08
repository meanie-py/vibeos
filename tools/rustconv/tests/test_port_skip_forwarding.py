"""`port translate` forwards a remembered --skip-fn only to the TU that defines it."""

from rustconv.port import skips_for_tu

DPLAY = """
#define DPQ_DECL_DELETECB( name, type ) void name( type elem )
DPQ_DECL_DELETECB( cbDeleteElemFromHeap, LPVOID )
{
  free( elem );
}

static void caller(void)
{
  cbOther( 0 );
}
"""


def test_a_macro_headed_definition_is_forwarded():
    assert skips_for_tu(["cbDeleteElemFromHeap"], DPLAY) == ["cbDeleteElemFromHeap"]


def test_a_call_site_is_not_a_definition():
    # cbOther is only CALLED here, so another TU owns it; `name(` used to forward it.
    assert skips_for_tu(["cbOther"], DPLAY) == []
