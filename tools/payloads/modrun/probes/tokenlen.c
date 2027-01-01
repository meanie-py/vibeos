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
int main(void)
{
    int odd;
    setvbuf(stdout, NULL, _IONBF, 0);
    OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token);
    for (odd = 0; odd < 2; odd++) {
        try("user", TokenUser, sizeof(answer), odd);
        try("groups", TokenGroups, sizeof(answer), odd);
        try("type", TokenType, sizeof(TOKEN_TYPE), odd);
        try("short", TokenUser, 4, odd);
    }
    printf("probe done\n");
    return 0;
}
