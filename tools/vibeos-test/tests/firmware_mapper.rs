//! The firmware mapper's byte work (pnpmgr-rust mapper_bytes.rs), which no guest in the gate
//! reaches: on ACPI machines the mapper is off, and elsewhere it finds no device it knows.
#[path = "../../../sdk/lib/rust/pnpmgr-rust/src/mapper_bytes.rs"]
mod mapper_bytes;
use mapper_bytes::{hardware_id, join, joined_len, LIST_HEADER};

const PORT: u8 = 1;
const DMA: u8 = 4;
const DEVICE_SPECIFIC: u8 = 5;

/// A full resource descriptor: `tag` marks the header, each entry is a descriptor of `size`
/// bytes that starts with its type, and `data` follows the last one.
fn list(tag: u8, size: usize, entries: &[(u8, u8)], data: &[u8]) -> Vec<u8> {
    let mut out = vec![tag; LIST_HEADER];
    out[12..16].copy_from_slice(&(entries.len() as u32).to_le_bytes());
    for &(kind, fill) in entries {
        out.push(kind);
        out.extend(std::iter::repeat(fill).take(size - 1));
    }
    out.extend(data);
    out
}

fn joined(parent: &[u8], own: &[u8], size: usize) -> Vec<u8> {
    let mut out = vec![0xEE; joined_len(parent, own, size).unwrap()];
    join(&mut out, parent, own, size);
    out
}

#[test]
fn the_parents_descriptors_come_first() {
    for size in [16, 20] {
        let parent = list(0xA0, size, &[(PORT, 1), (DMA, 2)], &[]);
        let own = list(0xB0, size, &[(PORT, 3)], &[]);
        let want = list(0xB0, size, &[(PORT, 1), (DMA, 2), (PORT, 3)], &[]);
        assert_eq!(joined(&parent, &own, size), want);
    }
}

#[test]
fn a_parent_that_ends_in_device_data_goes_last() {
    for size in [16, 20] {
        let parent = list(0xA0, size, &[(PORT, 1), (DEVICE_SPECIFIC, 2)], &[9; 7]);
        let own = list(0xB0, size, &[(PORT, 3)], &[]);
        let want = list(
            0xB0,
            size,
            &[(PORT, 3), (PORT, 1), (DEVICE_SPECIFIC, 2)],
            &[9; 7],
        );
        assert_eq!(joined(&parent, &own, size), want);
    }
}

#[test]
fn a_parent_without_descriptors_adds_nothing() {
    let own = list(0xB0, 20, &[(PORT, 3)], &[]);
    for parent in [
        vec![],
        list(0xA0, 20, &[], &[]),
        list(0xA0, 20, &[], &[7; 5]),
    ] {
        assert_eq!(joined(&parent, &own, 20), own);
    }
}

#[test]
fn a_short_list_is_refused_and_a_wrong_count_stays_inside_the_parent() {
    let parent = list(0xA0, 20, &[(PORT, 1)], &[]);
    assert_eq!(joined_len(&parent, &[0; LIST_HEADER - 1], 20), None);
    let own = list(0xB0, 20, &[(PORT, 3)], &[]);
    for count in [0, 2, u32::MAX] {
        let mut wrong = parent.clone();
        wrong[12..16].copy_from_slice(&count.to_le_bytes());
        let out = joined(&wrong, &own, 20);
        assert_eq!(
            out[LIST_HEADER..],
            [&parent[LIST_HEADER..], &own[LIST_HEADER..]].concat()
        );
    }
}

#[test]
fn a_hardware_id_has_both_terminators() {
    let want: Vec<u16> = "*PNP0501\0\0".encode_utf16().collect();
    assert_eq!(hardware_id!("*PNP0501")[..], want[..]);
}
