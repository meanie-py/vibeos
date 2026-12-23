/* modrun probe: does msv1_0 check passwords? LogonUserW goes through lsass to the msv1_0
 * authentication package (msv1_0-rust). A no-op `goto done` there once let every failed
 * check fall through into session and token creation: an unknown user name crashed lsass
 * (found by scan_noop_goto + this probe, 2026-10-07).
 *
 * A passwordless account accepts ANY password (msv1_0 sam.c: "No password check!"), and the
 * livecd's Administrator has none -- so the probe makes its own user with a password. */
#include <windows.h>
#include <lm.h>
#include <ntsecapi.h>
#include <stdio.h>
#include <string.h>

#define USER L"modrunprobe"
#define PASSWORD L"Correct-Horse-7"

static void try_logon(const char *what, const wchar_t *user, const wchar_t *password, DWORD type)
{
    HANDLE token = NULL;
    BOOL ok = LogonUserW(user, L".", password, type, LOGON32_PROVIDER_DEFAULT, &token);
    printf("logon %s type=%lu ok=%d err=%lu\n", what, type, ok, ok ? 0 : GetLastError());
    if (token)
        CloseHandle(token);
}

static void put_string(UNICODE_STRING *out, BYTE **cursor, const wchar_t *text)
{
    USHORT bytes = (USHORT)(wcslen(text) * sizeof(wchar_t));
    memcpy(*cursor, text, bytes);
    out->Length = out->MaximumLength = bytes;
    out->Buffer = (PWSTR)*cursor;
    *cursor += bytes;
}

/* A network logon that asks for its profile (MSV1_0_RETURN_PROFILE_PATH), which LogonUserW
 * never does. msv1_0 builds the profile in lsass and copies it here, so LogonServer has to
 * point into the returned buffer. The profile also holds session keys: never print those. */
static void try_network_profile(const wchar_t *user, const wchar_t *password)
{
    struct { MSV1_0_LM20_LOGON logon; BYTE text[512]; } in;
    BYTE *cursor = in.text;
    wchar_t computer[MAX_COMPUTERNAME_LENGTH + 1], server[MAX_COMPUTERNAME_LENGTH + 3] = L"\\\\";
    DWORD chars = ARRAYSIZE(computer);
    UNICODE_STRING text;
    LSA_STRING package = { 0 }, origin = { 0 };
    TOKEN_SOURCE source = { "modrun", { 0 } };
    MSV1_0_LM20_LOGON_PROFILE *profile = NULL;
    ULONG size = 0, id = 0;
    HANDLE lsa = NULL, token = NULL;
    QUOTA_LIMITS quotas;
    NTSTATUS st, sub = 0;
    LUID luid;

    GetComputerNameW(computer, &chars);
    wcscat(server, computer);

    package.Buffer = (PCHAR)MSV1_0_PACKAGE_NAME;
    package.Length = package.MaximumLength = (USHORT)strlen(MSV1_0_PACKAGE_NAME);
    origin.Buffer = (PCHAR)"modrun";
    origin.Length = origin.MaximumLength = 6;

    memset(&in, 0, sizeof(in));
    in.logon.MessageType = MsV1_0NetworkLogon;
    put_string(&in.logon.LogonDomainName, &cursor, L".");
    put_string(&in.logon.UserName, &cursor, user);
    put_string(&in.logon.Workstation, &cursor, computer);
    put_string(&text, &cursor, password);
    in.logon.CaseSensitiveChallengeResponse.Length = text.Length;
    in.logon.CaseSensitiveChallengeResponse.MaximumLength = text.MaximumLength;
    in.logon.CaseSensitiveChallengeResponse.Buffer = (PCHAR)text.Buffer;
    in.logon.ParameterControl = MSV1_0_CLEARTEXT_PASSWORD_ALLOWED | MSV1_0_RETURN_PROFILE_PATH;

    st = LsaConnectUntrusted(&lsa);
    if (st == 0)
        st = LsaLookupAuthenticationPackage(lsa, &package, &id);
    printf("netprofile connect status=0x%08lx\n", (ULONG)st);
    if (st == 0)
    {
        AllocateLocallyUniqueId(&source.SourceIdentifier);
        st = LsaLogonUser(lsa, &origin, Network, id, &in, sizeof(in), NULL, &source,
                          (PVOID *)&profile, &size, &luid, &token, &quotas, &sub);
        printf("netprofile logon status=0x%08lx sub=0x%08lx\n", (ULONG)st, (ULONG)sub);
        if (st == 0 && profile != NULL && size >= sizeof(*profile))
        {
            ULONG_PTR base = (ULONG_PTR)profile, at = (ULONG_PTR)profile->LogonServer.Buffer;
            ULONG len = profile->LogonServer.Length;
            BOOL inside = at >= base + sizeof(*profile) && len <= size && at - base <= size - len;
            printf("netprofile type=%d inside=%d\n", profile->MessageType, inside);
            printf("netprofile server-matches=%d\n",
                   inside && len == wcslen(server) * sizeof(wchar_t) &&
                       _wcsnicmp(profile->LogonServer.Buffer, server, len / sizeof(wchar_t)) == 0);
        }
        else
            printf("netprofile missing size=%lu\n", size);
        if (profile)
            LsaFreeReturnBuffer(profile);
        if (token)
            CloseHandle(token);
    }
    if (lsa)
        LsaDeregisterLogonProcess(lsa);
}

int main(void)
{
    USER_INFO_1 ui = { 0 };
    DWORD bad = 0;
    NET_API_STATUS st;

    NetUserDel(NULL, USER); /* a leftover from an aborted run */
    ui.usri1_name = USER;
    ui.usri1_password = PASSWORD;
    ui.usri1_priv = USER_PRIV_USER;
    ui.usri1_flags = UF_SCRIPT | UF_DONT_EXPIRE_PASSWD;
    st = NetUserAdd(NULL, 1, (LPBYTE)&ui, &bad);
    printf("useradd status=%lu\n", st);
    if (st == NERR_Success)
    {
        try_logon("wrong-password", USER, L"definitely-not-it", LOGON32_LOGON_INTERACTIVE);
        try_logon("wrong-password", USER, L"definitely-not-it", LOGON32_LOGON_BATCH);
        try_logon("empty-password", USER, L"", LOGON32_LOGON_INTERACTIVE);
        try_logon("right-password", USER, PASSWORD, LOGON32_LOGON_INTERACTIVE);
        try_logon("wrong-password", USER, L"definitely-not-it", LOGON32_LOGON_NETWORK);
        try_logon("right-password", USER, PASSWORD, LOGON32_LOGON_NETWORK);
        try_network_profile(USER, PASSWORD);
        printf("userdel status=%lu\n", NetUserDel(NULL, USER));
    }
    try_logon("unknown-user", L"NoSuchUser9", L"whatever", LOGON32_LOGON_INTERACTIVE);
    printf("probe done\n");
    fflush(stdout);
    return 0;
}
