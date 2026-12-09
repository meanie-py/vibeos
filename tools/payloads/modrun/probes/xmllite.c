/* modrun probe: xmllite (dll/win32/xmllite -> xmllite-rust), shipping Rust against the
 * pre-flip C.
 *
 * Staged twice: as xmllite_c.exe it loads xmllite_c.dll (the C oracle) from its directory,
 * as xmllite_probe.exe the system xmllite.dll. Every entry point comes from GetProcAddress on
 * that one module and only values are printed, so the two runs diff byte for byte.
 *
 * Aimed at what the port changed by hand and Wine's suite grades thinly:
 *  - the C's one-bit fields, now packed accessors: xmlreaderinput.pending (a stream that
 *    returns E_PENDING), xmlwriteroutput.written and xmlwriter.{bomwritten, starttagopen,
 *    textnode} (BOM on/off, self-closing vs open start tags, text-then-indent);
 *  - strval / reader_position, now Copy: every node's name/prefix/uri/value and its
 *    line/position, and ReadValueChunk's in-place length edit;
 *  - the UTF-8 / UTF-16LE BOM tables (0xef.. as u8) and the encoding-name map;
 *  - m_alloc/m_realloc/m_free on both paths: a counting IMalloc, and NULL (the CRT).
 */
#define COBJMACROS
#include <windows.h>
#include <objbase.h>
#include <initguid.h>
#include <xmllite.h>
#include <stdio.h>

typedef HRESULT(WINAPI *CREATE)(REFIID, void **, IMalloc *);
typedef HRESULT(WINAPI *CREATE_OUT_NAME)(IUnknown *, IMalloc *, LPCWSTR, IXmlWriterOutput **);
typedef HRESULT(WINAPI *CREATE_IN_NAME)(IUnknown *, IMalloc *, LPCWSTR, BOOL, LPCWSTR,
                                        IXmlReaderInput **);

static HMODULE dll;
static CREATE create_reader, create_writer;

/* ---- a counting IMalloc: the allocation pattern must match too ---- */
static LONG n_alloc, n_realloc, n_free;
static HRESULT WINAPI ma_qi(IMalloc *m, REFIID r, void **p) { *p = m; return S_OK; }
static ULONG WINAPI ma_addref(IMalloc *m) { return 2; }
static ULONG WINAPI ma_release(IMalloc *m) { return 1; }
static void *WINAPI ma_alloc(IMalloc *m, SIZE_T n) { n_alloc++; return HeapAlloc(GetProcessHeap(), 0, n); }
static void *WINAPI ma_realloc(IMalloc *m, void *p, SIZE_T n)
{
    n_realloc++;
    return p ? HeapReAlloc(GetProcessHeap(), 0, p, n) : HeapAlloc(GetProcessHeap(), 0, n);
}
static void WINAPI ma_free(IMalloc *m, void *p) { n_free++; HeapFree(GetProcessHeap(), 0, p); }
static SIZE_T WINAPI ma_size(IMalloc *m, void *p) { return HeapSize(GetProcessHeap(), 0, p); }
static int WINAPI ma_did(IMalloc *m, void *p) { return 1; }
static void WINAPI ma_min(IMalloc *m) {}
static IMallocVtbl ma_vtbl = {ma_qi, ma_addref, ma_release, ma_alloc, ma_realloc,
                              ma_free, ma_size, ma_did, ma_min};
static IMalloc counting = {&ma_vtbl};

/* ---- a sequential stream over a byte buffer, optionally E_PENDING once mid-way ---- */
typedef struct
{
    ISequentialStream iface;
    const BYTE *data;
    ULONG len, pos, chunk, pend_at;
    BOOL pended;
} memstream;

static HRESULT WINAPI ms_qi(ISequentialStream *s, REFIID r, void **p)
{
    if (IsEqualGUID(r, &IID_IUnknown) || IsEqualGUID(r, &IID_ISequentialStream))
    {
        *p = s;
        return S_OK;
    }
    *p = NULL;
    return E_NOINTERFACE;
}
static ULONG WINAPI ms_addref(ISequentialStream *s) { return 2; }
static ULONG WINAPI ms_release(ISequentialStream *s) { return 1; }
static HRESULT WINAPI ms_read(ISequentialStream *s, void *buf, ULONG cb, ULONG *got)
{
    memstream *m = (memstream *)s;
    ULONG n;
    if (m->pend_at && !m->pended && m->pos >= m->pend_at)
    {
        m->pended = TRUE;
        if (got) *got = 0;
        return E_PENDING;
    }
    n = m->len - m->pos;
    if (n > cb) n = cb;
    if (m->chunk && n > m->chunk) n = m->chunk;
    memcpy(buf, m->data + m->pos, n);
    m->pos += n;
    if (got) *got = n;
    return n ? S_OK : S_FALSE;
}
static HRESULT WINAPI ms_write(ISequentialStream *s, const void *buf, ULONG cb, ULONG *put)
{
    return E_NOTIMPL;
}
static ISequentialStreamVtbl ms_vtbl = {ms_qi, ms_addref, ms_release, ms_read, ms_write};

