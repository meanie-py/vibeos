/* dumpinfo: summarize every minidump in a directory to stdout, so a crash that Crashpad caught
 * (and so never reached the kernel's unhandled-exception print) is readable from the serial:
 * the exception record, the faulting thread's RIP/RSP, the module list, and every stack slot
 * of that thread pointing into a module (as module+offset), and Crashpad's annotations (Chrome's
 * crash keys: a DumpWithoutCrashing, code 0x0517a7ed, says why only there). Raw parsing, no
 * dbghelp: the guest's dbghelp is not the thing under test. Usage: dumpinfo <dir> */
#include <windows.h>
#include <stdio.h>
#include <string.h>

#pragma pack(push, 4)
typedef struct { DWORD Sig, Ver, NStreams, DirRva, CheckSum, Time; ULONG64 Flags; } Hdr;
typedef struct { DWORD Type, Size, Rva; } Dir;
typedef struct { ULONG64 Base; DWORD Size, CheckSum, Time, NameRva; BYTE rest[108 - 24]; } Mod;
typedef struct { DWORD ThreadId, align; DWORD Code, Flags; ULONG64 Rec, Addr; DWORD NParams, align2; ULONG64 Info[15]; DWORD CtxSize, CtxRva; } Exc;
typedef struct { DWORD ThreadId, Suspend, PriClass, Pri; ULONG64 Teb; ULONG64 StackStart; DWORD StackSize, StackRva; DWORD CtxSize, CtxRva; } Thr;
typedef struct { DWORD SizeOfHeader, SizeOfEntry; ULONG64 N; } MemInfoHdr;
typedef struct { ULONG64 Base, AllocBase; DWORD AllocProtect, pad1; ULONG64 Size; DWORD State, Protect, Type, pad2; } MemInfo;
#pragma pack(pop)

static int where(ULONG64 a, char *out, int n);

/* The memory-info stream (16): every VA region of the process, as VirtualQuery saw it. */
static MemInfo *minfo; static ULONG64 nminfo; static DWORD minfo_stride;

static void region(const char *why, MemInfo *m)
{
    char w[192] = "";
    where(m->AllocBase, w, sizeof w);
    printf("[DUMPINFO] region %s base=%llx size=%llx alloc=%llx allocprot=%lx state=%lx prot=%lx type=%lx %s\n",
           why, (unsigned long long)m->Base, (unsigned long long)m->Size, (unsigned long long)m->AllocBase,
           m->AllocProtect, m->State, m->Protect, m->Type, w);
}

/* The region holding `a`, if the dump says. */
static void region_of(const char *why, ULONG64 a)
{
    ULONG64 i;
    for (i = 0; i < nminfo; i++) {
        MemInfo *m = (MemInfo *)((BYTE *)minfo + i * minfo_stride);
        if (a >= m->Base && a - m->Base < m->Size) { region(why, m); return; }
    }
}

static BYTE *g; static DWORD gn; static Mod *mods; static DWORD nmods;

static void modname(DWORD rva, char *out, int n)
{
    DWORD len = *(DWORD *)(g + rva) / 2, i; WCHAR *w = (WCHAR *)(g + rva + 4); const WCHAR *base = w;
    for (i = 0; i < len; i++) if (w[i] == L'\\') base = w + i + 1;
    WideCharToMultiByte(CP_ACP, 0, base, (int)(len - (base - w)), out, n - 1, NULL, NULL);
    out[n - 1] = 0; out[len - (base - w) < (DWORD)n ? len - (base - w) : (DWORD)n - 1] = 0;
}

static int where(ULONG64 a, char *out, int n)
{
    DWORD i; char nm[128];
    for (i = 0; i < nmods; i++)
        if (a >= mods[i].Base && a < mods[i].Base + mods[i].Size) {
            modname(mods[i].NameRva, nm, sizeof(nm));
            _snprintf(out, n, "%s+0x%llx", nm, (unsigned long long)(a - mods[i].Base));
            return 1;
        }
    return 0;
}

/* Bytes at an RVA, or NULL when the span is outside the file. */
static BYTE *at(DWORD rva, DWORD len) { return rva < gn && len <= gn - rva ? g + rva : NULL; }

/* MinidumpUTF8String {DWORD length; char bytes[]} / MinidumpByteArray, printed as text. */
static void putbytes(DWORD rva)
{
    DWORD *len = (DWORD *)at(rva, 4), i; BYTE *b;
    if (!len || !(b = at(rva + 4, *len))) { printf("?"); return; }
    for (i = 0; i < *len && i < 400; i++) putchar(b[i] >= 0x20 && b[i] < 0x7f ? b[i] : '.');
}

