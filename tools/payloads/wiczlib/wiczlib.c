/* wiczlib — pictures packed with deflate, through WIC: libpng.dll and libtiff.dll unpack them
 * with zlib-rs. A PNG and two TIFFs packed by the host's zlib (pictures.py) must give the
 * pixels they were made from, damaged ones must fail or say so, and what WIC writes itself it
 * must read back (its TIFF encoder does not use deflate, its PNG encoder does).
 *
 * Verdict: "[WICZLIB] done PASS|FAIL". */
#define COBJMACROS
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <wincodec.h>
#include "pictures.h"

ULONG __cdecl DbgPrint(const char *Format, ...);

static int failures;
#define CHECK(cond, ...) do { if (!(cond)) { DbgPrint("[WICZLIB] FAIL " __VA_ARGS__); failures++; } } while (0)

static IWICImagingFactory *factory;
static BYTE made[W * H * 3], got[W * H * 3];

/* 24bppBGR, the pixels of pictures.py */
static void make(void)
{
    int x, y, c;
    for (y = 0; y < H; y++)
        for (x = 0; x < W; x++)
            for (c = 0; c < 3; c++)
                made[(y * W + x) * 3 + 2 - c] = (BYTE)(x * (c + 1) + y * 2 + ((x ^ y) >> 3));
}

static HRESULT read_picture(IStream *stream)
{
    IWICBitmapDecoder *decoder = NULL;
    IWICBitmapFrameDecode *frame = NULL;
    IWICBitmapSource *bgr = NULL;
    UINT w = 0, h = 0;
    HRESULT hr;

    ZeroMemory(got, sizeof(got));
    hr = IWICImagingFactory_CreateDecoderFromStream(factory, stream, NULL, WICDecodeMetadataCacheOnDemand, &decoder);
    if (SUCCEEDED(hr)) hr = IWICBitmapDecoder_GetFrame(decoder, 0, &frame);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameDecode_GetSize(frame, &w, &h);
    if (SUCCEEDED(hr) && (w != W || h != H)) hr = E_UNEXPECTED;
    if (SUCCEEDED(hr)) hr = WICConvertBitmapSource(&GUID_WICPixelFormat24bppBGR, (IWICBitmapSource *)frame, &bgr);
    if (SUCCEEDED(hr)) hr = IWICBitmapSource_CopyPixels(bgr, NULL, W * 3, sizeof(got), got);
    if (bgr) IWICBitmapSource_Release(bgr);
    if (frame) IWICBitmapFrameDecode_Release(frame);
    if (decoder) IWICBitmapDecoder_Release(decoder);
    return hr;
}

static IStream *stream_of(const BYTE *data, SIZE_T size)
{
    IStream *stream = NULL;
    LARGE_INTEGER zero = { 0 };
    CreateStreamOnHGlobal(NULL, TRUE, &stream);
    IStream_Write(stream, data, (ULONG)size, NULL);
    IStream_Seek(stream, zero, STREAM_SEEK_SET, NULL);
    return stream;
}

static void open_one(const char *name, const BYTE *data, SIZE_T size)
{
    IStream *stream = stream_of(data, size);
    BYTE *bad = HeapAlloc(GetProcessHeap(), 0, size);
    HRESULT hr = read_picture(stream);
    int i, refused = 0, differs = 0;

    IStream_Release(stream);
    CHECK(hr == S_OK, "%s: %08lx\n", name, hr);
    CHECK(!memcmp(got, made, sizeof(made)), "%s: other pixels\n", name);

    /* One byte of the packed data changed: no crash, and never the right pixels as if nothing
     * were wrong. */
    for (i = 1; i <= 16; i++)
    {
        CopyMemory(bad, data, size);
        bad[size / 4 + size / 40 * i] ^= 0x55;
        stream = stream_of(bad, size);
        hr = read_picture(stream);
        IStream_Release(stream);
        if (FAILED(hr)) refused++;
        else if (memcmp(got, made, sizeof(made))) differs++;
    }
    CHECK(refused + differs == 16, "%s: %d of 16 damaged ones read as if whole\n", name, 16 - refused - differs);
    HeapFree(GetProcessHeap(), 0, bad);
    DbgPrint("[WICZLIB] %s: %lu bytes, damaged: %d refused, %d with other pixels\n", name, (ULONG)size, refused, differs);
}