static const char *type_name(XmlNodeType t)
{
    switch (t)
    {
    case XmlNodeType_None: return "none";
    case XmlNodeType_Element: return "elem";
    case XmlNodeType_Attribute: return "attr";
    case XmlNodeType_Text: return "text";
    case XmlNodeType_CDATA: return "cdata";
    case XmlNodeType_ProcessingInstruction: return "pi";
    case XmlNodeType_Comment: return "comment";
    case XmlNodeType_DocumentType: return "doctype";
    case XmlNodeType_Whitespace: return "ws";
    case XmlNodeType_EndElement: return "end";
    case XmlNodeType_XmlDeclaration: return "decl";
    default: return "?";
    }
}

/* Escape a WCHAR string for one-line output: printable ASCII as is, the rest as \uXXXX. */
static void put_w(const WCHAR *s, UINT n)
{
    UINT i;
    putchar('\'');
    for (i = 0; s && i < n; i++)
    {
        if (s[i] >= 0x20 && s[i] < 0x7f && s[i] != '\\' && s[i] != '\'')
            putchar((char)s[i]);
        else
            printf("\\u%04x", s[i]);
    }
    putchar('\'');
}

static void node_line(IXmlReader *r, XmlNodeType t)
{
    const WCHAR *s;
    UINT n, line = 0, pos = 0, depth = 0;
    printf("  %s", type_name(t));
    if (SUCCEEDED(IXmlReader_GetQualifiedName(r, &s, &n))) { printf(" q="); put_w(s, n); }
    if (SUCCEEDED(IXmlReader_GetPrefix(r, &s, &n)) && n) { printf(" p="); put_w(s, n); }
    if (SUCCEEDED(IXmlReader_GetNamespaceUri(r, &s, &n)) && n) { printf(" ns="); put_w(s, n); }
    if (SUCCEEDED(IXmlReader_GetValue(r, &s, &n)) && n) { printf(" v="); put_w(s, n); }
    IXmlReader_GetLineNumber(r, &line);
    IXmlReader_GetLinePosition(r, &pos);
    IXmlReader_GetDepth(r, &depth);
    printf(" @%u:%u d%u", line, pos, depth);
    if (t == XmlNodeType_Element)
        printf(" empty=%d", IXmlReader_IsEmptyElement(r));
    printf("\n");
}

/* Read a whole document, every node and every attribute. */
static void read_doc(const char *name, const BYTE *data, ULONG len, ULONG chunk, ULONG pend_at,
                     IMalloc *ma, BOOL chunked_value)
{
    memstream st = {{&ms_vtbl}, data, len, 0, chunk, pend_at, FALSE};
    IXmlReader *r = NULL;
    XmlNodeType t;
    HRESULT hr;
    int guard = 0;
    LONG_PTR state = -1;

    n_alloc = n_realloc = n_free = 0;
    hr = create_reader(&IID_IXmlReader, (void **)&r, ma);
    printf("read %s create %08lx\n", name, hr);
    if (FAILED(hr)) return;
    IXmlReader_SetProperty(r, XmlReaderProperty_DtdProcessing, DtdProcessing_Parse);
    hr = IXmlReader_SetInput(r, (IUnknown *)&st.iface);
    printf("  setinput %08lx\n", hr);
    while (guard++ < 200)
    {
        hr = IXmlReader_Read(r, &t);
        if (hr == E_PENDING)
        {
            printf("  pending\n");
            continue;
        }
        if (hr != S_OK)
            break;
        if (chunked_value && t == XmlNodeType_Text)
        {
            WCHAR buf[4];
            UINT got = 0;
            HRESULT h2;
            printf("  text chunks:");
            do
            {
                h2 = IXmlReader_ReadValueChunk(r, buf, 3, &got);
                printf(" %08lx", h2);
                put_w(buf, got);
            } while (h2 == S_OK && got);
            printf("\n");
            node_line(r, t); /* what GetValue says after the chunks consumed it */
            continue;
        }
        node_line(r, t);
        if (t == XmlNodeType_Element || t == XmlNodeType_XmlDeclaration)
        {
            UINT na = 0;
            IXmlReader_GetAttributeCount(r, &na);
            if (na && IXmlReader_MoveToFirstAttribute(r) == S_OK)
            {
                do
                    node_line(r, XmlNodeType_Attribute);
                while (IXmlReader_MoveToNextAttribute(r) == S_OK);
                IXmlReader_MoveToElement(r);
            }
        }
    }
    IXmlReader_GetProperty(r, XmlReaderProperty_ReadState, &state);
    printf("  end %08lx state %ld\n", hr, (long)state);
    IXmlReader_Release(r);
    if (ma)
        printf("  malloc alloc=%ld realloc=%ld free=%ld\n", n_alloc, n_realloc, n_free);
}