/* MinidumpSimpleStringDictionary {count; {key rva, value rva}[]}. */
static void dict(const char *what, DWORD rva, DWORD size)
{
    DWORD *n = (DWORD *)at(rva, 4), i, *kv;
    if (!size || !n || !(kv = (DWORD *)at(rva + 4, *n * 8))) return;
    for (i = 0; i < *n; i++) {
        printf("[DUMPINFO] %s ", what); putbytes(kv[2 * i]); printf(" = "); putbytes(kv[2 * i + 1]); printf("\n");
    }
}

/* The Crashpad info stream (0x43500001): process-wide simple annotations, then per module its
 * simple annotations and annotation objects ({name rva; WORD type, reserved; value rva}). */
static void crashpad(DWORD rva, DWORD size)
{
    DWORD *ci = (DWORD *)at(rva, size >= 52 ? 52 : 0), *ml, i, j;
    if (!ci) return;
    /* version, report_id[4], client_id[4], simple_annotations {size, rva}, module_list {size, rva} */
    dict("annotation", ci[10], ci[9]);
    if (!ci[11] || !(ml = (DWORD *)at(ci[12], 4))) return;
    for (i = 0; i < ml[0]; i++) {
        DWORD *ent = (DWORD *)at(ci[12] + 4 + i * 12, 12), *m, *al;
        char nm[128] = "?";
        if (!ent || !(m = (DWORD *)at(ent[2], 28))) continue;
        if (ent[0] < nmods) modname(mods[ent[0]].NameRva, nm, sizeof nm);
        dict(nm, m[4], m[3]);
        if (m[5] && (al = (DWORD *)at(m[6], 4)))
            for (j = 0; j < al[0]; j++) {
                DWORD *a = (DWORD *)at(m[6] + 4 + j * 12, 12);
                if (!a) break;
                printf("[DUMPINFO] %s key ", nm); putbytes(a[0]);
                printf(" (type %lu) = ", a[1] & 0xffff); putbytes(a[2]); printf("\n");
            }
    }
}

