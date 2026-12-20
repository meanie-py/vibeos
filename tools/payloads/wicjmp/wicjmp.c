/* wicjmp — windowscodecs' libpng/libjpeg error paths, which leave by longjmp.
 *
 * libpng and libjpeg report a fatal error by longjmp'ing to a setjmp in windowscodecs'
 * guard frame. Each corrupt image below must come back as a clean failure HRESULT, with the
 * process alive and the codec usable for the next image. To show the error really left
 * through longjmp (and not some earlier check), the probe wraps windowscodecs.dll's own
 * import of msvcrt!longjmp with a counter that forwards to the real one: every corrupt
 * decode must raise the count by exactly one, every valid encode/decode by zero.
 *
 * Verdict: "[WICJMP] done VERDICT=PASS|FAIL". */
#define COBJMACROS
#define _WIN32_WINNT 0x0601
#include <windows.h>
#include <wincodec.h>

ULONG __cdecl DbgPrint(const char *Format, ...);

static void SAY(const char *Format, ...)
{
    char line[512];
    va_list args;
    DWORD n;
    HANDLE out = GetStdHandle(STD_OUTPUT_HANDLE);
    int len = lstrlenA(lstrcpyA(line, "[WICJMP] "));
    va_start(args, Format);
    wvsprintfA(line + len, Format, args);
    va_end(args);
    DbgPrint("%s", line);
    if (out && out != INVALID_HANDLE_VALUE)
        WriteFile(out, line, lstrlenA(line), &n, NULL);
}

static int failures;
#define CHECK(cond, ...) do { if (!(cond)) { SAY("FAIL " __VA_ARGS__); failures++; } } while (0)

/* ---- counting longjmp, patched into windowscodecs.dll's import table ---------------- */
typedef void (__cdecl *longjmp_fn)(void *buf, int value);
static longjmp_fn real_longjmp;
static volatile LONG longjmps;

static void __cdecl counting_longjmp(void *buf, int value)
{
    InterlockedIncrement(&longjmps);
    real_longjmp(buf, value);
}

static BOOL patch_import(HMODULE mod, const char *dll, const char *name, void *hook, void **orig)
{
    BYTE *base = (BYTE *)mod;
    IMAGE_NT_HEADERS *nt = (IMAGE_NT_HEADERS *)(base + ((IMAGE_DOS_HEADER *)base)->e_lfanew);
    IMAGE_DATA_DIRECTORY dir = nt->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT];
    IMAGE_IMPORT_DESCRIPTOR *imp = (IMAGE_IMPORT_DESCRIPTOR *)(base + dir.VirtualAddress);
    for (; imp->Name; imp++)
    {
        IMAGE_THUNK_DATA *names, *iat;
        if (lstrcmpiA((char *)(base + imp->Name), dll))
            continue;
        names = (IMAGE_THUNK_DATA *)(base + (imp->OriginalFirstThunk ? imp->OriginalFirstThunk : imp->FirstThunk));
        iat = (IMAGE_THUNK_DATA *)(base + imp->FirstThunk);
        for (; names->u1.AddressOfData; names++, iat++)
        {
            DWORD old;
            if (IMAGE_SNAP_BY_ORDINAL(names->u1.Ordinal))
                continue;
            if (lstrcmpA((char *)((IMAGE_IMPORT_BY_NAME *)(base + names->u1.AddressOfData))->Name, name))
                continue;
            if (!VirtualProtect(&iat->u1.Function, sizeof(void *), PAGE_READWRITE, &old))
                return FALSE;
            *orig = (void *)iat->u1.Function;
            iat->u1.Function = (ULONG_PTR)hook;
            VirtualProtect(&iat->u1.Function, sizeof(void *), old, &old);
            return TRUE;
        }
    }
    return FALSE;
}

/* ---- images ------------------------------------------------------------------------- */
static const BYTE png_1x1[] = {    /* a valid 1x1 RGBA PNG; the IHDR width is bytes 16..19 */
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x64, 0x60, 0xf8, 0x5f,
    0x0f, 0x00, 0x02, 0x87, 0x01, 0x80, 0xeb, 0x47, 0xba, 0x92, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4e, 0x44, 0xae, 0x42, 0x60, 0x82 };
/* The JPEG cases carry padding, so libjpeg reaches its error instead of suspending for
 * more input (a suspended read fails with E_FAIL too, but never longjmps). */
