/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Tests for client context handles
 */

#include <apitest.h>
#include <rpc.h>
#include <rpcndr.h>
#include <pseh/pseh2.h>

typedef struct
{
    ULONG Attributes;
    UUID Uuid;
} WIRE_CONTEXT;

static RPC_STATUS
BindingStatus(NDR_CCONTEXT Context, RPC_BINDING_HANDLE *Binding)
{
    RPC_STATUS Status = RPC_S_OK;

    *Binding = NULL;
    _SEH2_TRY
    {
        *Binding = NDRCContextBinding(Context);
    }
    _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
    {
        Status = _SEH2_GetExceptionCode();
    }
    _SEH2_END;
    return Status;
}

static RPC_STATUS
MarshallStatus(NDR_CCONTEXT Context, WIRE_CONTEXT *Wire)
{
    RPC_STATUS Status = RPC_S_OK;

    _SEH2_TRY
    {
        NDRCContextMarshall(Context, Wire);
    }
    _SEH2_EXCEPT(EXCEPTION_EXECUTE_HANDLER)
    {
        Status = _SEH2_GetExceptionCode();
    }
    _SEH2_END;
    return Status;
}

/* Uses a context handle on another thread, which has to get through */
static DWORD WINAPI
OtherThread(PVOID Context)
{
    RPC_BINDING_HANDLE Binding;

    return BindingStatus((NDR_CCONTEXT)Context, &Binding);
}

static void
CheckOtherThread(NDR_CCONTEXT Context)
{
    DWORD ExitCode = 0xdead;
    HANDLE hThread = CreateThread(NULL, 0, OtherThread, (PVOID)Context, 0, NULL);

    ok(hThread != NULL, "CreateThread failed\n");
    if (!hThread)
        return;
    ok_long(WaitForSingleObject(hThread, 10000), WAIT_OBJECT_0);
    GetExitCodeThread(hThread, &ExitCode);
    ok_long(ExitCode, RPC_S_OK);
    CloseHandle(hThread);
}

START_TEST(NDRCContext)
{
    static ULONG_PTR Zeroes[32];
    static WCHAR StringBinding[] = L"ncalrpc:[rpcrt4_apitest]";
    WIRE_CONTEXT Wire = { 0, { 0x12345678, 0x1234, 0x5678, { 1, 2, 3, 4, 5, 6, 7, 8 } } }, Out;
    RPC_BINDING_HANDLE Binding, Result;
    NDR_CCONTEXT Context = NULL;
    PVOID Handle;

    ok_long(RpcBindingFromStringBindingW(StringBinding, &Binding), RPC_S_OK);
    NDRCContextUnmarshall(&Context, Binding, &Wire, NDR_LOCAL_DATA_REPRESENTATION);
    ok(Context != NULL, "No context handle\n");
    if (!Context)
        return;

    ok_long(BindingStatus(Context, &Result), RPC_S_OK);
    ok(Result != NULL, "No binding\n");
    ZeroMemory(&Out, sizeof(Out));
    ok_long(MarshallStatus(Context, &Out), RPC_S_OK);
    ok(!memcmp(&Out, &Wire, sizeof(Wire)), "The context came back changed\n");

    /* Memory that isn't a context handle */
    ok_long(BindingStatus((NDR_CCONTEXT)Zeroes, &Result), RPC_X_SS_CONTEXT_MISMATCH);
    CheckOtherThread(Context);
    ok_long(MarshallStatus((NDR_CCONTEXT)Zeroes, &Out), RPC_X_SS_CONTEXT_MISMATCH);
    CheckOtherThread(Context);

    Handle = (PVOID)Zeroes;
    ok_long(RpcSmDestroyClientContext(&Handle), RPC_X_SS_CONTEXT_MISMATCH);
    CheckOtherThread(Context);

    Handle = (PVOID)Context;
    ok_long(RpcSmDestroyClientContext(&Handle), RPC_S_OK);
    ok(Handle == NULL, "The handle is still %p\n", Handle);

    RpcBindingFree(&Binding);
}
