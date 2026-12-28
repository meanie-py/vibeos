/* waveprobe -- waveOut playback from a WoW64 (32-bit) process, against a native control.
 *
 * A 32-bit app's sound goes winmm -> wdmaud.drv (mmixer) -> ksuser, all 32-bit, straight to the
 * KS pin. Two structs on that path change shape with the pointer size: KSPIN_CONNECT
 * (KsCreatePin; the data format follows it at +64 from a 32-bit caller, +72 natively) and
 * KSSTREAM_HEADER (every waveOutWrite; 48 bytes against 56). ks and portcls read both in the
 * 64-bit layout unless they ask IoIs32bitProcess, so a 32-bit waveOutOpen built a pin from
 * the wrong bytes and every 32-bit waveOutWrite was refused.
 *
 * QEMU's AC97 (payload.yaml) with the `none` audio backend still runs its DMA at the stream's
 * rate, so a buffer completes only if it was really handed to the device. Each build opens the
 * default output, plays a quarter second of tone, waits for WHDR_DONE, and checks the play
 * position moved. Explorer runs the two StartUp builds one after another; each records its
 * failure count under HKCU\Software\vibeos-waveprobe and the second to finish judges both.
 * It then records an eighth of a second (waveIn), the direction whose stream headers are copied
 * back to the caller on completion. Last it resets a stream whose buffers are still waiting.
 * Verdict: "[WAVEPROBE] done VERDICT=PASS|FAIL". */
#include <windows.h>
#include <mmsystem.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
LONG NTAPI NtQuerySystemInformation(ULONG, PVOID, ULONG, PULONG);

#ifdef _WIN64
#define TAG "[WAVEPROBE:64] "
#define MINE L"native"
#define THEIRS L"wow64"
#else
#define TAG "[WAVEPROBE:32] "
#define MINE L"wow64"
#define THEIRS L"native"
#endif
#define SAY(...) DbgPrint(TAG __VA_ARGS__)
#define KEY L"Software\\vibeos-waveprobe"

/* Stereo 16-bit at AC97's native 48 kHz: ac97.sys's render pin takes only its configured channel
 * count (TestDataFormat), and mmixer opens the pin with the caller's format unconverted. */
#define RATE 48000
#define CHANNELS 2
#define SAMPLES (RATE / 4 * CHANNELS)

static LONG failures;
static short pcm[SAMPLES];

static void play(void)
{
    WAVEFORMATEX fmt;
    WAVEHDR hdr;
    HWAVEOUT h = NULL;
    MMTIME pos;
    HANDLE ev = CreateEventW(NULL, FALSE, FALSE, NULL);
    MMRESULT r;
    UINT n = waveOutGetNumDevs();
    DWORD t0, i;

    SAY("waveOutGetNumDevs = %u\n", n);
    if (n == 0) {
        SAY("FAIL no wave output device\n");
        failures++;
        return;
    }
    for (i = 0; i < SAMPLES; i++)
        pcm[i] = ((i / (CHANNELS * 50)) & 1) ? 6000 : -6000; /* 480 Hz square */
    ZeroMemory(&fmt, sizeof(fmt));
    fmt.wFormatTag = WAVE_FORMAT_PCM;
    fmt.nChannels = CHANNELS;
    fmt.nSamplesPerSec = RATE;
    fmt.wBitsPerSample = 16;
    fmt.nBlockAlign = 2 * CHANNELS;
    fmt.nAvgBytesPerSec = RATE * 2 * CHANNELS;

    r = waveOutOpen(&h, WAVE_MAPPER, &fmt, (DWORD_PTR)ev, 0, CALLBACK_EVENT);
    SAY("waveOutOpen = %u\n", r);
    if (r != MMSYSERR_NOERROR) {
        SAY("FAIL waveOutOpen\n");
        failures++;
        return;
    }
    WaitForSingleObject(ev, 1000); /* WOM_OPEN */
    ZeroMemory(&hdr, sizeof(hdr));
    hdr.lpData = (LPSTR)pcm;
    hdr.dwBufferLength = sizeof(pcm);
    r = waveOutPrepareHeader(h, &hdr, sizeof(hdr));
    if (r != MMSYSERR_NOERROR) {
        SAY("FAIL waveOutPrepareHeader = %u\n", r);
        failures++;
        waveOutClose(h);
        return;
    }
    t0 = GetTickCount();
    r = waveOutWrite(h, &hdr, sizeof(hdr));
    SAY("waveOutWrite = %u\n", r);
    if (r != MMSYSERR_NOERROR) {
        SAY("FAIL waveOutWrite\n");
        failures++;
    } else {
        while (!(hdr.dwFlags & WHDR_DONE) && GetTickCount() - t0 < 15000)
            WaitForSingleObject(ev, 500);
        if (!(hdr.dwFlags & WHDR_DONE)) {
            SAY("FAIL the buffer never completed (15 s)\n");
            failures++;
        } else {
            SAY("buffer done after %lu ms\n", GetTickCount() - t0);
        }
        pos.wType = TIME_BYTES;
        r = waveOutGetPosition(h, &pos, sizeof(pos));
        SAY("waveOutGetPosition = %u, %lu bytes of %lu\n", r, pos.u.cb, (DWORD)sizeof(pcm));
        if (r != MMSYSERR_NOERROR || pos.u.cb == 0) {
            SAY("FAIL the play position never moved\n");
            failures++;
        }
    }
    waveOutReset(h);
    waveOutUnprepareHeader(h, &hdr, sizeof(hdr));
    r = waveOutClose(h);
    if (r != MMSYSERR_NOERROR) {
        SAY("FAIL waveOutClose = %u\n", r);
        failures++;
    }
}

