//! Host tests for the shipping Object Manager name policies. Import the
//! pure modules directly because ob-rust links Windows kernel imports.
#[path = "../../../sdk/lib/rust/ob-rust/src/dos_name.rs"]
mod dos_name;
#[path = "../../../sdk/lib/rust/ob-rust/src/type_name.rs"]
mod type_name;

use dos_name::{component, drive_letter, Component};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn dos_prefix_selects_the_directory_only_at_target_start() {
    let path = wide(r"\??\C:\dir");
    let first = component(&path, 0, true).unwrap();
    assert!(first.enter_dos_directory);
    assert_eq!(&path[first.units.clone()], wide("C:"));
    let next = component(&path, first.units.end, true).unwrap();
    assert!(!next.enter_dos_directory);
    assert_eq!(&path[next.units.clone()], wide("dir"));
    assert_eq!(component(&path, next.units.end, true), None);

    let ordinary = component(&path, 0, false).unwrap();
    assert!(!ordinary.enter_dos_directory);
    assert_eq!(&path[ordinary.units], wide("??"));
    let mid = wide(r"dir\??\C:");
    let part = component(&mid, 3, true).unwrap();
    assert!(!part.enter_dos_directory);
    assert_eq!(&mid[part.units], wide("??"));
}

#[test]
fn empty_components_stop_without_a_terminator_read() {
    for path in ["", r"\", r"\\dir", r"\??\", r"\??\\"] {
        assert_eq!(component(&wide(path), 0, true), None);
    }
    let trailing = wide(r"\Device\");
    assert_eq!(component(&trailing, 0, false).unwrap().units, 1..7);
    assert_eq!(component(&trailing, 7, false), None);
    let backing = wide(r"\??\Device");
    assert_eq!(component(&backing[..4], 0, true), None);
    assert_eq!(component(&backing[..3], 0, true).unwrap().units, 1..3);
}

#[test]
fn counted_nontext_and_maximum_length() {
    let path = [0xd800, 0, 0xdc00];
    assert_eq!(component(&path, 0, true).unwrap().units, 0..3);
    let full = vec![65; u16::MAX as usize / 2];
    assert_eq!(component(&full, 0, true).unwrap().units, 0..full.len());
    assert_eq!(component(&full, usize::MAX, true), None);
}

#[test]
fn drive_letter_is_exactly_two_units_before_kernel_upcasing() {
    assert_eq!(drive_letter(&wide("x:")), Some(b'x' as u16));
    assert_eq!(drive_letter(&wide("Z:")), Some(b'Z' as u16));
    for path in ["", "D", "C!", "D:\0", "C:\\"] {
        assert_eq!(drive_letter(&wide(path)), None);
    }
}

#[test]
fn compare_all_short_targets_with_counted_component_boundaries() {
    // Enumerate every target up to seven units from the prefix alphabet
    // plus embedded NUL. Model the old scan only while a unit remains.
    for len in 0..=7 {
        for mut code in 0..4usize.pow(len) {
            let mut path = Vec::new();
            for _ in 0..len {
                path.push([92, 63, 65, 0][code % 4]);
                code /= 4;
            }
            for allow in [false, true] {
                let mut cursor = 0;
                loop {
                    let dos = allow && cursor == 0 && path.starts_with(&[92, 63, 63, 92]);
                    let mut start = if dos { 4 } else { cursor };
                    if start < path.len() && path[start] == 92 {
                        start += 1;
                    }
                    let mut end = start;
                    while end < path.len() && path[end] != 92 {
                        end += 1;
                    }
                    let expected = (end > start).then_some(Component {
                        units: start..end,
                        enter_dos_directory: dos,
                    });
                    assert_eq!(component(&path, cursor, allow), expected, "{path:?}");
                    if end == start {
                        break;
                    }
                    cursor = end;
                }
            }
        }
    }
}
