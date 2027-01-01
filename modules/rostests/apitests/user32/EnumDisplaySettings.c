
#include "precomp.h"

#define SIZEOF_DEVMODEW_300_W 188
#define SIZEOF_DEVMODEW_400_W 212
#define SIZEOF_DEVMODEW_500_W 220

#define SIZEOF_DEVMODEW_300_A 124
#define SIZEOF_DEVMODEW_400_A 148
#define SIZEOF_DEVMODEW_500_A 156

/* Only a mode that the display has is accepted; nothing is changed here */
static void
TEST_RequestedModes(void)
{
    DEVMODEW dmCurrent, dm;

    ZeroMemory(&dmCurrent, sizeof(dmCurrent));
    dmCurrent.dmSize = sizeof(dmCurrent);
    ok(EnumDisplaySettingsW(NULL, ENUM_CURRENT_SETTINGS, &dmCurrent), "\n");
    dmCurrent.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_BITSPERPEL;

#define TEST_MODE(expected) \
    ok_long(ChangeDisplaySettingsExW(NULL, &dm, NULL, CDS_TEST, NULL), (expected))

    dm = dmCurrent;
    TEST_MODE(DISP_CHANGE_SUCCESSFUL);

    dm.dmFields |= DM_DISPLAYFREQUENCY;
    TEST_MODE(DISP_CHANGE_SUCCESSFUL);
    dm.dmDisplayFrequency = 1; /* the display's own rate */
    TEST_MODE(DISP_CHANGE_SUCCESSFUL);
    dm.dmDisplayFrequency = 1000;
    TEST_MODE(DISP_CHANGE_BADMODE);

    dm = dmCurrent;
    dm.dmPelsWidth = 1234;
    dm.dmPelsHeight = 777;
    TEST_MODE(DISP_CHANGE_BADMODE);
    dm.dmFields = DM_PELSWIDTH;
    TEST_MODE(DISP_CHANGE_BADMODE);

    dm = dmCurrent;
    dm.dmBitsPerPel = 64;
    TEST_MODE(DISP_CHANGE_BADMODE);
    dm.dmFields = DM_BITSPERPEL;
    dm.dmBitsPerPel = 24; /* 32 bits serve for it */
    TEST_MODE(DISP_CHANGE_SUCCESSFUL);
#undef TEST_MODE
}

