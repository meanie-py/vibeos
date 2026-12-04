// SPDX-License-Identifier: MIT
// VIBEOS PATCH (code cache loading): this whole file. FEX's Windows ImageTracker stops at TODOs for
// loading code caches ("CodeCache::LoadCache, RegisterMappedCodeBuffer", "EnableLoadedSection"),
// so the CPU layers load them here: vibeos's tools/fex/wowx64fex (x86-64 guests, where this was
// written) and WOW64/Module.cpp (x86 guests). Each DLL that includes it gets its own state.
#pragma once

#include <FEXCore/Config/Config.h>
#include <FEXCore/Core/CodeCache.h>
#include <FEXCore/Core/Context.h>
#include <FEXCore/Core/HostFeatures.h>
#include <FEXCore/Utils/TypeDefines.h>
#include <FEXCore/fextl/fmt.h>
#include <FEXCore/fextl/memory.h>
#include <FEXCore/fextl/string.h>

#include <atomic>
#include <cstdlib>
#include <cwchar>
#include <filesystem>
#include <mutex>
#include <span>
#include <string>
#include <vector>

#include <windef.h>
#include <winternl.h>

#include "Common/Config.h"
#include "CodeCacheConfigId.h"
#include "Handle.h"
#include "UniprocessorTSO.h"

