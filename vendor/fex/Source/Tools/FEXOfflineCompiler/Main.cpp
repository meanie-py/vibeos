// SPDX-License-Identifier: MIT
#ifndef _WIN32
#include "../FEXInterpreter/ELFCodeLoader.h"
#endif
#include <DummyHandlers.h>
#ifndef _WIN32
#include <PortabilityInfo.h>
#include <Thunks.h>
#endif

#include <FEXCore/Config/Config.h>
#include <FEXCore/Core/CodeCache.h>
#include <FEXCore/Utils/AllocatorHooks.h>
#include <FEXCore/Core/Context.h>
#include <FEXCore/Core/CoreState.h>
#include <FEXCore/Core/HostFeatures.h>
#include <FEXCore/Debug/InternalThreadState.h>
#include <FEXCore/HLE/SourcecodeResolver.h>

#include <Common/ArgumentLoader.h>
#include <Common/Config.h>
#include <Common/FEXServerClient.h>
#include <Common/HostFeatures.h>

#include <OptionParser.h>

#ifndef _WIN32
#include <elf.h>
#endif
#include <fmt/printf.h>
#include <libgen.h>

#include <fcntl.h>
#include <fstream>
#include <optional>
#include <ranges>

#ifndef _WIN32
#include <sys/mman.h>
#else
#include <Common/CPUFeatures.h>
#include <Common/Handle.h>
#include <Common/ImageTracker.h>
#include <Common/InvalidationTracker.h>
#include <Common/JITGuardPage.h>
#include <Common/Logging.h>
#include <Common/Module.h>
#include <Common/OvercommitTracker.h>
#include <Common/PortabilityInfo.h>
#include <Common/UniprocessorTSO.h>
#include <Common/CodeCacheConfigId.h> // VIBEOS PATCH (cache config id)

static std::unique_ptr<FEX::Windows::OvercommitTracker> OvercommitTracker;
#endif
static FEXCore::Core::InternalThreadState* Thread = nullptr;

#ifdef _WIN32
class AOTSyscallHandler : public FEXCore::HLE::SyscallHandler {
#else
class AOTSyscallHandler : public FEXCore::HLE::SyscallHandler, public FEX::HLE::SyscallMmapInterface {
#endif
public:
  AOTSyscallHandler(FEXCore::Context::Context& CTX, FEXCore::HLE::SyscallOSABI SyscallOSABI)
    : CTX(CTX) {
    OSABI = SyscallOSABI;
  }

  uint64_t HandleSyscall(FEXCore::Core::CpuStateFrame* Frame, FEXCore::HLE::SyscallArguments* Args) override {
    // Don't do anything
    return 0;
  }

  FEXCore::Context::Context& CTX;
#ifdef _WIN32
  FEX::Windows::ImageTracker ImageTracker {CTX, true};
  const std::unordered_map<DWORD, FEXCore::Core::InternalThreadState*> ThreadsUnused;
  FEX::Windows::InvalidationTracker InvalidationTracker {CTX, ThreadsUnused};
#else
  FEXCore::ExecutableFileInfo FileInfo;
  std::map<uint64_t, uint64_t> FileRanges;
#endif
  uintptr_t VAFileStart = 0;

  // These are no-ops implementations of the SyscallHandler API
  std::optional<FEXCore::ExecutableFileSectionInfo> LookupExecutableFileSection(FEXCore::Core::InternalThreadState*, uint64_t Address) override {
#ifndef _WIN32
    auto It = FileRanges.upper_bound(Address - VAFileStart);
    LOGMAN_THROW_A_FMT(It != FileRanges.begin(), "Could not find associated file mapping");
    --It;
    LOGMAN_THROW_A_FMT(VAFileStart + It->first + It->second > Address, "Could not find associated file mapping for {:#x}", Address);
    return FEXCore::ExecutableFileSectionInfo {FileInfo, VAFileStart, VAFileStart + It->first, VAFileStart + It->first + It->second};
#else
    return ImageTracker.LookupExecutableFileSection(Address);
#endif
  }

  FEXCore::HLE::ExecutableRangeInfo QueryGuestExecutableRange(FEXCore::Core::InternalThreadState* Thread, uint64_t Address) override {
#ifndef _WIN32
    return {0, UINT64_MAX, true};
#else
    return InvalidationTracker.QueryExecutableRange(Address);
#endif
  }

#ifndef _WIN32
  void* GuestMmap(FEXCore::Core::InternalThreadState*, void* addr, size_t Size, int prot, int Flags, int fd, off_t offset) override {
    // Force writeable to allow applying relocations
    auto Ret = mmap(addr, Size, prot | PROT_WRITE, Flags, fd, offset);
    if (Ret != MAP_FAILED && VAFileStart == 0) {
      VAFileStart = reinterpret_cast<uintptr_t>(Ret);
    }
    FileRanges[reinterpret_cast<uintptr_t>(Ret) - VAFileStart] = Size;
    return Ret;
  }

  uint64_t GuestMunmap(FEXCore::Core::InternalThreadState*, void* addr, uint64_t length) override {
    return munmap(addr, length);
  }

