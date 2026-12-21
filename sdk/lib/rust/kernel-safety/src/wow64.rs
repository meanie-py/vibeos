//! The WoW64 TEB32 descriptor decision a context switch makes, without kernel imports.
//!
//! On amd64 a 32-bit thread reaches its TEB32 through `fs`, selector KGDT64_R3_CMTEB, whose
//! descriptor lives in each CPU's GDT. `KiSwapContextResume` rewrites that descriptor's base
//! for every incoming WoW64 thread; wow64cpu's EnterGuest loads `fs` on every entry to
//! 32-bit code (and interrupt exits reload it from the trap frame), so the descriptor is the
//! only state that has to be right.

/// What the switch knows about the incoming thread.
#[derive(Clone, Copy, Debug)]
pub struct SwitchIn {
    /// The thread's TEB (the 64-bit one); 0 for a system thread.
    pub teb: usize,
    /// Whether the process that OWNS the thread (`KTHREAD::Process`) is WoW64.
    pub owner_is_wow64: bool,
    /// Whether the process the thread is currently attached to (`ApcState.Process`) is WoW64.
    /// Deliberately unused: the TEB belongs to the owner. Asking the attached process was the
    /// appstorm32 launcher hang (7 of 24 boots at -smp 2): CreateProcess attaches the parent's
    /// thread to the child to build its PEB before the child is marked WoW64, so a switch-in
    /// inside that window skipped the rewrite and the thread went back to 32-bit code on the
    /// previous thread's TEB32, often a freed one. It is a field so the tests can show it is
    /// ignored.
    pub attached_is_wow64: bool,
}

/// The base to write into the CMTEB descriptor for `t`, or `None` to leave it alone.
///
/// `teb32_offset` is where MmCreateTeb puts the TEB32 beyond the TEB (`WOW64_TEB32_OFFSET`).
/// `None` also when the TEB32 would not fit a 32-bit base: MmCreateTeb places a WoW64 TEB
/// below 2GB, so that cannot happen for a real thread, and truncating would point `fs` at
/// someone else's memory.
pub fn cmteb_base(t: SwitchIn, teb32_offset: usize) -> Option<u32> {
    if t.teb == 0 || !t.owner_is_wow64 {
        return None;
    }
    u32::try_from(t.teb.checked_add(teb32_offset)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    const WOW64_TEB32_OFFSET: usize = 0x2000;
    fn switch_in(owner: bool, attached: bool) -> SwitchIn {
        SwitchIn {
            teb: 0x7ffe_c000,
            owner_is_wow64: owner,
            attached_is_wow64: attached,
        }
    }

    #[test]
    fn a_wow64_thread_attached_to_a_child_not_yet_wow64_still_gets_its_teb32() {
        // The launcher hang: the parent's thread is attached to a child whose Wow64Process is
        // not set yet. The old predicate asked the attached process and wrote nothing.
        assert_eq!(
            cmteb_base(switch_in(true, false), WOW64_TEB32_OFFSET),
            Some(0x7ffe_e000)
        );
        let old_predicate = |t: SwitchIn| t.attached_is_wow64.then(|| t.teb + WOW64_TEB32_OFFSET);
        assert_eq!(
            old_predicate(switch_in(true, false)),
            None,
            "the bug this guards"
        );
    }

    #[test]
    fn a_native_thread_attached_to_a_wow64_process_leaves_the_descriptor() {
        // KeStackAttachProcess from a 64-bit or system thread into a WoW64 process: its TEB
        // has no TEB32 beside it, so writing teb + 0x2000 would aim fs at unrelated memory.
        assert_eq!(cmteb_base(switch_in(false, true), WOW64_TEB32_OFFSET), None);
    }

    #[test]
    fn unattached_threads_and_system_threads() {
        assert_eq!(
            cmteb_base(switch_in(true, true), WOW64_TEB32_OFFSET),
            Some(0x7ffe_e000)
        );
        assert_eq!(
            cmteb_base(switch_in(false, false), WOW64_TEB32_OFFSET),
            None
        );
        let system = SwitchIn {
            teb: 0,
            ..switch_in(true, true)
        };
        assert_eq!(cmteb_base(system, WOW64_TEB32_OFFSET), None);
    }

    #[test]
    fn a_teb32_past_4gb_is_refused_not_truncated() {
        let high = SwitchIn {
            teb: 0xffff_f000,
            ..switch_in(true, false)
        };
        assert_eq!(cmteb_base(high, WOW64_TEB32_OFFSET), None);
        assert_eq!(
            cmteb_base(
                SwitchIn {
                    teb: usize::MAX,
                    ..high
                },
                WOW64_TEB32_OFFSET
            ),
            None
        );
    }
}