/* Capture: the KS_READ_STREAM direction, where the I/O manager copies the completed
 * KSSTREAM_HEADERs back into the caller's buffer. From a WoW64 process those headers must come
 * back 48 bytes wide with DataUsed where the 32-bit struct keeps it; wdmaud.drv reads DataUsed to
 * set dwBytesRecorded, so a wrong copy-back shows as a buffer that completes empty. */
static short cap[RATE / 8 * CHANNELS];

static void record(void)
{
    WAVEFORMATEX fmt;
    WAVEHDR hdr;
    HWAVEIN h = NULL;
    HANDLE ev = CreateEventW(NULL, FALSE, FALSE, NULL);
    MMRESULT r;
    UINT n = waveInGetNumDevs();
    DWORD t0;

    SAY("waveInGetNumDevs = %u\n", n);
    if (n == 0) {
        SAY("FAIL no wave input device\n");
        failures++;
        return;
    }
    ZeroMemory(&fmt, sizeof(fmt));
    fmt.wFormatTag = WAVE_FORMAT_PCM;
    fmt.nChannels = CHANNELS;
    fmt.nSamplesPerSec = RATE;
    fmt.wBitsPerSample = 16;
    fmt.nBlockAlign = 2 * CHANNELS;
    fmt.nAvgBytesPerSec = RATE * 2 * CHANNELS;
    r = waveInOpen(&h, WAVE_MAPPER, &fmt, (DWORD_PTR)ev, 0, CALLBACK_EVENT);
    SAY("waveInOpen = %u\n", r);
    if (r != MMSYSERR_NOERROR) {
        SAY("FAIL waveInOpen\n");
        failures++;
        return;
    }
    WaitForSingleObject(ev, 1000); /* WIM_OPEN */
    ZeroMemory(&hdr, sizeof(hdr));
    hdr.lpData = (LPSTR)cap;
    hdr.dwBufferLength = sizeof(cap);
    if ((r = waveInPrepareHeader(h, &hdr, sizeof(hdr))) != MMSYSERR_NOERROR ||
        (r = waveInAddBuffer(h, &hdr, sizeof(hdr))) != MMSYSERR_NOERROR) {
        SAY("FAIL waveInPrepareHeader/AddBuffer = %u\n", r);
        failures++;
        waveInClose(h);
        return;
    }
    t0 = GetTickCount();
    r = waveInStart(h);
    SAY("waveInStart = %u\n", r);
    if (r != MMSYSERR_NOERROR) {
        SAY("FAIL waveInStart\n");
        failures++;
    } else {
        while (!(hdr.dwFlags & WHDR_DONE) && GetTickCount() - t0 < 15000)
            WaitForSingleObject(ev, 500);
        SAY("capture buffer %s after %lu ms, dwBytesRecorded %lu of %lu\n",
            (hdr.dwFlags & WHDR_DONE) ? "done" : "NOT done", GetTickCount() - t0,
            hdr.dwBytesRecorded, hdr.dwBufferLength);
        if (!(hdr.dwFlags & WHDR_DONE) || hdr.dwBytesRecorded != hdr.dwBufferLength) {
            SAY("FAIL the capture buffer did not fill\n");
            failures++;
        }
    }
    waveInReset(h);
    waveInUnprepareHeader(h, &hdr, sizeof(hdr));
    if ((r = waveInClose(h)) != MMSYSERR_NOERROR) {
        SAY("FAIL waveInClose = %u\n", r);
        failures++;
    }
}

