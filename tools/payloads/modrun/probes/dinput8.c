/* modrun probe: dinput8 (dinput-rust built with its `dinput8` feature) against its pre-flip C,
 * which compiled dinput's sources with DIRECTINPUT_VERSION=0x0800.
 *
 * What the version changes: DirectInput8Create's interface and version checks,
 * IDirectInput8::Initialize (exactly 0x0800), QueryInterface handing out the v8 interfaces and
 * refusing the v7 ones, and DIDEVTYPE values reported in the DI8DEVTYPE encoding. Then the
 * keyboard and mouse through IDirectInputDevice8, with no input needed (relative mouse only). */
#include "dx_probe.h"
#define DIRECTINPUT_VERSION 0x0800
#include <dinput.h>

/* dinputd.h's; mingw's headers lack it. */
DEFINE_GUID(IID_IDirectInputJoyConfig8, 0xEB0D7DFA, 0x1990, 0x4F27, 0xB4, 0xD6, 0xED, 0xF2, 0xEE, 0xC4, 0xA4, 0x4C);

/* Built by hand: c_dfDIKeyboard lives in mingw's libdinput8.a, whose import of dinput8.dll
 * would load the system DLL into the C variant too. */
static DIOBJECTDATAFORMAT keys[256];
static DIOBJECTDATAFORMAT mouse_objs[7];
static DIDATAFORMAT kbd_format = {sizeof(DIDATAFORMAT), sizeof(DIOBJECTDATAFORMAT), DIDF_RELAXIS, 256, 256, keys};
static DIDATAFORMAT mouse_format = {sizeof(DIDATAFORMAT), sizeof(DIOBJECTDATAFORMAT), DIDF_RELAXIS, 16, 7, mouse_objs};

static void formats(void)
{
    const GUID *axes[3] = {&GUID_XAxis, &GUID_YAxis, &GUID_ZAxis};
    DWORD i;
    for (i = 0; i < 256; i++)
    {
        keys[i].pguid = &GUID_Key;
        keys[i].dwOfs = i;
        keys[i].dwType = DIDFT_OPTIONAL | DIDFT_BUTTON | DIDFT_MAKEINSTANCE(i);
    }
    for (i = 0; i < 3; i++)
    {
        mouse_objs[i].pguid = axes[i];
        mouse_objs[i].dwOfs = i * 4;
        mouse_objs[i].dwType = DIDFT_AXIS | DIDFT_ANYINSTANCE | (i == 2 ? DIDFT_OPTIONAL : 0);
    }
    for (i = 3; i < 7; i++)
    {
        mouse_objs[i].pguid = &GUID_Button;
        mouse_objs[i].dwOfs = 12 + (i - 3);
        mouse_objs[i].dwType = DIDFT_BUTTON | DIDFT_ANYINSTANCE | (i > 4 ? DIDFT_OPTIONAL : 0);
    }
}

typedef HRESULT(WINAPI *CREATE8)(HINSTANCE, DWORD, REFIID, void **, IUnknown *);

static int devs;
static BOOL CALLBACK dev_cb(const DIDEVICEINSTANCEA *d, void *ctx)
{
    (void)ctx;
    devs++;
    printf("  dev type=%lx name=%s kbd=%d mouse=%d\n", d->dwDevType, d->tszInstanceName,
           IsEqualGUID(&d->guidInstance, &GUID_SysKeyboard), IsEqualGUID(&d->guidInstance, &GUID_SysMouse));
    return DIENUM_CONTINUE;
}
static int objs;
static BOOL CALLBACK obj_cb(const DIDEVICEOBJECTINSTANCEA *o, void *ctx)
{
    (void)ctx;
    if (objs++ < 8)
        printf("  obj ofs=%lu type=%lx name=%s\n", o->dwOfs, o->dwType, o->tszName);
    return DIENUM_CONTINUE;
}

static void qi(IUnknown *u, const char *tag, REFIID iid)
{
    IUnknown *p = NULL;
    HRESULT hr = IUnknown_QueryInterface(u, iid, (void **)&p);
    printf("qi %s hr=%08lx same=%d\n", tag, (unsigned long)hr, p == u);
    if (p)
        IUnknown_Release(p);
}

