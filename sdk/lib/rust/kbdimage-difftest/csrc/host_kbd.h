/* Host prelude for the genuine kbdlayout.c loader (539b424a612, lines 239-1111 minus
 * KbdLoadImage). LLP64 Windows widths on an LP64/ILP32 Linux host. */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t BYTE, UCHAR, *PBYTE; typedef uint16_t WORD, USHORT, WCHAR, *PUSHORT;
typedef uint32_t ULONG, DWORD, UINT, *PULONG; typedef int32_t LONG, INT, BOOL, NTSTATUS, *PBOOL;
typedef uint64_t ULONG64, ULONGLONG; typedef uintptr_t ULONG_PTR, SIZE_T; typedef intptr_t INT_PTR;
typedef void VOID, *PVOID; typedef WCHAR *LPWSTR; typedef const char *PCSTR;
#define TRUE 1
#define FALSE 0
#define CONST const
#define NTAPI
#define FASTCALL
#define _In_
#define _In_opt_
#define _Out_
#define _Inout_
#define _Inout_opt_
#define C_ASSERT(e) _Static_assert(e, #e)
#define FIELD_OFFSET(t, f) ((ULONG)__builtin_offsetof(t, f))
#define TYPE_ALIGNMENT(t) _Alignof(t)
#define RTL_NUMBER_OF(a) (sizeof(a) / sizeof((a)[0]))
#define min(a, b) ((a) < (b) ? (a) : (b))
#define RtlZeroMemory(p, n) memset((p), 0, (n))
#define RtlCopyMemory(d, s, n) memcpy((d), (s), (n))
#define RtlEqualMemory(a, b, n) (memcmp((a), (b), (n)) == 0)
#define ERR(...) ((void)0)
#define TRACE(...) ((void)0)
#define _SEH2_TRY
#define _SEH2_EXCEPT(x) if (0)
#define _SEH2_END
#define _SEH2_YIELD(x) x
#define _SEH2_GetExceptionCode() 0
#define _SEH2_VOLATILE volatile
#define PagedPool 1
#define ExAllocatePoolZero(t, n, tag) calloc(1, (n))
#define ExFreePoolWithTag(p, tag) free(p)
#define NTDDI_VERSION 0x05010000
#define NTDDI_WINXP 0x05010000
/* winnt.h PE structures */
#define IMAGE_DOS_SIGNATURE 0x5A4D
#define IMAGE_NT_SIGNATURE 0x00004550
#define IMAGE_SIZEOF_SHORT_NAME 8
#define IMAGE_NT_OPTIONAL_HDR32_MAGIC 0x10b
#define IMAGE_NT_OPTIONAL_HDR64_MAGIC 0x20b
#define IMAGE_FILE_MACHINE_I386 0x014c
#define IMAGE_FILE_MACHINE_ARMNT 0x01c4
#define IMAGE_FILE_MACHINE_AMD64 0x8664
#define IMAGE_FILE_MACHINE_ARM64 0xAA64
typedef struct { WORD e_magic, e_cblp, e_cp, e_crlc, e_cparhdr, e_minalloc, e_maxalloc, e_ss, e_sp,
  e_csum, e_ip, e_cs, e_lfarlc, e_ovno, e_res[4], e_oemid, e_oeminfo, e_res2[10]; LONG e_lfanew; } IMAGE_DOS_HEADER, *PIMAGE_DOS_HEADER;
typedef struct { WORD Machine, NumberOfSections; DWORD TimeDateStamp, PointerToSymbolTable, NumberOfSymbols;
  WORD SizeOfOptionalHeader, Characteristics; } IMAGE_FILE_HEADER;
typedef struct { DWORD VirtualAddress, Size; } IMAGE_DATA_DIRECTORY;
typedef struct { WORD Magic; BYTE MajorLinkerVersion, MinorLinkerVersion; DWORD SizeOfCode, SizeOfInitializedData,
  SizeOfUninitializedData, AddressOfEntryPoint, BaseOfCode, BaseOfData, ImageBase, SectionAlignment, FileAlignment;
  WORD MajorOperatingSystemVersion, MinorOperatingSystemVersion, MajorImageVersion, MinorImageVersion,
  MajorSubsystemVersion, MinorSubsystemVersion; DWORD Win32VersionValue, SizeOfImage, SizeOfHeaders, CheckSum;
  WORD Subsystem, DllCharacteristics; DWORD SizeOfStackReserve, SizeOfStackCommit, SizeOfHeapReserve,
  SizeOfHeapCommit, LoaderFlags, NumberOfRvaAndSizes; IMAGE_DATA_DIRECTORY DataDirectory[16]; } IMAGE_OPTIONAL_HEADER32;
typedef struct { WORD Magic; BYTE MajorLinkerVersion, MinorLinkerVersion; DWORD SizeOfCode, SizeOfInitializedData,
  SizeOfUninitializedData, AddressOfEntryPoint, BaseOfCode; ULONGLONG ImageBase; DWORD SectionAlignment, FileAlignment;
  WORD MajorOperatingSystemVersion, MinorOperatingSystemVersion, MajorImageVersion, MinorImageVersion,
  MajorSubsystemVersion, MinorSubsystemVersion; DWORD Win32VersionValue, SizeOfImage, SizeOfHeaders, CheckSum;
  WORD Subsystem, DllCharacteristics; ULONGLONG SizeOfStackReserve, SizeOfStackCommit, SizeOfHeapReserve,
  SizeOfHeapCommit; DWORD LoaderFlags, NumberOfRvaAndSizes; IMAGE_DATA_DIRECTORY DataDirectory[16]; } IMAGE_OPTIONAL_HEADER64;
typedef struct { DWORD Signature; IMAGE_FILE_HEADER FileHeader; IMAGE_OPTIONAL_HEADER32 OptionalHeader; } IMAGE_NT_HEADERS32, *PIMAGE_NT_HEADERS32;
typedef struct { DWORD Signature; IMAGE_FILE_HEADER FileHeader; IMAGE_OPTIONAL_HEADER64 OptionalHeader; } IMAGE_NT_HEADERS64, *PIMAGE_NT_HEADERS64;
#ifdef __LP64__
typedef IMAGE_NT_HEADERS64 IMAGE_NT_HEADERS, *PIMAGE_NT_HEADERS;
#else
typedef IMAGE_NT_HEADERS32 IMAGE_NT_HEADERS, *PIMAGE_NT_HEADERS;
#endif
typedef struct { BYTE Name[8]; union { DWORD PhysicalAddress, VirtualSize; } Misc; DWORD VirtualAddress, SizeOfRawData,
  PointerToRawData, PointerToRelocations, PointerToLinenumbers; WORD NumberOfRelocations, NumberOfLinenumbers;
  DWORD Characteristics; } IMAGE_SECTION_HEADER, *PIMAGE_SECTION_HEADER;
#define IMAGE_FIRST_SECTION(nt) ((PIMAGE_SECTION_HEADER)((ULONG_PTR)(nt) + FIELD_OFFSET(IMAGE_NT_HEADERS, OptionalHeader) + (nt)->FileHeader.SizeOfOptionalHeader))
_Static_assert(sizeof(IMAGE_NT_HEADERS64) == 264, "nt64");
_Static_assert(sizeof(IMAGE_NT_HEADERS32) == 248, "nt32");
_Static_assert(sizeof(IMAGE_SECTION_HEADER) == 40, "sec");
#include "kbd.h"