  void AddVirtualPage(FEXCore::Core::InternalThreadState* Thread, uint64_t addr, size_t length, int prot) override {
    LogMan::Msg::AFmt("Can't Track mmap through here");
    FEX_UNREACHABLE;
  }
#else
  void MarkOvercommitRange(uint64_t Start, uint64_t Length) override {
    OvercommitTracker->MarkRange(Start, Length);
  }
  void UnmarkOvercommitRange(uint64_t Start, uint64_t Length) override {
    OvercommitTracker->UnmarkRange(Start, Length);
  }
#endif
};

static void MsgHandler(LogMan::DebugLevels Level, const char* Message) {
  fmt::print("[{}] {}\n", LogMan::DebugLevelStr(Level), Message);
}

static void AssertHandler(const char* Message) {
  fmt::print("[A] {}\n", Message);
}

namespace FEXCore {
inline bool operator<(const ExecutableFileInfo& a, const ExecutableFileInfo& b) noexcept {
  return a.FileId < b.FileId;
}
} // namespace FEXCore

template<>
struct std::hash<FEXCore::ExecutableFileInfo> {
  std::size_t operator()(const FEXCore::ExecutableFileInfo& Val) const noexcept {
    return Val.FileId;
  }
};

// Windows requires O_BINARY, whereas on Linux it's implicit
#ifndef O_BINARY
#define O_BINARY 0
#endif

// Placeholder data to ensure the compile thread doesn't de-reference nullptr data
static FEXCore::Core::CPUState::gdt_segment gdt[32] {};
#if !defined(_WIN32) || defined(_M_ARM64EC)
static constexpr size_t DefaultCS {FEXCore::Core::CPUState::DEFAULT_USER_CS};
#else
static constexpr size_t DefaultCS {4};
#endif

static FEXCore::Core::InternalThreadState* SetupCompileThread(FEXCore::Context::Context& CTX, bool Is64Bit) {
  auto Thread = CTX.CreateThread(0, 0);

  auto Frame = Thread->CurrentFrame;
  Frame->State.segment_arrays[FEXCore::Core::CPUState::SEGMENT_ARRAY_INDEX_GDT] = &gdt[0];
  Frame->State.segment_arrays[FEXCore::Core::CPUState::SEGMENT_ARRAY_INDEX_LDT] = &gdt[0];
  Frame->State.cs_idx = DefaultCS << 3;
  auto GDT = FEXCore::Core::CPUState::GetSegmentFromIndex(Frame->State, Frame->State.cs_idx);
  FEXCore::Core::CPUState::SetGDTBase(GDT, 0);
  FEXCore::Core::CPUState::SetGDTLimit(GDT, 0xFFFFFU);
  Frame->State.cs_cached = FEXCore::Core::CPUState::CalculateGDTBase(*GDT);

  if (Is64Bit) {
    GDT->L = 1; // L = Long Mode = 64-bit
    GDT->D = 0; // D = Default Operand SIze = Reserved
  } else {
    GDT->L = 0; // L = Long Mode = 32-bit
    GDT->D = 1; // D = Default Operand Size = 32-bit
  }

  return Thread;
}

#ifdef _WIN32
static bool RelocateMappedImage(HMODULE Module) {
  const auto* NtHeaders = reinterpret_cast<FEX::Windows::ArchImageNtHeaders*>(RtlImageNtHeader(Module));
  if (!NtHeaders) {
    return false;
  }

  const auto BaseAddress = reinterpret_cast<uintptr_t>(Module);
  // VIBEOS PATCH (x64 cache generator): ImageBase by the image's own optional header.
  // ArchImageNtHeaders is the 32-bit layout outside ARM64EC, where a PE32+ ImageBase is a
  // 64-bit field at another offset: msvcrt's read as 0x7FF, every relocation went in with a
  // garbage delta, and the caches compiled from those images were of corrupted code.
  const uint64_t PreferredBase =
    NtHeaders->OptionalHeader.Magic == IMAGE_NT_OPTIONAL_HDR64_MAGIC ?
      reinterpret_cast<const IMAGE_NT_HEADERS64*>(NtHeaders)->OptionalHeader.ImageBase :
      NtHeaders->OptionalHeader.ImageBase;
  const auto Delta = static_cast<intptr_t>(BaseAddress - PreferredBase);

  // Wine will automatically relocate all DLLs to their mapped address, but PE relocations must still be applied so
  // FEXCore can correctly transform them into FEX relocations
  if (Delta == 0) {
    return true;
  }

  ULONG RelocSize = 0;
  auto* RelocBlock =
    reinterpret_cast<IMAGE_BASE_RELOCATION*>(RtlImageDirectoryEntryToData(Module, true, IMAGE_DIRECTORY_ENTRY_BASERELOC, &RelocSize));

  if (!RelocBlock || RelocSize == 0) {
    return true;
  }

  // Reprotect all sections as RW to apply relocations, saving their prior protections
  struct SectionPatchState {
    void* Address;
    SIZE_T Size;
    DWORD PreviousProtection;
  };
  std::vector<SectionPatchState> SectionStates;
  SectionStates.reserve(NtHeaders->FileHeader.NumberOfSections);

  auto* SectionHeader = IMAGE_FIRST_SECTION(NtHeaders);
  const auto* SectionHeaderEnd = SectionHeader + NtHeaders->FileHeader.NumberOfSections;
  for (; SectionHeader != SectionHeaderEnd; ++SectionHeader) {
    if (SectionHeader->SizeOfRawData == 0) {
      continue;
    }

    const auto SecAddr = reinterpret_cast<void*>(BaseAddress + SectionHeader->VirtualAddress);
    const SIZE_T SecSize = SectionHeader->Misc.VirtualSize;

    DWORD OldProt = 0;
    if (!VirtualProtect(SecAddr, SecSize, PAGE_READWRITE, &OldProt)) {
      for (const auto& State : SectionStates) {
        DWORD Ignored;
        VirtualProtect(State.Address, State.Size, State.PreviousProtection, &Ignored);
      }
      return false;
    }

    SectionStates.push_back({SecAddr, SecSize, OldProt});
  }

  // Apply relocations to all sections
  bool RelocSuccess = true;
  const uintptr_t RelocEnd = reinterpret_cast<uintptr_t>(RelocBlock) + RelocSize;
  const uint32_t ImageSize = NtHeaders->OptionalHeader.SizeOfImage;

  while (reinterpret_cast<uintptr_t>(RelocBlock) < RelocEnd && RelocBlock->SizeOfBlock) {
    if (RelocBlock->VirtualAddress >= ImageSize) {
      RelocSuccess = false;
      break;
    }

    const auto Count = (RelocBlock->SizeOfBlock - sizeof(IMAGE_BASE_RELOCATION)) / sizeof(USHORT);
    const auto PageAddress = BaseAddress + RelocBlock->VirtualAddress;

    RelocBlock = LdrProcessRelocationBlock(PageAddress, Count, reinterpret_cast<USHORT*>(RelocBlock + 1), Delta);

    if (!RelocBlock) {
      RelocSuccess = false;
      break;
    }
  }

  // Restore sections to previous protection states
  for (const auto& State : SectionStates) {
    DWORD Ignored;
    VirtualProtect(State.Address, State.Size, State.PreviousProtection, &Ignored);
  }

  if (!RelocSuccess) {
    return false;
  }

  LogMan::Msg::IFmt("Relocated image {:X} -> {:X}", PreferredBase, BaseAddress);
  return true;
}

#ifdef ARCHITECTURE_arm64ec
static void* MapView(HANDLE SectionHandle) {
  return MapViewOfFile(SectionHandle, FILE_MAP_EXECUTE | FILE_MAP_READ, 0, 0, 0);
}
#else
static void* MapView(HANDLE SectionHandle) {
  void* BaseAddress = nullptr;
  SIZE_T ViewSize = 0;
  LARGE_INTEGER Offset {};

#ifdef VIBEOS_X64_GUEST
  // VIBEOS PATCH (x64 cache generator): a 64-bit guest image may sit anywhere.
  const ULONG_PTR ZeroBits = 0;
#else
  // Map images in the lower 32-bits for WOW64 so relocations can be correctly applied
  const ULONG_PTR ZeroBits = 0x7fffffff;
#endif

  NTSTATUS Status =
    NtMapViewOfSection(SectionHandle, GetCurrentProcess(), &BaseAddress, ZeroBits, 0, &Offset, &ViewSize, ViewShare, 0, PAGE_EXECUTE_READ);

  if (Status < 0) {
    LogMan::Msg::EFmt("NtMapViewOfSection: {:#x}", static_cast<uint32_t>(Status)); // VIBEOS PATCH (cache generator)
    return nullptr;
  }

  return BaseAddress;
}
#endif

// Returns the base address of the mapped image
static std::optional<uint64_t> TryMapImage(FEX::Windows::InvalidationTracker& InvalidationTracker, FEX::Windows::ImageTracker& ImageTracker,
                                           const FEXCore::CodeMapFileId& ID, FEXCore::ExecutableFileInfo& Info) {
  {
    // VIBEOS PATCH (cache generator): GENERIC_EXECUTE too. An image section with
    // PAGE_EXECUTE_READ needs FILE_EXECUTE on the file (MmMakeFileAccess, as on Windows,
    // where LoadLibrary opens images for execute): read-only, every image was ERROR_ACCESS_DENIED.
    FEX::Windows::ScopedHandle File {CreateFileA(Info.Filename.c_str(), GENERIC_READ | GENERIC_EXECUTE | SYNCHRONIZE,
                                                 FILE_SHARE_READ | FILE_SHARE_DELETE, nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr)};
    if (!File) {
      LogMan::Msg::EFmt("Couldn't find image: {}", Info.Filename);
      return std::nullopt;
    }

    // VIBEOS PATCH (cache generator): CreateFileMapping reports failure as NULL, which a
    // ScopedHandle (empty only at INVALID_HANDLE_VALUE) took for a handle, so the failure
    // surfaced one call later as NtMapViewOfSection's STATUS_INVALID_HANDLE.
    HANDLE SectionHandle = CreateFileMappingA(*File, nullptr, SEC_IMAGE | PAGE_EXECUTE_READ, 0, 0, nullptr);
    if (!SectionHandle) {
      LogMan::Msg::EFmt("Couldn't create section for image: {} (error {})", Info.Filename, GetLastError());
      return std::nullopt;
    }
    FEX::Windows::ScopedHandle Section {SectionHandle};

    void* Mapping = MapView(*Section);
    if (!Mapping) {
      LogMan::Msg::EFmt("Couldn't map section for image: {}", Info.Filename);
      return std::nullopt;
    }

    if (!RelocateMappedImage(reinterpret_cast<HMODULE>(Mapping))) {
      LogMan::Msg::EFmt("Failed to apply image relocations");
      UnmapViewOfFile(Mapping);
      return std::nullopt;
    }

    uint64_t BaseAddress = reinterpret_cast<uint64_t>(Mapping);
    LogMan::Msg::IFmt("Mapped image: {} @ {:X}", Info.Filename, BaseAddress);

    InvalidationTracker.HandleImageMap(FEX::Windows::BaseName(Info.Filename), BaseAddress);
    ImageTracker.HandleImageMap(Info.Filename, BaseAddress, false /* unused during cache generation */);

    return BaseAddress;
  }
}

static LONG ExceptionHandler(_EXCEPTION_POINTERS* ExceptionInfo) {
  if (ExceptionInfo->ExceptionRecord->ExceptionCode == EXCEPTION_ACCESS_VIOLATION) {
    const auto FaultAddress = static_cast<uint64_t>(ExceptionInfo->ExceptionRecord->ExceptionInformation[1]);
    if (OvercommitTracker->HandleAccessViolation(FaultAddress)) {
      return EXCEPTION_CONTINUE_EXECUTION;
    }

#ifdef ARCHITECTURE_arm64ec
    ARM64_NT_CONTEXT ArmContext {};
    auto* Context = &ArmContext;
#else
    auto* Context = ExceptionInfo->ContextRecord;
#endif
    if (FEX::Windows::JITGuardPage::HandleJITGuardPage(Thread, reinterpret_cast<void*>(FaultAddress), Context->X,
                                                       reinterpret_cast<__uint128_t*>(Context->V), &Context->Pc)) {
#ifdef ARCHITECTURE_arm64ec
      auto* ECContext = reinterpret_cast<ARM64EC_NT_CONTEXT*>(ExceptionInfo->ContextRecord);
      ECContext->X0 = Context->X0;
      ECContext->X19 = Context->X19;
      ECContext->X20 = Context->X20;
      ECContext->X21 = Context->X21;
      ECContext->X22 = Context->X22;
      ECContext->X25 = Context->X25;
      ECContext->X26 = Context->X26;
      ECContext->X27 = Context->X27;
      ECContext->Fp = Context->Fp;
      ECContext->Lr = Context->Lr;
      ECContext->Sp = Context->Sp;
      ECContext->Pc = Context->Pc;

      for (size_t i = 0; i < 8; ++i) {
        memcpy(&reinterpret_cast<__uint128_t*>(ECContext->V)[8 + i], &reinterpret_cast<__uint128_t*>(Context->V)[8 + i], sizeof(uint64_t));
      }
#endif
      return EXCEPTION_CONTINUE_EXECUTION;
    }
#if !defined(ARCHITECTURE_arm64ec)
    // VIBEOS PATCH (cache generator): say where an unhandled fault came from, since the crash
    // report names only the faulting function (a memcpy in ntdll, called from who knows
    // where). Walks the frame-record chain: [fp] = caller's fp, [fp+8] = return address.
    fmt::print("[E] access violation at {:#x} (address {:#x}), lr {:#x}; frames:\n", Context->Pc, FaultAddress, Context->Lr);
    auto Fp = static_cast<uint64_t>(Context->Fp);
    for (int i = 0; i < 24 && Fp && !(Fp & 7); i++) {
      MEMORY_BASIC_INFORMATION Info;
      if (!VirtualQuery(reinterpret_cast<void*>(Fp), &Info, sizeof(Info)) || Info.State != MEM_COMMIT) {
        break;
      }
      const auto* Record = reinterpret_cast<const uint64_t*>(Fp);
      void* Base = nullptr;
      RtlPcToFileHeader(reinterpret_cast<void*>(Record[1]), &Base);
      fmt::print("[E]   {:#x} (module {:#x} + {:#x})\n", Record[1], reinterpret_cast<uint64_t>(Base),
                 Record[1] - reinterpret_cast<uint64_t>(Base));
      Fp = Record[0];
    }
#endif
  }
  return EXCEPTION_CONTINUE_SEARCH;
}

struct winsize {
  int ws_col;
};
#endif

#ifdef _WIN32
// VIBEOS PATCH (cache generator): code maps name each binary as the CPU layer saw it mapped,
// an NT device path (MemoryMappedFilenameInformation: "\device\ramdisk{...}\reactos\...",
// lower-cased by ImageTracker), which neither CreateFile nor a file stream opens. Rewrite the
// device prefix to the drive letter whose QueryDosDevice target it is.
static fextl::string OpenablePath(const fextl::string& Path) {
  if (Path.size() < 2 || Path[0] != '\\' || Path[1] == '\\') {
    return Path; // already a drive or UNC path
  }
  char Target[MAX_PATH];
  for (char Letter = 'A'; Letter <= 'Z'; Letter++) {
    const char Drive[3] = {Letter, ':', 0};
    if (!QueryDosDeviceA(Drive, Target, sizeof(Target))) {
      continue;
    }
    const size_t Length = strlen(Target);
    if (Path.size() > Length && Path[Length] == '\\' && !_strnicmp(Path.c_str(), Target, Length)) {
      return fextl::string {Drive} + Path.substr(Length);
    }
  }
  return Path;
}
#endif

// Returns filename of generated cache on success
static std::optional<std::string> GenerateSingleCache(FEXCore::ExecutableFileInfo& Binary, uint64_t CodeCacheConfigId,
                                                      fextl::set<uintptr_t> BlockList, std::string_view OutDir) {
#ifdef _WIN32
  Binary.Filename = OpenablePath(Binary.Filename); // VIBEOS PATCH (cache generator)
#endif
#ifndef _WIN32
  ELFCodeLoader Loader(Binary.Filename.c_str(), -1, "", fextl::vector<fextl::string> {Binary.Filename.c_str()},
                       fextl::vector<fextl::string> {}, nullptr, nullptr, true /* skip interpreter */);
  if (!Loader.ELFWasLoaded()) {
    fmt::print("Invalid or unsupported ELF file.\n");
    return std::nullopt;
  }
  const bool Is64Bit = Loader.Is64BitMode();
#elif defined(_M_ARM64EC) || defined(VIBEOS_X64_GUEST)
  // VIBEOS PATCH (x64 cache generator): VIBEOS_X64_GUEST builds this tool for vibeos's x64-guest
  // CPU layer (tools/fex/wowx64fex), which runs 64-bit guest code in a native arm64 process.
  const bool Is64Bit = true;
#else
  const bool Is64Bit = false;
#endif
  FEXCore::Config::Set(FEXCore::Config::CONFIG_IS64BIT_MODE, Is64Bit ? "1" : "0");

  // Load HostFeatures
#ifndef _WIN32
  auto HostFeatures = FEX::FetchHostFeatures();
#else
  const auto NtDll = GetModuleHandle("ntdll.dll");
  const bool IsWine = !!GetProcAddress(NtDll, "wine_get_version");
  auto HostFeatures = FEX::Windows::CPUFeatures::FetchHostFeatures(
#ifdef VIBEOS_X64_GUEST
    // VIBEOS PATCH (x64 cache generator): the host type wowx64fex runs its guests with, so cached
    // code is what that layer would compile (Arm64ec would add CHPE's `int 0x81`).
    IsWine, FEXCore::HostFeatures::HostTypeEnum::Wow64);
#else
    IsWine, Is64Bit ? FEXCore::HostFeatures::HostTypeEnum::Arm64ec : FEXCore::HostFeatures::HostTypeEnum::Wow64);
#endif
#endif

#ifdef _WIN32
  // VIBEOS PATCH (cache config id): name the cache by the configuration compiling it, as the
  // CPU layer names the one it looks for (Common/CodeCacheConfigId.h).
  CodeCacheConfigId = FEX::Windows::CodeCacheConfigId(HostFeatures);
#endif
  auto CTX = FEXCore::Context::Context::CreateNewContext(HostFeatures);
  CTX->GetCodeCache().InitiateCacheGeneration();

#ifdef _WIN32
  OvercommitTracker = std::make_unique<FEX::Windows::OvercommitTracker>(IsWine);
  // VIBEOS PATCH (cache generator): commit on touch, as the CPU layers do. Caching gives each
  // context a 128 MB code buffer, committed up front, one per binary: the eighth exhausted
  // vibeos's commit limit, came back null (the assert is compiled out) and the compile copied
  // its code to address 0. The tracker is replaced per binary, and the ranges with it.
  if (!IsWine) {
    FEXCore::Allocator::LazyCommitTrack = [](void* Base, size_t Size, bool Mark) {
      if (Mark) {
        OvercommitTracker->MarkRange(reinterpret_cast<uint64_t>(Base), Size);
      } else {
        OvercommitTracker->UnmarkRange(reinterpret_cast<uint64_t>(Base), Size);
      }
    };
  }

