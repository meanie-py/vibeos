/* modrun probe: alias (local group) membership when a member goes away, in samsrv.
 *
 * 1. NetUserDel -> SamrDeleteUser -> SampRemoveUserFromAllAliases (user.c, e46f4bb1a1e):
 *    every domain's Aliases\Members\<user SID> index lists the aliases holding the user, and
 *    the user is removed from each. Checked in an Account-domain alias the probe creates AND
 *    in Builtin\Users (alias RID 545), since the C walks every domain.
 * 2. SamRemoveMemberFromForeignDomain -> SampRemoveMemberFromAllAliases (domain.c): a
 *    foreign SID is removed from every alias of the domain. samrpc.c refuses a RID below
 *    1000 (STATUS_SPECIAL_ACCOUNT), so the SID is a made-up domain's RID 1500.
 * No oracle: samsrv runs inside lsass, so the expectations state what the C means. (For 2,
 * the C deletes the value from the alias key rather than its Members subkey and so leaves
 * the SID behind; samsrv-rust does what the function is for. The expectation is that.)
 *
 * Membership is read with SamGetMembersInAlias, which returns raw SIDs. NetLocalGroupGetMembers
 * resolves every member through LsaLookupSids, so it measures LSA's name lookups too, and an
 * LSA failure would grade samsrv. The one LSA name lookup is printed for information only.
 * samlib has no mingw import library, so its calls are resolved at run time. */
#include <windows.h>
#include <lm.h>
#include <ntsecapi.h>
#include <stdio.h>

typedef PVOID SAM_HANDLE;
#define SAMFN(ret, name, args) typedef ret(WINAPI *name##_t) args; static name##_t p##name;
SAMFN(LONG, SamConnect, (PUNICODE_STRING, SAM_HANDLE *, ACCESS_MASK, PVOID))
SAMFN(LONG, SamOpenDomain, (SAM_HANDLE, ACCESS_MASK, PSID, SAM_HANDLE *))
SAMFN(LONG, SamOpenAlias, (SAM_HANDLE, ACCESS_MASK, ULONG, SAM_HANDLE *))
SAMFN(LONG, SamLookupNamesInDomain, (SAM_HANDLE, ULONG, PUNICODE_STRING, PULONG *, PULONG *))
SAMFN(LONG, SamAddMemberToAlias, (SAM_HANDLE, PSID))
SAMFN(LONG, SamGetMembersInAlias, (SAM_HANDLE, PSID **, PULONG))
SAMFN(LONG, SamRemoveMemberFromForeignDomain, (SAM_HANDLE, PSID))
SAMFN(LONG, SamFreeMemory, (PVOID))
SAMFN(LONG, SamCloseHandle, (SAM_HANDLE))

#define SAM_SERVER_CONNECT 0x00000001
#define SAM_SERVER_LOOKUP_DOMAIN 0x00000020
#define DOMAIN_LOOKUP 0x00000200
#define ALIAS_ADD_MEMBER 0x00000001
#define ALIAS_LIST_MEMBERS 0x00000004
#define STATUS_MEMBER_IN_ALIAS ((LONG)0xC0000153)

#define USER L"mrsamuser"
#define GROUP L"mrsamgrp"

/* `domain` + one more sub-authority `rid`, in `out` (SamRidToSid is unimplemented). */
static PSID sid_with_rid(PSID domain, ULONG rid, BYTE *out)
{
    UCHAR n = *GetSidSubAuthorityCount(domain);
    CopySid(SECURITY_MAX_SID_SIZE, out, domain);
    *GetSidSubAuthorityCount(out) = n + 1;
    *GetSidSubAuthority(out, n) = rid;
    return out;
}

static ULONG rid_of(SAM_HANDLE dom, LPCWSTR name)
{
    UNICODE_STRING u;
    PULONG rids = NULL, use = NULL;
    ULONG rid = 0;
    u.Buffer = (PWSTR)name;
    u.Length = u.MaximumLength = (USHORT)(lstrlenW(name) * sizeof(WCHAR));
    LONG st = pSamLookupNamesInDomain(dom, 1, &u, &rids, &use);
    if (st == 0)
        rid = rids[0];
    printf("info: lookup %ls: %08lx rid %lu use %lu\n", name, (unsigned long)st, rid,
           st == 0 ? use[0] : 0);
    pSamFreeMemory(rids);
    pSamFreeMemory(use);
    return rid;
}

/* Is `sid` a member of the alias? -1 if the members cannot be read. */
static int has_member(SAM_HANDLE alias, PSID sid)
{
    PSID *m = NULL;
    ULONG n = 0, i;
    int found = 0;
    if (pSamGetMembersInAlias(alias, &m, &n) != 0)
        return -1;
    for (i = 0; i < n; i++)
        if (EqualSid(m[i], sid))
            found = 1;
    pSamFreeMemory(m);
    return found;
}

