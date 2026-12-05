//! Mandatory integrity labels on tokens (Vista+), which ReactOS's token never had.
//!
//! The label is one entry of `UserAndGroups` whose attributes carry `SE_GROUP_INTEGRITY`,
//! and whose SID is `S-1-16-<level>`, which is exactly how Windows reports it in
//! `TokenGroups`. Windows also caches its position (`IntegrityLevelIndex`); our TOKEN layout
//! is shared with C and has no such field, so it is found by scanning. The entry is never
//! `SE_GROUP_ENABLED` and never deny-only, so `SepSidInTokenEx` matches no ACE against it.
//!
//! ENFORCED (2026-12-05) by `mandatory_denied`, which the access check applies before the
//! DACL: a token below the object's level loses whatever the object's label policy withholds
//! (no-write-up by default). An object's level is the `SYSTEM_MANDATORY_LABEL_ACE` in its
//! SACL; an object without one is Medium, no-write-up, exactly as on Windows. Objects a
//! token below Medium creates get that token's level (`creator_label`), or the creator could
//! not reopen what it made. `LABEL_SECURITY_INFORMATION` sets and queries only the label
//! ACE of a SACL (`merge_sacl`), on WRITE_OWNER / READ_CONTROL rather than
//! ACCESS_SYSTEM_SECURITY, and raising a label above the caller's own level needs
//! SeRelabelPrivilege.
//!
//! Not modelled: a process's or thread's own label. Windows labels those objects with their
//! token's level (no-read-up | no-write-up); ours carry no label, so they read as Medium.
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::*;
use ntkrnl_sys::rtl::*;
use ntkrnl_sys::base::STATUS_INSUFFICIENT_RESOURCES;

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

pub const SYSTEM_MANDATORY_LABEL_ACE_TYPE: u8 = 0x11;
pub const SYSTEM_MANDATORY_LABEL_NO_WRITE_UP: ULONG = 0x1;
pub const SYSTEM_MANDATORY_LABEL_NO_READ_UP: ULONG = 0x2;
pub const SYSTEM_MANDATORY_LABEL_NO_EXECUTE_UP: ULONG = 0x4;
pub const SYSTEM_MANDATORY_LABEL_VALID_MASK: ULONG = 0x7;
pub const LABEL_SECURITY_INFORMATION: ULONG = 0x10;
pub const STATUS_INVALID_LABEL: NTSTATUS = 0xC0000446u32 as NTSTATUS;
pub const SE_RELABEL_PRIVILEGE: ULONG = 32;

const ACL_HEADER: usize = 8;
const INHERIT_ONLY: u8 = 0x08; // INHERIT_ONLY_ACE
/// header(4) + Mask(4) + `S-1-16-X`.
const LABEL_ACE_SIZE: usize = 8 + LABEL_SID_LENGTH as usize;

/// Each ACE of `acl` as (pointer, size), stopping at the first one that does not fit.
unsafe fn aces(acl: PACL) -> impl Iterator<Item = (*const u8, usize)> {
    let (base, size, count) = if acl.is_null() {
        (core::ptr::null::<u8>(), 0usize, 0usize)
    } else {
        (acl as *const u8, (*acl).AclSize as usize, (*acl).AceCount as usize)
    };
    let mut off = ACL_HEADER;
    (0..count).map_while(move |_| {
        if off + 4 > size {
            return None;
        }
        let ace = base.add(off);
        let len = core::ptr::read_unaligned(ace.add(2) as *const u16) as usize;
        if len < 4 || off + len > size {
            return None;
        }
        off += len;
        Some((ace, len))
    })
}

unsafe fn is_label_ace(ace: *const u8, len: usize) -> bool {
    *ace == SYSTEM_MANDATORY_LABEL_ACE_TYPE && len >= LABEL_ACE_SIZE && is_label_sid(ace.add(8) as PSID)
}

