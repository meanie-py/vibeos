/* modrun probe: dwrite (dll/directx/wine/dwrite -> dwrite-rust) against its pre-flip C.
 *
 * Windowed Chrome (ladder rung 3) died in the Rust dwrite on its first UI text: an access
 * violation in msvcrt's _wcsicmp reading address 0x10, called from create_matching_font
 * under IDWriteFontFallback::MapCharacters. Headless Chrome never draws UI text, which is why
 * rungs 1-2 kept passing while that path went untested. This drives the same API the way
 * Chrome's UI does: the factory, the system font collection (family count and lookups), and
 * the system font fallback over Latin, CJK, Arabic, Cyrillic and an emoji, with no base
 * family, an empty one, a real one and a missing one. Values only, so the two outputs diff
 * byte for byte. */
#include "dx_probe.h"
#include <dwrite_2.h>

typedef HRESULT(WINAPI *CREATE)(DWRITE_FACTORY_TYPE, REFIID, IUnknown **);

/* A minimal IDWriteTextAnalysisSource over one string, as a text layout hands MapCharacters. */
struct source {
    IDWriteTextAnalysisSource iface;
    const WCHAR *text;
    UINT32 len;
};

static HRESULT WINAPI src_qi(IDWriteTextAnalysisSource *iface, REFIID riid, void **out)
{
    if (IsEqualIID(riid, &IID_IUnknown) || IsEqualIID(riid, &IID_IDWriteTextAnalysisSource)) {
        *out = iface;
        return S_OK;
    }
    *out = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI src_addref(IDWriteTextAnalysisSource *iface) { (void)iface; return 2; }
static ULONG WINAPI src_release(IDWriteTextAnalysisSource *iface) { (void)iface; return 1; }
static HRESULT WINAPI src_text_at(IDWriteTextAnalysisSource *iface, UINT32 pos, const WCHAR **text,
                                  UINT32 *len)
{
    struct source *s = (struct source *)iface;
    if (pos >= s->len) {
        *text = NULL;
        *len = 0;
    } else {
        *text = s->text + pos;
        *len = s->len - pos;
    }
    return S_OK;
}
static HRESULT WINAPI src_text_before(IDWriteTextAnalysisSource *iface, UINT32 pos,
                                      const WCHAR **text, UINT32 *len)
{
    struct source *s = (struct source *)iface;
    if (pos == 0 || pos > s->len) {
        *text = NULL;
        *len = 0;
    } else {
        *text = s->text;
        *len = pos;
    }
    return S_OK;
}
static DWRITE_READING_DIRECTION WINAPI src_dir(IDWriteTextAnalysisSource *iface)
{
    (void)iface;
    return DWRITE_READING_DIRECTION_LEFT_TO_RIGHT;
}
static HRESULT WINAPI src_locale(IDWriteTextAnalysisSource *iface, UINT32 pos, UINT32 *len,
                                 const WCHAR **locale)
{
    struct source *s = (struct source *)iface;
    *len = pos < s->len ? s->len - pos : 0;
    *locale = L"en-us";
    return S_OK;
}
static HRESULT WINAPI src_numsub(IDWriteTextAnalysisSource *iface, UINT32 pos, UINT32 *len,
                                 IDWriteNumberSubstitution **sub)
{
    struct source *s = (struct source *)iface;
    *len = pos < s->len ? s->len - pos : 0;
    *sub = NULL;
    return S_OK;
}
static IDWriteTextAnalysisSourceVtbl src_vtbl = {
    src_qi, src_addref, src_release, src_text_at, src_text_before, src_dir, src_locale, src_numsub,
};

static void family_name(const char *tag, IDWriteFont *font)
{
    IDWriteFontFamily *family = NULL;
    IDWriteLocalizedStrings *names = NULL;
    WCHAR name[128] = L"";
    UINT32 n = 0;
    if (FAILED(IDWriteFont_GetFontFamily(font, &family))) {
        printf("%s family: none\n", tag);
        return;
    }
    if (SUCCEEDED(IDWriteFontFamily_GetFamilyNames(family, &names))) {
        n = IDWriteLocalizedStrings_GetCount(names);
        IDWriteLocalizedStrings_GetString(names, 0, name, 128);
        IDWriteLocalizedStrings_Release(names);
    }
    printf("%s family: %ls (%u names) weight=%d style=%d\n", tag, name, n,
           (int)IDWriteFont_GetWeight(font), (int)IDWriteFont_GetStyle(font));
    IDWriteFontFamily_Release(family);
}

int main(void)
{
    static const WCHAR *const texts[] = {
        L"Hello", L"\x4e2d\x6587\x5b57", L"\x0645\x0631\x062d\x0628\x0627",
        L"\x041f\x0440\x0438\x0432\x0435\x0442", L"\xd83d\xde00 ok", L"a\x4e2d" L"b",
    };
    static const WCHAR *const bases[] = {NULL, L"", L"Tahoma", L"Segoe UI", L"No Such Font"};
    static const WCHAR *const lookups[] = {L"Tahoma", L"tahoma", L"Arial", L"Segoe UI", L""};
    IDWriteFactory *factory = NULL;
    IDWriteFactory2 *factory2 = NULL;
    IDWriteFontCollection *collection = NULL;
    IDWriteFontFallback *fallback = NULL;
    CREATE create;
    unsigned t, b, i;

    dx_load(L"dwrite");
    create = (CREATE)dx_proc("DWriteCreateFactory");
    HR("create factory", create(DWRITE_FACTORY_TYPE_SHARED, &IID_IDWriteFactory,
                                (IUnknown **)&factory));
    if (!factory)
        return DONE();
    HR("system collection", IDWriteFactory_GetSystemFontCollection(factory, &collection, FALSE));
    if (collection) {
        printf("families %u\n", IDWriteFontCollection_GetFontFamilyCount(collection));
        for (i = 0; i < sizeof lookups / sizeof *lookups; i++) {
            UINT32 index = 0xdead;
            BOOL exists = 2;
            HRESULT hr = IDWriteFontCollection_FindFamilyName(collection, lookups[i], &index, &exists);
            printf("find \"%ls\" hr=%08lx exists=%d found=%d\n", lookups[i], (unsigned long)hr,
                   exists, index != 0xffffffffu);
        }
    }
    HR("factory2", IDWriteFactory_QueryInterface(factory, &IID_IDWriteFactory2, (void **)&factory2));
    if (factory2) {
        HR("system fallback", IDWriteFactory2_GetSystemFontFallback(factory2, &fallback));
    }
    if (fallback) {
        for (t = 0; t < sizeof texts / sizeof *texts; t++) {
            for (b = 0; b < sizeof bases / sizeof *bases; b++) {
                struct source s = {{&src_vtbl}, texts[t], (UINT32)wcslen(texts[t])};
                UINT32 mapped = 0xdead;
                IDWriteFont *font = NULL;
                float scale = -1.0f;
                char tag[64];
                HRESULT hr;
                printf("map text%u base%u ...\n", t, b);
                hr = IDWriteFontFallback_MapCharacters(fallback, &s.iface, 0, s.len, NULL, bases[b],
                                                       DWRITE_FONT_WEIGHT_NORMAL,
                                                       DWRITE_FONT_STYLE_NORMAL,
                                                       DWRITE_FONT_STRETCH_NORMAL, &mapped, &font,
                                                       &scale);
                printf("map text%u base%u hr=%08lx mapped=%u/%u scale=%d font=%d\n", t, b,
                       (unsigned long)hr, mapped, s.len, (int)(scale * 100), font != NULL);
                snprintf(tag, sizeof tag, "map text%u base%u", t, b);
                if (font) {
                    family_name(tag, font);
                    IDWriteFont_Release(font);
                }
            }
        }
        IDWriteFontFallback_Release(fallback);
    }
    if (collection)
        IDWriteFontCollection_Release(collection);
    if (factory2)
        IDWriteFactory2_Release(factory2);
    IDWriteFactory_Release(factory);
    return DONE();
}
