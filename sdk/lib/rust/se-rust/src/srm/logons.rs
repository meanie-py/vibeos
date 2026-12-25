//! Membership and reference transitions under the logon database mutex.
//! The owner supplies a live, acyclic chain of distinct session records.
#![deny(unsafe_op_in_unsafe_fn)]
use super::{
    RtlEqualLuid, LUID, NTSTATUS, PDEVICE_MAP, PLUID, PSEP_LOGON_SESSION_REFERENCES,
    PSEP_LOGON_SESSION_TERMINATED_NOTIFICATION, STATUS_BAD_LOGON_SESSION_STATE,
    STATUS_NO_SUCH_LOGON_SESSION,
};
use core::ptr::null_mut;

pub(super) struct LogonDb {
    sessions: PSEP_LOGON_SESSION_REFERENCES,
    pub(super) notifications: PSEP_LOGON_SESSION_TERMINATED_NOTIFICATION,
}

// SAFETY: the heads refer to kernel pool allocations shared across
// threads. Only the protected database owns membership. Use of a session
// after unlock requires a separate counted reference.
unsafe impl Send for LogonDb {}

impl LogonDb {
    pub(super) const fn new() -> Self {
        Self {
            sessions: null_mut(),
            notifications: null_mut(),
        }
    }

    // Return the incoming link so removal updates even the head.
    unsafe fn find_link(&mut self, luid: PLUID) -> Option<*mut PSEP_LOGON_SESSION_REFERENCES> {
        let mut link = &raw mut self.sessions;
        // SAFETY: a valid LUID and an exclusive, stable chain for this walk.
        unsafe {
            while !(*link).is_null() {
                let session = *link;
                if RtlEqualLuid(&raw const (*session).LogonId, luid) != 0 {
                    return Some(link);
                }
                link = &raw mut (*session).Next;
            }
        }
        None
    }

    /// Supply a readable ID. Hold the mutex until the last use of the
    /// result, or acquire a reference before releasing it.
    pub(super) unsafe fn find(&mut self, luid: PLUID) -> PSEP_LOGON_SESSION_REFERENCES {
        // SAFETY: same preconditions as find_link.
        unsafe { self.find_link(luid).map_or(null_mut(), |link| *link) }
    }

    /// Offer an initialized detached allocation. Ownership transfers only
    /// on success. All live records keep a unique, immutable logon ID.
    pub(super) unsafe fn insert(&mut self, session: PSEP_LOGON_SESSION_REFERENCES) -> bool {
        // SAFETY: the candidate is live and distinct from every member.
        unsafe {
            if !self.find(&raw mut (*session).LogonId).is_null() {
                return false;
            }
            (*session).Next = self.sessions;
            self.sessions = session;
        }
        true
    }

    /// Supply a readable ID. The callback may reject deletion or retire
    /// the map, but must not change membership or release the session.
    pub(super) unsafe fn remove(
        &mut self,
        luid: PLUID,
        prepare: impl FnOnce(PDEVICE_MAP) -> Result<(), NTSTATUS>,
    ) -> Result<PSEP_LOGON_SESSION_REFERENCES, NTSTATUS> {
        // SAFETY: the mutex keeps the incoming link stable through prepare.
        unsafe {
            let Some(link) = self.find_link(luid) else {
                DPRINT1!("SepRmDeleteLogonSession(): The logon session with this LUID doesn't exist!\n");
                return Err(STATUS_NO_SUCH_LOGON_SESSION);
            };
            let session = *link;
            if (*session).ReferenceCount != 0 {
                DPRINT1!("SepRmDeleteLogonSession(): The logon session is still in use!\n");
                return Err(STATUS_BAD_LOGON_SESSION_STATE);
            }
            prepare((*session).pDeviceMap)?;
            // The C freed a still-linked record. Splice only on success,
            // before returning exclusive ownership for the caller to free.
            *link = (*session).Next;
            Ok(session)
        }
    }

    /// Release one live reference for the supplied readable ID. On the
    /// final release, transfer the map reference and a copy of its ID.
    pub(super) unsafe fn release(
        &mut self,
        luid: PLUID,
    ) -> Result<Option<(LUID, PDEVICE_MAP)>, NTSTATUS> {
        // SAFETY: after unlock the session can be deleted. No session
        // pointer or interior LUID address escapes in the cleanup result.
        unsafe {
            let session = self.find(luid);
            if session.is_null() {
                return Err(STATUS_NO_SUCH_LOGON_SESSION);
            }
            let refs = (*session)
                .ReferenceCount
                .checked_sub(1)
                .ok_or(STATUS_BAD_LOGON_SESSION_STATE)?;
            (*session).ReferenceCount = refs;
            if refs != 0 || (*session).pDeviceMap.is_null() {
                return Ok(None);
            }
            let map = (*session).pDeviceMap;
            (*session).pDeviceMap = null_mut();
            Ok(Some(((*session).LogonId, map)))
        }
    }
}
