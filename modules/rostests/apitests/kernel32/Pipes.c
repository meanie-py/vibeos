/*
 * PROJECT:     ReactOS API tests
 * LICENSE:     GPL-2.0-or-later (https://spdx.org/licenses/GPL-2.0-or-later)
 * PURPOSE:     Test for pipe (CORE-17376)
 * COPYRIGHT:   Copyright 2024 Simone Mario Lombardo <me@simonelombardo.com>
 *              Copyright 2024 Julen Urizar Compains <julenuri@hotmail.com>
 */

#include "precomp.h"

static PCWSTR g_PipeName = L"\\\\.\\pipe\\rostest_pipe";

#define MINBUFFERSIZE 1
#define MAXBUFFERSIZE 255
#define TEST_MESSAGE "Test"
#define TEST_MESSAGE_SIZE (sizeof(TEST_MESSAGE) - sizeof(ANSI_NULL))

static DWORD g_dwReadBufferSize;

DWORD WINAPI PipeWriter(_In_ PVOID Param)
{
    HANDLE hPipe = (HANDLE)Param;
    DWORD cbWritten = 0;
    BOOL Success = WriteFile(hPipe, TEST_MESSAGE, TEST_MESSAGE_SIZE, &cbWritten, NULL);

    ok(Success, "WriteFile() failed, last error = 0x%lx\n", GetLastError());
    ok_int(cbWritten, TEST_MESSAGE_SIZE);

    return 0;
}

DWORD WINAPI PipeReader(_In_ PVOID Param)
{
    HANDLE hPipe = (HANDLE)Param;
    CHAR outMsg[MAXBUFFERSIZE];

    DWORD cbRead = 0;
    BOOL Success = ReadFile(hPipe, outMsg, g_dwReadBufferSize, &cbRead, NULL);

    if (g_dwReadBufferSize == MINBUFFERSIZE)
        ok(!Success, "ReadFile() succeeded unexpectedly\n");
    else
        ok(Success, "ReadFile() failed, last error = 0x%lx\n", GetLastError());

    ok(cbRead != 0, "cbRead == 0\n");

    if (g_dwReadBufferSize == MINBUFFERSIZE)
        ok_hex(GetLastError(), ERROR_MORE_DATA);

    return 0;
}

VOID StartTestCORE17376(_In_ DWORD adReadBufferSize)
{
    HANDLE hPipeReader, hPipeWriter, hThreadReader, hThreadWriter;
    trace("adReadBufferSize = %lu - START\n", adReadBufferSize);

    g_dwReadBufferSize = adReadBufferSize;

    hPipeReader = CreateNamedPipeW(
        g_PipeName,
        PIPE_ACCESS_DUPLEX,
        PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE,
        1,
        MAXBUFFERSIZE,
        MAXBUFFERSIZE,
        0,
        NULL);
    ok(hPipeReader != INVALID_HANDLE_VALUE, "CreateNamedPipeW failed\n");

    if (hPipeReader == INVALID_HANDLE_VALUE)
        return;

    hThreadReader = CreateThread(NULL, 0, PipeReader, hPipeReader, 0, NULL);
    ok(hThreadReader != INVALID_HANDLE_VALUE, "CreateThread failed\n");

    hPipeWriter = CreateFileW(
        g_PipeName,
        GENERIC_READ | GENERIC_WRITE,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
        NULL,
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL,
        NULL);
    ok(hPipeWriter != INVALID_HANDLE_VALUE, "CreateFileW failed\n");

    if (hPipeWriter != INVALID_HANDLE_VALUE)
    {
        hThreadWriter = CreateThread(NULL, 0, PipeWriter, hPipeWriter, 0, NULL);
        ok(hThreadWriter != INVALID_HANDLE_VALUE, "CreateThread failed\n");

        if (hThreadWriter != INVALID_HANDLE_VALUE)
        {
            WaitForSingleObject(hThreadWriter, INFINITE);
            CloseHandle(hThreadWriter);
        }
        CloseHandle(hPipeWriter);
    }

    if (hThreadReader != INVALID_HANDLE_VALUE)
    {
        WaitForSingleObject(hThreadReader, INFINITE);
        CloseHandle(hThreadReader);
    }
    CloseHandle(hPipeReader);

    trace("adReadBufferSize = %lu - COMPLETED\n", adReadBufferSize);
}

static DWORD WINAPI BlockedReader(_In_ PVOID Param)
{
    CHAR Buffer[4];
    DWORD Read = 0;

    ok(ReadFile((HANDLE)Param, Buffer, sizeof(Buffer), &Read, NULL), "ReadFile failed, error %lu\n", GetLastError());
    return Read;
}

/* A child that inherits the end of a pipe its parent is reading can ask for its type at once.
 * Every C runtime does so at startup. */
static VOID Test_TypeWhileReading(VOID)
{
    SECURITY_ATTRIBUTES Inherit = { sizeof(Inherit), NULL, TRUE };
    STARTUPINFOA Startup = { sizeof(Startup) };
    PROCESS_INFORMATION Info;
    HANDLE Read, Write, Thread;
    CHAR Path[MAX_PATH], Command[MAX_PATH + 60];
    DWORD Wait, Code = 0, Written;

    if (!CreatePipe(&Read, &Write, &Inherit, 0))
    {
        ok(FALSE, "CreatePipe failed, error %lu\n", GetLastError());
        return;
    }
    Thread = CreateThread(NULL, 0, BlockedReader, Read, 0, NULL);
    Sleep(300);

    GetModuleFileNameA(NULL, Path, _countof(Path));
    sprintf(Command, "\"%s\" Pipes type %Iu", Path, (ULONG_PTR)Read);
    if (CreateProcessA(NULL, Command, NULL, NULL, TRUE, 0, NULL, NULL, &Startup, &Info))
    {
        Wait = WaitForSingleObject(Info.hProcess, 20000);
        ok(Wait == WAIT_OBJECT_0, "The child waits for its parent's read\n");
        ok(WaitForSingleObject(Thread, 0) == WAIT_TIMEOUT, "The read ended early\n");
        WriteFile(Write, "done", 4, &Written, NULL);
        WaitForSingleObject(Info.hProcess, 20000);
        GetExitCodeProcess(Info.hProcess, &Code);
        ok(Code == 100 + FILE_TYPE_PIPE, "Child returned %lu\n", Code);
        CloseHandle(Info.hProcess);
        CloseHandle(Info.hThread);
    }
    else
    {
        ok(FALSE, "CreateProcess failed, error %lu\n", GetLastError());
        WriteFile(Write, "done", 4, &Written, NULL);
    }
    WaitForSingleObject(Thread, 20000);
    GetExitCodeThread(Thread, &Code);
    ok(Code == 4, "Read %lu bytes\n", Code);
    CloseHandle(Thread);
    CloseHandle(Read);
    CloseHandle(Write);
}

START_TEST(Pipes)
{
    char **argv;

    if (winetest_get_mainargs(&argv) >= 4 && !strcmp(argv[2], "type"))
        ExitProcess(100 + GetFileType((HANDLE)(ULONG_PTR)_strtoui64(argv[3], NULL, 10)));

    Test_TypeWhileReading();
    StartTestCORE17376(MINBUFFERSIZE);
    StartTestCORE17376(MAXBUFFERSIZE);
}