static void write_one(const char *name, const GUID *format)
{
    IStream *stream = NULL;
    IWICBitmapEncoder *encoder = NULL;
    IWICBitmapFrameEncode *frame = NULL;
    IPropertyBag2 *options = NULL;
    WICPixelFormatGUID pixels = GUID_WICPixelFormat24bppBGR;
    LARGE_INTEGER zero = { 0 };
    STATSTG stat = { 0 };
    HRESULT hr;

    CreateStreamOnHGlobal(NULL, TRUE, &stream);
    hr = IWICImagingFactory_CreateEncoder(factory, format, NULL, &encoder);
    if (SUCCEEDED(hr)) hr = IWICBitmapEncoder_Initialize(encoder, stream, WICBitmapEncoderNoCache);
    if (SUCCEEDED(hr)) hr = IWICBitmapEncoder_CreateNewFrame(encoder, &frame, &options);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_Initialize(frame, options);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_SetSize(frame, W, H);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_SetPixelFormat(frame, &pixels);
    if (SUCCEEDED(hr) && !IsEqualGUID(&pixels, &GUID_WICPixelFormat24bppBGR)) hr = E_UNEXPECTED;
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_WritePixels(frame, H, W * 3, sizeof(made), made);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_Commit(frame);
    if (SUCCEEDED(hr)) hr = IWICBitmapEncoder_Commit(encoder);
    CHECK(hr == S_OK, "writing %s: %08lx\n", name, hr);
    if (options) IPropertyBag2_Release(options);
    if (frame) IWICBitmapFrameEncode_Release(frame);
    if (encoder) IWICBitmapEncoder_Release(encoder);

    IStream_Stat(stream, &stat, STATFLAG_NONAME);
    IStream_Seek(stream, zero, STREAM_SEEK_SET, NULL);
    hr = read_picture(stream);
    CHECK(hr == S_OK && !memcmp(got, made, sizeof(made)), "reading %s back: %08lx\n", name, hr);
    DbgPrint("[WICZLIB] wrote %s: %lu bytes\n", name, stat.cbSize.LowPart);
    IStream_Release(stream);
}

/* On the LiveCD startup programs run while syssetup still registers the COM classes; it sets this
 * value when it is through (tools/payloads/modrun/modrun.c). An installed system has them. */
static void wait_for_registration(void)
{
    WCHAR root[MAX_PATH];
    DWORD done = 0, size = sizeof(done), start = GetTickCount();

    GetWindowsDirectoryW(root, MAX_PATH);
    if (root[0] != 'X' && root[0] != 'x') return;
    while (RegGetValueW(HKEY_LOCAL_MACHINE, L"SYSTEM\\Setup", L"VibeosRegistrationDone", RRF_RT_REG_DWORD, NULL, &done, &size) || !done)
    {
        if (GetTickCount() - start > 240000)
        {
            DbgPrint("[WICZLIB] the COM classes are still not registered\n");
            return;
        }
        size = sizeof(done);
        Sleep(500);
    }
}

int main(void)
{
    HRESULT hr;

    DbgPrint("[WICZLIB] start bits=%d\n", (int)sizeof(void *) * 8);
    make();
    wait_for_registration();
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    hr = CoCreateInstance(&CLSID_WICImagingFactory, NULL, CLSCTX_INPROC_SERVER, &IID_IWICImagingFactory, (void **)&factory);
    CHECK(hr == S_OK, "no factory: %08lx\n", hr);
    if (factory)
    {
        open_one("PNG", png, sizeof(png));
        open_one("TIFF", tiff, sizeof(tiff));
        open_one("TIFF with predictor", tiff_predictor, sizeof(tiff_predictor));
        write_one("PNG", &GUID_ContainerFormatPng);
        write_one("TIFF", &GUID_ContainerFormatTiff);
    }
    DbgPrint("[WICZLIB] done %s bits=%d failures=%d\n", failures ? "FAIL" : "PASS", (int)sizeof(void *) * 8, failures);
    ExitProcess(failures != 0);
}
