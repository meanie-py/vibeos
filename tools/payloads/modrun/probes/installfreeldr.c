/*
 * installfreeldr probe for suites/installfreeldr.yaml. Staged twice: as installfreeldr_c_probe.exe
 * it drives the pre-flip C (installfreeldr_c.exe, from c_oracle.cmake), as
 * installfreeldr_probe.exe the shipped Rust (installfreeldr.exe); the suite stages both exes
 * beside the probes, since the installer ships only on the bootcd. Smoke never runs it.
 *
 * A volume name that is not `X:` is opened as given, so the installer can run against a disk
 * IMAGE FILE: the probe writes one per case into %TEMP% (else C:\) -- sector 0 a recognisable
 * BPB, the rest a pattern -- runs `installer <image> <fs_type>`, and prints the exit code and
 * the installer's stdout (minus the `file:line: ` prefix, which names install.c in one variant
 * and install.rs in the other).
 *
 * `errors` (no argument): the cases that fail before writing -- both variants, byte for byte.
 * `install`: every image is then checked against the installer's documented effect, computed
 * here from fat.bin/fat32.bin (staged beside the probe) and the image's own BPB. The C never
 * finishes these: BackupBootSector's `<image>\bootsect.NNN` cannot exist under a FILE, and its
 * inverted test retries every error but ALREADY_EXISTS forever (installfreeldr-rust fixes it).
 */
#include <windows.h>
#include <stdio.h>
#include <string.h>

#define SECTORS 32

static char dir[MAX_PATH], exe[MAX_PATH], exe_dir[MAX_PATH];

static void image_bytes(unsigned char *img, unsigned seed)
{
    int s, i;
    for (s = 0; s < SECTORS; s++) {
        unsigned char *buf = img + 512 * s;
        for (i = 0; i < 512; i++)
            buf[i] = (unsigned char)(i * 7 + s * 13 + seed);
        if (s == 0) {
            buf[0] = 0xEB; buf[1] = 0x3C; buf[2] = 0x90;
            memcpy(buf + 3, "MSWIN4.1", 8);  /* OEM name: inside the BPB both lengths copy */
            buf[510] = 0x55; buf[511] = 0xAA;
        }
    }
}

static int make_image(const char *path, unsigned seed)
{
    static unsigned char img[512 * SECTORS];
    FILE *f = fopen(path, "wb");
    if (!f)
        return 0;
    image_bytes(img, seed);
    fwrite(img, 1, sizeof img, f);
    fclose(f);
    return 1;
}

static int read_file(const char *path, unsigned char *buf, int len)
{
    FILE *f = fopen(path, "rb");
    int n;
    if (!f)
        return -1;
    n = (int)fread(buf, 1, len, f);
    fclose(f);
    return n;
}

/* The installer's documented effect, computed independently of it: the boot sector becomes
 * fat.bin (fat32.bin: sector 0 from its first 512 bytes, sector 14 from the second) with the
 * volume's own BPB kept -- bytes 3..62 for FAT, 3..90 for FAT32 -- and nothing else changes.
 * fs is NULL for "the image must be untouched". Prints the first sector that differs. */
static void verify(const char *id, const char *image, const char *fs, unsigned seed)
{
    static unsigned char want[512 * SECTORS], got[512 * SECTORS], bin[1024];
    char path[MAX_PATH];
    int s;
    image_bytes(want, seed);
    if (fs) {
        int fat32 = _stricmp(fs, "fat32") == 0, bpb = fat32 ? 87 : 59;
        unsigned char keep[90];
        sprintf(path, "%s%s.bin", exe_dir, fat32 ? "fat32" : "fat");
        if (read_file(path, bin, sizeof bin) != (fat32 ? 1024 : 512)) {
            printf("%s: verify: cannot read %s\n", id, path);
            return;
        }
        memcpy(keep, want + 3, bpb);
        memcpy(want, bin, 512);
        memcpy(want + 3, keep, bpb);
        if (fat32)
            memcpy(want + 512 * 14, bin + 512, 512);
    }
    if (read_file(image, got, sizeof got) != (int)sizeof got) {
        printf("%s: verify: image short or gone\n", id);
        return;
    }
    for (s = 0; s < SECTORS; s++)
        if (memcmp(want + 512 * s, got + 512 * s, 512)) {
            printf("%s: verify: sector %d differs\n", id, s);
            return;
        }
    printf("%s: verify ok\n", id);
}

/* Print the installer's output line by line, with any `<file>:<line>: ` prefix dropped. */
static void print_output(const char *log)
{
    char line[512];
    FILE *f = fopen(log, "rb");
    if (!f) {
        printf("  (no output file)\n");
        return;
    }
    while (fgets(line, sizeof line, f)) {
        char *p = line, *colon;
        size_t n = strlen(line);
        while (n && (line[n - 1] == '\n' || line[n - 1] == '\r'))
            line[--n] = 0;
        /* "<path>.c:53: " / "<path>.rs:53: " -- the C and the Rust name different files */
        if ((colon = strstr(p, ": ")) && (strstr(p, ".c:") || strstr(p, ".rs:")) &&
            colon < p + n && strchr(p, ':') < colon)
            p = colon + 2;
        printf("  out: %s\n", p);
    }
    fclose(f);
}

