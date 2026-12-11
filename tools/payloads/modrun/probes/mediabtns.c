/* modrun probe: explorer's volume keys (base/shell/explorer/mediabtns.cpp, CMultimediaBackend
 * -> explorer-rust mediabtns.rs, wired into taskswnd's HandleAppCommand).
 *
 * One source, two builds:
 * - As mediabtns_probe.exe (plain mingw, build.sh), it drives the shipped path. Each key is
 *   the shell hook's last hop into the running explorer: SendMessage(MSTaskSwWClass,
 *   RegisterWindowMessage("SHELLHOOK"), HSHELL_APPCOMMAND, MAKELPARAM(0, cmd)). SendMessage
 *   is synchronous, so the mixer has changed when it returns.
 * - As mediabtns_c.exe (cmake, -DMEDIABTNS_ORACLE, linked with upstream's unmodified
 *   mediabtns.cpp), each key calls the C class itself, as upstream's taskswnd does.
 *
 * Both builds set the same starting state through winmm, apply the same keys, and print the
 * master speaker Mute and per-channel Volume after each one. So the outputs must match byte
 * for byte, except where the Rust deliberately does better than the C (the suite names those).
 *
 * argv[1]: the starting volume as a list of per-mille values, one per channel and repeated
 *          for missing channels ("500" or "500,250"), optionally followed by "m" for muted.
 * argv[2..]: keys, each one of up/down/mute. */
#include <windows.h>
#include <mmsystem.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifndef HSHELL_APPCOMMAND
#define HSHELL_APPCOMMAND 12
#endif
#define CMD_MUTE 8
#define CMD_DOWN 9
#define CMD_UP 10

typedef MMRESULT(WINAPI *OPEN)(LPHMIXER, UINT, DWORD_PTR, DWORD_PTR, DWORD);
typedef MMRESULT(WINAPI *LINE)(HMIXEROBJ, LPMIXERLINEW, DWORD);
typedef MMRESULT(WINAPI *CTRLS)(HMIXEROBJ, LPMIXERLINECONTROLSW, DWORD);
typedef MMRESULT(WINAPI *DETAILS)(HMIXEROBJ, LPMIXERCONTROLDETAILS, DWORD);
typedef UINT(WINAPI *NUMDEVS)(void);

static OPEN pOpen;
static LINE pLine;
static CTRLS pCtrls;
static DETAILS pGet, pSet;
static HMIXER mixer;
static DWORD channels, vmin, vmax, mute_id, vol_id;
static int have_mute;

#ifdef MEDIABTNS_ORACLE
/* mediabtns_oracle.cpp: the C++ class behind three C entry points. */
void mb_create(void);
int mb_mute(void);
int mb_adjust(unsigned cmd);
#else
static HWND task_switch;

static BOOL CALLBACK find_task_switch(HWND hwnd, LPARAM unused)
{
    WCHAR cls[64];
    (void)unused;
    if (GetClassNameW(hwnd, cls, 64) && !wcscmp(cls, L"MSTaskSwWClass")) {
        task_switch = hwnd;
        return FALSE;
    }
    return TRUE;
}
#endif

