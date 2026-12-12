"""bindgen_opaque_accessors: pointer accessors for the island's packed+over-aligned opaque types."""
import importlib.util
from pathlib import Path

_SPEC = importlib.util.spec_from_file_location(
    "bindgen_opaque_accessors", Path(__file__).resolve().parents[1] / "bindgen_opaque_accessors.py"
)
boa = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(boa)

# Trimmed from clang 19 -fdump-record-layouts-complete, x86_64, dbghelp.h under pack(4).
DUMP = """
*** Dumping AST Record Layout
         0 | struct _MINIDUMP_THREAD_CALLBACK
         0 |   ULONG ThreadId
         4 |   HANDLE ThreadHandle
        12 |   struct _CONTEXT Context
        12 |     DWORD64 P1Home
      1244 |   ULONG SizeOfContext
           | [sizeof=1264, align=4]

*** Dumping AST Record Layout
         0 | struct _MINIDUMP_CALLBACK_INPUT
         0 |   ULONG ProcessId
         4 |   HANDLE ProcessHandle
        12 |   ULONG CallbackType
        16 |   union _MINIDUMP_CALLBACK_INPUT::(unnamed at /w/sdk/include/psdk/dbghelp.h:706:5) u
        16 |     struct _MINIDUMP_THREAD_CALLBACK Thread
        16 |       ULONG ThreadId
        20 |   union X::(anonymous at /w/a.h:1:1)
    24:0-2 |   BYTE Flags
        24 |   WCHAR Name[2][4]
           | [sizeof=1296, align=4]
"""


def test_offsets_come_from_clang_and_nested_rows_are_skipped():
    out = boa.emit(boa.records(DUMP)["_MINIDUMP_CALLBACK_INPUT"], "_MINIDUMP_CALLBACK_INPUT")
    assert "pub const ProcessHandle_OFFSET: usize = 4;" in out
    assert "(this as *mut u8).add(12) as *mut ULONG" in out
    assert "Thread" not in out.replace("ThreadId", "")  # depth-2 rows get no accessor
    assert "ThreadId" not in out


def test_a_named_anonymous_union_is_bindgens_numbered_type():
    out = boa.emit(boa.records(DUMP)["_MINIDUMP_CALLBACK_INPUT"], "_MINIDUMP_CALLBACK_INPUT")
    assert "pub unsafe fn u(this: *mut Self) -> *mut _MINIDUMP_CALLBACK_INPUT__bindgen_ty_1" in out


def test_unnamed_members_bitfields_and_arrays():
    out = boa.emit(boa.records(DUMP)["_MINIDUMP_CALLBACK_INPUT"], "_MINIDUMP_CALLBACK_INPUT")
    assert "// no accessor: unnamed member `union X::(anonymous)` at byte 20" in out
    assert "// no accessor: bitfield `BYTE Flags` at byte 24" in out
    assert "-> *mut [[WCHAR; 4]; 2]" in out


def test_no_absolute_path_reaches_the_island():
    out = boa.emit(boa.records(DUMP)["_MINIDUMP_CALLBACK_INPUT"], "_MINIDUMP_CALLBACK_INPUT")
    assert "/w/" not in out


def test_each_record_is_read_from_its_own_dump_block():
    recs = boa.records(DUMP)
    assert [r[0] for r in recs["_MINIDUMP_THREAD_CALLBACK"] if r[1] == 1] == [0, 4, 12, 1244]
