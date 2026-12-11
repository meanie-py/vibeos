/* modrun probe: LSA name <-> SID lookup through advapi32 into lsasrv (lsass).
 *
 * LookupAccountNameW failed with 1783 (RPC_X_BAD_STUB_DATA) on i386 only, in the samsrv
 * suite. This calls each layer separately and prints its raw status, so a failure names
 * the call, the direction (name -> SID or SID -> name) and the kind of name:
 *   - LsaLookupNames (LsarLookupNames) and LsaLookupNames2 (LsarLookupNames3),
 *   - LsaLookupSids (LsarLookupSids),
 *   - for a well-known name, a builtin alias, a domain-qualified name, and an account
 *     that does not exist.
 * No oracle (lsass hosts the one lsasrv): the expectations are what Windows returns. */
#include <windows.h>
#include <ntsecapi.h>
#include <sddl.h>
#include <stdio.h>

#ifndef STATUS_NONE_MAPPED
#define STATUS_NONE_MAPPED ((NTSTATUS)0xC0000073)
#endif

static void init_us(LSA_UNICODE_STRING *u, LPCWSTR s)
{
    u->Buffer = (PWSTR)s;
    u->Length = (USHORT)(lstrlenW(s) * sizeof(WCHAR));
    u->MaximumLength = u->Length + sizeof(WCHAR);
}

static void names1(LSA_HANDLE pol, const char *tag, LPCWSTR name)
{
    LSA_UNICODE_STRING u;
    PLSA_REFERENCED_DOMAIN_LIST doms = NULL;
    PLSA_TRANSLATED_SID sids = NULL;
    NTSTATUS st;
    init_us(&u, name);
    st = LsaLookupNames(pol, 1, &u, &doms, &sids);
    printf("names1 %s: %08lx use %d rid %lu\n", tag, (unsigned long)st,
           (st == 0 && sids) ? (int)sids[0].Use : -1, (st == 0 && sids) ? sids[0].RelativeId : 0);
    if (doms) LsaFreeMemory(doms);
    if (sids) LsaFreeMemory(sids);
}

static void names2(LSA_HANDLE pol, const char *tag, LPCWSTR name)
{
    LSA_UNICODE_STRING u;
    PLSA_REFERENCED_DOMAIN_LIST doms = NULL;
    PLSA_TRANSLATED_SID2 sids = NULL;
    NTSTATUS st;
    LPWSTR s = NULL;
    init_us(&u, name);
    st = LsaLookupNames2(pol, 0, 1, &u, &doms, &sids);
    if (st == 0 && sids && sids[0].Sid)
        ConvertSidToStringSidW(sids[0].Sid, &s);
    printf("names2 %s: %08lx use %d sid %ls\n", tag, (unsigned long)st,
           (st == 0 && sids) ? (int)sids[0].Use : -1, s ? s : L"-");
    if (s) LocalFree(s);
    if (doms) LsaFreeMemory(doms);
    if (sids) LsaFreeMemory(sids);
}

static void sids1(LSA_HANDLE pol, const char *tag, LPCWSTR sddl)
{
    PSID sid = NULL;
    PLSA_REFERENCED_DOMAIN_LIST doms = NULL;
    PLSA_TRANSLATED_NAME names = NULL;
    NTSTATUS st;
    ConvertStringSidToSidW(sddl, &sid);
    st = LsaLookupSids(pol, 1, &sid, &doms, &names);
    printf("sids %s: %08lx use %d name %.*ls\n", tag, (unsigned long)st,
           (st == 0 && names) ? (int)names[0].Use : -1,
           (st == 0 && names) ? (int)(names[0].Name.Length / 2) : 1,
           (st == 0 && names) ? names[0].Name.Buffer : L"-");
    if (doms) LsaFreeMemory(doms);
    if (names) LsaFreeMemory(names);
    LocalFree(sid);
}

int main(void)
{
    LSA_OBJECT_ATTRIBUTES oa = {0};
    LSA_HANDLE pol = NULL;
    BYTE sid[SECURITY_MAX_SID_SIZE];
    WCHAR dom[256];
    DWORD n = sizeof(sid), dn = 256;
    SID_NAME_USE use;
    NTSTATUS st;
    BOOL ok;

    st = LsaOpenPolicy(NULL, &oa, POLICY_LOOKUP_NAMES | POLICY_VIEW_LOCAL_INFORMATION, &pol);
    printf("open %08lx\n", (unsigned long)st);
    if (st != 0)
        return 1;

    names1(pol, "everyone", L"Everyone");
    names1(pol, "administrators", L"Administrators");
    names1(pol, "builtin-qualified", L"BUILTIN\\Administrators");
    names1(pol, "unknown", L"mr-no-such-account");
    names2(pol, "everyone", L"Everyone");
    names2(pol, "administrators", L"Administrators");
    names2(pol, "builtin-qualified", L"BUILTIN\\Administrators");
    sids1(pol, "everyone", L"S-1-1-0");
    sids1(pol, "administrators", L"S-1-5-32-544");
    sids1(pol, "system", L"S-1-5-18");
    LsaClose(pol);

    ok = LookupAccountNameW(NULL, L"Administrators", sid, &n, dom, &dn, &use);
    printf("LookupAccountNameW administrators: ok %d err %lu use %d\n", ok,
           ok ? 0 : GetLastError(), ok ? (int)use : -1);
    printf("probe done\n");
    return 0;
}