static int setup(void)
{
    HMODULE winmm = LoadLibraryW(L"winmm.dll");
    MIXERLINEW line;
    MIXERCONTROLW ctrl;
    MIXERLINECONTROLSW lc;
    MMRESULT r;

    if (!winmm) {
        printf("no winmm\n");
        return 0;
    }
    pOpen = (OPEN)GetProcAddress(winmm, "mixerOpen");
    pLine = (LINE)GetProcAddress(winmm, "mixerGetLineInfoW");
    pCtrls = (CTRLS)GetProcAddress(winmm, "mixerGetLineControlsW");
    pGet = (DETAILS)GetProcAddress(winmm, "mixerGetControlDetailsW");
    pSet = (DETAILS)GetProcAddress(winmm, "mixerSetControlDetails");
    if (!((NUMDEVS)GetProcAddress(winmm, "waveOutGetNumDevs"))()) {
        printf("no wave device\n");
        return 0;
    }
    printf("device present\n");

    /* The guest has one wave device, so mixer 0 is the one the backend picks. */
    r = pOpen(&mixer, 0, 0, 0, MIXER_OBJECTF_MIXER);
    if (r) {
        printf("mixerOpen %u\n", r);
        return 0;
    }
    memset(&line, 0, sizeof(line));
    line.cbStruct = sizeof(line);
    line.dwComponentType = MIXERLINE_COMPONENTTYPE_DST_SPEAKERS;
    r = pLine((HMIXEROBJ)mixer, &line, MIXER_OBJECTF_HMIXER | MIXER_GETLINEINFOF_COMPONENTTYPE);
    if (r) {
        printf("speakers line %u\n", r);
        return 0;
    }
    channels = line.cChannels;

    memset(&lc, 0, sizeof(lc));
    lc.cbStruct = sizeof(lc);
    lc.dwLineID = line.dwLineID;
    lc.cControls = 1;
    lc.cbmxctrl = sizeof(ctrl);
    lc.pamxctrl = &ctrl;
    lc.dwControlType = MIXERCONTROL_CONTROLTYPE_MUTE;
    r = pCtrls((HMIXEROBJ)mixer, &lc, MIXER_OBJECTF_HMIXER | MIXER_GETLINECONTROLSF_ONEBYTYPE);
    have_mute = !r;
    mute_id = ctrl.dwControlID;
    printf("mute control %s\n", have_mute ? "present" : "absent");

    lc.dwControlType = MIXERCONTROL_CONTROLTYPE_VOLUME;
    r = pCtrls((HMIXEROBJ)mixer, &lc, MIXER_OBJECTF_HMIXER | MIXER_GETLINECONTROLSF_ONEBYTYPE);
    if (r) {
        printf("volume control absent %u\n", r);
        return 0;
    }
    vol_id = ctrl.dwControlID;
    vmin = ctrl.Bounds.dwMinimum;
    vmax = ctrl.Bounds.dwMaximum;
    printf("volume control present: channels=%lu range=%lu-%lu\n", channels, vmin, vmax);
    return channels > 0 && channels <= 16;
}

static MMRESULT details(DETAILS f, DWORD id, DWORD n, void *values)
{
    MIXERCONTROLDETAILS d;
    memset(&d, 0, sizeof(d));
    d.cbStruct = sizeof(d);
    d.dwControlID = id;
    d.cChannels = n;
    d.cbDetails = sizeof(DWORD);
    d.paDetails = values;
    return f((HMIXEROBJ)mixer, &d, MIXER_OBJECTF_HMIXER | MIXER_GETCONTROLDETAILSF_VALUE);
}

static void show(const char *after)
{
    DWORD v[16], m = 0;
    DWORD i;
    MMRESULT r = details(pGet, vol_id, channels, v);
    printf("%-5s mute=", after);
    if (!have_mute)
        printf("-");
    else if (details(pGet, mute_id, 1, &m))
        printf("?");
    else
        printf("%lu", m);
    if (r) {
        printf(" volume read %u\n", r);
        return;
    }
    printf(" vol=");
    for (i = 0; i < channels; i++)
        printf("%s%lu", i ? "," : "", v[i]);
    printf("\n");
}

/* "500,250m": per-mille of the range per channel (the last repeats), "m" = muted. */
static void start(const char *spec)
{
    DWORD v[16], i, m = strchr(spec, 'm') != NULL;
    const char *p = spec;
    unsigned long permille = 0;
    for (i = 0; i < channels; i++) {
        if (*p && *p != 'm') {
            permille = strtoul(p, (char **)&p, 10);
            if (*p == ',')
                p++;
        }
        v[i] = vmin + (DWORD)((unsigned long long)(vmax - vmin) * permille / 1000);
    }
    if (details(pSet, vol_id, channels, v))
        printf("start: volume set failed\n");
    if (have_mute && details(pSet, mute_id, 1, &m))
        printf("start: mute set failed\n");
    show("start");
}

static void key(const char *name)
{
    unsigned cmd = !strcmp(name, "up") ? CMD_UP : !strcmp(name, "down") ? CMD_DOWN : CMD_MUTE;
#ifdef MEDIABTNS_ORACLE
    if (cmd == CMD_MUTE)
        mb_mute();
    else
        mb_adjust(cmd);
#else
    static UINT shellhook;
    if (!shellhook)
        shellhook = RegisterWindowMessageW(L"SHELLHOOK");
    SendMessageW(task_switch, shellhook, HSHELL_APPCOMMAND, MAKELPARAM(0, cmd));
#endif
    show(name);
}

int main(int argc, char **argv)
{
    int i;
    if (!setup()) {
        printf("probe done\n");
        return 0;
    }
#ifdef MEDIABTNS_ORACLE
    mb_create();
#else
    EnumChildWindows(FindWindowW(L"Shell_TrayWnd", NULL), find_task_switch, 0);
    if (!task_switch) {
        printf("no MSTaskSwWClass window\n");
        return 1;
    }
#endif
    start(argc > 1 ? argv[1] : "500");
    for (i = 2; i < argc; i++)
        key(argv[i]);
    printf("probe done\n");
    return 0;
}