  // VIBEOS PATCH (cache config): the syscall ABI the Windows CPU layers run with. Under a Linux
  // ABI a compiled `syscall` stores the handler's return value into RAX; the Windows layers'
  // handlers write the guest's NTSTATUS into the context themselves and return 0, so cached
  // code saw every syscall succeed (an NtQueryDirectoryFile loop never ended).
  auto SyscallOSABI = FEXCore::HLE::SyscallOSABI::OS_GENERIC;
  auto SyscallHandler = std::make_unique<AOTSyscallHandler>(*CTX, SyscallOSABI);

  SyscallHandler->VAFileStart =
    TryMapImage(SyscallHandler->InvalidationTracker, SyscallHandler->ImageTracker, Binary.FileId, Binary).value_or(0);
  if (!SyscallHandler->VAFileStart) {
    return std::nullopt;
  }

  // Register exception handler for OvercommitTracker
  // VIBEOS PATCH (cache generator): once per process, not once per binary ProcessAll generates.
  static const auto Registered = AddVectoredExceptionHandler(1, ExceptionHandler);
  (void)Registered;
#else
  Loader.CalculateHWCaps(CTX.get());

  auto SyscallOSABI = Is64Bit ? FEXCore::HLE::SyscallOSABI::OS_LINUX64 : FEXCore::HLE::SyscallOSABI::OS_LINUX32;
  auto SyscallHandler = std::make_unique<AOTSyscallHandler>(*CTX, SyscallOSABI);