static void run_case(const char *id, const char *fs, int with_image, unsigned seed,
                     const char *effect)
{
    char image[MAX_PATH], log[MAX_PATH], cmd[3 * MAX_PATH];
    STARTUPINFOA si;
    PROCESS_INFORMATION pi;
    SECURITY_ATTRIBUTES sa = {sizeof sa, NULL, TRUE};
    HANDLE out;
    DWORD code = 0xdead;

    sprintf(image, "%s\\%s.img", dir, id);
    sprintf(log, "%s\\%s.log", dir, id);
    DeleteFileA(image);
    if (with_image && !make_image(image, seed)) {
        printf("%s: cannot create image (%lu)\n", id, GetLastError());
        return;
    }
    if (fs)
        sprintf(cmd, "\"%s\" \"%s\" %s", exe, image, fs);
    else
        sprintf(cmd, "\"%s\" \"%s\"", exe, image);

    out = CreateFileA(log, GENERIC_WRITE, FILE_SHARE_READ, &sa, CREATE_ALWAYS, 0, NULL);
    memset(&si, 0, sizeof si);
    si.cb = sizeof si;
    si.dwFlags = STARTF_USESTDHANDLES;
    si.hStdOutput = out;
    si.hStdError = out;
    si.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    if (!CreateProcessA(NULL, cmd, NULL, NULL, TRUE, 0, NULL, dir, &si, &pi)) {
        printf("%s: CreateProcess failed (%lu)\n", id, GetLastError());
        CloseHandle(out);
        return;
    }
    if (WaitForSingleObject(pi.hProcess, 30000) != WAIT_OBJECT_0) {
        TerminateProcess(pi.hProcess, 99);
        printf("%s: TIMEOUT\n", id);
    }
    GetExitCodeProcess(pi.hProcess, &code);
    CloseHandle(pi.hThread);
    CloseHandle(pi.hProcess);
    CloseHandle(out);

    printf("%s: exit %ld\n", id, (long)code);
    print_output(log);
    if (with_image)
        verify(id, image, effect, seed);
}

int main(int argc, char **argv)
{
    char me[MAX_PATH], *slash;
    const char *variant;

    GetModuleFileNameA(NULL, me, sizeof me);
    variant = strstr(me, "installfreeldr_c_probe") ? "c" : "rust";
    strcpy(exe, me);
    if ((slash = strrchr(exe, '\\')))
        slash[1] = 0;
    strcpy(exe_dir, exe);
    strcat(exe, strcmp(variant, "c") == 0 ? "installfreeldr_c.exe" : "installfreeldr.exe");
    if (GetFileAttributesA(exe) == INVALID_FILE_ATTRIBUTES) {
        printf("installer missing: %s\n", strcmp(variant, "c") == 0 ? "c" : "rust");
        return 1;
    }

    /* ONE directory for both variants: the installer prints the image path ("Opening volume
     * '%s'"), so it must be the same string. Each case recreates its image first. */
    /* %TEMP% may name a directory that exists but is not writable (the livecd), so each
     * candidate is PROVED by writing a file in it, as the tftpd probe does. */
    {
        char tmp[MAX_PATH], test[MAX_PATH];
        int c, ok = 0;
        FILE *f;
        GetTempPathA(sizeof tmp, tmp);
        for (c = 0; c < 2 && !ok; c++) {
            const char *root = c == 0 ? tmp : "C:\\";
            size_t n = strlen(root);
            sprintf(dir, "%s%sifl_probe", root, n && root[n - 1] == '\\' ? "" : "\\");
            CreateDirectoryA(dir, NULL);
            sprintf(test, "%s\\w.tmp", dir);
            if ((f = fopen(test, "wb"))) {
                fclose(f);
                DeleteFileA(test);
                ok = 1;
            }
        }
        if (!ok) {
            printf("no writable directory for the images\n");
            return 1;
        }
    }

    /* `errors`: both variants, compared byte for byte. `install`: the Rust alone, each image
     * checked against fat.bin/fat32.bin -- the C never finishes these, see the suite. */
    if (argc > 1 && strcmp(argv[1], "install") == 0) {
        run_case("fat", "fat", 1, 1, "fat");
        run_case("fat32", "fat32", 1, 2, "fat32");
        run_case("fat_upper", "FAT", 1, 3, "fat");  /* _tcsicmp: case-insensitive */
        run_case("unknown_fs", "ntfs", 1, 4, NULL); /* "File system type ntfs unknown." */
    } else {
        run_case("missing_image", "fat", 0, 5, NULL); /* OpenVolume fails */
        run_case("too_few_args", NULL, 1, 6, NULL);   /* usage, image untouched */
    }
    printf("probe done\n");
    return 0;
}