static void one(const char *path)
{
    HANDLE f = CreateFileA(path, GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, OPEN_EXISTING, 0, NULL);
    DWORD i, got; Hdr *h; Dir *d; Exc *e = NULL; Thr *thr = NULL; DWORD nthr = 0; char w[192];
    printf("[DUMPINFO] file %s\n", path);
    if (f == INVALID_HANDLE_VALUE) { printf("[DUMPINFO] cannot open (%lu)\n", GetLastError()); return; }
    gn = GetFileSize(f, NULL); g = HeapAlloc(GetProcessHeap(), 0, gn);
    ReadFile(f, g, gn, &got, NULL); CloseHandle(f);
    h = (Hdr *)g;
    if (got < sizeof(Hdr) || h->Sig != 0x504d444d) { printf("[DUMPINFO] not a minidump (%lu bytes)\n", got); return; }
    d = (Dir *)(g + h->DirRva); mods = NULL; nmods = 0; minfo = NULL; nminfo = 0;
    for (i = 0; i < h->NStreams; i++) {
        if (d[i].Type == 4) { nmods = *(DWORD *)(g + d[i].Rva); mods = (Mod *)(g + d[i].Rva + 4); }
        if (d[i].Type == 6) e = (Exc *)(g + d[i].Rva);
        if (d[i].Type == 3) { nthr = *(DWORD *)(g + d[i].Rva); thr = (Thr *)(g + d[i].Rva + 4); }
        if (d[i].Type == 16) {
            MemInfoHdr *mh = (MemInfoHdr *)at(d[i].Rva, sizeof(MemInfoHdr));
            if (mh && mh->SizeOfEntry >= sizeof(MemInfo) &&
                at(d[i].Rva + mh->SizeOfHeader, (DWORD)(mh->N * mh->SizeOfEntry))) {
                minfo = (MemInfo *)(g + d[i].Rva + mh->SizeOfHeader);
                nminfo = mh->N; minfo_stride = mh->SizeOfEntry;
            }
        }
    }
    for (i = 0; i < h->NStreams; i++)
        if (d[i].Type == 0x43500001) crashpad(d[i].Rva, d[i].Size);
    for (i = 0; i < nmods; i++) { modname(mods[i].NameRva, w, sizeof(w)); printf("[DUMPINFO] module %016llx %08lx %s\n", (unsigned long long)mods[i].Base, mods[i].Size, w); }
    if (!e) { printf("[DUMPINFO] no exception stream\n"); return; }
    w[0] = 0; where(e->Addr, w, sizeof(w));
    printf("[DUMPINFO] exception tid=%lu code=0x%08lx flags=0x%lx addr=%016llx %s nparams=%lu",
           e->ThreadId, e->Code, e->Flags, (unsigned long long)e->Addr, w, e->NParams);
    for (i = 0; i < e->NParams && i < 15; i++) printf(" p%lu=%llx", i, (unsigned long long)e->Info[i]);
    printf("\n");
    if (e->CtxSize >= 0x100) {
        CONTEXT *c = (CONTEXT *)(g + e->CtxRva);
        printf("[DUMPINFO] rip=%016llx rsp=%016llx rbp=%016llx rax=%llx rbx=%llx rcx=%llx rdx=%llx r8=%llx r9=%llx\n",
               c->Rip, c->Rsp, c->Rbp, c->Rax, c->Rbx, c->Rcx, c->Rdx, c->R8, c->R9);
        /* The rest of the GPRs: a CHECK's subject usually lives in a callee-saved register
         * (PartitionAlloc's "pointer not in any pool" free check holds it in rdi). */
        printf("[DUMPINFO] rsi=%llx rdi=%llx r10=%llx r11=%llx r12=%llx r13=%llx r14=%llx r15=%llx\n",
               c->Rsi, c->Rdi, c->R10, c->R11, c->R12, c->R13, c->R14, c->R15);
        /* What each candidate pointer lives in: PartitionAlloc's no-pool CHECK fires on a
         * pointer just past its regular pool (0x8_0000_0000 + 32 GiB), so name that region's
         * owner, and list everything around the pool's end. */
        printf("[DUMPINFO] memory-info regions: %llu\n", (unsigned long long)nminfo);
        region_of("rbx", c->Rbx); region_of("rdi", c->Rdi); region_of("rsi", c->Rsi);
        region_of("r12", c->R12); region_of("r13", c->R13); region_of("r14", c->R14); region_of("r15", c->R15);
        {
            ULONG64 i;
            for (i = 0; i < nminfo; i++) {
                MemInfo *m = (MemInfo *)((BYTE *)minfo + i * minfo_stride);
                if (m->Base + m->Size > 0x800000000ull && m->Base < 0x1100000000ull) region("pool-end", m);
            }
        }
        for (i = 0; i < nthr; i++) {
            ULONG64 *s, k, n;
            if (thr[i].ThreadId != e->ThreadId) continue;
            s = (ULONG64 *)(g + thr[i].StackRva); n = thr[i].StackSize / 8;
            /* The first words at rsp raw: a CHECK's operands (a result struct, an error code)
             * are usually locals of the faulting frame. */
            if (c->Rsp >= thr[i].StackStart && c->Rsp + 0x100 <= thr[i].StackStart + thr[i].StackSize) {
                ULONG64 *r = (ULONG64 *)(g + thr[i].StackRva + (c->Rsp - thr[i].StackStart)); int q;
                for (q = 0; q < 32; q += 4)
                    printf("[DUMPINFO] rsp+%03x %016llx %016llx %016llx %016llx\n", q * 8,
                           (unsigned long long)r[q], (unsigned long long)r[q + 1], (unsigned long long)r[q + 2], (unsigned long long)r[q + 3]);
            }
            /* Names on the stack: a delay-load failure hook keeps the DLL name in a local buffer. */
            {
                BYTE *sb = (BYTE *)s; DWORD j, run = 0;
                for (j = 0; j < thr[i].StackSize; j++) {
                    if (sb[j] >= 0x20 && sb[j] < 0x7f) { run++; continue; }
                    if (run >= 5 && (sb[j - 4] == '.' || run >= 12)) {
                        char str[256]; DWORD L = run < 255 ? run : 255;
                        memcpy(str, sb + j - run, L); str[L] = 0;
                        if (strstr(str, ".dll") || strstr(str, ".DLL")) printf("[DUMPINFO] stack string \"%s\"\n", str);
                    }
                    run = 0;
                }
            }
            for (k = c->Rsp >= thr[i].StackStart ? (c->Rsp - thr[i].StackStart) / 8 : 0; k < n; k++)
                if (where(s[k], w, sizeof(w)))
                    printf("[DUMPINFO] stack +%04llx %016llx %s\n", (unsigned long long)(k * 8 - (c->Rsp - thr[i].StackStart)), (unsigned long long)s[k], w);
        }
    }
}

int main(int argc, char **argv)
{
    WIN32_FIND_DATAA fd; HANDLE fh; char pat[MAX_PATH], p[MAX_PATH]; int n = 0;
    if (argc < 2) return 2;
    _snprintf(pat, sizeof(pat), "%s\\*.dmp", argv[1]);
    fh = FindFirstFileA(pat, &fd);
    if (fh != INVALID_HANDLE_VALUE) {
        do { _snprintf(p, sizeof(p), "%s\\%s", argv[1], fd.cFileName); one(p); n++; } while (FindNextFileA(fh, &fd));
        FindClose(fh);
    }
    printf("[DUMPINFO] %d dump(s) in %s\n", n, argv[1]);
    return 0;
}
