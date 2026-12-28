/* Replies in which a structure points to strings or values, asked for many times: NetServerGetInfo
 * (srvsvc), LsaRetrievePrivateData, LsaLookupNames and DsRoleGetPrimaryDomainInformation (lsasrv),
 * NetScheduleJobEnum (schedsvc). Every answer must be complete and right.
 * Usage: rpcblocks server|private|names|members|role|jobs */
#define UNICODE
#define _UNICODE
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <ntsecapi.h>
#include <lm.h>
#include <lmat.h>
#include <dsrole.h>
#include <stdio.h>
#define ROUNDS 400
/* "<what>: ok", or why not */
static BOOL say(BOOL ok, const char *what, const char *f, ...)
{
    va_list a;
    printf("%s: ", what);
    if (ok) printf("ok\n");
    else { va_start(a, f); vprintf(f, a); va_end(a); printf("\n"); }
    fflush(stdout); return ok;
}
/* The three structures start with the platform and the name. */
static void server(void)
{
    WCHAR name[64]; DWORD n = 64, level, r = 0, i, same = 0; char what[30];
    GetComputerName(name, &n);
    for (level = 100; level <= 102; level++) {
        for (i = same = 0; i < ROUNDS; i++) {
            SERVER_INFO_100 *s = NULL;
            if ((r = NetServerGetInfo(NULL, level, (BYTE **)&s))) break;
            same += s->sv100_platform_id == PLATFORM_ID_NT && !lstrcmpi(s->sv100_name, name);
            NetApiBufferFree(s);
        }
        sprintf(what, "level %lu", level); say(!r && same == ROUNDS, what, "r=%lu round=%lu same=%lu", r, i, same);
    }
}
static LSA_HANDLE policy(ACCESS_MASK access)
{
    LSA_OBJECT_ATTRIBUTES oa = {sizeof(oa)}; LSA_HANDLE h = NULL; NTSTATUS s = LsaOpenPolicy(NULL, &oa, access, &h);
    return say(!s, "policy", "%08lx", s) ? h : NULL;
}
static void set(LSA_UNICODE_STRING *u, const WCHAR *s) { u->Buffer = (WCHAR *)s; u->Length = lstrlen(s) * 2; u->MaximumLength = u->Length + 2; }
static void private(void)
{
    LSA_HANDLE h = policy(POLICY_ALL_ACCESS); LSA_UNICODE_STRING key, in, *out; WCHAR text[250]; NTSTATUS s = 0; DWORD i, k, same = 0;
    if (!h) return;
    set(&key, L"rpcblocks");
    for (i = 0; i < ROUNDS && !s; i++) {
        for (k = 0; k < 1 + i % 240; k++) text[k] = 'a' + (i + k) % 26;
        text[k] = 0; set(&in, text); out = NULL;
        if ((s = LsaStorePrivateData(h, &key, &in)) || (s = LsaRetrievePrivateData(h, &key, &out))) break;
        same += out && out->Length == in.Length && !memcmp(out->Buffer, in.Buffer, in.Length);
        LsaFreeMemory(out);
    }
    say(!s && same == ROUNDS, "values", "%08lx round=%lu same=%lu", s, i, same);
    s = LsaStorePrivateData(h, &key, NULL); say(!s, "delete", "%08lx", s); LsaClose(h);
}
/* A name that exists and one that doesn't, in one call. */
static void names(void)
{
    LSA_HANDLE h = policy(POLICY_LOOKUP_NAMES); LSA_UNICODE_STRING n[2]; NTSTATUS s = 0; DWORD i, good = 0;
    BYTE b[SECURITY_MAX_SID_SIZE]; DWORD cb = sizeof(b), cn = 64, cd = 64; WCHAR user[64], domain[64]; SID_NAME_USE use = 0;
    if (!h) return;
    CreateWellKnownSid(WinBuiltinAdministratorsSid, NULL, b, &cb); /* the group's name depends on the language */
    if (!say(LookupAccountSid(NULL, b, user, &cn, domain, &cd, &use), "group", "err=%lu", GetLastError())) return;
    set(&n[0], user); set(&n[1], L"rpcblocks-nobody");
    for (i = 0; i < ROUNDS; i++) {
        LSA_REFERENCED_DOMAIN_LIST *d = NULL; LSA_TRANSLATED_SID *t = NULL;
        s = LsaLookupNames(h, 2, n, &d, &t);
        if (s != (NTSTATUS)0x107 || !t) break; /* STATUS_SOME_NOT_MAPPED */
        good += t[0].Use == SidTypeAlias && t[0].RelativeId == DOMAIN_ALIAS_RID_ADMINS && t[1].Use == SidTypeUnknown;
        LsaFreeMemory(d); LsaFreeMemory(t);
    }
    say(good == ROUNDS, "one of two", "%08lx round=%lu good=%lu", s, i, good); LsaClose(h);
}
/* A new local group: one member's name exists, the other doesn't. */
static void members(void)
{
    LOCALGROUP_INFO_0 g = {L"rpcblocks"}; LOCALGROUP_MEMBERS_INFO_3 m[2]; WCHAR user[64]; DWORD n = 64, r, some, one, none;
    if (!GetUserName(user, &n)) return;
    m[0].lgrmi3_domainandname = user; m[1].lgrmi3_domainandname = L"rpcblocks-nobody";
    NetLocalGroupDel(NULL, g.lgrpi0_name); r = NetLocalGroupAdd(NULL, 0, (BYTE *)&g, NULL); if (!say(!r, "group", "r=%lu", r)) return;
    some = NetLocalGroupAddMembers(NULL, g.lgrpi0_name, 3, (BYTE *)m, 2); say(some == ERROR_NO_SUCH_MEMBER, "one of two", "r=%lu", some);
    none = NetLocalGroupAddMembers(NULL, g.lgrpi0_name, 3, (BYTE *)&m[1], 1); say(none == ERROR_NO_SUCH_MEMBER, "nobody", "r=%lu", none);
    one = NetLocalGroupAddMembers(NULL, g.lgrpi0_name, 3, (BYTE *)m, 1); say(!one, "user", "r=%lu", one);
    r = NetLocalGroupDel(NULL, g.lgrpi0_name); say(!r, "delete", "r=%lu", r);
}
/* The computer's role and the name of its workgroup, which the policy has too (empty on a live system). */
static void role(void)
{
    LSA_HANDLE h = policy(POLICY_VIEW_LOCAL_INFORMATION); POLICY_PRIMARY_DOMAIN_INFO *p = NULL; DWORD i, r = 0, same = 0; NTSTATUS s;
    if (!h) return;
    s = LsaQueryInformationPolicy(h, PolicyPrimaryDomainInformation, (void **)&p); if (!say(!s && p, "workgroup", "%08lx", s)) return;
    for (i = 0; i < ROUNDS; i++) {
        DSROLE_PRIMARY_DOMAIN_INFO_BASIC *b = NULL; DWORD n = p->Name.Length / sizeof(WCHAR);
        if ((r = DsRoleGetPrimaryDomainInformation(NULL, DsRolePrimaryDomainInfoBasic, (BYTE **)&b))) break;
        same += b->MachineRole == DsRole_RoleStandaloneWorkstation && b->DomainNameFlat && lstrlen(b->DomainNameFlat) == (int)n &&
                !memcmp(b->DomainNameFlat, p->Name.Buffer, n * sizeof(WCHAR));
        if (!i) printf("flat=%ls\n", b->DomainNameFlat);
        DsRoleFreeMemory(b);
    }
    say(!r && same == ROUNDS, "role", "r=%lu round=%lu same=%lu", r, i, same); LsaFreeMemory(p); LsaClose(h);
}
/* Five jobs with commands of different length, read whole and in parts. */
static void jobs(void)
{
    WCHAR cmd[5][201]; DWORD id[5], r = 0, i, k, n, t, h, seen, parts, whole = 0;
    for (i = 0; i < 5; i++) {
        AT_INFO in = {13 * 3600000 + i * 60000, 1, 0, 0, cmd[i]};
        for (k = 0; k < 40 * (i + 1); k++) cmd[i][k] = 'a' + i;
        cmd[i][k] = 0; if ((r = NetScheduleJobAdd(NULL, (BYTE *)&in, &id[i]))) break;
    }
    if (!say(!r, "add", "r=%lu", r)) return;
    for (i = 0; i < ROUNDS; i++) {
        AT_ENUM *l = NULL; n = t = h = 0; seen = 0;
        if ((r = NetScheduleJobEnum(NULL, (BYTE **)&l, MAX_PREFERRED_LENGTH, &n, &t, &h))) break;
        for (k = 0; k < n; k++) { DWORD j; for (j = 0; j < 5; j++) if (l[k].JobId == id[j] && !lstrcmp(l[k].Command, cmd[j])) seen |= 1 << j; }
        whole += seen == 31; NetApiBufferFree(l);
    }
    say(!r && whole == ROUNDS, "list", "r=%lu round=%lu whole=%lu", r, i, whole);
    /* Room for one or two entries at a time: every job comes once. */
    for (h = parts = seen = 0; parts < 100; parts++) {
        AT_ENUM *l = NULL; n = t = 0; r = NetScheduleJobEnum(NULL, (BYTE **)&l, 500, &n, &t, &h);
        for (k = 0; l && k < n; k++) { DWORD j; for (j = 0; j < 5; j++) if (l[k].JobId == id[j]) seen += 1 << 4 * j; }
        if (l) NetApiBufferFree(l);
        if (r != ERROR_MORE_DATA || !n) break;
    }
    say(!r && seen == 0x11111 && parts > 1, "parts", "r=%lu parts=%lu seen=%lx", r, parts, seen);
    for (i = r = 0; i < 5; i++) r |= NetScheduleJobDel(NULL, id[i], id[i]);
    say(!r, "delete", "r=%lu", r);
}
int main(int argc, char **argv)
{
    static const struct { const char *name; void (*run)(void); } parts[] = {{"server", server}, {"private", private}, {"names", names}, {"members", members}, {"role", role}, {"jobs", jobs}};
    unsigned i;
    for (i = 0; i < sizeof(parts) / sizeof(*parts); i++) if (argc > 1 && !strcmp(argv[1], parts[i].name)) parts[i].run();
    printf("probe done\n"); return 0;
}
