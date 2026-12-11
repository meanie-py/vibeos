/* modrun probe: mciavi32 (dll/win32/mciavi32 -> mciavi32-rust), shipping Rust against the
 * pre-flip C. mciavi32 has no Wine suite, so this is its only grade.
 *
 * Staged twice: as mciavi32_c.exe it drives mciavi32_c.dll (the C oracle) from its own
 * directory, as mciavi32_probe.exe the system mciavi32.dll. An MCI driver is only reachable
 * through winmm (DriverProc's device data lives in winmm's device table), so the probe
 * registers one device type (pointing at the DLL under test) under HKLM\...\Windows NT\CurrentVersion\MCI -- winmm's
 * DRIVER_GetLibName reads it and LoadLibrary takes the path -- and sends string commands
 * to an AVI it writes to the first writable of %TEMP%, C:\, %USERPROFILE%: 4x4 24-bit
 * BI_RGB, 3 frames at 10 fps, with an idx1 index.
 * Only the command, its error code and its returned string are printed, so the two runs
 * diff byte for byte.
 *
 * Aimed at what the port changed by hand: MAKEMCIRESOURCE packing (DWORD_PTR in STATUS,
 * DWORD in GETDEVCAPS), the frame/ms time-format conversion (the `(delta / 1000.0) as
 * DWORD` cast), the RIFF/idx1 parse (TWOCC/LOWORD stream-id compares), and the info/where/
 * put/window paths.
 */
#include <windows.h>
#include <stdio.h>

/* vfw.h values, defined here so the probe links nothing but winmm (by GetProcAddress). */
#define AVIF_HASINDEX 0x00000010
#define AVIIF_KEYFRAME 0x00000010

typedef MCIERROR(WINAPI *SENDSTRING)(LPCWSTR, LPWSTR, UINT, HWND);
static SENDSTRING send_string;

static void put32(BYTE **p, DWORD v) { memcpy(*p, &v, 4); *p += 4; }
static void put4cc(BYTE **p, const char *s) { memcpy(*p, s, 4); *p += 4; }

/* RIFF('AVI ' LIST('hdrl' avih LIST('strl' strh strf)) LIST('movi' 00db*3) idx1) */
static BOOL write_avi(const WCHAR *path)
{
    enum { W = 4, H = 4, FRAMES = 3, ROW = W * 3, IMG = ROW * H };
    static BYTE buf[4096];
    BYTE *p = buf, *riff_size, *hdrl_size, *strl_size, *movi_size, *movi_start;
    DWORD offsets[FRAMES], i, written;
    HANDLE f;

    put4cc(&p, "RIFF"); riff_size = p; put32(&p, 0); put4cc(&p, "AVI ");
    put4cc(&p, "LIST"); hdrl_size = p; put32(&p, 0); put4cc(&p, "hdrl");
    /* MainAVIHeader */
    put4cc(&p, "avih"); put32(&p, 56);
    put32(&p, 100000);          /* dwMicroSecPerFrame: 10 fps */
    put32(&p, IMG * 10);        /* dwMaxBytesPerSec */
    put32(&p, 0);               /* dwPaddingGranularity */
    put32(&p, AVIF_HASINDEX);   /* dwFlags */
    put32(&p, FRAMES);          /* dwTotalFrames */
    put32(&p, 0);               /* dwInitialFrames */
    put32(&p, 1);               /* dwStreams */
    put32(&p, IMG + 8);         /* dwSuggestedBufferSize */
    put32(&p, W); put32(&p, H);
    put32(&p, 0); put32(&p, 0); put32(&p, 0); put32(&p, 0);
    put4cc(&p, "LIST"); strl_size = p; put32(&p, 0); put4cc(&p, "strl");
    /* AVIStreamHeader */
    put4cc(&p, "strh"); put32(&p, 56);
    put4cc(&p, "vids"); put4cc(&p, "DIB ");
    put32(&p, 0);               /* dwFlags */
    put32(&p, 0);               /* wPriority, wLanguage */
    put32(&p, 0);               /* dwInitialFrames */
    put32(&p, 1); put32(&p, 10);/* dwScale, dwRate: 10 fps */
    put32(&p, 0);               /* dwStart */
    put32(&p, FRAMES);          /* dwLength */
    put32(&p, IMG);             /* dwSuggestedBufferSize */
    put32(&p, (DWORD)-1);       /* dwQuality */
    put32(&p, 0);               /* dwSampleSize */
    put32(&p, 0); put32(&p, (H << 16) | W); /* rcFrame (shorts) */
    /* BITMAPINFOHEADER */
    put4cc(&p, "strf"); put32(&p, 40);
    put32(&p, 40); put32(&p, W); put32(&p, H);
    put32(&p, (24 << 16) | 1);  /* biPlanes = 1, biBitCount = 24 */
    put32(&p, BI_RGB); put32(&p, IMG);
    put32(&p, 0); put32(&p, 0); put32(&p, 0); put32(&p, 0);
    *(DWORD *)strl_size = (DWORD)(p - strl_size - 4);
    *(DWORD *)hdrl_size = (DWORD)(p - hdrl_size - 4);

    put4cc(&p, "LIST"); movi_size = p; put32(&p, 0); movi_start = p; put4cc(&p, "movi");
    for (i = 0; i < FRAMES; i++)
    {
        offsets[i] = (DWORD)(p - movi_start);
        put4cc(&p, "00db"); put32(&p, IMG);
        memset(p, 0x40 * (i + 1), IMG); p += IMG;
    }
    *(DWORD *)movi_size = (DWORD)(p - movi_size - 4);

    put4cc(&p, "idx1"); put32(&p, FRAMES * 16);
    for (i = 0; i < FRAMES; i++)
    {
        put4cc(&p, "00db"); put32(&p, AVIIF_KEYFRAME); put32(&p, offsets[i]); put32(&p, IMG);
    }
    *(DWORD *)riff_size = (DWORD)(p - riff_size - 4);

    f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, 0, NULL);
    if (f == INVALID_HANDLE_VALUE) return FALSE;
    WriteFile(f, buf, (DWORD)(p - buf), &written, NULL);
    CloseHandle(f);
    return written == (DWORD)(p - buf);
}

