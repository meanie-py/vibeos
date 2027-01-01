/* usbrefuse: a USB transfer the controller driver refuses must be sent again, or end with an
 * error the disk driver can recover from, with no other traffic on the bus.
 *
 * usbport's test switch (tripwire USBPORT_REFUSE=<hex ms>, usbport-rust/src/retry.rs) refuses
 * every fourth bulk transfer of READ_BYTES for that long. This program reads that size, one read
 * at a time with pauses between, from the disk payload.yaml adds, which nothing else uses and which
 * it knows by its size. Under 5 s of refusal the transfer is sent late; over that it fails and the disk driver
 * has to repeat the request. Either way every read must succeed, and the disk must go on.
 *
 * That disk reads as zeros, so CHECKED reads of the other USB disks follow, where they hold data, each
 * compared with a read of a size the switch leaves alone: an answer that arrives one request too
 * late has the right length and the wrong bytes.
 *
 * Last, one write the disk cuts short: 1024 bytes sent with a command for 512. The disk answers
 * "passed" and reports 512 bytes left over, and usbstor logs one line, "[USBSTOR] device ... with
 * 512 bytes not processed". Only on payload.yaml's own disk.
 *
 * Between the two, every running USB controller is asked to go, as Device Manager's Disable does. usbport
 * can't stop one, so each must refuse and keep running: the second part's reads go through one of them.
 * payload.yaml adds a controller without a disk, where nobody else can have refused.
 *
 * PASS: all of that, no read failed or differed, none took SLOW_LIMIT_MS, and at least MIN_REFUSED were slowed
 * down (else the switch was off and nothing was tested). A read that never returns is reported by
 * a second thread after STUCK_MS.
 */
#include <windows.h>
#include <winioctl.h>
#include <ntddscsi.h>
#include <cfgmgr32.h>
#include <stdio.h>

ULONG __cdecl DbgPrint(const char *Format, ...);
#define SAY(...) DbgPrint("[USBREFUSE] " __VA_ARGS__)

#define READ_BYTES 0xA00 /* TEST_BYTES in retry.rs */
#define READS 48
#define CHECKED 24
#define EXTRA_DISK_BYTES 268435456 /* payload.yaml */
#define WHOLE_BYTES 0x10000
#define REFUSED_MS 80 /* a read this slow was refused */
#define MIN_REFUSED 6
#define SLOW_LIMIT_MS 15000
#define STUCK_MS 60000

static volatile LONG since, current;

static DWORD WINAPI watch(void *unused)
{
    (void)unused;
    for (;;) {
        Sleep(1000);
        LONG t = since;
        if (t && GetTickCount() - (DWORD)t > STUCK_MS) {
            SAY("read %ld has not returned after %d ms\n", current, STUCK_MS);
            SAY("done VERDICT=FAIL (stuck)\n");
            return 0;
        }
    }
}

static struct {
    HANDLE h;
    LONGLONG bytes;
} disks[16]; /* the USB disks other than payload.yaml's own */
static int disk_count;

/* Fill disks[] and return payload.yaml's own disk, known by its size and opened for writing. */
static HANDLE open_usb_disks(void)
{
    HANDLE own = INVALID_HANDLE_VALUE;
    for (int i = 0; i < 16; i++) {
        STORAGE_PROPERTY_QUERY q = {StorageDeviceProperty, PropertyStandardQuery};
        DECLSPEC_ALIGN(16) BYTE out[512] = {0};
        GET_LENGTH_INFORMATION len = {0};
        WCHAR path[32];
        DWORD ret;
        wsprintfW(path, L"\\\\.\\PhysicalDrive%d", i);
        HANDLE h = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL,
                               OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
        if (h == INVALID_HANDLE_VALUE)
            continue;
        if (!DeviceIoControl(h, IOCTL_STORAGE_QUERY_PROPERTY, &q, sizeof q, out, sizeof out, &ret,
                             NULL) ||
            ((STORAGE_DEVICE_DESCRIPTOR *)out)->BusType != BusTypeUsb ||
            !DeviceIoControl(h, IOCTL_DISK_GET_LENGTH_INFO, NULL, 0, &len, sizeof len, &ret, NULL)) {
            CloseHandle(h);
            continue;
        }
        BOOL is_own = own == INVALID_HANDLE_VALUE && len.Length.QuadPart == EXTRA_DISK_BYTES;
        SAY("%ls: USB, %I64d bytes%s\n", path, len.Length.QuadPart, is_own ? ", the test's own" : "");
        if (is_own) {
            CloseHandle(h);
            own = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE,
                              NULL, OPEN_EXISTING, FILE_FLAG_NO_BUFFERING, NULL);
        } else {
            disks[disk_count].h = h;
            disks[disk_count++].bytes = len.Length.QuadPart;
        }
    }
    return own;
}