  // Populate relocations from ELF file
  {
    ELFParser RelocParser;
    RelocParser.ReadElf(Binary.Filename);
    Binary.Relocations = RelocParser.PopulateRelocations();
    SyscallHandler->FileInfo.Relocations = Binary.Relocations;
  }

  if (!Is64Bit) {
    const auto PageSize = sysconf(_SC_PAGESIZE);
    // Block upper address space
    FEXCore::Allocator::SetupHooks(PageSize > 0 ? PageSize : FEXCore::Utils::FEX_PAGE_SIZE);
  }
#endif

  if (!std::filesystem::exists(Binary.Filename)) {
    fmt::print("File {} does not exist\n", Binary.Filename);
    // TODO: Pressure vessel hits this
    return /*EXIT_FAILURE*/ std::nullopt;
  }

  auto SignalDelegation = std::make_unique<FEX::DummyHandlers::DummySignalDelegator>();
  CTX->SetSignalDelegator(SignalDelegation.get());
  CTX->SetSyscallHandler(SyscallHandler.get());
#ifndef _WIN32
  auto ThunkHandler = FEX::HLE::CreateThunkHandler();
  CTX->SetThunkHandler(ThunkHandler.get());
#endif

  if (!CTX->InitCore()) {
    return std::nullopt;
  }

