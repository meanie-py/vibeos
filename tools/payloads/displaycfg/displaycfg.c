/* displaycfg - every display-configuration query for the active path must succeed.
 *
 * user32:monitor accepts ERROR_GEN_FAILURE from these calls under __REACTOS__ ("Win8"), so it
 * passed while none of them worked for the target. Here only ERROR_SUCCESS with an answer in
 * the structure passes. The sizes are what Windows uses; a header that disagrees does not build.
 *
 * Verdict: "[DISPLAYCFG] done VERDICT=PASS|FAIL".
 */
#define _WIN32_WINNT 0x0A00
#include <windows.h>

ULONG __cdecl DbgPrint(PCSTR Format, ...);
#define SAY(...) DbgPrint("[DISPLAYCFG] " __VA_ARGS__)

C_ASSERT(sizeof(DISPLAYCONFIG_DEVICE_INFO_HEADER) == 20);
C_ASSERT(sizeof(DISPLAYCONFIG_PATH_INFO) == 72);
C_ASSERT(sizeof(DISPLAYCONFIG_MODE_INFO) == 64);

static int failures;

#define CHECK(name, cond, fmt, ...) do { \
    if (cond) SAY("ok   %s\n", name); \
    else { SAY("FAIL %s: " fmt "\n", name, __VA_ARGS__); failures++; } } while (0)

#define ASK(packet, kind, path) \
    (ZeroMemory(&(packet), sizeof(packet)), (packet).header.type = (kind), \
     (packet).header.size = sizeof(packet), (packet).header.adapterId = (path).adapterId, \
     (packet).header.id = (path).id, DisplayConfigGetDeviceInfo(&(packet).header))

static void query(const char *name, UINT32 flags)
{
    DISPLAYCONFIG_PATH_INFO paths[8];
    DISPLAYCONFIG_MODE_INFO modes[16];
    UINT32 path_count = 0, mode_count = 0;
    DISPLAYCONFIG_TOPOLOGY_ID topology;
    DISPLAYCONFIG_SOURCE_DEVICE_NAME source;
    DISPLAYCONFIG_TARGET_DEVICE_NAME target;
    DISPLAYCONFIG_TARGET_PREFERRED_MODE preferred;
    DISPLAYCONFIG_ADAPTER_NAME adapter;
    DISPLAY_DEVICEW monitor;
    DEVMODEW dm;
    LONG ret;

    SAY("-- %s\n", name);
    ret = GetDisplayConfigBufferSizes(flags, &path_count, &mode_count);
    CHECK("buffer sizes", ret == ERROR_SUCCESS && path_count && path_count <= 8 && mode_count
          && mode_count <= 16, "ret=%ld paths=%u modes=%u", ret, path_count, mode_count);
    path_count = 8;
    mode_count = 16;
    ret = QueryDisplayConfig(flags, &path_count, paths, &mode_count, modes,
                             flags == QDC_DATABASE_CURRENT ? &topology : NULL);
    CHECK("query", ret == ERROR_SUCCESS && path_count, "ret=%ld paths=%u", ret, path_count);
    if (ret != ERROR_SUCCESS || !path_count)
        return;

    ret = ASK(source, DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, paths[0].sourceInfo);
    CHECK("source name", ret == ERROR_SUCCESS && source.viewGdiDeviceName[0], "ret=%ld", ret);
    ret = ASK(target, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, paths[0].targetInfo);
    /* A framebuffer without a monitor device has no name or path; then both must say so. */
    ZeroMemory(&monitor, sizeof(monitor));
    monitor.cb = sizeof(monitor);
    EnumDisplayDevicesW(source.viewGdiDeviceName, 0, &monitor, EDD_GET_DEVICE_INTERFACE_NAME);
    CHECK("target name", ret == ERROR_SUCCESS
          && !lstrcmpW(target.monitorFriendlyDeviceName, monitor.DeviceString)
          && !lstrcmpiW(target.monitorDevicePath, monitor.DeviceID), "ret=%ld name=%d path=%d id=%d", ret,
          lstrlenW(target.monitorFriendlyDeviceName), lstrlenW(target.monitorDevicePath),
          lstrlenW(monitor.DeviceID));
    if (ret == ERROR_SUCCESS)
        SAY("monitor path: %S\n", target.monitorDevicePath[0] ? target.monitorDevicePath : L"none");
    ret = ASK(preferred, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_PREFERRED_MODE, paths[0].targetInfo);
    CHECK("preferred mode", ret == ERROR_SUCCESS && preferred.width && preferred.height,
          "ret=%ld %ux%u", ret, preferred.width, preferred.height);
    ret = ASK(adapter, DISPLAYCONFIG_DEVICE_INFO_GET_ADAPTER_NAME, paths[0].sourceInfo);
    CHECK("adapter name", ret == ERROR_SUCCESS && adapter.adapterDevicePath[0], "ret=%ld", ret);

    ZeroMemory(&dm, sizeof(dm));
    dm.dmSize = sizeof(dm);
    CHECK("current settings", EnumDisplaySettingsW(source.viewGdiDeviceName, ENUM_CURRENT_SETTINGS, &dm)
          && dm.dmPelsWidth && dm.dmPelsHeight, "error=%lu", GetLastError());
}

int main(void)
{
    query("active paths", QDC_ONLY_ACTIVE_PATHS);
    query("all paths", QDC_ALL_PATHS);
    query("database", QDC_DATABASE_CURRENT);
    SAY("done VERDICT=%s (%d failures)\n", failures ? "FAIL" : "PASS", failures);
    return failures != 0;
}