static void short_write(HANDLE h, BYTE *buf)
{
    SCSI_PASS_THROUGH_DIRECT s = {.Length = sizeof s, .CdbLength = 10, .DataIn = SCSI_IOCTL_DATA_OUT,
                                  .DataTransferLength = 1024, .TimeOutValue = 10, .DataBuffer = buf};
    DWORD ret;

    ZeroMemory(buf, 1024);
    s.Cdb[0] = 0x2A; /* WRITE(10), one block at 8 */
    s.Cdb[5] = 8;
    s.Cdb[8] = 1;
    for (int i = 0; i < 2; i++) {
        BOOL ok = DeviceIoControl(h, IOCTL_SCSI_PASS_THROUGH_DIRECT, &s, sizeof s, &s, sizeof s, &ret, NULL);
        SAY("short write %d: ok=%d err=%lu status=%u\n", i, ok, ok ? 0 : GetLastError(), s.ScsiStatus);
    }
}

static int controllers, self_refused, went;

static BOOL is_started(DEVINST dev)
{
    ULONG status = 0, problem = 0;
    return CM_Get_DevNode_Status(&status, &problem, dev, 0) == CR_SUCCESS && (status & DN_STARTED);
}

/* Ask every running USB controller below `parent` to go. */
static void ask_controllers(DEVINST parent)
{
    DEVINST dev;
    if (CM_Get_Child(&dev, parent, 0) != CR_SUCCESS)
        return;
    do {
        char service[64] = "", id[MAX_DEVICE_ID_LEN] = "", veto[MAX_PATH] = "";
        ULONG size = sizeof(service);
        PNP_VETO_TYPE type = PNP_VetoTypeUnknown;
        CM_Get_DevNode_Registry_PropertyA(dev, CM_DRP_SERVICE, NULL, service, &size, 0);
        if ((!_stricmp(service, "usbxhci") || !_stricmp(service, "usbehci") ||
             !_stricmp(service, "usbuhci") || !_stricmp(service, "usbohci")) && is_started(dev)) {
            controllers++;
            CM_Get_Device_IDA(dev, id, sizeof(id), 0);
            CONFIGRET remove = CM_Query_And_Remove_SubTreeA(dev, &type, veto, sizeof(veto), CM_REMOVE_UI_NOT_OK);
            CONFIGRET disable = CM_Disable_DevNode(dev, CM_DISABLE_UI_NOT_OK);
            BOOL runs = is_started(dev);
            SAY("%s %s: remove cr=%lu, refused by %s, disable cr=%lu, %s\n", service, id, remove, veto, disable,
                runs ? "still running" : "STOPPED");
            if (remove != CR_REMOVE_VETOED || disable != CR_REMOVE_VETOED || !runs)
                went++;
            else if (type == PNP_VetoDevice && !_stricmp(veto, id))
                self_refused++;
        }
        ask_controllers(dev);
    } while (CM_Get_Sibling(&dev, dev, 0) == CR_SUCCESS);
}

static int errors, refused;
static DWORD longest;