  Thread = SetupCompileThread(*CTX, Is64Bit);

#ifndef _WIN32
  {
    auto ElfBase = Loader.LoadMainElfFile(nullptr, SyscallHandler.get(), Thread);
    if (!ElfBase.has_value()) {
      ERROR_AND_DIE_FMT("Failed to load ELF file {} ({})", Binary.Filename, Binary.FileId);
    }

    {
      ELFParser RelocParser;
      RelocParser.ReadElf(Binary.Filename);
      auto relocs32 = RelocParser.ReadRawRelocations32();

      for (auto& reloc : relocs32) {
        if (ELF32_R_TYPE(reloc.r_info) == R_386_RELATIVE) {
          // The FEX-relocation is applied on top of this during cache serialization, so this must be countered
          uint32_t val = *reinterpret_cast<uint32_t*>(SyscallHandler->VAFileStart + reloc.r_offset) + SyscallHandler->VAFileStart;
          memcpy(reinterpret_cast<uint32_t*>(SyscallHandler->VAFileStart + reloc.r_offset), &val, sizeof(val));
        } else if (ELF32_R_TYPE(reloc.r_info) == R_386_32) {
          // The FEX-relocation is applied on top of this during cache serialization, so this must be countered
          uint32_t* orig = reinterpret_cast<uint32_t*>(SyscallHandler->VAFileStart + reloc.r_offset);
          uint32_t val = *orig + reloc.r_addend + SyscallHandler->VAFileStart;
          memcpy(orig, &val, sizeof(val));
        }
      }
    }
  }
#endif

  {
    // Refuse to continue if the block list contains any out-of-bounds blocks.
    // This often indicates a corrupted code map.
    {
      auto [min_val, max_val] = std::ranges::minmax_element(BlockList, std::less {});
      auto MinBound = SyscallHandler->LookupExecutableFileSection(Thread, *min_val + SyscallHandler->VAFileStart);
      auto MaxBound = SyscallHandler->LookupExecutableFileSection(Thread, *max_val + SyscallHandler->VAFileStart);
      LOGMAN_THROW_A_FMT(MinBound && MaxBound, "Cached blocks offsets {:#x}-{:#x} out of bounds for library {} ({:016x} @ {:#x})!",
                         *min_val, *max_val, Binary.Filename, Binary.FileId, SyscallHandler->VAFileStart);
    }

    fmt::print(stderr, "Compiling code...\n");

    FEX_CONFIG_OPT(MaxInst, MAXINST);
    for (auto Addr : BlockList) {
      if (!CTX->CheckIfBlockIsCacheable(*Thread, Addr + SyscallHandler->VAFileStart, MaxInst)) {
        continue;
      }

      CTX->CompileRIP(Thread, Addr + SyscallHandler->VAFileStart);
    }

    auto Filename = fmt::format("{}{}-{:016x}", OutDir, FEXCore::CodeMap::GetBaseFilename(Binary, false), CodeCacheConfigId);
    auto FilenameNew = Filename + ".new";
    int fd = open(FilenameNew.c_str(), O_CREAT | O_WRONLY | O_BINARY, 0644);
    {
      auto Entry = SyscallHandler->LookupExecutableFileSection(Thread, SyscallHandler->VAFileStart).value();
#ifndef _WIN32
      CTX->GetCodeCache().SaveData(*Thread, fd, Entry, 0 /* TODO: Use static base address information if available */);
#else
      CTX->GetCodeCache().SaveData(*Thread, fd, Entry, SyscallHandler->VAFileStart);
#endif
    }
    close(fd);
    std::filesystem::rename(FilenameNew.c_str(), Filename.c_str());
    return Filename;
  }
}

