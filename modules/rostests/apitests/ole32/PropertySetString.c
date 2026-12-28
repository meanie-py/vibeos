/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     The bytes a property set in a non-Unicode code page stores for a string, and the string read back
 */

#define COBJMACROS
#include <apitest.h>
#include <objbase.h>
#include <ole2.h>

#define PROP 2

static const GUID test_fmtid = { 0x5e1a4b52, 0x0c1f, 0x4c0e, { 0x9a, 0x2d, 0x11, 0x57, 0x3b, 0x60, 0x7f, 0x21 } };

/* Blocks the next allocations are likely to get, full of 0xCC */
static void DirtyHeap(void)
{
    void *Blocks[64];
    int i;

    for (i = 0; i < 64; i++)
    {
        Blocks[i] = HeapAlloc(GetProcessHeap(), 0, i / 2 + 1);
        if (Blocks[i])
            memset(Blocks[i], 0xCC, i / 2 + 1);
    }
    for (i = 0; i < 64; i++)
        HeapFree(GetProcessHeap(), 0, Blocks[i]);
}

static DWORD ReadDword(const BYTE *Data, DWORD Size, DWORD At)
{
    DWORD Value = 0;

    if (At + sizeof(Value) <= Size)
        memcpy(&Value, Data + At, sizeof(Value));
    return Value;
}

/* A string comes back as long as it was, without the terminator the stream counts */
static void ReadBack(IPropertySetStorage *Sets, const WCHAR *Text, UINT Length)
{
    IPropertyStorage *Set = NULL;
    PROPSPEC Spec;
    PROPVARIANT Var;
    HRESULT hr;

    hr = IPropertySetStorage_Open(Sets, &test_fmtid, STGM_READ | STGM_SHARE_EXCLUSIVE, &Set);
    ok_hex(hr, S_OK);
    if (FAILED(hr))
        return;

    Spec.ulKind = PRSPEC_PROPID;
    Spec.propid = PROP;
    PropVariantInit(&Var);
    hr = IPropertyStorage_ReadMultiple(Set, 1, &Spec, &Var);
    ok_hex(hr, S_OK);
    ok(Var.vt == VT_BSTR, "type %u\n", Var.vt);
    if (hr == S_OK && Var.vt == VT_BSTR)
    {
        ok(SysStringLen(Var.bstrVal) == Length, "%u characters, expected %u\n", SysStringLen(Var.bstrVal), Length);
        if (SysStringLen(Var.bstrVal) == Length)
            ok(!memcmp(Var.bstrVal, Text, Length * sizeof(WCHAR)), "the text differs\n");
    }
    PropVariantClear(&Var);
    IPropertyStorage_Release(Set);
}

