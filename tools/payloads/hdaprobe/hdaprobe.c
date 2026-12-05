/* hdaprobe — hdaudbus.sys end to end, from user mode.
 *
 * No default QEMU config has an HD Audio controller, so a plain boot never loads hdaudbus.
 * payload.yaml adds QEMU's intel-hda (PCI 8086:2668) with an hda-duplex codec, and then the
 * only way an HDAUDIO\ device exists at all is that the Rust bus driver
 *   1. started on the controller (HDA_FDOStartDevice: resources, MMIO map, interrupt),
 *   2. reset the link and found the codec (HDA_ResetController, HDA_InitCodec over CORB/RIRB),
 *   3. reported it as a child (HDA_FDOQueryBusRelations) and answered its ID queries
 *      (HDA_PDOQueryId).
 * Step 3's IDs are checked, not just found: SUBSYS is VEN<<16|DEV. A translation that
 * shifted the 16-bit VendorId in its own width wrote SUBSYS_0000dddd.
 * Verdict: "[HDAPROBE] done VERDICT=PASS|FAIL". */
#include <windows.h>
#include <stdio.h>
#include <string.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[HDAPROBE] " __VA_ARGS__)

/* Every HDAUDIO\ device key PnP has recorded; 1 when one carries consistent IDs. */
static int check(int *seen)
{
    HKEY root;
    char name[256];
    DWORD i, len;
    int good = 0;
    *seen = 0;
    if (RegOpenKeyExA(HKEY_LOCAL_MACHINE, "SYSTEM\\CurrentControlSet\\Enum\\HDAUDIO", 0,
                      KEY_READ, &root) != ERROR_SUCCESS)
        return 0;
    for (i = 0;; i++) {
        unsigned func, ven, dev, subsys;
        len = sizeof(name);
        if (RegEnumKeyExA(root, i, name, &len, NULL, NULL, NULL, NULL) != ERROR_SUCCESS)
            break;
        (*seen)++;
        if (sscanf(name, "FUNC_%x&VEN_%x&DEV_%x&SUBSYS_%x", &func, &ven, &dev, &subsys) != 4) {
            SAY("device %s: not FUNC_&VEN_&DEV_&SUBSYS_ form\n", name);
            continue;
        }
        if (subsys != ((ven << 16) | dev)) {
            SAY("FAIL device %s: SUBSYS %08X is not VEN<<16|DEV %08X\n", name, subsys,
                (ven << 16) | dev);
            continue;
        }
        if (ven == 0 || ven == 0xFFFF) {
            SAY("FAIL device %s: vendor %04X is not a codec's\n", name, ven);
            continue;
        }
        SAY("device %s: func %02X vendor %04X device %04X subsys %08X OK\n", name, func, ven,
            dev, subsys);
        good = 1;
    }
    RegCloseKey(root);
    return good;
}

int main(void)
{
    int seen = 0, t;
    SAY("start\n");
    /* The controller is installed after the desktop (newdev), and the codec after it. */
    for (t = 0; t < 240; t += 2) {
        if (check(&seen)) {
            SAY("done VERDICT=PASS (%d HDAUDIO device key(s), after %ds)\n", seen, t);
            return 0;
        }
        Sleep(2000);
    }
    SAY("FAIL no HDAUDIO device with consistent IDs after 240s (%d key(s) seen)\n", seen);
    SAY("done VERDICT=FAIL\n");
    return 1;
}
