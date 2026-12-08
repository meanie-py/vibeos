/* modrun probe: alias (local group) membership when a member goes away, in samsrv.
 *
 * 1. NetUserDel -> SamrDeleteUser -> SampRemoveUserFromAllAliases (user.c, e46f4bb1a1e):
 *    every domain's Aliases\Members\<user SID> index lists the aliases holding the user, and
 *    the user is removed from each. Checked in an Account-domain alias the probe creates AND
 *    in Builtin\Users (S-1-5-32-545), since the C walks every domain.
 * 2. SamRemoveMemberFromForeignDomain -> SampRemoveMemberFromAllAliases (domain.c): a
 *    foreign SID (INTERACTIVE, S-1-5-4) is removed from every alias of the domain.
 * No oracle: samsrv runs inside lsass, so the expectations state what the C means. (For 2,
 * the C deletes the value from the alias key rather than its Members subkey and so leaves
 * the SID behind; samsrv-rust does what the function is for. The expectation is that.)
 *
 * samlib has no mingw import library, so its five calls are resolved at run time. */
#include <windows.h>
#include <lm.h>
#include <ntsecapi.h>
#include <sddl.h>
#include <stdio.h>

typedef PVOID SAM_HANDLE;
typedef LONG(WINAPI *SamConnect_t)(PUNICODE_STRING, SAM_HANDLE *, ACCESS_MASK, PVOID);
typedef LONG(WINAPI *SamOpenDomain_t)(SAM_HANDLE, ACCESS_MASK, PSID, SAM_HANDLE *);
typedef LONG(WINAPI *SamRemoveMemberFromForeignDomain_t)(SAM_HANDLE, PSID);
typedef LONG(WINAPI *SamCloseHandle_t)(SAM_HANDLE);

#define SAM_SERVER_CONNECT 0x00000001
#define SAM_SERVER_LOOKUP_DOMAIN 0x00000020
#define DOMAIN_LOOKUP 0x00000200

#define USER L"mrsamuser"
#define GROUP L"mrsamgrp"

/* Is `sid` among the members of local group `group`? -1 if the group cannot be read. */
static int has_member(LPCWSTR group, PSID sid)
{
    LOCALGROUP_MEMBERS_INFO_0 *m = NULL;
    DWORD read = 0, total = 0, i;
    int found = 0;
    if (NetLocalGroupGetMembers(NULL, group, 0, (LPBYTE *)&m, MAX_PREFERRED_LENGTH, &read,
                                &total, NULL) != NERR_Success)
        return -1;
    for (i = 0; i < read; i++)
        if (EqualSid(m[i].lgrmi0_sid, sid))
            found = 1;
    NetApiBufferFree(m);
    return found;
}

