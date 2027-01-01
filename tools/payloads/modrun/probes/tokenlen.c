/*
 * NtQueryInformationToken: the length may be stored at any address, and what the answer points to lies
 * in the caller's buffer. Prints the same lines on Windows 11 (`vibeos-cli winref run`).
 */
#include <windows.h>
#include <winternl.h>
#include <stdio.h>

NTSTATUS NTAPI NtQueryInformationToken(HANDLE, TOKEN_INFORMATION_CLASS, PVOID, ULONG, PULONG);

static HANDLE token;
static char room[16];
static union { char bytes[4096]; void *align; } answer;

static int inside(const void *p)
{
    return (const char *)p >= answer.bytes && (const char *)p < answer.bytes + sizeof(answer);
}
static void try(const char *what, TOKEN_INFORMATION_CLASS class, ULONG size, int odd)
{
    ULONG length = 0;
    NTSTATUS status;
    int in = -1;
    memset(room, 0, sizeof(room));
    memset(&answer, 0, sizeof(answer));
    status = NtQueryInformationToken(token, class, &answer, size, (PULONG)(room + 4 + odd));
    memcpy(&length, room + 4 + odd, sizeof(length));
    if (status >= 0 && class == TokenUser)
        in = inside(((TOKEN_USER *)&answer)->User.Sid) && IsValidSid(((TOKEN_USER *)&answer)->User.Sid);
    if (status >= 0 && class == TokenGroups)
        in = inside(((TOKEN_GROUPS *)&answer)->Groups[0].Sid);
    printf("%s+%d: status=0x%lx length=%d inside=%d\n", what, odd, (unsigned long)status, length != 0, in);
}
/* A restricted token's answer has a second list of SIDs, directly behind the first one's SIDs. */
static void restricted(const char *what, HANDLE full)
{
    SID_IDENTIFIER_AUTHORITY nt = SECURITY_NT_AUTHORITY;
    SID_AND_ATTRIBUTES only = { NULL, 0 };
    TOKEN_GROUPS_AND_PRIVILEGES *all = (TOKEN_GROUPS_AND_PRIVILEGES *)&answer;
    HANDLE limited;
    ULONG length = 0, i;
    NTSTATUS status;
    int good = 1;

    AllocateAndInitializeSid(&nt, 1, SECURITY_INTERACTIVE_RID, 0, 0, 0, 0, 0, 0, 0, &only.Sid);
    if (!CreateRestrictedToken(full, 0, 0, NULL, 0, NULL, 1, &only, &limited)) {
        printf("%s: no token, %lu\n", what, GetLastError());
        return;
    }
    memset(&answer, 0, sizeof(answer));
    status = NtQueryInformationToken(limited, TokenGroupsAndPrivileges, &answer, sizeof(answer), &length);
    for (i = 0; status >= 0 && i < all->SidCount; i++)
        good &= inside(all->Sids[i].Sid) && IsValidSid(all->Sids[i].Sid);
    good &= status >= 0 && all->RestrictedSidCount == 1 && inside(all->RestrictedSids);
    if (good) {
        SID_AND_ATTRIBUTES one;
        memcpy(&one, all->RestrictedSids, sizeof(one));
        good = inside(one.Sid) && EqualSid(one.Sid, only.Sid);
    }
    printf("%s: status=0x%lx count=%lu good=%d\n", what, (unsigned long)status, all->RestrictedSidCount, good);
    printf("note: %s: %lu SIDs, the second list is %lu past a multiple of 8\n", what, all->SidCount, (ULONG)((ULONG_PTR)all->RestrictedSids % 8));
}
int main(void)
{
    HANDLE full;
    int odd;
    setvbuf(stdout, NULL, _IONBF, 0);
    OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token);
    for (odd = 0; odd < 2; odd++) {
        try("user", TokenUser, sizeof(answer), odd);
        try("groups", TokenGroups, sizeof(answer), odd);
        try("type", TokenType, sizeof(TOKEN_TYPE), odd);
        try("short", TokenUser, 4, odd);
    }
    if (OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_DUPLICATE, &full))
        restricted("restricted", full);
    /* Other groups, so the second list starts elsewhere. */
    if (ImpersonateAnonymousToken(GetCurrentThread())
        && OpenThreadToken(GetCurrentThread(), TOKEN_QUERY | TOKEN_DUPLICATE, TRUE, &full)) {
        RevertToSelf();
        restricted("anonymous", full);
    } else {
        DWORD error = GetLastError();
        RevertToSelf();
        printf("anonymous: no token, %lu\n", error);
    }
    printf("probe done\n");
    return 0;
}