int main(void)
{
    static BYTE usid[SECURITY_MAX_SID_SIZE], foreign[SECURITY_MAX_SID_SIZE];
    static BYTE builtin[SECURITY_MAX_SID_SIZE], probe_sid[SECURITY_MAX_SID_SIZE];
    static const SID_IDENTIFIER_AUTHORITY nt = {SECURITY_NT_AUTHORITY};
    HMODULE samlib = LoadLibraryW(L"samlib.dll");
    USER_INFO_1 ui = {0};
    LOCALGROUP_INFO_0 gi = {(LPWSTR)GROUP};
    LSA_OBJECT_ATTRIBUTES oa = {0};
    LSA_HANDLE pol = NULL;
    POLICY_ACCOUNT_DOMAIN_INFO *acct = NULL;
    SAM_HANDLE srv = NULL, acctdom = NULL, bdom = NULL, grp = NULL, users = NULL;
    ULONG rid, grid;
    DWORD n, dn;
    WCHAR dname[256];
    SID_NAME_USE use;
    PSID fs = NULL;
    LONG st;

#define LOAD(name) if (!(p##name = (name##_t)GetProcAddress(samlib, #name))) { printf("samlib lacks %s\n", #name); return 1; }
    LOAD(SamConnect) LOAD(SamOpenDomain) LOAD(SamOpenAlias) LOAD(SamLookupNamesInDomain)
    LOAD(SamAddMemberToAlias) LOAD(SamGetMembersInAlias) LOAD(SamRemoveMemberFromForeignDomain)
    LOAD(SamFreeMemory) LOAD(SamCloseHandle)

    NetUserDel(NULL, USER);
    NetLocalGroupDel(NULL, GROUP);
    ui.usri1_name = (LPWSTR)USER;
    ui.usri1_password = (LPWSTR)L"Mr-Sam-Pw-41";
    ui.usri1_priv = USER_PRIV_USER;
    ui.usri1_flags = UF_SCRIPT;
    printf("useradd %lu\n", NetUserAdd(NULL, 1, (LPBYTE)&ui, NULL));
    printf("grpadd %lu\n", NetLocalGroupAdd(NULL, 0, (LPBYTE)&gi, NULL));

    st = LsaOpenPolicy(NULL, &oa, POLICY_VIEW_LOCAL_INFORMATION, &pol);
    if (st == 0)
        st = LsaQueryInformationPolicy(pol, PolicyAccountDomainInformation, (PVOID *)&acct);
    printf("account domain %08lx\n", (unsigned long)st);
    if (st != 0)
        return 1;
    n = sizeof(builtin);
    CreateWellKnownSid(WinBuiltinDomainSid, NULL, builtin, &n);
    st = pSamConnect(NULL, &srv, SAM_SERVER_CONNECT | SAM_SERVER_LOOKUP_DOMAIN, NULL);
    if (st == 0)
        st = pSamOpenDomain(srv, DOMAIN_LOOKUP, acct->DomainSid, &acctdom);
    if (st == 0)
        st = pSamOpenDomain(srv, DOMAIN_LOOKUP, builtin, &bdom);
    printf("open domains %08lx\n", (unsigned long)st);
    if (st != 0)
        return 1;

    rid = rid_of(acctdom, USER);
    grid = rid_of(acctdom, GROUP);
    printf("rids found %d\n", rid >= 1000 && grid >= 1000);
    sid_with_rid(acct->DomainSid, rid, usid);
    st = pSamOpenAlias(acctdom, ALIAS_ADD_MEMBER | ALIAS_LIST_MEMBERS, grid, &grp);
    if (st == 0)
        st = pSamOpenAlias(bdom, ALIAS_ADD_MEMBER | ALIAS_LIST_MEMBERS, DOMAIN_ALIAS_RID_USERS, &users);
    printf("open aliases %08lx\n", (unsigned long)st);
    if (st != 0)
        return 1;

    /* For information: does LSA name -> SID lookup work here? Not graded. */
    n = sizeof(probe_sid);
    dn = 256;
    printf("info: lsa LookupAccountNameW %s\n",
           LookupAccountNameW(NULL, USER, probe_sid, &n, dname, &dn, &use) ? "ok" : "failed");

    printf("add to grp %08lx\n", (unsigned long)pSamAddMemberToAlias(grp, usid));
    st = pSamAddMemberToAlias(users, usid);
    printf("add to users %s\n", st == 0 || st == STATUS_MEMBER_IN_ALIAS ? "ok" : "failed");
    printf("before delete: grp has user %d, users has user %d\n", has_member(grp, usid),
           has_member(users, usid));
    printf("userdel %lu\n", NetUserDel(NULL, USER));
    printf("after delete: grp has user %d, users has user %d\n", has_member(grp, usid),
           has_member(users, usid));

    /* A foreign domain's RID 1500, removed from all of the Account domain's aliases. */
    AllocateAndInitializeSid((PSID_IDENTIFIER_AUTHORITY)&nt, 4, 21, 111, 222, 333, 0, 0, 0, 0, &fs);
    sid_with_rid(fs, 1500, foreign);
    FreeSid(fs);
    printf("add foreign %08lx\n", (unsigned long)pSamAddMemberToAlias(grp, foreign));
    printf("before remove: grp has foreign %d\n", has_member(grp, foreign));
    printf("remove foreign %08lx\n",
           (unsigned long)pSamRemoveMemberFromForeignDomain(acctdom, foreign));
    printf("after remove: grp has foreign %d\n", has_member(grp, foreign));

    pSamCloseHandle(grp);
    pSamCloseHandle(users);
    pSamCloseHandle(bdom);
    pSamCloseHandle(acctdom);
    pSamCloseHandle(srv);
    LsaFreeMemory(acct);
    LsaClose(pol);
    printf("grpdel %lu\n", NetLocalGroupDel(NULL, GROUP));
    printf("probe done\n");
    return 0;
}
