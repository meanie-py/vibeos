// SPDX-License-Identifier: MIT
#pragma once
#include <FEXCore/Debug/InternalThreadState.h>
#include <FEXCore/Utils/LongJump.h>

namespace FEX::Windows::JITGuardPage {
static inline bool HandleJITGuardPage(FEXCore::Core::InternalThreadState* Thread, void* Address, uint64_t* GPRs, __uint128_t* FPRs, uint64_t* PC) {
  // VIBEOS PATCH (JIT guard page before the first compile): no thread, or a thread that has never
  // compiled, has no guard page; JITGuardPage is then 0 and the null page would match, so a null
  // dereference was "restarted" into RestartJump, which is unset: a context of all zeros. A thread
  // running on cached code alone may never compile (WOW64/Module.cpp calls this before its own
  // `if (Thread)`; vibeos's wowx64fex hit it first, wow64-x64-guest-design.md item 7).
  if (!Thread || !Thread->JITGuardPage) {
    return false;
  }
  if (Address >= reinterpret_cast<void*>(Thread->JITGuardPage) &&
      Address < reinterpret_cast<void*>(Thread->JITGuardPage + FEXCore::Utils::FEX_PAGE_SIZE)) {
    FEXCore::UncheckedLongJump::ManuallyLoadJumpBuf(Thread->RestartJump, Thread->JITGuardOverflowArgument, GPRs, FPRs, PC);
    return true;
  }

  return false;
}

} // namespace FEX::Windows::JITGuardPage