int main(void)
{
    BYTE usid[SECURITY_MAX_SID_SIZE], users_sid[SECURITY_MAX_SID_SIZE];
    BYTE inter_sid[SECURITY_MAX_SID_SIZE];
    WCHAR users[256], dom[256];
    DWORD n = sizeof(usid), dn = 256, un = 256, rc;
    SID_NAME_USE use;
    USER_INFO_1 ui = {0};
    LOCALGROUP_INFO_0 gi = {(LPWSTR)GROUP};
    LOCALGROUP_MEMBERS_INFO_0 mi;
    LOCALGROUP_MEMBERS_INFO_3 m3 = {(LPWSTR)USER};

    NetUserDel(NULL, USER);
    NetLocalGroupDel(NULL, GROUP);

    ui.usri1_name = (LPWSTR)USER;
    ui.usri1_password = (LPWSTR)L"Mr-Sam-Pw-41";
    ui.usri1_priv = USER_PRIV_USER;
    ui.usri1_flags = UF_SCRIPT;
    printf("useradd %lu\n", NetUserAdd(NULL, 1, (LPBYTE)&ui, NULL));
    printf("grpadd %lu\n", NetLocalGroupAdd(NULL, 0, (LPBYTE)&gi, NULL));
    if (!LookupAccountNameW(NULL, USER, usid, &n, dom, &dn, &use)) {
        printf("lookup user failed %lu\n", GetLastError());
        return 1;
    }

    /* Builtin\Users by its well-known SID; its name is localized. */
    n = sizeof(users_sid);
    CreateWellKnownSid(WinBuiltinUsersSid, NULL, users_sid, &n);
    dn = 256;
    if (!LookupAccountSidW(NULL, users_sid, users, &un, dom, &dn, &use)) {
        printf("lookup Users failed %lu\n", GetLastError());
        return 1;
    }

    printf("add to grp %lu\n", NetLocalGroupAddMembers(NULL, GROUP, 3, (LPBYTE)&m3, 1));
    rc = NetLocalGroupAddMembers(NULL, users, 3, (LPBYTE)&m3, 1);
    printf("add to users %s\n", rc == NERR_Success || rc == ERROR_MEMBER_IN_ALIAS ? "ok" : "failed");
    printf("before delete: grp has user %d, users has user %d\n", has_member(GROUP, usid),
           has_member(users, usid));

    printf("userdel %lu\n", NetUserDel(NULL, USER));
    printf("after delete: grp has user %d, users has user %d\n", has_member(GROUP, usid),
           has_member(users, usid));

    /* A foreign SID, removed from all of the Account domain's aliases at once. */
    n = sizeof(inter_sid);
    CreateWellKnownSid(WinInteractiveSid, NULL, inter_sid, &n);
    mi.lgrmi0_sid = inter_sid;
    printf("add interactive %lu\n", NetLocalGroupAddMembers(NULL, GROUP, 0, (LPBYTE)&mi, 1));
    printf("before remove: grp has interactive %d\n", has_member(GROUP, inter_sid));
    {
        HMODULE samlib = LoadLibraryW(L"samlib.dll");
        SamConnect_t Connect = (SamConnect_t)GetProcAddress(samlib, "SamConnect");
        SamOpenDomain_t OpenDomain = (SamOpenDomain_t)GetProcAddress(samlib, "SamOpenDomain");
        SamRemoveMemberFromForeignDomain_t Remove = (SamRemoveMemberFromForeignDomain_t)
            GetProcAddress(samlib, "SamRemoveMemberFromForeignDomain");
        SamCloseHandle_t Close = (SamCloseHandle_t)GetProcAddress(samlib, "SamCloseHandle");
        LSA_OBJECT_ATTRIBUTES oa = {0};
        LSA_HANDLE pol = NULL;
        POLICY_ACCOUNT_DOMAIN_INFO *acct = NULL;
        SAM_HANDLE srv = NULL, domh = NULL;
        LONG st;
        if (!Connect || !OpenDomain || !Remove || !Close) {
            printf("samlib exports missing\n");
            return 1;
        }
        st = LsaOpenPolicy(NULL, &oa, POLICY_VIEW_LOCAL_INFORMATION, &pol);
        if (st == 0)
            st = LsaQueryInformationPolicy(pol, PolicyAccountDomainInformation, (PVOID *)&acct);
        printf("account domain %08lx\n", (unsigned long)st);
        st = Connect(NULL, &srv, SAM_SERVER_CONNECT | SAM_SERVER_LOOKUP_DOMAIN, NULL);
        if (st == 0)
            st = OpenDomain(srv, DOMAIN_LOOKUP, acct->DomainSid, &domh);
        printf("open domain %08lx\n", (unsigned long)st);
        printf("remove foreign %08lx\n", (unsigned long)Remove(domh, inter_sid));
        Close(domh);
        Close(srv);
        LsaFreeMemory(acct);
        LsaClose(pol);
    }
    printf("after remove: grp has interactive %d\n", has_member(GROUP, inter_sid));

    printf("grpdel %lu\n", NetLocalGroupDel(NULL, GROUP));
    printf("probe done\n");
    return 0;
}