/* What portcls holds in the nonpaged pool: allocations with its tag that are not freed yet. The
 * 32-bit build gets no usable list and reports 0, so only the native one judges this. */
static LONG portcls_allocations(void)
{
    static struct { ULONG Tag, PagedAllocs, PagedFrees; SIZE_T PagedUsed; ULONG Allocs, Frees; SIZE_T Used; } *tag;
    static BYTE info[512 * 1024];
    ULONG i, got = 0;
    LONG st = NtQuerySystemInformation(22 /* SystemPoolTagInformation */, info, sizeof(info), &got);

    if (st) {
        SAY("FAIL reading the pool tags: %08lx\n", st);
        failures++;
        return 0;
    }
    tag = (void *)(info + sizeof(SIZE_T)); /* a ULONG count, then the aligned array */
    for (i = 0; i < *(ULONG *)info; i++)
        if (tag[i].Tag == 0x534C4350)
            return (LONG)(tag[i].Allocs - tag[i].Frees);
    return 0;
}

/* waveOutReset with `waiting` buffers in the queue: each comes back done. Returns how much
 * portcls's allocations grew, opening and closing included. */
#define RESETS 25
#define WAITING 6
static LONG reset_waiting(DWORD waiting)
{
    WAVEFORMATEX fmt = { WAVE_FORMAT_PCM, CHANNELS, RATE, RATE * 2 * CHANNELS, 2 * CHANNELS, 16, 0 };
    WAVEHDR hdr[WAITING];
    HWAVEOUT h = NULL;
    MMRESULT r = MMSYSERR_NOERROR;
    LONG before = 0, after;
    DWORD i, n, t0, undone = 0;

    for (n = 0; n <= RESETS && !undone && r == MMSYSERR_NOERROR; n++) {
        if (n == 1)
            before = portcls_allocations(); /* the first round fills whatever is kept */
        if ((r = waveOutOpen(&h, WAVE_MAPPER, &fmt, 0, 0, CALLBACK_NULL)) != MMSYSERR_NOERROR)
            break;
        ZeroMemory(hdr, sizeof(hdr));
        for (i = 0; i < waiting && r == MMSYSERR_NOERROR; i++) {
            hdr[i].lpData = (LPSTR)pcm;
            hdr[i].dwBufferLength = sizeof(pcm);
            if ((r = waveOutPrepareHeader(h, &hdr[i], sizeof(hdr[i]))) == MMSYSERR_NOERROR)
                r = waveOutWrite(h, &hdr[i], sizeof(hdr[i]));
        }
        Sleep(20);
        waveOutReset(h);
        for (i = 0; i < waiting; i++) {
            for (t0 = GetTickCount(); !(hdr[i].dwFlags & WHDR_DONE) && GetTickCount() - t0 < 5000;)
                Sleep(10);
            undone += !(hdr[i].dwFlags & WHDR_DONE);
            waveOutUnprepareHeader(h, &hdr[i], sizeof(hdr[i]));
        }
        if (waveOutClose(h) != MMSYSERR_NOERROR)
            undone++;
    }
    Sleep(500);
    after = portcls_allocations();
    SAY("reset with %lu buffers waiting: %lu rounds, result %u, %lu not done, portcls allocations %ld -> %ld\n",
        waiting, n, r, undone, before, after);
    if (r != MMSYSERR_NOERROR || undone) {
        SAY("FAIL waveOutReset with waiting buffers\n");
        failures++;
    }
    return after - before;
}

/* AudioSrv must still be running once the device is up. Its ServiceMain thread returns right
 * after reporting SERVICE_RUNNING (the dispatcher keeps the process), which the kernel's per-thread
 * exit trace shows as one "[EXIT-THR] image=audiosrv.exe"; that is not the service exiting. */