/// The object's label from its SACL: (level, policy). The first effective label ACE wins,
/// as on Windows; an inherit-only one describes children, not this object.
pub unsafe fn object_label(sacl: PACL) -> Option<(ULONG, ULONG)> {
    aces(sacl)
        .find(|&(a, l)| is_label_ace(a, l) && *a.add(1) & INHERIT_ONLY == 0)
        .map(|(a, _)| {
            let mask = core::ptr::read_unaligned(a.add(4) as *const ULONG);
            (label_rid(a.add(8) as PSID), mask & SYSTEM_MANDATORY_LABEL_VALID_MASK)
        })
}

/// The token's level, `None` for a token that carries no label (enforce nothing for it).
pub unsafe fn token_rid(token: PTOKEN) -> Option<ULONG> {
    if token.is_null() {
        return None;
    }
    find_group((*token).UserAndGroups, (*token).UserAndGroupCount, SE_GROUP_INTEGRITY)
        .map(|i| label_rid((*(*token).UserAndGroups.add(i)).Sid))
}

/// The rights a token at `token_rid` may NOT have on an object labelled (`obj_rid`, `policy`),
/// after generic mapping. A right that one of the still-permitted generic classes also
/// carries (READ_CONTROL and SYNCHRONIZE sit in GenericRead as well as GenericWrite) stays
/// permitted. No-write-up also withholds DELETE, WRITE_DAC and WRITE_OWNER, which no
/// generic-write mapping need carry and which a lower level must never get on a higher object.
pub unsafe fn mandatory_denied(
    token_rid: ULONG,
    obj_rid: ULONG,
    policy: ULONG,
    mapping: PGENERIC_MAPPING,
) -> ACCESS_MASK {
    if token_rid >= obj_rid {
        return 0;
    }
    let m = &*mapping;
    let (mut denied, mut allowed) = (0, 0);
    if policy & SYSTEM_MANDATORY_LABEL_NO_WRITE_UP != 0 {
        denied |= m.GenericWrite | DELETE | WRITE_DAC | WRITE_OWNER;
    } else {
        allowed |= m.GenericWrite;
    }
    if policy & SYSTEM_MANDATORY_LABEL_NO_READ_UP != 0 {
        denied |= m.GenericRead;
    } else {
        allowed |= m.GenericRead;
    }
    if policy & SYSTEM_MANDATORY_LABEL_NO_EXECUTE_UP != 0 {
        denied |= m.GenericExecute;
    } else {
        allowed |= m.GenericExecute;
    }
    denied & !allowed
}

/// What `mandatory_denied` withholds from `token` on the object `sd` describes. An object
/// without a label is Medium, no-write-up.
pub unsafe fn denied_for(sd: PSECURITY_DESCRIPTOR, token: PTOKEN, mapping: PGENERIC_MAPPING) -> ACCESS_MASK {
    let Some(rid) = token_rid(token) else { return 0 };
    if rid >= SECURITY_MANDATORY_SYSTEM_RID {
        return 0; // nothing outranks System; skip the SACL walk
    }
    let mut sacl: PACL = core::ptr::null_mut();
    let (mut present, mut defaulted): (BOOLEAN, BOOLEAN) = (0, 0);
    if sd.is_null() || RtlGetSaclSecurityDescriptor(sd, &mut present, &mut sacl, &mut defaulted) < 0 || present == 0 {
        sacl = core::ptr::null_mut();
    }
    let (obj, policy) = object_label(sacl).unwrap_or((SECURITY_MANDATORY_MEDIUM_RID, SYSTEM_MANDATORY_LABEL_NO_WRITE_UP));
    mandatory_denied(rid, obj, policy, mapping)
}

