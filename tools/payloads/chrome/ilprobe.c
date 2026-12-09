/* ilprobe: mandatory integrity (no-write-up), as Chrome's sandbox relies on it.
 * A Low token may read and wait on a Medium object but not write it; what it creates is
 * labelled Low so it can still write that; a label is set and read with
 * LABEL_SECURITY_INFORMATION (Chrome's SetObjectIntegrityLabel is
 * SetSecurityInfo(.., LABEL_SECURITY_INFORMATION, .., "S:(ML;;NW;;;LW)")), and a Low caller
 * cannot raise a label above itself. The Low token differs from ours ONLY in its level (same
 * user, same groups, no privileges), so each refusal here is the mandatory rule, not the DACL.
 * On Windows every line passes. */
#include <windows.h>
#include <aclapi.h>
#include <sddl.h>
#include <stdio.h>

#ifndef LABEL_SECURITY_INFORMATION
#define LABEL_SECURITY_INFORMATION 0x10
#endif

static int fails;

static void report(const char *what, BOOL ok, DWORD err)
{
    printf("[ILPROBE] %-62s %s (err=%lu)\n", what, ok ? "ok" : "FAILED", err);
    if (!ok)
        fails++;
}

static HANDLE low_token(void)
{
    HANDLE tok = NULL, r = NULL, imp = NULL;
    PSID low = NULL;
    if (!OpenProcessToken(GetCurrentProcess(), TOKEN_ALL_ACCESS, &tok))
        return NULL;
    /* No privileges, so SeRelabelPrivilege cannot excuse a raised label. */
    if (!CreateRestrictedToken(tok, DISABLE_MAX_PRIVILEGE, 0, NULL, 0, NULL, 0, NULL, &r))
        return NULL;
    if (!DuplicateTokenEx(r, TOKEN_ALL_ACCESS, NULL, SecurityImpersonation, TokenImpersonation, &imp))
        return NULL;
    ConvertStringSidToSidA("S-1-16-4096", &low);
    TOKEN_MANDATORY_LABEL tml = { { low, SE_GROUP_INTEGRITY } };
    if (!SetTokenInformation(imp, TokenIntegrityLevel, &tml, sizeof tml + GetLengthSid(low)))
        return NULL;
    CloseHandle(r);
    CloseHandle(tok);
    return imp;
}

/* The label's level on `h`, from GetSecurityInfo(LABEL_SECURITY_INFORMATION); 0x2000 (Medium)
 * when there is none, -1 on failure. */
static long label_of(HANDLE h)
{
    PACL sacl = NULL;
    PSECURITY_DESCRIPTOR sd = NULL;
    DWORD e = GetSecurityInfo(h, SE_KERNEL_OBJECT, LABEL_SECURITY_INFORMATION, NULL, NULL, NULL, &sacl, &sd);
    if (e != ERROR_SUCCESS)
        return -1;
    long rid = 0x2000;
    ACE_HEADER *ace;
    if (sacl && sacl->AceCount && GetAce(sacl, 0, (void **)&ace) && ace->AceType == SYSTEM_MANDATORY_LABEL_ACE_TYPE) {
        PSID sid = &((SYSTEM_MANDATORY_LABEL_ACE *)ace)->SidStart;
        rid = (long)*GetSidSubAuthority(sid, 0);
    }
    LocalFree(sd);
    return rid;
}

static DWORD set_label(HANDLE h, const wchar_t *sddl)
{
    PSECURITY_DESCRIPTOR sd = NULL;
    PACL sacl = NULL;
    BOOL present = FALSE, defaulted = FALSE;
    if (!ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl, SDDL_REVISION_1, &sd, NULL))
        return GetLastError();
    GetSecurityDescriptorSacl(sd, &present, &sacl, &defaulted);
    DWORD e = SetSecurityInfo(h, SE_KERNEL_OBJECT, LABEL_SECURITY_INFORMATION, NULL, NULL, NULL, sacl);
    LocalFree(sd);
    return e;
}

int main(void)
{
    char medium_name[64], low_name[64];
    sprintf(medium_name, "ilprobe_medium_%lu", GetCurrentProcessId());
    sprintf(low_name, "ilprobe_low_%lu", GetCurrentProcessId());

    HANDLE medium = CreateEventA(NULL, TRUE, FALSE, medium_name);
    report("CreateEvent (our own level)", medium != NULL, GetLastError());
    report("an object we create unlabelled reads as Medium", label_of(medium) == 0x2000, GetLastError());
    HANDLE low = low_token();
    report("Low impersonation token (no privileges)", low != NULL, GetLastError());
    if (!medium || !low) {
        printf("[ILPROBE] done VERDICT=FAIL\n");
        return 1;
    }

    report("SetThreadToken(Low)", SetThreadToken(NULL, low), GetLastError());
    HANDLE h = OpenEventA(EVENT_MODIFY_STATE, FALSE, medium_name);
    DWORD e = GetLastError();
    report("Low: OpenEvent(MODIFY_STATE) of a Medium event is refused", !h && e == ERROR_ACCESS_DENIED, e);
    if (h) CloseHandle(h);
    h = OpenEventA(SYNCHRONIZE, FALSE, medium_name);
    report("Low: OpenEvent(SYNCHRONIZE) of a Medium event", h != NULL, GetLastError());
    if (h) CloseHandle(h);
    h = OpenEventA(MAXIMUM_ALLOWED, FALSE, medium_name);
    report("Low: OpenEvent(MAXIMUM_ALLOWED) of a Medium event", h != NULL, GetLastError());
    if (h) {
        BOOL set = SetEvent(h);
        e = GetLastError();
        report("Low: ... and that handle cannot SetEvent", !set && e == ERROR_ACCESS_DENIED, e);
        CloseHandle(h);
    }

    HANDLE mine = CreateEventA(NULL, TRUE, FALSE, low_name);
    report("Low: CreateEvent", mine != NULL, GetLastError());
    long lv = mine ? label_of(mine) : -1;
    printf("[ILPROBE] label of the Low-created event 0x%lx\n", (unsigned long)lv);
    report("Low: what Low creates is labelled Low", lv == 0x1000, GetLastError());
    h = OpenEventA(EVENT_MODIFY_STATE, FALSE, low_name);
    report("Low: OpenEvent(MODIFY_STATE) of its own event", h != NULL, GetLastError());
    if (h) CloseHandle(h);
    e = mine ? set_label(mine, L"S:(ML;;NW;;;SI)") : 0;
    report("Low: labelling its own event System is refused", e != ERROR_SUCCESS, e);
    report("Low: ... and the label is still Low", mine && label_of(mine) == 0x1000, GetLastError());
    RevertToSelf();

    e = set_label(medium, L"S:(ML;;NW;;;LW)");
    report("SetSecurityInfo(LABEL) Low on the Medium event", e == ERROR_SUCCESS, e);
    report("GetSecurityInfo(LABEL) reads it back Low", label_of(medium) == 0x1000, GetLastError());
    SetThreadToken(NULL, low);
    h = OpenEventA(EVENT_MODIFY_STATE, FALSE, medium_name);
    report("Low: OpenEvent(MODIFY_STATE) once it is labelled Low", h != NULL, GetLastError());
    if (h) CloseHandle(h);
    RevertToSelf();

    printf("[ILPROBE] done VERDICT=%s\n", fails ? "FAIL" : "PASS");
    return fails ? 1 : 0;
}
