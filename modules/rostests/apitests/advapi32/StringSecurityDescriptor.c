/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     SIDs as text, on their own and in a security descriptor string.
 *              In an ACE the parser used to read each one to the end of the string, so only the last
 *              ACE could have one, and it read sub-authorities as signed.
 */

#include "precomp.h"

#include <sddl.h>

static void CheckAce(PACL Acl, DWORD Index, ACCESS_MASK Mask, const char *ExpectedSid)
{
    PACCESS_ALLOWED_ACE Ace;
    LPSTR Sid;

    if (!GetAce(Acl, Index, (PVOID *)&Ace))
    {
        ok(FALSE, "GetAce(%lu) failed: %lu\n", Index, GetLastError());
        return;
    }
    ok(Ace->Mask == Mask, "ACE %lu: mask 0x%lx, expected 0x%lx\n", Index, Ace->Mask, Mask);
    if (!ConvertSidToStringSidA((PSID)&Ace->SidStart, &Sid))
    {
        ok(FALSE, "ConvertSidToStringSidA(%lu) failed: %lu\n", Index, GetLastError());
        return;
    }
    ok(!strcmp(Sid, ExpectedSid), "ACE %lu: SID %s, expected %s\n", Index, Sid, ExpectedSid);
    LocalFree(Sid);
}

/* Each row as Windows 11 answers it: the text of the SID that comes out, NULL for ERROR_INVALID_SID, and
 * "" for a SID of a revision that has no text. */
static const struct
{
    const char *Text;
    const char *Back;
} Sids[] =
{
    { "S-1-5", NULL },
    { "S-1-5-", NULL },
    { "S-1-5-32", "S-1-5-32" },
    { "S-1-5-32-544", "S-1-5-32-544" },
    { "S-1-5-32-544-", NULL },
    { "S-1-5--32", NULL },
    { "S-1--5-32", NULL },
    { "S--1-5-32", NULL },
    { "S-1-5-32-544)", NULL },
    { "S-1-5-32-544 ", NULL },
    { " S-1-5-32-544", NULL },
    { "S-1-5- 32", NULL },
    { "S-1-5-32x", NULL },
    { "S-1-5-x32", NULL },
    { "S-1-5-+32", NULL },
    { "S-1-5-0x20", "S-1-5-32" },
    { "S-1-5-032", "S-1-5-32" },
    { "S-1-0x5-32", "S-1-5-32" },
    { "S-1-0x000000000005-32", "S-1-5-32" },
    { "S-1-0x123456789ABC-32", "S-1-0x123456789ABC-32" },
    { "S-1-0x1234567890ABC-32", NULL },
    { "S-1-4294967295-1", "S-1-4294967295-1" },
    { "S-1-4294967296-1", "S-1-0x100000000-1" },
    { "S-1-281474976710655-1", "S-1-0xFFFFFFFFFFFF-1" },
    { "S-1-281474976710656-1", NULL },
    { "S-1-x-32", NULL },
    { "S-1-05-32", "S-1-5-32" },
    { "S-0x1-5-32", "S-1-5-50" },
    { "S-01-5-32", "S-1-5-32" },
    { "S-2-5-32", "" },
    { "S-0-5-32", "" },
    { "S-257-5-32", NULL },
    { "S-1-5-2147483648", "S-1-5-2147483648" },
    { "S-1-5-4294967295", "S-1-5-4294967295" },
    { "S-1-5-4294967296", "S-1-5-4294967295" },
    { "S-1-5-99999999999999999999", "S-1-5-4294967295" },
    { "s-1-5-32-544", "S-1-5-32-544" },
    { "S-1", NULL },
    { "S-1-", NULL },
    { "S-", NULL },
    { "S", NULL },
    { "", NULL },
    { "BA", "S-1-5-32-544" },
    { "ba", "S-1-5-32-544" },
    { "BAx", NULL },
    { "BA ", NULL },
    { " BA", NULL },
    { "BA)", NULL },
    { "B", NULL },
    { "ZZ", NULL },
    { "x", NULL },
    { "S-1-5-1", "S-1-5-1" },
    { "S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14", "S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14" },
    { "S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14-15", "S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14-15" },
    { "S-1-0x0001234567890-1", "S-1-0x1234567890-1" },
    { "S-1-0x-1", NULL },
    { "S-1-5-0x", NULL },
    { "S-0x1-10-10", "S-1-16-16" },
    { "S-1-5-0X20", "S-1-5-32" },
};

