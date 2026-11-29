//! Mandatory integrity labels on tokens (Vista+), which ReactOS's token never had.
//!
//! The label is one entry of `UserAndGroups` whose attributes carry `SE_GROUP_INTEGRITY`,
//! and whose SID is `S-1-16-<level>`, which is exactly how Windows reports it in
//! `TokenGroups`. Windows also caches its position (`IntegrityLevelIndex`); our TOKEN layout
//! is shared with C and has no such field, so it is found by scanning. The entry is never
//! `SE_GROUP_ENABLED` and never deny-only, so `SepSidInTokenEx` matches no ACE against it.
//!
//! NOT ENFORCED: the access check has no mandatory-label (no-write-up) rule yet, so a Low
//! token can still write a Medium object. `NtSetInformationToken(TokenIntegrityLevel)`
//! says so on the debug port every time; a label must never read as a working sandbox.
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::*;
use ntkrnl_sys::rtl::*;

pub const SECURITY_MANDATORY_UNTRUSTED_RID: ULONG = 0x0000;
pub const SECURITY_MANDATORY_LOW_RID: ULONG = 0x1000;
pub const SECURITY_MANDATORY_MEDIUM_RID: ULONG = 0x2000;
pub const SECURITY_MANDATORY_HIGH_RID: ULONG = 0x3000;
pub const SECURITY_MANDATORY_SYSTEM_RID: ULONG = 0x4000;

/// SECURITY_MANDATORY_LABEL_AUTHORITY, `{0,0,0,0,0,16}`.
const LABEL_AUTHORITY: [u8; 6] = [0, 0, 0, 0, 0, 16];

/// `S-1-16-X`: the 8-byte SID header plus one sub-authority.
pub const LABEL_SID_LENGTH: ULONG = 12;

pub const LABEL_ATTRIBUTES: ULONG = SE_GROUP_INTEGRITY | SE_GROUP_INTEGRITY_ENABLED;

/// Whether `sid` is a mandatory label `S-1-16-X` (exactly one sub-authority, as every
/// label Windows defines has).
pub unsafe fn is_label_sid(sid: PSID) -> bool {
    let s = sid as *const u8;
    !s.is_null() && *s == 1 && *s.add(1) == 1 && core::slice::from_raw_parts(s.add(2), 6) == LABEL_AUTHORITY
}

/// The label's level, `S-1-16-<rid>`. Caller has checked `is_label_sid`.
pub unsafe fn label_rid(sid: PSID) -> ULONG {
    core::ptr::read_unaligned((sid as *const u8).add(8) as *const ULONG)
}

/// Writes `S-1-16-<rid>` into `LABEL_SID_LENGTH` bytes at `dst`.
pub unsafe fn write_label_sid(dst: PVOID, rid: ULONG) {
    let d = dst as *mut u8;
    *d = 1;
    *d.add(1) = 1;
    core::ptr::copy_nonoverlapping(LABEL_AUTHORITY.as_ptr(), d.add(2), 6);
    core::ptr::write_unaligned(d.add(8) as *mut ULONG, rid);
}

/// Index into `UserAndGroups` of the first entry whose attributes contain all of `mask`.
pub unsafe fn find_group(groups: PSID_AND_ATTRIBUTES, count: ULONG, mask: ULONG) -> Option<usize> {
    (0..count as usize).find(|&i| (*groups.add(i)).Attributes & mask == mask)
}

/// The level a new token gets when its creator supplied no label, as Windows' LSA assigns
/// it with UAC off (vibeos has no split admin token): SYSTEM is System, anonymous is
/// Untrusted, a member of Administrators is High, everyone else Medium.
pub unsafe fn default_label_rid(
    user: PSID,
    groups: PSID_AND_ATTRIBUTES,
    group_count: ULONG,
    local_system: PSID,
    anonymous: PSID,
    admins: PSID,
) -> ULONG {
    if !local_system.is_null() && RtlEqualSid(user, local_system) != 0 {
        return SECURITY_MANDATORY_SYSTEM_RID;
    }
    if !anonymous.is_null() && RtlEqualSid(user, anonymous) != 0 {
        return SECURITY_MANDATORY_UNTRUSTED_RID;
    }
    let admin = (0..group_count as usize).any(|i| {
        let g = &*groups.add(i);
        g.Attributes & SE_GROUP_USE_FOR_DENY_ONLY == 0 && !admins.is_null() && RtlEqualSid(admins, g.Sid) != 0
    });
    if admin {
        SECURITY_MANDATORY_HIGH_RID
    } else {
        SECURITY_MANDATORY_MEDIUM_RID
    }
}