static void device(IDirectInput8A *di, HWND hwnd, REFGUID g, LPCDIDATAFORMAT f, const char *tag)
{
    IDirectInputDevice8A *d = NULL;
    DIDEVCAPS c;
    DIPROPDWORD p;
    BYTE state[256];
    HRESULT hr;

    hr = IDirectInput8_CreateDevice(di, g, &d, NULL);
    printf("%s create hr=%08lx\n", tag, (unsigned long)hr);
    if (FAILED(hr))
        return;
    memset(&c, 0, sizeof(c));
    c.dwSize = sizeof(c);
    HR("  caps", IDirectInputDevice8_GetCapabilities(d, &c));
    printf("  caps flags=%lx type=%lx axes=%lu buttons=%lu\n", c.dwFlags, c.dwDevType, c.dwAxes, c.dwButtons);
    objs = 0;
    HR("  enum objects", IDirectInputDevice8_EnumObjects(d, obj_cb, NULL, DIDFT_ALL));
    printf("  objects %d\n", objs);
    HR("  acquire before format", IDirectInputDevice8_Acquire(d));
    HR("  format", IDirectInputDevice8_SetDataFormat(d, f));
    memset(&p, 0, sizeof(p));
    p.diph.dwSize = sizeof(p);
    p.diph.dwHeaderSize = sizeof(DIPROPHEADER);
    p.diph.dwHow = DIPH_DEVICE;
    HR("  bufsize get", IDirectInputDevice8_GetProperty(d, DIPROP_BUFFERSIZE, &p.diph));
    printf("  bufsize %lu\n", p.dwData);
    p.dwData = 16;
    HR("  bufsize set", IDirectInputDevice8_SetProperty(d, DIPROP_BUFFERSIZE, &p.diph));
    HR("  coop", IDirectInputDevice8_SetCooperativeLevel(d, hwnd, DISCL_NONEXCLUSIVE | DISCL_BACKGROUND));
    hr = IDirectInputDevice8_Acquire(d);
    HR("  acquire", hr);
    if (SUCCEEDED(hr))
    {
        DWORD n = 16;
        DIDEVICEOBJECTDATA data[16];
        memset(state, 0, sizeof(state));
        HR("  state", IDirectInputDevice8_GetDeviceState(d, f->dwDataSize, state));
        HR("  data", IDirectInputDevice8_GetDeviceData(d, sizeof(DIDEVICEOBJECTDATA), data, &n, DIGDD_PEEK));
        HR("  poll", IDirectInputDevice8_Poll(d));
        IDirectInputDevice8_Unacquire(d);
    }
    qi((IUnknown *)d, "dev8a", &IID_IDirectInputDevice8A);
    qi((IUnknown *)d, "dev8w", &IID_IDirectInputDevice8W);
    printf("%s release %lu\n", tag, IDirectInputDevice8_Release(d));
}

int main(void)
{
    CREATE8 create;
    IDirectInput8A *di = NULL;
    IDirectInput8W *diw = NULL;
    IUnknown *u = NULL;
    HINSTANCE hinst = GetModuleHandleA(NULL);
    HWND hwnd;
    HRESULT hr;

    dx_load(L"dinput8");
    create = (CREATE8)dx_proc("DirectInput8Create");
    HR("create v7", create(hinst, 0x0700, &IID_IDirectInput8A, (void **)&di, NULL));
    HR("create v9", create(hinst, 0x0900, &IID_IDirectInput8A, (void **)&di, NULL));
    HR("create null hinst", create(NULL, 0x0800, &IID_IDirectInput8A, (void **)&di, NULL));
    HR("create v7 iid", create(hinst, 0x0800, &IID_IDirectInput7A, (void **)&u, NULL));
    if (u)
        IUnknown_Release(u);
    u = NULL;
    HR("create unknown", create(hinst, 0x0800, &IID_IUnknown, (void **)&u, NULL));
    if (u)
        printf("  unknown release %lu\n", IUnknown_Release(u));
    hr = create(hinst, 0x0800, &IID_IDirectInput8W, (void **)&diw, NULL);
    HR("create w", hr);
    if (diw)
        printf("  w release %lu\n", IDirectInput8_Release(diw));
    hr = create(hinst, 0x0800, &IID_IDirectInput8A, (void **)&di, NULL);
    HR("create v8", hr);
    if (FAILED(hr))
        return DONE();
    qi((IUnknown *)di, "unknown", &IID_IUnknown);
    qi((IUnknown *)di, "di8a", &IID_IDirectInput8A);
    qi((IUnknown *)di, "di8w", &IID_IDirectInput8W);
    qi((IUnknown *)di, "di7a", &IID_IDirectInput7A);
    qi((IUnknown *)di, "di2a", &IID_IDirectInput2A);
    qi((IUnknown *)di, "dia", &IID_IDirectInputA);
    qi((IUnknown *)di, "joycfg8", &IID_IDirectInputJoyConfig8);
    HR("init v7", IDirectInput8_Initialize(di, hinst, 0x0700));
    HR("init v9", IDirectInput8_Initialize(di, hinst, 0x0900));
    HR("init v8", IDirectInput8_Initialize(di, hinst, 0x0800));
    hwnd = dx_window();
    formats();
    HR("enum all", IDirectInput8_EnumDevices(di, DI8DEVCLASS_ALL, dev_cb, NULL, DIEDFL_ALLDEVICES));
    printf("devices %d\n", devs);
    devs = 0;
    HR("enum keyboards", IDirectInput8_EnumDevices(di, DI8DEVCLASS_KEYBOARD, dev_cb, NULL, DIEDFL_ATTACHEDONLY));
    printf("keyboards %d\n", devs);
    devs = 0;
    HR("enum pointers", IDirectInput8_EnumDevices(di, DI8DEVCLASS_POINTER, dev_cb, NULL, DIEDFL_ATTACHEDONLY));
    printf("pointers %d\n", devs);
    HR("status kbd", IDirectInput8_GetDeviceStatus(di, &GUID_SysKeyboard));
    HR("status bogus", IDirectInput8_GetDeviceStatus(di, &GUID_Key));
    device(di, hwnd, &GUID_SysKeyboard, &kbd_format, "keyboard");
    device(di, hwnd, &GUID_SysMouse, &mouse_format, "mouse");
    printf("di release %lu\n", IDirectInput8_Release(di));
    DestroyWindow(hwnd);
    return DONE();
}
