/* The TLS provider's context calls: a handshake starts with the right handles, and a zeroed
 * handle, an invalidated one and one that isn't a context (the credentials' own) each give
 * SEC_E_INVALID_HANDLE, but deleting a zeroed one is fine. Windows 11 (64 and 32 bit, 2026-12-25) agrees except for
 * InitializeSecurityContext with the credentials' handle, which starts a new handshake there:
 * SEC_I_CONTINUE_NEEDED. We answer as the other three calls do. */
#define SECURITY_WIN32
#include <windows.h>
#include <security.h>
#include <schannel.h>
#include <stdio.h>
#include <string.h>
#include <stdarg.h>

static void say(const char *f, ...)
{
    char t[256];
    va_list a;
    int n = sprintf(t, "[SSPICTX] ");
    va_start(a, f);
    n += _vsnprintf(t + n, sizeof t - n - 3, f, a);
    va_end(a);
    strcpy(t + n, "\n");
    fputs(t, stdout);
    OutputDebugStringA(t);
}

static int failed;
static void is(const char *what, SECURITY_STATUS got, SECURITY_STATUS want)
{
    say("%s %s: %08lx", got == want ? "ok  " : "FAIL", what, (unsigned long)got);
    failed += got != want;
}

int main(void)
{
    CredHandle cred;
    CtxtHandle ctx, other, bad[3] = {{0}};
    static const char *const names[] = {"zeroed", "invalidated", "not a context"};
    TimeStamp expiry;
    SCHANNEL_CRED want = {SCHANNEL_CRED_VERSION};
    char token[8192], data[64] = "x";
    SecBuffer out = {sizeof(token), SECBUFFER_TOKEN, token};
    SecBuffer in[2] = {{5, SECBUFFER_TOKEN, "\x16\x03\x03\x00\x00"}, {0, SECBUFFER_EMPTY, NULL}};
    SecBuffer msg[4] = {{16, SECBUFFER_STREAM_HEADER, data}, {16, SECBUFFER_DATA, data + 16},
                        {16, SECBUFFER_STREAM_TRAILER, data + 32}, {0, SECBUFFER_EMPTY, NULL}};
    SecBuffer enc[4] = {{48, SECBUFFER_DATA, data}, {0, SECBUFFER_EMPTY, NULL},
                        {0, SECBUFFER_EMPTY, NULL}, {0, SECBUFFER_EMPTY, NULL}};
    SecBufferDesc outd = {SECBUFFER_VERSION, 1, &out}, ind = {SECBUFFER_VERSION, 2, in};
    SecBufferDesc msgd = {SECBUFFER_VERSION, 4, msg}, encd = {SECBUFFER_VERSION, 4, enc};
    SecPkgContext_StreamSizes sizes;
    ULONG attrs;
    DWORD flags = ISC_REQ_STREAM | ISC_REQ_CONFIDENTIALITY;

    setvbuf(stdout, NULL, _IONBF, 0);
    want.dwFlags = SCH_CRED_NO_DEFAULT_CREDS | SCH_CRED_MANUAL_CRED_VALIDATION;
    is("AcquireCredentialsHandle", AcquireCredentialsHandleA(NULL, UNISP_NAME_A,
        SECPKG_CRED_OUTBOUND, NULL, &want, NULL, NULL, &cred, &expiry), SEC_E_OK);
    is("InitializeSecurityContext, new", InitializeSecurityContextA(&cred, NULL, "localhost",
        flags, 0, 0, NULL, 0, &ctx, &outd, &attrs, &expiry), SEC_I_CONTINUE_NEEDED);
    say("%s token of %lu bytes", out.cbBuffer ? "ok  " : "FAIL", out.cbBuffer);
    failed += !out.cbBuffer;

    SecInvalidateHandle(&bad[1]);
    bad[2] = cred;
    for (int i = 0; i < 3; i++)
    {
        say("a handle that is %s:", names[i]);
        out.cbBuffer = sizeof(token);
        is("InitializeSecurityContext", InitializeSecurityContextA(&cred, &bad[i], "localhost",
            flags, 0, 0, &ind, 0, &other, &outd, &attrs, &expiry), SEC_E_INVALID_HANDLE);
        is("QueryContextAttributes",
            QueryContextAttributesA(&bad[i], SECPKG_ATTR_STREAM_SIZES, &sizes), SEC_E_INVALID_HANDLE);
        is("EncryptMessage", EncryptMessage(&bad[i], 0, &msgd, 0), SEC_E_INVALID_HANDLE);
        is("DecryptMessage", DecryptMessage(&bad[i], &encd, 0, NULL), SEC_E_INVALID_HANDLE);
        if (i < 2)
            is("DeleteSecurityContext", DeleteSecurityContext(&bad[i]),
               i ? SEC_E_INVALID_HANDLE : SEC_E_OK);
    }

    is("DeleteSecurityContext", DeleteSecurityContext(&ctx), SEC_E_OK);
    is("FreeCredentialsHandle", FreeCredentialsHandle(&cred), SEC_E_OK);
    say("done %s", failed ? "FAIL" : "PASS");
    return failed;
}