static BOOL timed_read(HANDLE h, int i, LONGLONG offset, BYTE *buf)
{
    LARGE_INTEGER at = {.QuadPart = offset};
    DWORD got = 0, t0 = GetTickCount();
    current = i;
    SetFilePointerEx(h, at, NULL, FILE_BEGIN);
    since = (LONG)(t0 ? t0 : 1);
    BOOL ok = ReadFile(h, buf, READ_BYTES, &got, NULL);
    DWORD err = GetLastError(), ms = GetTickCount() - t0;
    since = 0;
    if (ms > longest)
        longest = ms;
    if (!ok || got != READ_BYTES) {
        errors++;
        SAY("read %d failed after %lu ms: err=%lu, %lu bytes\n", i, ms, err, got);
        return FALSE;
    }
    if (ms >= REFUSED_MS) {
        refused++;
        SAY("read %d took %lu ms\n", i, ms);
    }
    return TRUE;
}

int main(void)
{
    int wrong = 0, nonzero = 0;

    Sleep(30000); /* let the logon finish: the point is a bus with nothing else on it */
    HANDLE h = open_usb_disks();
    BYTE *buf = VirtualAlloc(NULL, 2 * WHOLE_BYTES, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
    if (h == INVALID_HANDLE_VALUE || !buf || !disk_count) {
        SAY("done VERDICT=FAIL (USB disks missing)\n");
        return 1;
    }
    CreateThread(NULL, 0, watch, NULL, 0, NULL);
    for (int i = 0; i < READS; i++) {
        timed_read(h, i, (LONGLONG)(i + 1) * 0x10000, buf);
        Sleep(200);
    }
    short_write(h, buf);
    CloseHandle(h);

    DEVINST root;
    if (CM_Locate_DevNodeA(&root, NULL, CM_LOCATE_DEVNODE_NORMAL) == CR_SUCCESS)
        ask_controllers(root);
    SAY("%d controllers asked, %d refused themselves, %d did not refuse\n", controllers, self_refused, went);

    /* Places that hold data, over all the other disks and round again: one of them can be nearly
     * empty. */
    BYTE *whole = buf + WHOLE_BYTES;
    LONGLONG offset = 0;
    int disk = 0;
    for (int i = READS; i < READS + CHECKED; i++) {
        BOOL data = FALSE;
        DWORD in = 0;
        for (int tries = 0; !data && tries < 16384; tries++, offset += WHOLE_BYTES) {
            LARGE_INTEGER at;
            DWORD got = 0;
            if (offset + WHOLE_BYTES > disks[disk].bytes) {
                disk = (disk + 1) % disk_count;
                offset = 0;
            }
            h = disks[disk].h;
            at.QuadPart = offset;
            SetFilePointerEx(h, at, NULL, FILE_BEGIN);
            if (!ReadFile(h, whole, WHOLE_BYTES, &got, NULL) || got != WHOLE_BYTES) {
                errors++;
                SAY("whole read at %I64x failed: err=%lu, %lu bytes\n", offset, GetLastError(), got);
                break;
            }
            for (in = 0; in + READ_BYTES <= WHOLE_BYTES; in += READ_BYTES) {
                for (DWORD j = 0; !data && j < READ_BYTES; j++)
                    data = whole[in + j] != 0;
                if (data)
                    break;
            }
        }
        if (!data)
            break;
        nonzero++;
        FillMemory(buf, READ_BYTES, 0xA5);
        if (!timed_read(h, i, offset - WHOLE_BYTES + in, buf))
            continue;
        if (memcmp(buf, whole + in, READ_BYTES)) {
            wrong++;
            SAY("read %d has the wrong bytes\n", i);
        }
    }
    int pass = !errors && !wrong && !went && self_refused && nonzero == CHECKED && refused >= MIN_REFUSED && longest < SLOW_LIMIT_MS;
    SAY("%d reads, %d errors, %d slowed down, longest %lu ms\n", READS + CHECKED, errors, refused,
        longest);
    SAY("%d of %d compared, %d wrong\n", nonzero, CHECKED, wrong);
    SAY("done VERDICT=%s\n", pass ? "PASS" : refused < MIN_REFUSED ? "FAIL (was the switch on?)" : "FAIL");
    return !pass;
}
