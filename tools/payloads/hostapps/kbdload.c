/* kbdload — LoadKeyboardLayout for the layouts upstream 3d4a8069433's loader changed: US, the
 * two multi-table layouts (kbdjpn/kbdkor, whose KbdLayerMultiDescriptor / KbdLayerRealDllFile
 * pick the real table), Albanian (kbdal.dll, refused by the new loader: WCH_DEAD with no
 * dead-key table) and German. For each it prints whether the load succeeded and which
 * physical key types a few characters, which tells US-101 tables from Japanese-106 ones
 * ('@' is Shift+2 on 101 and an unshifted OEM key on 106). Windows 11's answers go in
 * kbdload.win11.txt.
 * Expected differences from the reference: 00000411 follows i8042prt\Parameters "LayerDriver
 * JPN", which is kbd101.dll on the US-keyboard host the reference came from and kbd106.dll
 * in our hivesys.inf, so the guest types '@' unshifted. 0000041C fails until kbdal gets its
 * dead-key table (roadmap).
 * A layout the session did not already have is unloaded again, so running this on a real
 * desktop leaves its input switcher as it was.
 *   kbdload.exe
 */
#include <windows.h>
#include <stdio.h>

static HKL before[64];
static int nbefore;

static int was_loaded(HKL hkl)
{
    int i;
    for (i = 0; i < nbefore; i++)
        if (before[i] == hkl)
            return 1;
    return 0;
}

static void probe(const wchar_t *klid)
{
    static const wchar_t chars[] = L"@:^_\\[";
    HKL hkl;
    DWORD err;
    int i;

    SetLastError(0xdeadbeef);
    hkl = LoadKeyboardLayoutW(klid, KLF_NOTELLSHELL);
    err = GetLastError();
    printf("%ls load: %s", klid, hkl ? "ok" : "FAILED");
    if (!hkl) {
        printf(" err=%lu\n", err);
        return;
    }
    printf(" lang=%04x\n", (unsigned)(LOWORD((ULONG_PTR)hkl)));
    printf("%ls keys:", klid);
    for (i = 0; chars[i]; i++) {
        SHORT vk = VkKeyScanExW(chars[i], hkl);
        printf(" '%lc'=%04x", chars[i], (unsigned)(USHORT)vk);
    }
    printf(" sc(VK_OEM_3)=%02x\n", MapVirtualKeyExW(VK_OEM_3, MAPVK_VK_TO_VSC, hkl));
    if (!was_loaded(hkl))
        UnloadKeyboardLayout(hkl);
}

int main(void)
{
    static const wchar_t *klids[] = { L"00000409", L"00000411", L"00000412", L"0000041C", L"00000407" };
    unsigned i;
    /* Unbuffered, so a crash part-way through still shows how far it got. */
    setvbuf(stdout, NULL, _IONBF, 0);
    nbefore = GetKeyboardLayoutList(64, before);
    for (i = 0; i < sizeof(klids) / sizeof(klids[0]); i++)
        probe(klids[i]);
    return 0;
}