// FEX's code cache, loaded per image (docs/engineering/wow64-x64-guest-design.md, item 7).
// With EnableCodeCachingWIP, the ImageTracker writes a code map of the blocks this process
// compiled (codemap\new under FEX's cache directory, machine-wide on vibeos), fexcachegen64.exe
// turns maps into one cache per image (cache\<fileid>-<configid>), and this loads that cache
// when the image maps: its blocks go into the lookup cache, so they are never compiled here.
// FEX's Windows ImageTracker stops at TODOs for the loading half, and expects a per-executable
// directory that the generator's `process-all` never writes, so the frontend does it, in the
// generator's layout.
//
// Lazily, with EnableLazyCodeCachingWIP: the code starts reserved and inaccessible, and the
// access violation of the first execution of a page commits, relocates and publishes it
// (FinalizeCodePages, a vibeos patch on Windows). Eagerly, each process would hold a private,
// relocated copy of every cached block of every image it maps.
namespace FEX::Windows::CodeCacheFiles {
struct Loaded {
  std::span<std::byte> File;
  fextl::unique_ptr<FEXCore::MappedCodeCacheFile> Code;
};
inline std::mutex Lock;            // the list, and every page finalization (one at a time, as on Linux)
inline std::vector<Loaded> Caches; // never shrinks: a thread may still run cached code of an unmapped image
inline std::atomic<bool> Any;      // whether an access violation need look at all
inline uint64_t Images, Blocks, PagesFinalized;
// Which configuration's caches this process can run (Common/CodeCacheConfigId.h): set from the
// config and host features the context is created with, as the generator names what it writes.
inline uint64_t ConfigId;
// The context and the CPU layer's log tag, from Init.
inline FEXCore::Context::Context* Ctx;
inline const char* Tag = "FEX";
// Caches built with the image (docs/engineering/wow64-x64-guest-design.md, item 7): the host
// stages a training boot's caches into <SystemRoot>\fex-emu\cache with this marker beside them.
// Such a boot loads them, lazily, without the tripwire, and writes no code maps: nothing would
// consume them, and every process would leave one behind on the boot volume.
inline constexpr const char* ImageMarker = "image-caches.txt";
inline bool ImageMode;

// Before the context exists (it reads the caching options when constructed). An explicit
// FEX_ENABLECODECACHINGWIP, in the environment or the tripwire, is a training or A/B run: leave
// it to do what it says, maps included.
inline void ConfigureImageMode() {
  if (getenv("FEX_ENABLECODECACHINGWIP") || UniprocessorTSODetail::ForEachTripwireToken([](const wchar_t* Text, size_t Length) {
        return Length > 25 && !wcsncmp(Text, L"FEX_ENABLECODECACHINGWIP=", 25);
      })) {
    return;
  }
  std::error_code ec;
  if (!std::filesystem::exists(FEX::Config::GetCacheDirectory() + ImageMarker, ec) || ec) {
    return;
  }
  ImageMode = true;
  FEXCore::Config::Set(FEXCore::Config::CONFIG_ENABLECODECACHINGWIP, "1");
  FEXCore::Config::Set(FEXCore::Config::CONFIG_ENABLELAZYCODECACHINGWIP, "1");
}

inline std::span<std::byte> MapFile(const fextl::string& Path) {
  std::wstring NtPath = L"\\??\\";
  for (char c : Path) {
    NtPath.push_back(static_cast<wchar_t>(c));
  }
  UNICODE_STRING Name;
  RtlInitUnicodeString(&Name, NtPath.c_str());
  OBJECT_ATTRIBUTES Attributes;
  InitializeObjectAttributes(&Attributes, &Name, OBJ_CASE_INSENSITIVE, nullptr, nullptr);
  IO_STATUS_BLOCK IOSB;
  ScopedHandle File;
  if (NtOpenFile(&*File, GENERIC_READ | SYNCHRONIZE, &Attributes, &IOSB, FILE_SHARE_READ | FILE_SHARE_DELETE,
                 FILE_SYNCHRONOUS_IO_NONALERT | FILE_NON_DIRECTORY_FILE)) {
    return {};
  }
  ScopedHandle Section;
  if (NtCreateSection(&*Section, SECTION_MAP_READ | SECTION_QUERY, nullptr, nullptr, PAGE_READONLY, SEC_COMMIT, *File)) {
    return {};
  }
  void* View = nullptr;
  SIZE_T Size = 0;
  if (NtMapViewOfSection(*Section, NtCurrentProcess(), &View, 0, 0, nullptr, &Size, ViewUnmap, 0, PAGE_READONLY)) {
    return {};
  }
  // The view is page-rounded; the cache's own header bounds what is read.
  return {static_cast<std::byte*>(View), Size};
}

inline void OnImageMap(const FEXCore::ExecutableFileSectionInfo& Section) {
  if (!FEXCore::Config::Get_ENABLECODECACHINGWIP()) {
    return;
  }
  const auto Path = fextl::fmt::format("{}cache\\{}-{:016x}", FEX::Config::GetCacheDirectory(),
                                       FEXCore::CodeMap::GetBaseFilename(Section.FileInfo, false), ConfigId);
  auto File = MapFile(Path);
  if (File.empty()) {
    return;
  }
  auto& CodeCache = Ctx->GetCodeCache();
  auto Code = CodeCache.LoadCache(File, Section.FileInfo, Section.FileStartVA);
  if (!Code) {
    NtUnmapViewOfSection(NtCurrentProcess(), File.data());
    return;
  }
  // Listed before its blocks become reachable, so the first fault on one of its pages is
  // recognized; and the list lock is not held across EnableLoadedSection, so a fault taken
  // inside it cannot deadlock on it.
  auto* Cache = Code.get();
  {
    std::scoped_lock Lk {Lock};
    CodeCache.RegisterMappedCodeBuffer(*Code);
    // Once per process: the x86 layer has no exit report (vibeos's wow64 does not call
    // BTCpuProcessTerm), so this is what says a process ran on caches at all.
    if (!Images) {
      DbgPrint("[%s] pid %u cache: loading (%s, config %016I64x)\n", Tag, static_cast<unsigned>(GetCurrentProcessId()),
               ImageMode ? "image" : "tripwire", ConfigId);
    }
    Images++;
    Blocks += Code->NumBlocks;
    Caches.push_back({File, std::move(Code)});
    Any.store(true, std::memory_order_release);
  }
  // As ImageTracker::HandleImageMap: no compile or invalidation while the blocks go in.
  std::scoped_lock Invalidation(Ctx->GetCodeInvalidationMutex());
  CodeCache.EnableLoadedSection(nullptr /* only MarkGuestExecutableRange reads it, and ignores it */, *Cache, Section);
}

// The first execution of a cached page that is not loaded yet. Also a thread that jumped in
// while another was loading it: by the time it has the lock the page is loaded, and nothing
// is left to do but retry.
// Not thread_local: implicit TLS is not set up for a DLL loaded at run time, so touching it
// faults, inside this fault handler, recursively, until the native stack runs out.
inline std::atomic<DWORD> FinalizingThread; // a fault inside finalization would wait on Lock forever
inline uint64_t LastFault, Repeats;         // under Lock

inline bool HandleAccessViolation(uint64_t FaultAddress) {
  if (!Any.load(std::memory_order_acquire)) {
    return false;
  }
  if (FinalizingThread.load(std::memory_order_relaxed) == GetCurrentThreadId()) {
    DbgPrint("[%s] pid %u cache: fault at %p while finalizing a page; not handled\n", Tag,
             static_cast<unsigned>(GetCurrentProcessId()), reinterpret_cast<void*>(FaultAddress));
    return false;
  }
  std::scoped_lock Lk {Lock};
  for (auto& [File, Code] : Caches) {
    const auto Begin = reinterpret_cast<uint64_t>(Code->CodeBuffer.data());
    if (FaultAddress < Begin || FaultAddress >= Begin + Code->CodeBuffer.size_bytes()) {
      continue;
    }
    const size_t Page = (FaultAddress - Begin) / FEXCore::Utils::FEX_PAGE_SIZE;
    auto Range = Ctx->GetCodeCache().SelectCodeRangeToFinalize(*Code, Page, Page + 1);
    if (!Range.empty()) {
      FinalizingThread = GetCurrentThreadId();
      Ctx->GetCodeCache().FinalizeCodePages(*Code, Range);
      FinalizingThread = 0;
      PagesFinalized += Range.size_bytes() / FEXCore::Utils::FEX_PAGE_SIZE;
      return true;
    }
    // Already loaded: by another thread while this one waited for the lock, which leaves the
    // page executable and the access retryable. Anything else is a real fault in cached code,
    // and claiming it would retry it forever.
    MEMORY_BASIC_INFORMATION Info;
    const bool Retry = VirtualQuery(reinterpret_cast<void*>(FaultAddress), &Info, sizeof(Info)) && Info.Protect == PAGE_EXECUTE_READWRITE;
    Repeats = FaultAddress == LastFault ? Repeats + 1 : 0;
    LastFault = FaultAddress;
    if (Retry && Repeats == 1000) {
      DbgPrint("[%s] pid %u cache: %p faults again on a loaded page (state %lx protect %lx); not handled\n", Tag,
               static_cast<unsigned>(GetCurrentProcessId()), reinterpret_cast<void*>(FaultAddress), Info.State, Info.Protect);
      return false;
    }
    return Retry;
  }
  return false;
}

// Once the context exists, with the host features it was created from.
inline void Init(FEXCore::Context::Context* Context, const FEXCore::HostFeatures& Host, const char* LogTag) {
  Ctx = Context;
  Tag = LogTag;
  ConfigId = CodeCacheConfigId(Host);
}

inline void Report() {
  std::scoped_lock Lk {Lock};
  if (Images) {
    DbgPrint("[%s] pid %u cache: %I64u images, %I64u blocks loaded, %I64u pages run (%s, config %016I64x)\n", Tag,
             static_cast<unsigned>(GetCurrentProcessId()), Images, Blocks, PagesFinalized, ImageMode ? "image" : "tripwire", ConfigId);
  }
}
} // namespace FEX::Windows::CodeCacheFiles