static void audiosrv_alive(void)
{
    SC_HANDLE scm = OpenSCManagerW(NULL, NULL, SC_MANAGER_CONNECT), svc = NULL;
    SERVICE_STATUS_PROCESS st;
    DWORD need = 0, code = 0;
    HANDLE proc;

    if (scm)
        svc = OpenServiceW(scm, L"AudioSrv", SERVICE_QUERY_STATUS);
    if (!svc || !QueryServiceStatusEx(svc, SC_STATUS_PROCESS_INFO, (BYTE *)&st, sizeof(st), &need)) {
        SAY("FAIL querying AudioSrv: %lu\n", GetLastError());
        failures++;
    } else {
        proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, st.dwProcessId);
        if (proc) {
            GetExitCodeProcess(proc, &code);
            CloseHandle(proc);
        }
        SAY("AudioSrv state=%lu pid=%lu process %s\n", st.dwCurrentState, st.dwProcessId,
            proc ? (code == STILL_ACTIVE ? "alive" : "exited") : "not found");
        if (st.dwCurrentState != SERVICE_RUNNING || !proc || code != STILL_ACTIVE) {
            SAY("FAIL AudioSrv is not running\n");
            failures++;
        }
    }
    if (svc)
        CloseServiceHandle(svc);
    if (scm)
        CloseServiceHandle(scm);
}

static void rendezvous(void)
{
    HKEY k;
    DWORD mine = (DWORD)failures, theirs = 0, sz = sizeof(theirs), type = 0;
    LONG r = RegCreateKeyExW(HKEY_CURRENT_USER, KEY, 0, NULL, 0, KEY_ALL_ACCESS, NULL, &k, NULL);
    if (r != ERROR_SUCCESS) {
        SAY("FAIL opening the rendezvous key: %ld\n", r);
        DbgPrint("[WAVEPROBE] done VERDICT=FAIL (no rendezvous)\n");
        return;
    }
    RegSetValueExW(k, MINE, 0, REG_DWORD, (const BYTE *)&mine, sizeof(mine));
    r = RegQueryValueExW(k, THEIRS, NULL, &type, (BYTE *)&theirs, &sz);
    RegCloseKey(k);
    if (r != ERROR_SUCCESS) {
        SAY("recorded %lu failures; the other build has not finished, it judges\n", mine);
        return;
    }
    DbgPrint("[WAVEPROBE] done VERDICT=%s wow64=%lu native=%lu\n", mine || theirs ? "FAIL" : "PASS",
#ifdef _WIN64
             theirs, mine
#else
             mine, theirs
#endif
    );
}

/* KSCATEGORY_RENDER interfaces PnP has registered. The StartUp launch runs as soon as the shell
 * is up, and PnP installs the AC97 card (ac97.inf, then portcls's filters and swenum's software
 * devices) after that, so the probe waits for a render filter to exist. */
static DWORD render_interfaces(void)
{
    HKEY k;
    DWORD n = 0;
    if (RegOpenKeyExW(HKEY_LOCAL_MACHINE,
                      L"SYSTEM\\CurrentControlSet\\Control\\DeviceClasses\\"
                      L"{65E8773E-8F56-11D0-A3B9-00A0C9223196}",
                      0, KEY_READ, &k) != ERROR_SUCCESS)
        return 0;
    RegQueryInfoKeyW(k, NULL, NULL, NULL, &n, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
    RegCloseKey(k);
    return n;
}

int main(void)
{
    WCHAR self[MAX_PATH], cmd[MAX_PATH + 16];
    STARTUPINFOW si;
    PROCESS_INFORMATION pi;
    DWORD t0 = GetTickCount(), n, rc = 1;

    /* The child does the playing: winmm enumerates wave drivers once, when it loads, so it must
     * load in a process that starts after the device exists. */
    if (wcsstr(GetCommandLineW(), L" --play")) {
        LONG grown;

        play();
        record();
        grown = reset_waiting(0);
        if (reset_waiting(WAITING) - grown >= RESETS) {
            SAY("FAIL cancelled buffers stay allocated\n");
            failures++;
        }
        return (int)failures;
    }
    SAY("start\n");
    while ((n = render_interfaces()) == 0 && GetTickCount() - t0 < 240000)
        Sleep(2000);
    SAY("%lu KSCATEGORY_RENDER interface(s) after %lu s\n", n, (GetTickCount() - t0) / 1000);
    Sleep(5000); /* sysaudio and the mixer graph follow the filter's arrival */
    GetModuleFileNameW(NULL, self, MAX_PATH);
    wsprintfW(cmd, L"\"%s\" --play", self);
    ZeroMemory(&si, sizeof(si));
    si.cb = sizeof(si);
    if (CreateProcessW(self, cmd, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi)) {
        WaitForSingleObject(pi.hProcess, 60000);
        GetExitCodeProcess(pi.hProcess, &rc);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    } else {
        SAY("FAIL CreateProcess for the playing child: %lu\n", GetLastError());
    }
    failures = (LONG)(rc ? 1 : 0);
    audiosrv_alive();
    rendezvous();
    return 0;
}