/* No SOI marker: JERR_NO_SOI. */
static const BYTE jpeg_no_soi[64] = { 0 };
/* SOI, then a SOF0 for a 0x0 image with no components: JERR_EMPTY_IMAGE. */
static const BYTE jpeg_empty_sof[64] = { 0xff, 0xd8, 0xff, 0xc0, 0x00, 0x08, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00 };

static HMODULE wic;

/* Instances come straight from the module's class factory: the live image has not
 * registered WIC (or its codec list) by the time startup programs run, and this also
 * guarantees they come from the instance whose import was patched. */
static HRESULT create(REFCLSID clsid, REFIID iid, void **out)
{
    HRESULT (WINAPI *get_class)(REFCLSID, REFIID, void **) =
        (void *)GetProcAddress(wic, "DllGetClassObject");
    IClassFactory *cf = NULL;
    HRESULT hr = get_class ? get_class(clsid, &IID_IClassFactory, (void **)&cf) : E_NOINTERFACE;
    *out = NULL;
    if (SUCCEEDED(hr))
    {
        hr = IClassFactory_CreateInstance(cf, NULL, iid, out);
        IClassFactory_Release(cf);
    }
    return hr;
}

static IStream *memory_stream(const BYTE *data, DWORD size)
{
    IStream *stream = NULL;
    LARGE_INTEGER zero = {{0}};
    if (FAILED(CreateStreamOnHGlobal(NULL, TRUE, &stream)))
        return NULL;
    IStream_Write(stream, data, size, NULL);
    IStream_Seek(stream, zero, STREAM_SEEK_SET, NULL);
    return stream;
}

static HRESULT decode_bytes(const CLSID *decoder, const BYTE *data, DWORD size)
{
    IWICBitmapDecoder *dec = NULL;
    IStream *stream = memory_stream(data, size);
    HRESULT hr = stream ? create(decoder, &IID_IWICBitmapDecoder, (void **)&dec) : E_OUTOFMEMORY;
    if (SUCCEEDED(hr))
        hr = IWICBitmapDecoder_Initialize(dec, stream, WICDecodeMetadataCacheOnDemand);
    if (stream) IStream_Release(stream);
    if (dec) IWICBitmapDecoder_Release(dec);
    return hr;
}

static void corrupt(const char *what, const CLSID *fmt, const BYTE *data, DWORD size, HRESULT want)
{
    LONG before = longjmps;
    HRESULT hr = decode_bytes(fmt, data, size);
    LONG jumps = longjmps - before;
    SAY("%s: hr=%08lx longjmps=%ld\n", what, hr, jumps);
    CHECK(hr == want, "%s: hr %08lx, want %08lx\n", what, hr, want);
    CHECK(jumps == 1, "%s: %ld longjmps, want 1 (the error did not leave through the guard)\n", what, jumps);
}

/* Encode a 4x4 BGR image with WIC, decode it back with a fresh decoder. Exercises every
 * encoder guard and the decoder guard on their non-error path. */
