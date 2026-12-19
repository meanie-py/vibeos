//! Kernel bindings for the scoped process working set. The lock helpers
//! maintain the thread ownership bits, APC state and flight recorder.
use super::working_set::VadKind;
use crate::ARM3::vadnode::{MiInsertNode, MiLocateVad, MiRemoveNode};
pub(super) use ntkrnl_sys::ddk::{PsGetCurrentThread, PEPROCESS, PETHREAD, PMMADDRESS_NODE};
pub(super) use ntkrnl_sys::inline::mm::{
    MiLockProcessWorkingSet, MiLockProcessWorkingSetForFault, MiLockProcessWorkingSetShared,
    MiLockProcessWorkingSetUnsafe, MiUnlockProcessWorkingSet, MiUnlockProcessWorkingSetForFault,
    MiUnlockProcessWorkingSetShared, MiUnlockProcessWorkingSetUnsafe,
};

/// The caller holds the process working set. The numerical lookup key is
/// never dereferenced. Only the classification survives the lock.
pub(super) unsafe fn classify(process: PEPROCESS, key: usize) -> VadKind {
    let vad = MiLocateVad(&raw mut (*process).VadRoot, key as _);
    if vad.is_null() {
        VadKind::Absent
    } else if ntkrnl_sys::mm::MI_IS_ROSMM_VAD(vad.cast()) {
        VadKind::Legacy
    } else {
        VadKind::Arm3
    }
}

/// The caller owns a fresh node, the search position and both locks.
pub(super) unsafe fn insert(
    process: PEPROCESS,
    node: PMMADDRESS_NODE,
    parent: PMMADDRESS_NODE,
    side: i32,
) {
    (*process).VadRoot.NodeHint = node.cast();
    MiInsertNode(&raw mut (*process).VadRoot, node, parent, side);
}

/// The caller holds exclusive rights to unlink this process's node.
pub(super) unsafe fn remove(process: PEPROCESS, node: PMMADDRESS_NODE) {
    MiRemoveNode(node, &raw mut (*process).VadRoot);
}