/* ---- writer: a growable HGLOBAL stream, dumped as hex ---- */
static void dump_stream(IStream *s)
{
    HGLOBAL g;
    STATSTG st;
    BYTE *p;
    ULONG i;
    IStream_Stat(s, &st, STATFLAG_NONAME);
    GetHGlobalFromStream(s, &g);
    p = GlobalLock(g);
    printf("  bytes %lu:", st.cbSize.LowPart);
    for (i = 0; i < st.cbSize.LowPart; i++)
        printf("%02x", p[i]);
    printf("\n");
    GlobalUnlock(g);
}

static IXmlWriter *new_writer(const char *name, IStream **out, const WCHAR *encoding, BOOL bom,
                              BOOL indent, BOOL omit, IMalloc *ma)
{
    IXmlWriter *w = NULL;
    HRESULT hr;
    CreateStreamOnHGlobal(NULL, TRUE, out);
    hr = create_writer(&IID_IXmlWriter, (void **)&w, ma);
    printf("write %s create %08lx\n", name, hr);
    if (FAILED(hr)) return NULL;
    IXmlWriter_SetProperty(w, XmlWriterProperty_ByteOrderMark, bom);
    IXmlWriter_SetProperty(w, XmlWriterProperty_Indent, indent);
    IXmlWriter_SetProperty(w, XmlWriterProperty_OmitXmlDeclaration, omit);
    if (encoding)
    {
        CREATE_OUT_NAME cn =
            (CREATE_OUT_NAME)GetProcAddress(dll, "CreateXmlWriterOutputWithEncodingName");
        IXmlWriterOutput *o = NULL;
        hr = cn((IUnknown *)*out, ma, encoding, &o);
        printf("  output %08lx\n", hr);
        hr = IXmlWriter_SetOutput(w, (IUnknown *)o);
        if (o) IUnknown_Release(o);
    }
    else
        hr = IXmlWriter_SetOutput(w, (IUnknown *)*out);
    printf("  setoutput %08lx\n", hr);
    return w;
}

#define W(call) printf("  %-14s %08lx\n", #call, (call))

static void write_tree(const char *name, const WCHAR *encoding, BOOL bom, BOOL indent, BOOL omit)
{
    IStream *s;
    IXmlWriter *w = new_writer(name, &s, encoding, bom, indent, omit, NULL);
    if (!w) return;
    W(IXmlWriter_WriteStartDocument(w, XmlStandalone_Yes));
    W(IXmlWriter_WriteStartElement(w, NULL, L"root", L"urn:a"));
    W(IXmlWriter_WriteAttributeString(w, L"x", L"k", L"urn:x", L"a<b&\"c\""));
    W(IXmlWriter_WriteStartElement(w, NULL, L"empty", NULL));
    W(IXmlWriter_WriteEndElement(w));
    W(IXmlWriter_WriteStartElement(w, NULL, L"t", NULL));
    W(IXmlWriter_WriteString(w, L"1 < 2 & é中"));
    W(IXmlWriter_WriteCharEntity(w, 0x263a));
    W(IXmlWriter_WriteSurrogateCharEntity(w, 0xdc00, 0xd83d));
    W(IXmlWriter_WriteEndElement(w));
    W(IXmlWriter_WriteComment(w, L"c--x"));
    W(IXmlWriter_WriteCData(w, L"a]]>b"));
    W(IXmlWriter_WriteProcessingInstruction(w, L"pi", L"go"));
    W(IXmlWriter_WriteElementString(w, NULL, L"es", NULL, L"v"));
    W(IXmlWriter_WriteFullEndElement(w));
    W(IXmlWriter_WriteEndDocument(w));
    W(IXmlWriter_Flush(w));
    /* After the document is closed: the writer's state machine must refuse. */
    W(IXmlWriter_WriteStartElement(w, NULL, L"late", NULL));
    dump_stream(s);
    IXmlWriter_Release(w);
    IStream_Release(s);
}