static void cmd(const WCHAR *c)
{
    WCHAR ret[256];
    MCIERROR err;
    ret[0] = 0;
    err = send_string(c, ret, ARRAYSIZE(ret), NULL);
    {
        /* Narrow output: the probes link msvcrt-os, which has no __stdio_common wide printf. */
        char a[256], b[256];
        WideCharToMultiByte(CP_ACP, 0, c, -1, a, sizeof(a), NULL, NULL);
        WideCharToMultiByte(CP_ACP, 0, ret, -1, b, sizeof(b), NULL, NULL);
        printf("%s -> %lu '%s'\n", a, (unsigned long)err, b);
    }
}

int main(void)
{
    WCHAR dir[MAX_PATH], tmp[MAX_PATH], exe[MAX_PATH], lib[MAX_PATH], avi[MAX_PATH], line[MAX_PATH + 64], *slash;
    const WCHAR *type;
    BOOL is_c;
    HKEY key;
    HMODULE winmm;
    LONG r;

    GetModuleFileNameW(NULL, exe, MAX_PATH);
    lstrcpyW(dir, exe);
    slash = wcsrchr(dir, L'\\');
    if (slash) *slash = 0;
    is_c = wcsstr(exe, L"_c.exe") != NULL;
    /* One device type for both variants: the command text is echoed, so it must not differ.
     * Each run writes the value before its first open, so the other run's never serves it. */
    type = L"probeavi";
    if (is_c)
        wsprintfW(lib, L"%ls\\mciavi32_c.dll", dir);
    else
        lstrcpyW(lib, L"mciavi32.dll");
    r = RegCreateKeyExW(HKEY_LOCAL_MACHINE, L"Software\\Microsoft\\Windows NT\\CurrentVersion\\MCI",
                        0, NULL, 0, KEY_SET_VALUE, NULL, &key, NULL);
    if (r == ERROR_SUCCESS)
    {
        r = RegSetValueExW(key, type, 0, REG_SZ, (const BYTE *)lib, (lstrlenW(lib) + 1) * sizeof(WCHAR));
        RegCloseKey(key);
    }
    printf("register %ld\n", r);

    winmm = LoadLibraryW(L"winmm.dll");
    send_string = winmm ? (SENDSTRING)GetProcAddress(winmm, "mciSendStringW") : NULL;
    if (!send_string)
    {
        printf("no mciSendStringW\n");
        return 1;
    }
    /* The first writable of %TEMP%, C:\, %USERPROFILE% (zipfldr's probe does the same): the
     * exe's directory and, under modrun, %TEMP% too are on the read-only boot medium. Both
     * variants run in one boot, so they pick the same directory and echo the same paths. */
    {
        WCHAR cands[3][MAX_PATH];
        int k, ok = 0;
        GetTempPathW(MAX_PATH, cands[0]);
        lstrcpyW(cands[1], L"C:\\");
        if (!GetEnvironmentVariableW(L"USERPROFILE", cands[2], MAX_PATH - 1)) cands[2][0] = 0;
        else if (cands[2][lstrlenW(cands[2]) - 1] != L'\\') lstrcatW(cands[2], L"\\");
        for (k = 0; k < 3 && !ok; k++)
        {
            if (!cands[k][0]) continue;
            lstrcpyW(tmp, cands[k]);
            wsprintfW(avi, L"%lsprobe.avi", tmp);
            ok = write_avi(avi);
        }
        printf("write avi %d\n", ok);
    }

    /* A file that is not there: the error path. */
    wsprintfW(line, L"open %lsmissing.avi type %ls alias m", tmp, type);
    cmd(line);
    wsprintfW(line, L"open %lsprobe.avi type %ls alias v style popup", tmp, type);
    cmd(line);
    cmd(L"window v state hide");
    cmd(L"status v mode");
    cmd(L"status v ready");
    cmd(L"status v length");
    cmd(L"status v position");
    cmd(L"status v time format");
    cmd(L"status v frame rate");
    cmd(L"status v number of tracks");
    cmd(L"status v media present");
    cmd(L"status v window visible");
    cmd(L"status v speed");
    cmd(L"status v audio");
    cmd(L"status v video");
    cmd(L"status v bitsperpel");
    cmd(L"status v nominal frame rate");
    cmd(L"status v stretch");
    cmd(L"capability v can play");
    cmd(L"capability v can record");
    cmd(L"capability v can save");
    cmd(L"capability v can eject");
    cmd(L"capability v can stretch");
    cmd(L"capability v can reverse");
    cmd(L"capability v can freeze");
    cmd(L"capability v has audio");
    cmd(L"capability v has video");
    cmd(L"capability v uses files");
    cmd(L"capability v compound device");
    cmd(L"capability v device type");
    cmd(L"capability v fast play rate");
    cmd(L"capability v normal play rate");
    cmd(L"capability v slow play rate");
    cmd(L"capability v windows");
    cmd(L"info v product");
    cmd(L"info v version");
    cmd(L"info v window text");
    cmd(L"where v source");
    cmd(L"where v destination");
    cmd(L"put v destination at 0 0 2 2");
    cmd(L"where v destination");
    cmd(L"put v source at 1 1 2 2");
    cmd(L"where v source");
    /* Time formats: frames, then milliseconds (the delta / 1000.0 conversion). */
    cmd(L"set v time format frames");
    cmd(L"seek v to 2");
    cmd(L"status v position");
    cmd(L"set v time format ms");
    cmd(L"status v length");
    cmd(L"status v position");
    cmd(L"seek v to 100");
    cmd(L"status v position");
    cmd(L"seek v to start");
    cmd(L"status v position");
    cmd(L"seek v to end");
    cmd(L"status v position");
    cmd(L"set v time format bytes");
    cmd(L"set v time format frames");
    cmd(L"step v by 1");
    cmd(L"status v position");
    cmd(L"seek v to 0");
    cmd(L"play v wait");
    cmd(L"status v mode");
    cmd(L"status v position");
    cmd(L"seek v to 5");
    cmd(L"set v speed 500");
    cmd(L"status v speed");
    cmd(L"set v audio all off");
    cmd(L"close v");
    cmd(L"status v mode");
    printf("probe done\n");
    return 0;
}