START_TEST(EnumDisplaySettings)
{
    DEVMODEW dmW;
    DEVMODEA dmA;
    HDC icDisplay;

    /* TODO: test with a printer driver */

    icDisplay = CreateICW(L"DISPLAY", NULL, NULL, NULL);
    ok(icDisplay != NULL, "\n");

    dmW.dmDriverExtra = 0x7777;

    /* Try ridiculous size */
    dmW.dmSize = 0x8888;
    ok(EnumDisplaySettingsW(NULL, ENUM_CURRENT_SETTINGS, &dmW), "\n");
    ok(dmW.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmW.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmW.dmSize == SIZEOF_DEVMODEW_300_W, "%d\n", dmW.dmSize);
    ok(dmW.dmDriverExtra == 0, "%d\n", dmW.dmDriverExtra);

    /* Try a tiny size */
    dmW.dmSize = 4;
    ok(EnumDisplaySettingsW(NULL, ENUM_CURRENT_SETTINGS, &dmW), "\n");
    ok(dmW.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmW.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmW.dmSize == SIZEOF_DEVMODEW_300_W, "%d\n", dmW.dmSize);

    /* Something in between */
    dmW.dmSize = (SIZEOF_DEVMODEW_300_W + SIZEOF_DEVMODEW_400_W) / 2 ;
    ok(EnumDisplaySettingsW(NULL, ENUM_CURRENT_SETTINGS, &dmW), "\n");
    ok(dmW.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmW.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmW.dmSize == SIZEOF_DEVMODEW_300_W, "%d\n", dmW.dmSize);

    /* WINVER < 0x0400 */
    dmW.dmSize = SIZEOF_DEVMODEW_300_W;
    ok(EnumDisplaySettingsW(NULL, ENUM_CURRENT_SETTINGS, &dmW), "\n");
    ok(dmW.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmW.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmW.dmSize == SIZEOF_DEVMODEW_300_W, "%d\n", dmW.dmSize);

    /* WINVER < 0x0500 */
    dmW.dmSize = SIZEOF_DEVMODEW_400_W;
    ok(EnumDisplaySettingsW(NULL, ENUM_CURRENT_SETTINGS, &dmW), "\n");
    ok(dmW.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmW.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmW.dmSize == SIZEOF_DEVMODEW_300_W, "%d\n", dmW.dmSize);

    /* "Modern" windows */
    dmW.dmSize = SIZEOF_DEVMODEW_500_W;
    ok(EnumDisplaySettingsW(NULL, ENUM_CURRENT_SETTINGS, &dmW), "\n");
    ok(dmW.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmW.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmW.dmSize == SIZEOF_DEVMODEW_300_W, "%d\n", dmW.dmSize);

    DeleteDC(icDisplay);

    icDisplay = CreateICA("DISPLAY", NULL, NULL, NULL);
    ok(icDisplay != NULL, "\n");

    dmA.dmDriverExtra = 0x7777;

    /* Try ridiculous size */
    dmA.dmSize = 0x8888;
    ok(EnumDisplaySettingsA(NULL, ENUM_CURRENT_SETTINGS, &dmA), "\n");
    ok(dmA.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmA.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmA.dmSize == SIZEOF_DEVMODEW_300_A, "%d\n", dmA.dmSize);
    ok(dmA.dmDriverExtra == 0, "%d\n", dmA.dmDriverExtra);

    /* Try a tiny size */
    dmA.dmSize = 4;
    ok(EnumDisplaySettingsA(NULL, ENUM_CURRENT_SETTINGS, &dmA), "\n");
    ok(dmA.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmA.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmA.dmSize == SIZEOF_DEVMODEW_300_A, "%d\n", dmA.dmSize);

    /* Something in between */
    dmA.dmSize = (SIZEOF_DEVMODEW_300_A + SIZEOF_DEVMODEW_400_A) / 2 ;
    ok(EnumDisplaySettingsA(NULL, ENUM_CURRENT_SETTINGS, &dmA), "\n");
    ok(dmA.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmA.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmA.dmSize == SIZEOF_DEVMODEW_300_A, "%d\n", dmA.dmSize);

    /* WINVER < 0x0400 */
    dmA.dmSize = SIZEOF_DEVMODEW_300_A;
    ok(EnumDisplaySettingsA(NULL, ENUM_CURRENT_SETTINGS, &dmA), "\n");
    ok(dmA.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmA.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmA.dmSize == SIZEOF_DEVMODEW_300_A, "%d\n", dmA.dmSize);

    /* WINVER < 0x0500 */
    dmA.dmSize = SIZEOF_DEVMODEW_400_A;
    ok(EnumDisplaySettingsA(NULL, ENUM_CURRENT_SETTINGS, &dmA), "\n");
    ok(dmA.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmA.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmA.dmSize == SIZEOF_DEVMODEW_300_A, "%d\n", dmA.dmSize);

    /* "Modern" windows */
    dmA.dmSize = SIZEOF_DEVMODEW_500_A;
    ok(EnumDisplaySettingsA(NULL, ENUM_CURRENT_SETTINGS, &dmA), "\n");
    ok(dmA.dmBitsPerPel == GetDeviceCaps(icDisplay, BITSPIXEL), "%lu, should be %d.\n", dmA.dmBitsPerPel, GetDeviceCaps(icDisplay, BITSPIXEL));
    ok(dmA.dmSize == SIZEOF_DEVMODEW_300_A, "%d\n", dmA.dmSize);

    DeleteDC(icDisplay);

    TEST_RequestedModes();
}