// Command handler that parses the given code map and generates a code cache for the selected x86 binary.
// If no binary is selected explicitly, it is inferred from the code map ExecutableFileId block.
static int GenerateCache(int argc, const char** argv) {
  optparse::OptionParser Parser {};
  Parser.add_option("--outdir").set_default(FEX::Config::GetCacheDirectory() + "cache").help("Output directory for generated cache files");
  Parser.add_option("--fileid").help("Select binary to generate cache for");

  optparse::Values Options = Parser.parse_args(argc, argv);
  if (Parser.args().size() != 1) {
    Parser.print_usage();
    return 1;
  }
  const fextl::string CodeMapPath = Parser.args()[0];

  std::ifstream Codemap(CodeMapPath.c_str(), std::ios_base::binary);
  if (!Codemap) {
    fmt::print("Could not open {}\n", CodeMapPath);
    return 1;
  }

  FEXCore::ExecutableFileInfo ProgramName;
  std::map<FEXCore::ExecutableFileInfo, fextl::set<uintptr_t>> Data;
  {
    auto Parsed = FEXCore::CodeMap::ParseCodeMap(Codemap);

    // If an explicit file id is selected, use it.
    // Otherwise, fall back to an IsExecutable marker (or pick the first entry if there's only one)
    auto ExplicitFileId = strtoull(((fextl::string)Options.get("fileid")).data(), nullptr, 16);
    if (ExplicitFileId) {
      ProgramName.FileId = ExplicitFileId;
      ProgramName.Filename = Parsed.at(ExplicitFileId).Filename;
    }

    for (auto& [FileId, Contents] : Parsed) {
      if (!ExplicitFileId && (Contents.IsExecutable || Parsed.size() == 1)) {
        ProgramName.FileId = FileId;
        ProgramName.Filename = Contents.Filename;
      }
      Data.emplace(std::piecewise_construct, std::forward_as_tuple(nullptr, FileId, std::move(Contents.Filename)),
                   std::forward_as_tuple(std::move(Contents.Blocks)));
    }
  }
  if (!ProgramName.FileId) {
    fmt::print("Cannot generate cache from unsanitized code map {}", CodeMapPath);
    return 1;
  }

  for (auto& [File, Blocks] : Data) {
    if (!Blocks.empty()) {
      fmt::print("Parsed {} codemap entries for {} ({:016x})\n", Blocks.size(), File.Filename, File.FileId);
    } else {
      fmt::print("Found dependency {} ({:016x})\n", File.Filename, File.FileId);
    }
  }

  if (!Data.contains(ProgramName)) {
    throw std::runtime_error(fmt::format("Input code map {} did not contain {} ({:016x})", CodeMapPath, ProgramName.Filename, ProgramName.FileId));
  }

  fextl::string OutDir(Options.get("outdir"));
  if (!OutDir.ends_with('/')) {
    OutDir.push_back('/');
  }
  std::filesystem::create_directories(OutDir);

  const auto PortableInfo = FEX::ReadPortabilityInformation();
  FEXCore::Config::Shutdown();
#ifdef _WIN32
  // VIBEOS PATCH (cache config): a cache is valid only for the configuration that compiled it, and
  // its header checks FEX's version alone (the config id, Common/CodeCacheConfigId.h, names it), so generate with the
  // configuration the CPU layers run with: this boot's tripwire FEX options, and TSO emulation
  // off on a uniprocessor (Common/UniprocessorTSO.h, which both layers call the same way).
  FEX::Config::LoadConfig("", FEX::Windows::EnvironmentWithTripwireOptions(_environ), PortableInfo);
  FEX::Windows::DisableTSOOnUniprocessor();
#else
  char* envp[] = {nullptr};
  FEX::Config::LoadConfig("", envp, PortableInfo);
#endif

  auto NumBlocks = Data.at(ProgramName).size();
  auto GeneratedCache = GenerateSingleCache(ProgramName, 0 /* TODO: Config id */, Data.at(ProgramName), OutDir);
  if (GeneratedCache) {
    fmt::print("Successfully populated cache {} ({} blocks) via {}\n\n", GeneratedCache.value(), NumBlocks,
               std::filesystem::path {CodeMapPath}.filename().string());
  }
  return GeneratedCache ? 0 : 1;
}

/**
 * Writes aggregated code map data into a single code map file that is ready to be used for cache generation
 */
static void WriteNewCodeMap(const FEXCore::ExecutableFileInfo& File, const std::string& OutputName, const fextl::set<uintptr_t>& Blocks,
                            bool IsExecutable, const std::set<FEXCore::ExecutableFileInfo>& Dependencies) {
  fmt::print("Writing {} blocks to {}\n", Blocks.size(), OutputName);

  struct CodeMapOpener : FEXCore::CodeMapOpener {
    CodeMapOpener(const std::string& Filename) {
      FD = open(Filename.c_str(), O_CREAT | O_TRUNC | O_WRONLY | O_BINARY, 0644);
    }

    int OpenCodeMapFile() override {
      return FD;
    }

    int FD;
  };

  CodeMapOpener CodeMapOpener(OutputName);
  FEXCore::CodeMapWriter OutputCodeMap(CodeMapOpener, true);
  if (IsExecutable) {
    // List the main executable and all used libraries
    OutputCodeMap.AppendSetMainExecutable(File);

    for (auto& Dependency : Dependencies) {
      OutputCodeMap.AppendLibraryLoad(Dependency);
    }
  } else {
    // List only the library itself
    OutputCodeMap.AppendLibraryLoad(File);
  }

  for (auto& Block : Blocks) {
    OutputCodeMap.AppendBlock(FEXCore::ExecutableFileSectionInfo {File, 0}, Block);
  }
}

struct ParsedContentsAndDependencies {
  fextl::string Filename;
  fextl::set<uint64_t> Blocks;
  bool IsExecutable = false;
  std::set<FEXCore::CodeMapFileId> Dependencies;
};

/**
 * Discovers any pending code maps, parses their contents into a runtime data structure, and deletes them
 */
