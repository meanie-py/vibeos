//! The firmware mapper's work on bytes, without the registry: hardware ids as they are stored,
//! and a device's boot resources joined with its parent's.
//!
//! No machine in the gate has a device the mapper finds, so the host tests here
//! (tools/vibeos-test/tests/firmware_mapper.rs) are what checks this.

/// A hardware id with both terminators of the `REG_MULTI_SZ` it is stored as.
macro_rules! hardware_id {
    ($id:literal) => {{
        const ID: &[u16; $id.len() + 2] = &{
            let mut out = [0u16; $id.len() + 2];
            let mut i = 0;
            while i < $id.len() {
                assert!($id.as_bytes()[i].is_ascii());
                out[i] = $id.as_bytes()[i] as u16;
                i += 1;
            }
            out
        };
        ID
    }};
}
pub(crate) use hardware_id;

/// `CM_FULL_RESOURCE_DESCRIPTOR` up to its first descriptor: interface type and bus number,
/// then the partial list's version, revision and count.
pub(crate) const LIST_HEADER: usize = 16;
const COUNT: core::ops::Range<usize> = 12..16;
/// `CmResourceTypeDeviceSpecific`: data follows such a descriptor, so it must stay last.
const DEVICE_SPECIFIC: u8 = 5;

fn count(list: &[u8]) -> u32 {
    list.get(COUNT)
        .and_then(|bytes| bytes.try_into().ok())
        .map_or(0, u32::from_le_bytes)
}

/// Whether the parent has a descriptor to add. `descriptor` is the size of one, which differs
/// between 32 and 64 bits.
fn adds_nothing(parent: &[u8], descriptor: usize) -> bool {
    parent.len() < LIST_HEADER + descriptor
}

/// The bytes [`join`] writes; `None` if `own` is too short to be joined with anything.
pub(crate) fn joined_len(parent: &[u8], own: &[u8], descriptor: usize) -> Option<usize> {
    if adds_nothing(parent, descriptor) {
        return Some(own.len());
    }
    own.len()
        .checked_sub(LIST_HEADER)?
        .checked_add(parent.len())
}

/// Write `own` with the parent's descriptors into `out`, which is [`joined_len`] bytes long.
/// The header is `own`'s, with the sum of both counts.
pub(crate) fn join(out: &mut [u8], parent: &[u8], own: &[u8], descriptor: usize) {
    if adds_nothing(parent, descriptor) {
        out.copy_from_slice(own);
        return;
    }
    let (header, own_list) = own.split_at(LIST_HEADER);
    let parent_list = &parent[LIST_HEADER..];
    let last = (count(parent) as usize)
        .checked_sub(1)
        .and_then(|n| parent_list.get(n.checked_mul(descriptor)?));
    let (first, second) = if last == Some(&DEVICE_SPECIFIC) {
        (own_list, parent_list)
    } else {
        (parent_list, own_list)
    };
    let (out_header, rest) = out.split_at_mut(LIST_HEADER);
    let (out_first, out_second) = rest.split_at_mut(first.len());
    out_header.copy_from_slice(header);
    out_first.copy_from_slice(first);
    out_second.copy_from_slice(second);
    let total = count(own).wrapping_add(count(parent));
    out[COUNT].copy_from_slice(&total.to_le_bytes());
}
