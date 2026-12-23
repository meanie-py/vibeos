/*
 * PROJECT:     ReactOS api tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     SIDs written out in full inside the ACEs of a security descriptor string.
 *              The parser used to read each one to the end of the string, so only the last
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
    PSID Sid;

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

    /* The closing bracket ends a SID inside an ACE only. */
    SetLastError(0xdeadbeef);
    Sid = NULL;
    if (ConvertStringSidToSidA("S-1-5-32-544)", &Sid))
    {
        ok(FALSE, "A SID with a trailing bracket was accepted\n");
        LocalFree(Sid);
    }
}