static std::map<FEXCore::CodeMapFileId, ParsedContentsAndDependencies> ImportPendingCodeMaps(const std::string& NewCodeMapDirectory) {
  // TODO: Handle nomb code maps
  std::map<FEXCore::CodeMapFileId, ParsedContentsAndDependencies> Result;
  for (auto& Entry : std::filesystem::directory_iterator(NewCodeMapDirectory)) {
    if (!Entry.is_regular_file()) {
      continue;
    }
    const auto Name = Entry.path().filename().string();
    if (!Name.ends_with(".bin")) {
      continue;
    }

    if (std::filesystem::file_size(Entry.path()) == 0) {
      fmt::println("Found zero-size code map {}, deleting", Name);
      std::filesystem::remove(Entry.path());
      continue;
    }

    std::ifstream Incoming(Entry.path(), std::ios_base::binary);
    if (!Incoming) {
      // VIBEOS PATCH (cache generator): a running process holds its code map open, unshared,
      // until it exits; leave the map for the next run instead of parsing an empty stream.
      fmt::print("Skipping code map {} (still being written)\n", Name);
      continue;
    }
    fmt::print("Importing new code map {}\n", Name);
    std::set<FEXCore::CodeMapFileId> Dependencies;
    std::optional<FEXCore::CodeMapFileId> ExecutableFileId;
    for (auto& [FileId, Contents] : FEXCore::CodeMap::ParseCodeMap(Incoming)) {
      auto& [Filename, Blocks, IsExecutable, _] =
        Result.emplace(std::piecewise_construct, std::forward_as_tuple(FileId), std::tuple {}).first->second;
      Filename = std::move(Contents.Filename);
      Blocks.merge(std::move(Contents.Blocks));
      IsExecutable = Contents.IsExecutable;
      if (IsExecutable) {
        LOGMAN_THROW_A_FMT(!ExecutableFileId, "Expected a unique executable identifiers per code map");
        ExecutableFileId = FileId;
      } else {
        Dependencies.insert(FileId);
      }
    }

    // Every imported code map should have had exactly one executable marker
    LOGMAN_THROW_A_FMT(ExecutableFileId, "Could not find an executable identifer in the code map");
    Result.at(*ExecutableFileId).Dependencies = std::move(Dependencies);

    // Delete imported code map
    Incoming.close();
    std::error_code RemoveError; // VIBEOS PATCH (cache generator): never throw here
    std::filesystem::remove(Entry.path(), RemoveError);
  }

  return Result;
}

/**
 * Checks and processes new code maps generated by FEX
 *
 * Processed code maps are merged into the reference ("ready") code maps
 */
static void AggregateCodeMaps(const std::string& NewCodeMapDirectory, const std::string& ReadyCodeMapDirectory) {
  auto IncomingCodeMap = ImportPendingCodeMaps(NewCodeMapDirectory);

  for (auto& [FileId, Contents] : IncomingCodeMap) {
    // For each referenced binary, add the newly referenced offsets to that binary's reference code map
    const FEXCore::ExecutableFileInfo File {nullptr, FileId, Contents.Filename};
    const auto BinaryName = std::string {FEXCore::CodeMap::GetBaseFilename(File, false)};
    auto OutputName = fmt::format("{}/{}", ReadyCodeMapDirectory, BinaryName);

    if (auto ReferenceCodeMap = std::ifstream(OutputName, std::ios_base::binary)) {
      auto PreviousBlocks = FEXCore::CodeMap::ParseCodeMap(ReferenceCodeMap).at(File.FileId).Blocks;
      auto NumPreviousBlocks = PreviousBlocks.size();
      Contents.Blocks.merge(std::move(PreviousBlocks));
      if (Contents.Blocks.size() == NumPreviousBlocks) {
        // No new blocks => skip updating
        continue;
      } else {
        fmt::println("  Found {} new blocks ({} total) in code map {} for {}", Contents.Blocks.size() - NumPreviousBlocks,
                     Contents.Blocks.size(), BinaryName, File.Filename);
      }
    }

    // Update code map
    std::set<FEXCore::ExecutableFileInfo> Dependencies;
    for (auto& Dependency : Contents.Dependencies) {
      Dependencies.emplace(nullptr, Dependency, IncomingCodeMap.at(Dependency).Filename);
    }
    WriteNewCodeMap(File, OutputName, Contents.Blocks, Contents.IsExecutable, Dependencies);
  }
}

#ifdef _WIN32
// VIBEOS PATCH (x86 cache generator): the guest machine this build compiles for. Both CPU layers
// write their code maps to the one machine-wide directory, and each generator takes its own.
#ifdef VIBEOS_X64_GUEST
constexpr WORD GuestMachine = IMAGE_FILE_MACHINE_AMD64;
#else
constexpr WORD GuestMachine = IMAGE_FILE_MACHINE_I386;
#endif
// Whether the PE file at Path is an image of GuestMachine, from its headers.
static bool IsGuestImage(const fextl::string& Path) {
  std::ifstream File(Path.c_str(), std::ios_base::binary);
  IMAGE_DOS_HEADER Dos {};
  if (!File.read(reinterpret_cast<char*>(&Dos), sizeof(Dos)) || Dos.e_magic != IMAGE_DOS_SIGNATURE) {
    return false;
  }
  DWORD Signature = 0;
  IMAGE_FILE_HEADER Header {};
  File.seekg(Dos.e_lfanew);
  if (!File.read(reinterpret_cast<char*>(&Signature), sizeof(Signature)) || Signature != IMAGE_NT_SIGNATURE ||
      !File.read(reinterpret_cast<char*>(&Header), sizeof(Header))) {
    return false;
  }
  return Header.Machine == GuestMachine;
}

// VIBEOS PATCH (cache config id): the config id `generate` will name this boot's caches with, so
// the up-to-date check below looks at the cache this configuration would load. The same config
// load and host features as GenerateCache and GenerateSingleCache.
static uint64_t GeneratorConfigId() {
  const auto PortableInfo = FEX::ReadPortabilityInformation();
  FEXCore::Config::Shutdown();
  FEX::Config::LoadConfig("", FEX::Windows::EnvironmentWithTripwireOptions(_environ), PortableInfo);
  FEX::Windows::DisableTSOOnUniprocessor();
  FEXCore::Config::Set(FEXCore::Config::CONFIG_IS64BIT_MODE, GuestMachine == IMAGE_FILE_MACHINE_AMD64 ? "1" : "0");
  const bool IsWine = !!GetProcAddress(GetModuleHandle("ntdll.dll"), "wine_get_version");
  return FEX::Windows::CodeCacheConfigId(FEX::Windows::CPUFeatures::FetchHostFeatures(IsWine, FEXCore::HostFeatures::HostTypeEnum::Wow64));
}
#endif

