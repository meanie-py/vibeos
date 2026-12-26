/* A mixer that one process has open hears of a change that another process makes: here both
 * have the sound card's one mixer. It gets the two messages Windows 11 sends for a change:
 * MM_MIXM_CONTROL_CHANGE with the control and MM_MIXM_LINE_CHANGE with its line. */
#include <stdio.h>
#include <windows.h>
#include <mmsystem.h>

static DWORD line, control;

static MMRESULT find(HMIXEROBJ mixer, DWORD flag, DWORD type)
{
    MIXERLINEA l = { sizeof(l) };
    MIXERCONTROLA c;
    MIXERLINECONTROLSA lc = { sizeof(lc) };
    MMRESULT r;

    l.dwComponentType = MIXERLINE_COMPONENTTYPE_DST_SPEAKERS;
    r = mixerGetLineInfoA(mixer, &l, flag | MIXER_GETLINEINFOF_COMPONENTTYPE);
    if (r) return r;
    line = lc.dwLineID = l.dwLineID;
    lc.dwControlType = type;
    lc.cControls = 1;
    lc.cbmxctrl = sizeof(c);
    lc.pamxctrl = &c;
    r = mixerGetLineControlsA(mixer, &lc, flag | MIXER_GETLINECONTROLSF_ONEBYTYPE);
    control = c.dwControlID;
    return r;
}

/* The other process: change the control and put it back. */
static int change(DWORD type)
{
    MIXERCONTROLDETAILS d = { sizeof(d) };
    DWORD old = 0, value;
    HMIXER mixer;
    MMRESULT r = mixerOpen(&mixer, 0, 0, 0, 0);

    if (!r) r = find((HMIXEROBJ)mixer, MIXER_OBJECTF_HMIXER, type);
    if (r) return r;
    d.dwControlID = control;
    d.cChannels = 1;
    d.cbDetails = sizeof(DWORD);
    d.paDetails = &old;
    r = mixerGetControlDetailsA((HMIXEROBJ)mixer, &d, MIXER_OBJECTF_HMIXER);
    value = type == MIXERCONTROL_CONTROLTYPE_MUTE ? !old : old > 0x8000 ? old - 0x2000 : old + 0x2000;
    d.paDetails = &value;
    if (!r) r = mixerSetControlDetails((HMIXEROBJ)mixer, &d, MIXER_OBJECTF_HMIXER);
    d.paDetails = &old;
    if (!r) r = mixerSetControlDetails((HMIXEROBJ)mixer, &d, MIXER_OBJECTF_HMIXER);
    mixerClose(mixer);
    return r;
}

static void other(const char *what, const char *step, HMIXER mixer)
{
    char self[MAX_PATH], command[MAX_PATH + 20];
    STARTUPINFOA si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    DWORD code = 99, end;
    int controls = 0, lines = 0, stray = 0;
    MSG m;

    GetModuleFileNameA(NULL, self, MAX_PATH);
    sprintf(command, "\"%s\" %s", self, what);
    if (!CreateProcessA(NULL, command, NULL, NULL, FALSE, 0, NULL, NULL, &si, &pi))
    {
        printf("%s: no process, %lu\n", what, GetLastError());
        return;
    }
    WaitForSingleObject(pi.hProcess, 60000);
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    for (end = GetTickCount() + 2000; (int)(end - GetTickCount()) > 0; Sleep(20))
        while (PeekMessageA(&m, NULL, 0, 0, PM_REMOVE))
        {
            if (m.message != MM_MIXM_CONTROL_CHANGE && m.message != MM_MIXM_LINE_CHANGE) continue;
            if ((HMIXER)m.wParam != mixer) stray++;
            else if (m.message == MM_MIXM_CONTROL_CHANGE && m.lParam == control) controls++;
            else if (m.message == MM_MIXM_LINE_CHANGE && m.lParam == line) lines++;
        }
    printf("%s, %s: set=%lu control=%s line=%s stray=%d\n", what, step, code,
           controls ? "told" : "silent", lines ? "told" : "silent", stray);
}

int main(int argc, char **argv)
{
    HWND window;
    HMIXER mixer;
    int i;

    if (argc > 1)
        return change(argv[1][0] == 'm' ? MIXERCONTROL_CONTROLTYPE_MUTE : MIXERCONTROL_CONTROLTYPE_VOLUME);
    for (i = 0; i < 60 && !mixerGetNumDevs(); i++) Sleep(1000);
    window = CreateWindowA("STATIC", "mixnote", 0, 0, 0, 9, 9, NULL, NULL, NULL, NULL);
    for (i = 0; i < 2; i++)
    {
        MMRESULT r = mixerOpen(&mixer, 0, (DWORD_PTR)window, 0, CALLBACK_WINDOW);
        printf("open=%u\n", r);
        if (r) break;
        find((HMIXEROBJ)mixer, MIXER_OBJECTF_HMIXER, MIXERCONTROL_CONTROLTYPE_MUTE);
        other("mute", "open", mixer);
        find((HMIXEROBJ)mixer, MIXER_OBJECTF_HMIXER, MIXERCONTROL_CONTROLTYPE_VOLUME);
        other("volume", "open", mixer);
        printf("close=%u\n", mixerClose(mixer));
        other("volume", "closed", mixer);
    }
    puts("probe done");
    return 0;
}