/* Stores Text, and gives back the property as it stands in the stream, from its type on */
static DWORD Store(UINT CodePage, VARTYPE Type, const void *Text, UINT Length, BYTE *Out, DWORD OutSize)
{
    ILockBytes *Bytes = NULL;
    IStorage *Storage = NULL;
    IPropertySetStorage *Sets = NULL;
    IPropertyStorage *Set = NULL;
    IStream *Stream = NULL;
    PROPSPEC Spec;
    PROPVARIANT Var;
    WCHAR Name[32];
    BYTE Data[1024];
    DWORD Size = 0, Section, Count, i, At, Result = 0;
    HRESULT hr;

    hr = CreateILockBytesOnHGlobal(NULL, TRUE, &Bytes);
    ok_hex(hr, S_OK);
    hr = StgCreateDocfileOnILockBytes(Bytes, STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE, 0, &Storage);
    ok_hex(hr, S_OK);
    if (FAILED(hr))
        goto Exit;
    hr = StgCreatePropSetStg(Storage, 0, &Sets);
    ok_hex(hr, S_OK);
    if (FAILED(hr))
        goto Exit;
    hr = IPropertySetStorage_Create(Sets, &test_fmtid, NULL, PROPSETFLAG_ANSI,
                                    STGM_CREATE | STGM_READWRITE | STGM_SHARE_EXCLUSIVE, &Set);
    ok_hex(hr, S_OK);
    if (FAILED(hr))
        goto Exit;

    Spec.ulKind = PRSPEC_PROPID;
    if (CodePage)
    {
        Spec.propid = PID_CODEPAGE;
        PropVariantInit(&Var);
        Var.vt = VT_I2;
        Var.iVal = (SHORT)CodePage;
        hr = IPropertyStorage_WriteMultiple(Set, 1, &Spec, &Var, PID_FIRST_USABLE);
        ok_hex(hr, S_OK);
    }

    Spec.propid = PROP;
    PropVariantInit(&Var);
    Var.vt = Type;
    if (Type == VT_BSTR)
        Var.bstrVal = SysAllocStringLen(Text, Length);
    else
        Var.pszVal = (LPSTR)Text;
    hr = IPropertyStorage_WriteMultiple(Set, 1, &Spec, &Var, PID_FIRST_USABLE);
    ok_hex(hr, S_OK);
    DirtyHeap();
    hr = IPropertyStorage_Commit(Set, STGC_DEFAULT);
    ok_hex(hr, S_OK);
    if (Type == VT_BSTR)
        SysFreeString(Var.bstrVal);
    IPropertyStorage_Release(Set);
    Set = NULL;

    if (Type == VT_BSTR)
        ReadBack(Sets, Text, Length);

    hr = FmtIdToPropStgName(&test_fmtid, Name);
    ok_hex(hr, S_OK);
    hr = IStorage_OpenStream(Storage, Name, NULL, STGM_READ | STGM_SHARE_EXCLUSIVE, 0, &Stream);
    ok_hex(hr, S_OK);
    if (FAILED(hr))
        goto Exit;
    memset(Data, 0xEE, sizeof(Data));
    hr = IStream_Read(Stream, Data, sizeof(Data), &Size);
    ok(SUCCEEDED(hr), "Read: 0x%lx\n", hr);

    /* PROPERTYSETHEADER, FORMATIDOFFSET; the section: its size, a count, (id, offset) pairs */
    Section = ReadDword(Data, Size, 28 + 16);
    Count = ReadDword(Data, Size, Section + 4);
    for (i = 0; i < Count && i < 16; i++)
    {
        if (ReadDword(Data, Size, Section + 8 + i * 8) != PROP)
            continue;
        At = Section + ReadDword(Data, Size, Section + 8 + i * 8 + 4);
        if (At >= Size)
            break;
        Result = min(Size - At, OutSize);
        memcpy(Out, Data + At, Result);
    }

Exit:
    if (Stream)
        IStream_Release(Stream);
    if (Set)
        IPropertyStorage_Release(Set);
    if (Sets)
        IPropertySetStorage_Release(Sets);
    if (Storage)
        IStorage_Release(Storage);
    if (Bytes)
        ILockBytes_Release(Bytes);
    return Result;
}

#define CHECK(CodePage, Type, Text, Length, Count, Expected) \
    Check(__LINE__, CodePage, Type, Text, Length, Count, Expected, sizeof(Expected) - 1)

static void Check(int Line, UINT CodePage, VARTYPE Type, const void *Text, UINT Length,
                  DWORD Count, const char *Expected, DWORD ExpectedSize)
{
    BYTE Got[64];
    DWORD Size, i;
    int Round;

    for (Round = 0; Round < 8; Round++)
    {
        memset(Got, 0xEE, sizeof(Got));
        Size = Store(CodePage, Type, Text, Length, Got, sizeof(Got));
        ok_(__FILE__, Line)(Size >= 8 + ExpectedSize, "%lu bytes\n", Size);
        ok_(__FILE__, Line)(ReadDword(Got, sizeof(Got), 0) == Type, "type %lu\n", ReadDword(Got, sizeof(Got), 0));
        ok_(__FILE__, Line)(ReadDword(Got, sizeof(Got), 4) == Count, "count %lu\n", ReadDword(Got, sizeof(Got), 4));
        for (i = 0; i < ExpectedSize; i++)
        {
            ok_(__FILE__, Line)(Got[8 + i] == (BYTE)Expected[i], "round %d, byte %lu: 0x%02x, expected 0x%02x\n",
                                Round, i, Got[8 + i], (BYTE)Expected[i]);
        }
    }
}

START_TEST(PropertySetString)
{
    HRESULT hr = OleInitialize(NULL);
    ok_hex(hr, S_OK);

    /* The count takes in the terminator, and the value is padded to four bytes */
    CHECK(0, VT_BSTR, L"abc", 3, 4, "abc\0");
    CHECK(0, VT_BSTR, L"abcd", 4, 5, "abcd\0\0\0\0");
    CHECK(0, VT_BSTR, L"abcdefghijklmnopq", 17, 18, "abcdefghijklmnopq\0\0\0");
    CHECK(0, VT_BSTR, L"", 0, 1, "\0\0\0\0");
    CHECK(0, VT_BSTR, L"a\0b", 3, 4, "a\0b\0");
    CHECK(1252, VT_BSTR, L"\x00e4\x20ac", 2, 3, "\xe4\x80\0\0");
    CHECK(932, VT_BSTR, L"\x3042z", 2, 4, "\x82\xa0z\0");
    CHECK(0, VT_LPSTR, "abc", 3, 4, "abc\0");
    CHECK(0, VT_LPSTR, "abcd", 4, 5, "abcd\0\0\0\0");

    OleUninitialize();
}