/* The same for a whole security descriptor; NULL where it is refused. */
static const struct
{
    const char *Text;
    const char *Back;
} Descriptors[] =
{
    { "D:(A;;GA;;;S-1-5-1)", "D:(A;;GA;;;S-1-5-1)" },
    { "O:S-1-5-1", "O:S-1-5-1" },
    { "D:(A;;GA;;;S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14)", "D:(A;;GA;;;S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14)" },
    { "O:S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14", "O:S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14" },
    { "D:(A;;GA;;;S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14-15)", "D:(A;;GA;;;S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14-15)" },
    { "O:S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14-15", "O:S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14-15" },
    { "O:S-1-5-32-544", "O:BA" },
    { "O:S-1-5-32-544G:S-1-5-18", "O:BAG:SY" },
    { "O:BAG:SY", "O:BAG:SY" },
    { "O:S-1-5-32-544)", NULL },
    { "O:S-1-5-32x", NULL },
    { "O:S-1-5--32", NULL },
    { "O:S-1-5-", NULL },
    { "D:(A;;GA;;;S-1-5-32-544)", "D:(A;;GA;;;BA)" },
    { "D:(A;;GA;;;S-1-5-32-544)(A;;GR;;;S-1-5-18)", "D:(A;;GA;;;BA)(A;;GR;;;SY)" },
    { "D:(A;;GA;;;S-1-5-32-544x)", NULL },
    { "D:(A;;GA;;;S-1-5--544)", NULL },
    { "D:(A;;GA;;;S-1-5-32-)", NULL },
    { "D:(A;;GA;;;S-1-5-32-544 )", NULL },
    { "D:(A;;GA;;; S-1-5-32-544)", "D:(A;;GA;;;BA)" },
    { "D:(A;;GA;;;S-1-5)", NULL },
    { "D:(A;;GA;;;S-1-0x5-32)", "D:(A;;GA;;;S-1-5-32)" },
    { "D:(A;;GA;;;S-1-5-4294967296)", "D:(A;;GA;;;S-1-5-4294967295)" },
    { "D:(A;;GA;;;BA)", "D:(A;;GA;;;BA)" },
    { "D:(A;;GA;;;BAx)", NULL },
    { "D:(A;;GA;;;)", NULL },
    { "O: BA", NULL },
    { "O:BA ", "O:BA" },
    { "O:BA G:SY", "O:BAG:SY" },
    { "O: S-1-5-18", NULL },
    { "O:S-1-5-18 ", NULL },
    { "O:S-1-5-18 G:BA", NULL },
    { "G: SY", NULL },
    { "O:", NULL },
    { "O:G:SY", NULL },
    { "O:x", NULL },
    { "O:BAx", NULL },
    { "O:BA)", NULL },
    { "O:S-1-5-32-544)", NULL },
    { " O:BA", "O:BA" },
    { "D:(A;;GA;;; BA)", "D:(A;;GA;;;BA)" },
    { "D:(A;;GA;;;BA )", "D:(A;;GA;;;BA)" },
    { "D:(A;;GA;;;ba)", "D:(A;;GA;;;BA)" },
    { "D:(A;;GA;;;B)", NULL },
    { "D:(A;;GA;;; )", NULL },
    { "D:(A;;GA;;;S-1-5-18", NULL },
    { "D:(A;;GA;;;s-1-5-18)", "D:(A;;GA;;;SY)" },
    { "O:BAD:(A;;GA;;;SY)", "O:BAD:(A;;GA;;;SY)" },
    { "O:BA D:(A;;GA;;;SY)", "O:BAD:(A;;GA;;;SY)" },
};

