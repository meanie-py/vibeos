/* setupdone.h — wait until the live CD's setup is finished. Shared by the payloads that need it.
 *
 * On the live CD, setup runs beside the shell: it installs devices (its "Please wait..." box is
 * topmost) and registers COM classes, while the programs in the Startup folder already run. Don't
 * look for the box instead: it may not have opened yet (fontsel took "no box" for "finished").
 * syssetup sets HKLM\SYSTEM\Setup\VibeosRegistrationDone at the end.
 *
 * It returns at once only on a system that is known to be installed. The caller must fail on -1:
 * a setup that hangs isn't a pass. SYSTEM isn't redirected for a 32-bit program. */
#ifndef PAYLOAD_SETUPDONE_H
#define PAYLOAD_SETUPDONE_H
#include <windows.h>

static BOOL setup_value(const char *name, DWORD *value)
{
    DWORD cb = sizeof *value;
    return RegGetValueA(HKEY_LOCAL_MACHINE, "SYSTEM\\Setup", name, RRF_RT_REG_DWORD, NULL, value, &cb) == ERROR_SUCCESS;
}

/* The milliseconds it waited, or -1: setup didn't finish within `limit` ms, or this is neither a
 * live CD nor an installed system. */
static long wait_for_setup(DWORD limit)
{
    DWORD value, t0 = GetTickCount();
    HKEY live;
    /* The kernel creates this key, volatile, when it boots with /MININT (ex-rust init.rs). */
    if (RegOpenKeyExA(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Control\\MiniNT", 0, KEY_QUERY_VALUE, &live)
        != ERROR_SUCCESS)
        /* Setup clears it at the end of an installation (syssetup's SetInstallationCompleted), as
         * Windows does; until then it is 1. */
        return setup_value("SystemSetupInProgress", &value) && !value ? 0 : -1;
    RegCloseKey(live);
    while (!setup_value("VibeosRegistrationDone", &value) || !value) {
        if (GetTickCount() - t0 > limit)
            return -1;
        Sleep(500);
    }
    return (long)(GetTickCount() - t0);
}
#endif