static int ProcessAll() {
  const auto CacheDirectory = FEX::Config::GetCacheDirectory();
  const std::string NewCodeMapDirectory = fmt::format("{}codemap/new", CacheDirectory);
  const std::string ReadyCodeMapDirectory = fmt::format("{}codemap/ready", CacheDirectory);

  // Import new code maps and aggregate them into ready code maps
  std::filesystem::create_directories(ReadyCodeMapDirectory);
  AggregateCodeMaps(NewCodeMapDirectory, ReadyCodeMapDirectory);

  // Generate caches
  fextl::string OutDir = CacheDirectory + "cache/";
  std::filesystem::create_directories(OutDir);

#ifdef _WIN32
  // VIBEOS PATCH (x64 cache generator, x86 cache generator): one cache per guest binary with merged blocks, not
  // per executable. Upstream walks executables and generates their dependencies, but a code
  // map names an executable only once a block of its own was compiled, so most arrive
  // nameless and took their DLLs with them; and the cache is machine-wide on vibeos, so a
  // DLL's blocks are worth caching whichever program ran them. Both CPU layers write their
  // maps here: each generator takes the binaries of its own guest machine and leaves the rest.
  const uint64_t ConfigId = GeneratorConfigId();
  fmt::println("Cache config id {:016x}", ConfigId);
  for (auto& Entry : std::filesystem::directory_iterator(ReadyCodeMapDirectory)) {
    std::ifstream CodeMap(Entry.path(), std::ios_base::binary);
    for (auto& [FileId, Contents] : FEXCore::CodeMap::ParseCodeMap(CodeMap)) {
      if (Contents.Blocks.empty() || Contents.Filename.empty()) {
        continue;
      }
      const FEXCore::ExecutableFileInfo File {nullptr, FileId, Contents.Filename};
      const auto BinaryName = FEXCore::CodeMap::GetBaseFilename(File, false);
      if (!IsGuestImage(OpenablePath(Contents.Filename))) {
        continue;
      }
      const auto CacheFilename = fmt::format("{}{}-{:016x}", OutDir, BinaryName, ConfigId);
      std::error_code ec;
      const auto MapTime = std::filesystem::last_write_time(Entry.path(), ec);
      if (!ec && std::filesystem::last_write_time(CacheFilename, ec) > MapTime && !ec) {
        fmt::println("Cache up to date: {}", BinaryName);
        continue;
      }
      const auto FileIdArg = fmt::format("{:016x}", FileId);
      const auto MapPath = Entry.path().string();
      std::vector<const char*> GenerateArgs {"generate", "--fileid", FileIdArg.c_str(), "--outdir", OutDir.c_str(), MapPath.c_str()};
      if (GenerateCache(GenerateArgs.size(), GenerateArgs.data()) != 0) {
        fmt::println("ERROR: Cache generation failed for {}", BinaryName);
      }
    }
  }
  return 0;
#endif
  // Iterate over all executables (.exe).
  // These determine the emulator configuration to use when compiling dependencies.
  for (auto& Entry : std::filesystem::directory_iterator(ReadyCodeMapDirectory)) {
    std::ifstream CodeMap(Entry.path(), std::ios_base::binary);
    auto Parsed = FEXCore::CodeMap::ParseCodeMap(CodeMap);
    auto ExecutableIt = std::ranges::find_if(Parsed, [](const auto& Entry) { return Entry.second.IsExecutable; });
    if (ExecutableIt == Parsed.end()) {
      // Skip libraries; they're only processed as dependencies of a main executable
      continue;
    }

    fmt::println("\nChecking caches for executable {}", ExecutableIt->second.Filename);

    // TODO: Compute the cache config id from the active FEX configuration
    uint64_t CodeCacheConfigId = 0;

    auto GetCacheFilename = [&](const FEXCore::ExecutableFileInfo& File) {
      return fmt::format("{}{}-{:016x}", OutDir, FEXCore::CodeMap::GetBaseFilename(File, false), CodeCacheConfigId);
    };

    // Check the main binary and all of its dependencies
    for (auto& [FileId, Contents] : Parsed) {
      const FEXCore::ExecutableFileInfo File {nullptr, FileId, Contents.Filename};
      std::error_code ec;
      const auto BinaryName = FEXCore::CodeMap::GetBaseFilename(File, false);
      const auto MergedCodeMapFilename = fmt::format("{}/{}", ReadyCodeMapDirectory, BinaryName);
      const auto LastCodeMapUpdate = std::filesystem::last_write_time(MergedCodeMapFilename, ec);
      if (ec) {
        // No reference code map exists for this dependency yet, so there's nothing to generate a cache from
        continue;
      }

      if (std::filesystem::last_write_time(GetCacheFilename(File), ec) > LastCodeMapUpdate && !ec) {
        fmt::println("  Cache up to date: {}", BinaryName);
        continue;
      }

      // TODO: Also check for matching FEX version from cache header

      fmt::println("  {} cache: {}", ec ? "Generating" : "Updating outdated", BinaryName);

      // Defer to GenerateCache
      const auto FileIdArg = fmt::format("{:016x}", FileId);
      std::vector<const char*> GenerateArgs {
        "generate", "--fileid", FileIdArg.c_str(), "--outdir", OutDir.c_str(), MergedCodeMapFilename.c_str(),
      };
      if (GenerateCache(GenerateArgs.size(), GenerateArgs.data()) != 0) {
        fmt::println("ERROR: Cache generation failed for {}", BinaryName);
      }
    }
  }

  return 0;
}

int main(int argc, char** argv) {
  // VIBEOS PATCH (cache generator logging): this tool's own stdout handlers on Windows too.
  // FEX::Windows::Logging::Init reads SilentLog before any config is loaded, from a null meta
  // layer: the tool died at start with an access violation in MetaLayer::GetConv, printing
  // nothing. And its log goes to a file under %LOCALAPPDATA% (or Wine's debug channel), where
  // a caller capturing this tool's output (appstorm) never sees it.
  LogMan::Throw::InstallHandler(AssertHandler);
  LogMan::Msg::InstallHandler(MsgHandler);
  // Unbuffered, so a caller reading a pipe sees progress as it happens rather than at exit.
  setvbuf(stdout, nullptr, _IONBF, 0);
  setvbuf(stderr, nullptr, _IONBF, 0);

  std::vector<const char*> Args {argv + 1, argv + argc};
  auto CommandName = std::string {basename(argv[0])} + " " + (argc > 1 ? argv[1] : "");
  if (!Args.empty()) {
    Args[0] = CommandName.c_str();
  }

  if (argc >= 2 && argv[1] == std::string_view {"generate"}) {
    return GenerateCache(argc - 1, Args.data());
  } else if (argc >= 2 && argv[1] == std::string_view {"process-all"}) {
    return ProcessAll();
  } else {
    fmt::print("Usage: {} <command>\n\n", basename(argv[0]));
    fmt::print("Commands:\n");
    fmt::print("  generate\tTrigger cache generation from combined code map\n");
    fmt::print("  process-all\tProcess all new code maps and update all caches\n");
    return EXIT_FAILURE;
  }
}