static void round_trip(const char *what, const CLSID *encoder, const CLSID *decoder, BOOL exact)
{
    BYTE pixels[4 * 4 * 3], back[4 * 4 * 3];
    IStream *stream = NULL;
    IWICBitmapEncoder *enc = NULL;
    IWICBitmapFrameEncode *frame = NULL;
    IPropertyBag2 *bag = NULL;
    IWICBitmapDecoder *dec = NULL;
    IWICBitmapFrameDecode *dframe = NULL;
    WICPixelFormatGUID pf = GUID_WICPixelFormat24bppBGR;
    LARGE_INTEGER zero = {{0}};
    UINT w = 0, h = 0, i;
    LONG before = longjmps;
    HRESULT hr;

    for (i = 0; i < sizeof(pixels); i++)
        pixels[i] = (BYTE)(i * 13);
    hr = CreateStreamOnHGlobal(NULL, TRUE, &stream);
    if (SUCCEEDED(hr)) hr = create(encoder, &IID_IWICBitmapEncoder, (void **)&enc);
    if (SUCCEEDED(hr)) hr = IWICBitmapEncoder_Initialize(enc, stream, WICBitmapEncoderNoCache);
    if (SUCCEEDED(hr)) hr = IWICBitmapEncoder_CreateNewFrame(enc, &frame, &bag);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_Initialize(frame, bag);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_SetSize(frame, 4, 4);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_SetPixelFormat(frame, &pf);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_WritePixels(frame, 4, 12, sizeof(pixels), pixels);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_Commit(frame);
    if (SUCCEEDED(hr)) hr = IWICBitmapEncoder_Commit(enc);
    CHECK(SUCCEEDED(hr), "%s encode: hr %08lx\n", what, hr);
    if (SUCCEEDED(hr)) hr = IStream_Seek(stream, zero, STREAM_SEEK_SET, NULL);
    if (SUCCEEDED(hr)) hr = create(decoder, &IID_IWICBitmapDecoder, (void **)&dec);
    if (SUCCEEDED(hr)) hr = IWICBitmapDecoder_Initialize(dec, stream, WICDecodeMetadataCacheOnDemand);
    if (SUCCEEDED(hr)) hr = IWICBitmapDecoder_GetFrame(dec, 0, &dframe);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameDecode_GetSize(dframe, &w, &h);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameDecode_CopyPixels(dframe, NULL, 12, sizeof(back), back);
    SAY("%s round trip: hr=%08lx %ux%u exact=%d longjmps=%ld\n", what, hr, w, h,
        SUCCEEDED(hr) && !memcmp(pixels, back, sizeof(back)), longjmps - before);
    CHECK(SUCCEEDED(hr) && w == 4 && h == 4, "%s decode after errors: hr %08lx %ux%u\n", what, hr, w, h);
    if (exact)
        CHECK(SUCCEEDED(hr) && !memcmp(pixels, back, sizeof(back)), "%s round trip: pixels differ\n", what);
    CHECK(longjmps == before, "%s round trip: unexpected longjmp\n", what);
    if (dframe) IWICBitmapFrameDecode_Release(dframe);
    if (dec) IWICBitmapDecoder_Release(dec);
    if (bag) IPropertyBag2_Release(bag);
    if (frame) IWICBitmapFrameEncode_Release(frame);
    if (enc) IWICBitmapEncoder_Release(enc);
    if (stream) IStream_Release(stream);
}

int main(void)
{
    BYTE zero_width[sizeof(png_1x1)];
    HRESULT hr;
    int pass;

    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    wic = LoadLibraryW(L"windowscodecs.dll");
    CHECK(wic != NULL, "LoadLibrary(windowscodecs) %lu\n", GetLastError());
    CHECK(wic && patch_import(wic, "msvcrt.dll", "longjmp", (void *)counting_longjmp, (void **)&real_longjmp),
          "windowscodecs.dll imports no msvcrt!longjmp to count\n");
    if (!real_longjmp)
        goto done;

    /* libpng here does not check chunk CRCs, so the bad PNG carries bad IHDR data instead
     * (width 0: "Invalid IHDR data"). */
    CopyMemory(zero_width, png_1x1, sizeof(zero_width));
    zero_width[19] = 0;
    hr = decode_bytes(&CLSID_WICPngDecoder, png_1x1, sizeof(png_1x1));
    CHECK(SUCCEEDED(hr) && longjmps == 0, "valid PNG: hr %08lx longjmps %ld\n", hr, longjmps);

    /* Twice each: the second pass shows the guard frame is clean after a longjmp. */
    for (pass = 0; pass < 2; pass++)
    {
        corrupt("png zero width", &CLSID_WICPngDecoder, zero_width, sizeof(zero_width), WINCODEC_ERR_UNKNOWNIMAGEFORMAT);
        corrupt("png truncated", &CLSID_WICPngDecoder, png_1x1, 37, WINCODEC_ERR_UNKNOWNIMAGEFORMAT);
        corrupt("jpeg no SOI", &CLSID_WICJpegDecoder, jpeg_no_soi, sizeof(jpeg_no_soi), E_FAIL);
        corrupt("jpeg empty SOF", &CLSID_WICJpegDecoder, jpeg_empty_sof, sizeof(jpeg_empty_sof), E_FAIL);
    }
    round_trip("png", &CLSID_WICPngEncoder, &CLSID_WICPngDecoder, TRUE);
    round_trip("jpeg", &CLSID_WICJpegEncoder, &CLSID_WICJpegDecoder, FALSE);
done:
    SAY("done VERDICT=%s failures=%d longjmps=%ld\n", failures ? "FAIL" : "PASS", failures, longjmps);
    return failures != 0;
}