/* reader -> writer: writer_write_node / WriteNode over a parsed document. */
static void copy_doc(const char *name, const char *xml, IMalloc *ma)
{
    memstream st = {{&ms_vtbl}, (const BYTE *)xml, (ULONG)strlen(xml), 0, 0, 0, FALSE};
    IXmlReader *r = NULL;
    IStream *s;
    IXmlWriter *w;
    n_alloc = n_realloc = n_free = 0;
    w = new_writer(name, &s, NULL, FALSE, FALSE, TRUE, ma);
    if (!w) return;
    create_reader(&IID_IXmlReader, (void **)&r, ma);
    IXmlReader_SetInput(r, (IUnknown *)&st.iface);
    W(IXmlWriter_WriteNode(w, r, TRUE));
    W(IXmlWriter_Flush(w));
    dump_stream(s);
    IXmlReader_Release(r);
    IXmlWriter_Release(w);
    IStream_Release(s);
    if (ma)
        printf("  malloc alloc=%ld realloc=%ld free=%ld\n", n_alloc, n_realloc, n_free);
}

static const char doc_plain[] =
    "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n"
    "<!-- head -->\n"
    "<a:root xmlns:a=\"urn:a\" xmlns=\"urn:d\" x='1' a:y=\"2&amp;3\">\n"
    "  <child>t&lt;e&#x41;&#66;xt</child>\n"
    "  <e/><e attr=\"\" />\n"
    "  <![CDATA[ <raw> ]]>\n"
    "  <?target some data?>\n"
    "  <deep><deeper><deepest>z</deepest></deeper></deep>\n"
    "</a:root>\n";

static const char doc_bad[] = "<r>\n  <open>\n    <x a=\"1\" a=\"2\"/>\n</r>";
static const char doc_text[] = "<r>abcdefghij</r>";
static const char doc_dtd[] =
    "<?xml version=\"1.0\"?><!DOCTYPE r [<!ENTITY e \"x\">]><r>&e;</r>";

int main(void)
{
    WCHAR self[MAX_PATH];
    DWORD len = GetModuleFileNameW(NULL, self, MAX_PATH);
    BYTE buf[1024];
    ULONG n, i;

    if (len > 6 && !lstrcmpiW(self + len - 6, L"_c.exe"))
    {
        lstrcpyW(self + len - 4, L".dll");
        dll = LoadLibraryW(self);
    }
    else
        dll = LoadLibraryW(L"xmllite.dll");
    if (!dll)
    {
        printf("LoadLibrary failed %lu\n", GetLastError());
        return 1;
    }
    CoInitialize(NULL);
    create_reader = (CREATE)GetProcAddress(dll, "CreateXmlReader");
    create_writer = (CREATE)GetProcAddress(dll, "CreateXmlWriter");

    read_doc("plain", (const BYTE *)doc_plain, sizeof(doc_plain) - 1, 0, 0, NULL, FALSE);
    /* 7-byte reads: every token boundary lands mid-buffer; plus one E_PENDING mid-document */
    read_doc("chunked", (const BYTE *)doc_plain, sizeof(doc_plain) - 1, 7, 0, &counting, FALSE);
    read_doc("pending", (const BYTE *)doc_plain, sizeof(doc_plain) - 1, 16, 48, &counting, FALSE);
    read_doc("bad", (const BYTE *)doc_bad, sizeof(doc_bad) - 1, 0, 0, NULL, FALSE);
    read_doc("valuechunk", (const BYTE *)doc_text, sizeof(doc_text) - 1, 0, 0, NULL, TRUE);
    read_doc("dtd", (const BYTE *)doc_dtd, sizeof(doc_dtd) - 1, 0, 0, NULL, FALSE);

    /* UTF-8 with BOM */
    buf[0] = 0xef; buf[1] = 0xbb; buf[2] = 0xbf;
    memcpy(buf + 3, doc_text, sizeof(doc_text) - 1);
    read_doc("utf8bom", buf, 3 + sizeof(doc_text) - 1, 0, 0, NULL, FALSE);
    /* UTF-16LE with BOM, and without (start-symbol detection) */
    buf[0] = 0xff; buf[1] = 0xfe;
    for (i = 0, n = 2; doc_text[i]; i++) { buf[n++] = doc_text[i]; buf[n++] = 0; }
    read_doc("utf16bom", buf, n, 0, 0, NULL, FALSE);
    read_doc("utf16", buf + 2, n - 2, 0, 0, NULL, FALSE);

    write_tree("utf8", NULL, FALSE, FALSE, FALSE);
    write_tree("indent-bom", NULL, TRUE, TRUE, FALSE);
    write_tree("utf16", L"utf-16", TRUE, TRUE, TRUE);
    write_tree("ascii", L"us-ascii", FALSE, FALSE, FALSE);
    write_tree("bogus-enc", L"no-such-encoding", FALSE, FALSE, FALSE);
    copy_doc("copy", doc_plain, &counting);

    CoUninitialize();
    printf("probe done\n");
    return 0;
}