static void TestSidText(void)
{
    /* One part more than a SID can have. Windows 11 makes a SID of it that no function takes. */
    static const char TooMany[] = "S-1-5-1-2-3-4-5-6-7-8-9-10-11-12-13-14-15-16";
    unsigned i;

    for (i = 0; i <= _countof(Sids); i++)
    {
        const char *Text = i < _countof(Sids) ? Sids[i].Text : TooMany;
        const char *Expected = i < _countof(Sids) ? Sids[i].Back : NULL;
        PSID Sid = NULL;
        LPSTR Back = NULL;
        DWORD Error;
        BOOL Ret;

        SetLastError(0xdeadbeef);
        Ret = ConvertStringSidToSidA(Text, &Sid);
        Error = GetLastError();
        ok(Ret == (Expected != NULL), "'%s': returned %d, error %lu\n", Text, Ret, Error);
        if (!Ret)
        {
            ok(Error == ERROR_INVALID_SID, "'%s': error %lu\n", Text, Error);
            continue;
        }
        SetLastError(0xdeadbeef);
        if (ConvertSidToStringSidA(Sid, &Back))
        {
            ok(Expected && !strcmp(Back, Expected), "'%s': became '%s', expected '%s'\n", Text, Back, Expected ? Expected : "-");
            LocalFree(Back);
        }
        else
        {
            ok(Expected && !*Expected, "'%s': no text, error %lu\n", Text, GetLastError());
            ok(GetLastError() == ERROR_INVALID_SID, "'%s': error %lu\n", Text, GetLastError());
        }
        LocalFree(Sid);
    }
}

static void TestDescriptorText(void)
{
    unsigned i;

    for (i = 0; i < _countof(Descriptors); i++)
    {
        const char *Text = Descriptors[i].Text, *Expected = Descriptors[i].Back;
        PSECURITY_DESCRIPTOR Sd = NULL;
        LPSTR Back = NULL;
        BOOL Ret = ConvertStringSecurityDescriptorToSecurityDescriptorA(Text, SDDL_REVISION_1, &Sd, NULL);

        ok(Ret == (Expected != NULL), "'%s': returned %d, error %lu\n", Text, Ret, GetLastError());
        if (!Ret)
            continue;
        Ret = ConvertSecurityDescriptorToStringSecurityDescriptorA(Sd, SDDL_REVISION_1,
            OWNER_SECURITY_INFORMATION | GROUP_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION, &Back, NULL);
        ok(Ret && Expected && !strcmp(Back, Expected), "'%s': became '%s', expected '%s'\n",
           Text, Ret ? Back : "-", Expected ? Expected : "-");
        if (Ret)
            LocalFree(Back);
        LocalFree(Sd);
    }
}

START_TEST(StringSecurityDescriptor)
{
    /* The shape of a Windows 11 user hive's DACL. */
    static const char Sddl[] =
        "D:P(A;OICI;0x20019;;;S-1-5-12)(A;OICI;0xf003f;;;SY)(A;OICI;0xf003f;;;S-1-5-32-544)"
        "(A;;0x20019;;;S-1-15-3-1024-1065365936-1281604716-3511738428-1654721687-432734479-"
        "3232135806-4053264122-3456934681)(A;;0x20019;;;S-1-5-21-1-4294967295-3-500)";
    PSECURITY_DESCRIPTOR Sd;
    PACL Dacl = NULL;
    BOOL Present = FALSE, Defaulted;

    if (!ConvertStringSecurityDescriptorToSecurityDescriptorA(Sddl, SDDL_REVISION_1, &Sd, NULL))
    {
        ok(FALSE, "Conversion failed: %lu\n", GetLastError());
        return;
    }
    ok(GetSecurityDescriptorDacl(Sd, &Present, &Dacl, &Defaulted), "No DACL: %lu\n", GetLastError());
    ok(Present && Dacl != NULL, "Present %d, Dacl %p\n", Present, Dacl);
    if (Present && Dacl != NULL)
    {
        ok(IsValidAcl(Dacl), "Invalid ACL\n");
        ok(Dacl->AceCount == 5, "AceCount %u\n", Dacl->AceCount);
        CheckAce(Dacl, 0, KEY_READ, "S-1-5-12");
        CheckAce(Dacl, 1, KEY_ALL_ACCESS, "S-1-5-18");
        CheckAce(Dacl, 2, KEY_ALL_ACCESS, "S-1-5-32-544");
        CheckAce(Dacl, 3, KEY_READ,
                 "S-1-15-3-1024-1065365936-1281604716-3511738428-1654721687-432734479-"
                 "3232135806-4053264122-3456934681");
        CheckAce(Dacl, 4, KEY_READ, "S-1-5-21-1-4294967295-3-500");
    }
    LocalFree(Sd);

    TestSidText();
    TestDescriptorText();
}
