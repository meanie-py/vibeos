// SPDX-License-Identifier: MIT
// VIBEOS PATCH (cache config id): this whole file. The code cache's file name carries a config id
// (`<fileid>-<configid>`) that upstream leaves at 0 ("TODO: Compute the cache config id from the
// active FEX configuration"), and a cache's header checks FEX's version alone. With caches built
// once and shipped in the image, the configuration that compiled them is no longer the one
// loading them: a cache trained on one processor (TSO emulation off) would load into a process
// on two (TSO on), and one trained under QEMU's `-cpu max` into a host without LSE atomics.
// Both the generator (FEXOfflineCompiler) and the CPU layer (tools/fex/wowx64fex) name caches
// with this, after loading their config and turning TSO off on a uniprocessor, so a cache
// compiled under any other configuration is never found: the process compiles instead.
#pragma once

#include <FEXCore/Config/Config.h>
#include <FEXCore/Core/HostFeatures.h>
#include <FEXCore/fextl/fmt.h>
#include <FEXCore/fextl/string.h>

#include <cstdint>
#include <type_traits>
#include <xxhash.h>

namespace FEX::Windows {
inline uint64_t CodeCacheConfigId(const FEXCore::HostFeatures& Host) {
  fextl::string Text;
  // The options that change the code FEX emits for a block. A value nobody set hashes as
  // empty: both binaries carry the same compiled-in defaults.
  // Read through the typed getter: reading a set option as its type replaces the string it was
  // set from, and Config::Get, which wants that string, then aborts. The context has read
  // TSOENABLED by now, so on one processor, where it is set, every guest died here.
  const auto Add = [&](const char* Name, FEXCore::Config::ConfigOption Option, const auto& Value) {
    Text += Name;
    Text += '=';
    if (FEXCore::Config::Exists(Option)) {
      if constexpr (std::is_same_v<std::remove_cvref_t<decltype(Value)>, bool>) {
        Text += Value ? '1' : '0';
      } else {
        Text += fextl::fmt::format("{}", Value);
      }
    }
    Text += ';';
  };
#define VIBEOS_CACHE_OPT(enum) Add(#enum, FEXCore::Config::CONFIG_##enum, FEXCore::Config::Get_##enum()())
  VIBEOS_CACHE_OPT(MULTIBLOCK);
  VIBEOS_CACHE_OPT(MAXINST);
  VIBEOS_CACHE_OPT(HOSTFEATURES);
  VIBEOS_CACHE_OPT(CPUFEATUREREGISTERS);
  VIBEOS_CACHE_OPT(HIDEHYBRID);
  VIBEOS_CACHE_OPT(SMALLTSCSCALE);
  VIBEOS_CACHE_OPT(O0);
  VIBEOS_CACHE_OPT(FORCESVEWIDTH);
  VIBEOS_CACHE_OPT(SMCCHECKS);
  VIBEOS_CACHE_OPT(TSOENABLED);
  VIBEOS_CACHE_OPT(VECTORTSOENABLED);
  VIBEOS_CACHE_OPT(MEMCPYSETTSOENABLED);
  VIBEOS_CACHE_OPT(HALFBARRIERTSOENABLED);
  VIBEOS_CACHE_OPT(STRICTINPROCESSSPLITLOCKS);
  VIBEOS_CACHE_OPT(KERNELUNALIGNEDATOMICBACKPATCHING);
  VIBEOS_CACHE_OPT(VOLATILEMETADATA);
  VIBEOS_CACHE_OPT(X87REDUCEDPRECISION);
  VIBEOS_CACHE_OPT(MONOHACKS);
  VIBEOS_CACHE_OPT(ENABLECODECACHEVALIDATION);
#undef VIBEOS_CACHE_OPT
  // The host features the backend emits for, one character each (not the struct's bytes:
  // padding is not part of the configuration). MIDRs only size CPUID's core count at run time.
  const bool Flags[] = {
    Host.SupportsCacheMaintenanceOps, Host.SupportsAES, Host.SupportsCRC, Host.SupportsCLZERO, Host.SupportsAtomics,
    Host.SupportsRCPC, Host.SupportsTSOImm9, Host.SupportsRAND, Host.SupportsAVX, Host.SupportsSVE128, Host.SupportsSVE256,
    Host.SupportsSHA, Host.SupportsPMULL_128Bit, Host.SupportsCSSC, Host.SupportsFCMA, Host.SupportsFlagM, Host.SupportsFlagM2,
    Host.SupportsRPRES, Host.SupportsPreserveAllABI, Host.SupportsAES256, Host.SupportsSVEBitPerm,
    Host.SupportsCPUIndexInTPIDRRO, Host.SupportsFRINTTS, Host.SupportsECV, Host.SupportsWFXT, Host.Supports3DNow,
    Host.SupportsSSE4a, Host.SupportsMOPS, Host.PreferZVAForVZero, Host.SupportsAFP, Host.SupportsFloatExceptions,
  };
  Text += "host=";
  for (bool Flag : Flags) {
    Text += Flag ? '1' : '0';
  }
  Text += ";dc=" + fextl::fmt::format("{}", Host.DCacheLineSize) + ";ic=" + fextl::fmt::format("{}", Host.ICacheLineSize) +
          ";type=" + fextl::fmt::format("{}", static_cast<int>(Host.HostType));
  return XXH3_64bits(Text.data(), Text.size());
}
} // namespace FEX::Windows