/// One debug-port line per mandatory refusal, bounded like the token-label line (a sandboxed
/// Chrome can be refused thousands of times per boot): the first 16, then every 256th.
pub unsafe fn report_denial(token: PTOKEN, desired: ACCESS_MASK, denied: ACCESS_MASK, refused: bool) {
    static N: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, core::sync::atomic::Ordering::Relaxed) + 1;
    if n <= 16 || n % 256 == 0 {
        crate::dbg_print!(
            b"[SE] integrity: token 0x%x %s desired 0x%x (label withholds 0x%x) [#%u]\n\0",
            token_rid(token).unwrap_or(0xFFFF_FFFF),
            if refused { b"REFUSED\0".as_ptr() } else { b"trimmed\0".as_ptr() },
            desired,
            denied,
            n
        );
    }
}

/// Which ACEs of a source ACL `merge_sacl` keeps.
#[derive(Clone, Copy, PartialEq)]
pub enum Keep {
    Labels,
    Others,
}

/// A new pool ACL holding, in order, the `Keep`-selected ACEs of each source, then `extra`
/// (a label ACE: level, policy) if given. Null with STATUS_SUCCESS when nothing is selected
/// and there is no extra, so the caller can leave the SACL absent. Free with `ExFreePoolWithTag(.., tag)`.
pub unsafe fn merge_sacl(
    sources: &[(PACL, Keep)],
    extra: Option<(ULONG, ULONG)>,
    pool: POOL_TYPE,
    tag: ULONG,
) -> Result<PACL, NTSTATUS> {
    let keep = |a: *const u8, l: usize, k: Keep| is_label_ace(a, l) == (k == Keep::Labels);
    let mut size = ACL_HEADER;
    let mut count = 0usize;
    let mut revision: u8 = ACL_REVISION as u8;
    for &(acl, k) in sources {
        if !acl.is_null() {
            revision = revision.max((*acl).AclRevision);
        }
        for (_, l) in aces(acl).filter(|&(a, l)| keep(a, l, k)) {
            size += l;
            count += 1;
        }
    }
    if extra.is_some() {
        size += LABEL_ACE_SIZE;
        count += 1;
    }
    if count == 0 {
        return Ok(core::ptr::null_mut());
    }
    if size > 0xFFFC {
        return Err(STATUS_INVALID_ACL);
    }
    let new = ExAllocatePoolWithTag(pool, size as SIZE_T, tag) as *mut u8;
    if new.is_null() {
        return Err(STATUS_INSUFFICIENT_RESOURCES);
    }
    *new = revision;
    *new.add(1) = 0;
    core::ptr::write_unaligned(new.add(2) as *mut u16, size as u16);
    core::ptr::write_unaligned(new.add(4) as *mut u16, count as u16);
    core::ptr::write_unaligned(new.add(6) as *mut u16, 0);
    let mut off = ACL_HEADER;
    for &(acl, k) in sources {
        for (a, l) in aces(acl).filter(|&(a, l)| keep(a, l, k)) {
            core::ptr::copy_nonoverlapping(a, new.add(off), l);
            off += l;
        }
    }
    if let Some((rid, policy)) = extra {
        let a = new.add(off);
        *a = SYSTEM_MANDATORY_LABEL_ACE_TYPE;
        *a.add(1) = 0;
        core::ptr::write_unaligned(a.add(2) as *mut u16, LABEL_ACE_SIZE as u16);
        core::ptr::write_unaligned(a.add(4) as *mut ULONG, policy);
        write_label_sid(a.add(8) as PVOID, rid);
    }
    Ok(new as PACL)
}

/// The label a new object gets from its creator: a token below Medium stamps its own level
/// (no-write-up) on what it creates unless the object already has a label, explicit or
/// inherited. At Medium and above nothing is added: unlabelled already reads as Medium.
pub unsafe fn creator_label(token: PTOKEN, sacl: PACL) -> Option<(ULONG, ULONG)> {
    let rid = token_rid(token)?;
    if rid >= SECURITY_MANDATORY_MEDIUM_RID || aces(sacl).any(|(a, l)| is_label_ace(a, l)) {
        return None;
    }
    Some((rid, SYSTEM_MANDATORY_LABEL_NO_WRITE_UP))
}
