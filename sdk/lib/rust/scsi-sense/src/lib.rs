//! Reading SCSI sense data: the `FORCEINLINE` functions of `sdk/include/ddk/scsi.h`, with their C
//! names and signatures. Sense data comes from the device, so every length in it is checked against
//! the buffer it came in. The byte-level work is on slices; the C-shaped functions only wrap it.
//!
//! Two places DIVERGE from the C, both noted where they are: a descriptor's length isn't cut to a
//! byte, and the VALID bit of an information descriptor is bit 7.

#![cfg_attr(not(test), no_std)]
#![allow(non_snake_case)]

use core::ffi::c_void;

type PVOID = *mut c_void;
type UCHAR = u8;
type ULONG = u32;
type BOOLEAN = u8;

const FIXED_CURRENT: u8 = 0x70;
const FIXED_DEFERRED: u8 = 0x71;
const DESCRIPTOR_CURRENT: u8 = 0x72;
const DESCRIPTOR_DEFERRED: u8 = 0x73;

const TYPE_INFORMATION: u8 = 0x00;
const TYPE_BLOCK_COMMAND: u8 = 0x05;

pub const SCSI_SENSE_OPTIONS_FIXED_FORMAT_IF_UNKNOWN_FORMAT_INDICATED: ULONG = 1;

const MAX_SENSE_BUFFER_SIZE: u8 = 255;
/// Both formats have the additional length in byte 7: this is the size up to and with it.
const THROUGH_ADDITIONAL_LENGTH: usize = 8;
/// `sizeof(FIXED_SENSE_DATA)`.
const FIXED_SENSE_SIZE: usize = 18;
/// `sizeof(SCSI_SENSE_DESCRIPTOR_HEADER)`: the type and the length of what follows.
const DESCRIPTOR_HEADER_SIZE: usize = 2;
const INFORMATION_DESCRIPTOR_SIZE: usize = 12;
const BLOCK_COMMAND_DESCRIPTOR_SIZE: usize = 4;

/// The sense key and the additional sense code with its qualifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Codes {
    key: u8,
    asc: u8,
    ascq: u8,
}

fn error_code(sense: &[u8]) -> u8 {
    sense[0] & 0x7f
}

fn is_fixed(sense: &[u8]) -> bool {
    matches!(error_code(sense), FIXED_CURRENT | FIXED_DEFERRED)
}

fn is_descriptor(sense: &[u8]) -> bool {
    matches!(error_code(sense), DESCRIPTOR_CURRENT | DESCRIPTOR_DEFERRED)
}

fn fixed_codes(sense: &[u8]) -> Option<Codes> {
    let additional = *sense.get(THROUGH_ADDITIONAL_LENGTH - 1)? as usize;
    let valid = &sense[..sense.len().min(additional + THROUGH_ADDITIONAL_LENGTH)];
    Some(Codes {
        key: sense[2] & 0x0f,
        asc: valid.get(12).copied().unwrap_or(0),
        ascq: valid.get(13).copied().unwrap_or(0),
    })
}

fn descriptor_codes(sense: &[u8]) -> Option<Codes> {
    if sense.len() < THROUGH_ADDITIONAL_LENGTH {
        return None;
    }
    Some(Codes {
        key: sense[1] & 0x0f,
        asc: sense[2],
        ascq: sense[3],
    })
}

fn codes(sense: &[u8], options: ULONG) -> Option<Codes> {
    if is_descriptor(sense) {
        descriptor_codes(sense)
    } else if options & SCSI_SENSE_OPTIONS_FIXED_FORMAT_IF_UNKNOWN_FORMAT_INDICATED != 0
        || is_fixed(sense)
    {
        fixed_codes(sense)
    } else {
        None
    }
}

/// The additional length, if the whole of the data fits a sense buffer.
fn additional_length(sense: &[u8]) -> Option<u8> {
    let length = *sense.get(THROUGH_ADDITIONAL_LENGTH - 1)?;
    (length <= MAX_SENSE_BUFFER_SIZE - THROUGH_ADDITIONAL_LENGTH as u8).then_some(length)
}

/// The list of descriptors behind the header, as far as the buffer holds it; None if it's empty.
fn descriptors(sense: &[u8]) -> Option<&[u8]> {
    if !is_descriptor(sense) {
        return None;
    }
    let end = additional_length(sense)? as usize + THROUGH_ADDITIONAL_LENGTH;
    let list = &sense[THROUGH_ADDITIONAL_LENGTH..end.min(sense.len())];
    (!list.is_empty()).then_some(list)
}

/// The first descriptor of one of these types, with everything behind it.
fn next_descriptor<'a>(mut list: &'a [u8], types: &[u8]) -> Option<&'a [u8]> {
    while list.len() >= DESCRIPTOR_HEADER_SIZE {
        if types.contains(&list[0]) {
            return Some(list);
        }
        // DIVERGES from the C, which keeps this length in a UCHAR: 254 + 2 became 0 there, and the
        // search stayed where it was.
        let length = DESCRIPTOR_HEADER_SIZE + list[1] as usize;
        if list.len() <= length {
            break;
        }
        list = &list[length..];
    }
    None
}

fn is_whole_descriptor(descriptor: &[u8], kind: u8, size: usize) -> bool {
    descriptor.len() >= size
        && descriptor[0] == kind
        && descriptor[1] as usize == size - DESCRIPTOR_HEADER_SIZE
}

fn is_valid_information(descriptor: &[u8]) -> bool {
    // DIVERGES from the C, whose bit field puts VALID in bit 0. It's bit 7 of byte 2 in SPC
    // (and in Linux's scsi_set_sense_information), so the C turned down what devices send.
    is_whole_descriptor(descriptor, TYPE_INFORMATION, INFORMATION_DESCRIPTOR_SIZE)
        && descriptor[2] & 0x80 != 0
}

fn is_valid_block_command(descriptor: &[u8]) -> bool {
    is_whole_descriptor(
        descriptor,
        TYPE_BLOCK_COMMAND,
        BLOCK_COMMAND_DESCRIPTOR_SIZE,
    )
}

/// Descriptor-format sense data rewritten in the fixed format, without the information field.
fn to_fixed(sense: &[u8]) -> Option<[u8; FIXED_SENSE_SIZE]> {
    if !is_descriptor(sense) {
        return None;
    }
    let codes = codes(sense, 0)?;
    let mut fixed = [0u8; FIXED_SENSE_SIZE];
    fixed[0] = if error_code(sense) == DESCRIPTOR_CURRENT {
        FIXED_CURRENT
    } else {
        FIXED_DEFERRED
    };
    fixed[2] = codes.key;
    fixed[7] = (FIXED_SENSE_SIZE - THROUGH_ADDITIONAL_LENGTH) as u8;
    fixed[12] = codes.asc;
    fixed[13] = codes.ascq;
    Some(fixed)
}

/// `length` bytes at `buffer`, or None where the C returns FALSE for them.
unsafe fn bytes<'a>(buffer: PVOID, length: UCHAR) -> Option<&'a [u8]> {
    if buffer.is_null() || length == 0 {
        return None;
    }
    Some(core::slice::from_raw_parts(
        buffer as *const u8,
        length as usize,
    ))
}

unsafe fn store<T>(to: *mut T, value: T) {
    if !to.is_null() {
        to.write(value);
    }
}

unsafe fn store_codes(
    codes: Option<Codes>,
    key: *mut UCHAR,
    asc: *mut UCHAR,
    ascq: *mut UCHAR,
) -> BOOLEAN {
    let Some(codes) = codes else { return 0 };
    store(key, codes.key);
    store(asc, codes.asc);
    store(ascq, codes.ascq);
    1
}

/// # Safety
/// `SenseInfoBuffer` has at least one byte.
pub unsafe fn ScsiGetSenseErrorCode(SenseInfoBuffer: PVOID) -> UCHAR {
    *(SenseInfoBuffer as *const u8) & 0x7f
}

/// # Safety
/// `SenseInfoBuffer` has at least one byte.
pub unsafe fn IsDescriptorSenseDataFormat(SenseInfoBuffer: PVOID) -> BOOLEAN {
    is_descriptor(&[*(SenseInfoBuffer as *const u8)]) as BOOLEAN
}

/// # Safety
/// `SenseInfoBuffer` has at least one byte.
pub unsafe fn IsSenseDataFormatValueValid(SenseInfoBuffer: PVOID) -> BOOLEAN {
    let first = [*(SenseInfoBuffer as *const u8)];
    (is_fixed(&first) || is_descriptor(&first)) as BOOLEAN
}

/// The size of a descriptor with its header, up to 257: it doesn't fit a UCHAR.
///
/// # Safety
/// `DescriptorBuffer` has at least the two bytes of the header.
pub unsafe fn ScsiGetSenseDescriptorLength(DescriptorBuffer: PVOID) -> usize {
    let [_, additional] = *(DescriptorBuffer as *const [u8; 2]);
    DESCRIPTOR_HEADER_SIZE + additional as usize
}

/// # Safety
/// `SenseInfoBuffer` is null or has `SenseInfoBufferLength` bytes; the other pointer is null or valid.
pub unsafe fn ScsiGetTotalSenseByteCountIndicated(
    SenseInfoBuffer: PVOID,
    SenseInfoBufferLength: UCHAR,
    TotalByteCountIndicated: *mut UCHAR,
) -> BOOLEAN {
    if TotalByteCountIndicated.is_null() {
        return 0;
    }
    match bytes(SenseInfoBuffer, SenseInfoBufferLength).and_then(additional_length) {
        Some(length) => {
            *TotalByteCountIndicated = length + THROUGH_ADDITIONAL_LENGTH as u8;
            1
        }
        None => 0,
    }
}

/// # Safety
/// `SenseInfoBuffer` is null or has `SenseInfoBufferLength` bytes; the others are null or valid.
pub unsafe fn ScsiGetFixedSenseKeyAndCodes(
    SenseInfoBuffer: PVOID,
    SenseInfoBufferLength: UCHAR,
    SenseKey: *mut UCHAR,
    AdditionalSenseCode: *mut UCHAR,
    AdditionalSenseCodeQualifier: *mut UCHAR,
) -> BOOLEAN {
    let codes = bytes(SenseInfoBuffer, SenseInfoBufferLength).and_then(fixed_codes);
    store_codes(
        codes,
        SenseKey,
        AdditionalSenseCode,
        AdditionalSenseCodeQualifier,
    )
}

/// # Safety
/// `SenseInfoBuffer` is null or has `SenseInfoBufferLength` bytes; the others are null or valid.
pub unsafe fn ScsiGetSenseKeyAndCodes(
    SenseInfoBuffer: PVOID,
    SenseInfoBufferLength: UCHAR,
    Options: ULONG,
    SenseKey: *mut UCHAR,
    AdditionalSenseCode: *mut UCHAR,
    AdditionalSenseCodeQualifier: *mut UCHAR,
) -> BOOLEAN {
    let codes = bytes(SenseInfoBuffer, SenseInfoBufferLength).and_then(|s| codes(s, Options));
    store_codes(
        codes,
        SenseKey,
        AdditionalSenseCode,
        AdditionalSenseCodeQualifier,
    )
}

/// # Safety
/// `SenseInfoBuffer` is null or has `SenseInfoBufferLength` bytes; the others are null or valid.
pub unsafe fn ScsiGetSenseDescriptor(
    SenseInfoBuffer: PVOID,
    SenseInfoBufferLength: UCHAR,
    DescriptorBuffer: *mut PVOID,
    DescriptorBufferLength: *mut UCHAR,
) -> BOOLEAN {
    let Some(sense) = bytes(SenseInfoBuffer, SenseInfoBufferLength) else {
        return 0;
    };
    if DescriptorBuffer.is_null() || DescriptorBufferLength.is_null() {
        return 0;
    }
    let list = descriptors(sense);
    *DescriptorBuffer = list.map_or(core::ptr::null_mut(), |l| l.as_ptr() as PVOID);
    *DescriptorBufferLength = list.map_or(0, |l| l.len() as UCHAR);
    list.is_some() as BOOLEAN
}

/// # Safety
/// `Buffer` is null or has `BufferLength` bytes, `TypeList` is null or has `TypeListCount`; the
/// others are null or valid.
pub unsafe fn ScsiGetNextSenseDescriptorByType(
    Buffer: PVOID,
    BufferLength: UCHAR,
    TypeList: *const UCHAR,
    TypeListCount: ULONG,
    OutType: *mut UCHAR,
    OutBuffer: *mut PVOID,
    OutBufferLength: *mut UCHAR,
) -> BOOLEAN {
    let Some(list) = bytes(Buffer, BufferLength) else {
        return 0;
    };
    if TypeList.is_null()
        || TypeListCount == 0
        || OutType.is_null()
        || OutBuffer.is_null()
        || OutBufferLength.is_null()
    {
        return 0;
    }
    let types = core::slice::from_raw_parts(TypeList, TypeListCount as usize);
    let found = next_descriptor(list, types);
    *OutBuffer = found.map_or(core::ptr::null_mut(), |d| d.as_ptr() as PVOID);
    *OutBufferLength = found.map_or(0, |d| d.len() as UCHAR);
    *OutType = found.map_or(0, |d| d[0]);
    found.is_some() as BOOLEAN
}

/// # Safety
/// `DescriptorBuffer` is null or has `DescriptorBufferLength` bytes.
pub unsafe fn ScsiValidateInformationSenseDescriptor(
    DescriptorBuffer: PVOID,
    DescriptorBufferLength: UCHAR,
) -> BOOLEAN {
    bytes(DescriptorBuffer, DescriptorBufferLength).is_some_and(is_valid_information) as BOOLEAN
}

/// # Safety
/// `DescriptorBuffer` is null or has `DescriptorBufferLength` bytes.
pub unsafe fn ScsiValidateBlockCommandSenseDescriptor(
    DescriptorBuffer: PVOID,
    DescriptorBufferLength: UCHAR,
) -> BOOLEAN {
    bytes(DescriptorBuffer, DescriptorBufferLength).is_some_and(is_valid_block_command) as BOOLEAN
}

/// # Safety
/// `SenseInfoBuffer` is null or has `SenseInfoBufferLength` bytes, `OutBuffer` is null or has
/// `OutBufferLength`, and they don't overlap.
pub unsafe fn ScsiConvertToFixedSenseFormat(
    SenseInfoBuffer: PVOID,
    SenseInfoBufferLength: UCHAR,
    OutBuffer: PVOID,
    OutBufferLength: UCHAR,
) -> BOOLEAN {
    let Some(sense) = bytes(SenseInfoBuffer, SenseInfoBufferLength) else {
        return 0;
    };
    if OutBuffer.is_null() || (OutBufferLength as usize) < FIXED_SENSE_SIZE || !is_descriptor(sense)
    {
        return 0;
    }
    core::ptr::write_bytes(OutBuffer as *mut u8, 0, OutBufferLength as usize);
    let Some(fixed) = to_fixed(sense) else {
        return 0;
    };
    core::ptr::copy_nonoverlapping(fixed.as_ptr(), OutBuffer as *mut u8, FIXED_SENSE_SIZE);
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// COPY TARGET DEVICE ERROR / data underrun: an ATA descriptor to skip, then an information
    /// descriptor and a block command descriptor.
    fn sense() -> Vec<u8> {
        let mut s = vec![0x72, 0x0a, 0x0d, 0x04, 0, 0, 0, 0];
        s.extend([0x09, 0x0c, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
        s.extend([0x00, 0x0a, 0x80, 0, 0, 0, 0, 1, 2, 3, 4, 5]);
        s.extend([0x05, 0x02, 0, 0x20]);
        s[7] = (s.len() - 8) as u8;
        s
    }

    fn ptr(s: &[u8]) -> PVOID {
        s.as_ptr() as PVOID
    }

    #[test]
    fn walks_the_descriptors_as_the_class_driver_does() {
        let s = sense();
        let (mut at, mut left) = (core::ptr::null_mut(), 0u8);
        let mut seen = vec![];
        unsafe {
            assert_eq!(
                ScsiGetSenseDescriptor(ptr(&s), s.len() as u8, &mut at, &mut left),
                1
            );
            assert_eq!(left as usize, s.len() - 8);
            let (mut kind, mut found, mut length) = (0xffu8, core::ptr::null_mut(), 0u8);
            while ScsiGetNextSenseDescriptorByType(
                at,
                left,
                [0u8, 5].as_ptr(),
                2,
                &mut kind,
                &mut found,
                &mut length,
            ) != 0
            {
                seen.push((
                    kind,
                    ScsiValidateInformationSenseDescriptor(found, length),
                    ScsiValidateBlockCommandSenseDescriptor(found, length),
                ));
                let size = ScsiGetSenseDescriptorLength(found);
                at = (found as *mut u8).add(size) as PVOID;
                left = length - size as u8;
            }
            // Nothing of that type: the outputs are cleared.
            assert_eq!(
                ScsiGetSenseDescriptor(ptr(&s), s.len() as u8, &mut at, &mut left),
                1
            );
            let none = ScsiGetNextSenseDescriptorByType(
                at,
                left,
                [3u8].as_ptr(),
                1,
                &mut kind,
                &mut found,
                &mut length,
            );
            assert_eq!((none, kind, found.is_null(), length), (0, 0, true, 0));
        }
        assert_eq!(seen, [(0, 1, 0), (5, 0, 1)]);
    }

    #[test]
    fn a_descriptor_as_long_as_a_byte_can_say_ends_the_search() {
        for length in [253u8, 254, 255] {
            let mut list = vec![0u8; 255];
            list[0] = 9;
            list[1] = length;
            assert_eq!(next_descriptor(&list, &[5]), None);
        }
    }

    #[test]
    fn a_length_beyond_the_buffer_is_cut_to_it() {
        let mut s = sense();
        s[7] = 247;
        assert_eq!(descriptors(&s).unwrap().len(), s.len() - 8);
        s[7] = 248;
        assert_eq!(descriptors(&s), None);
        assert_eq!(additional_length(&s), None);
        s[7] = 0;
        assert_eq!(descriptors(&s), None);
        assert_eq!(descriptors(&s[..7]), None);
    }

    #[test]
    fn information_needs_its_size_and_the_valid_bit() {
        let mut d = [0u8, 10, 0x80, 0, 1, 2, 3, 4, 5, 6, 7, 8];
        assert!(is_valid_information(&d));
        assert!(!is_valid_information(&d[..11]));
        d[2] = 0x01;
        assert!(!is_valid_information(&d));
        d[2] = 0x80;
        d[1] = 9;
        assert!(!is_valid_information(&d));
        assert!(is_valid_block_command(&[5, 2, 0, 0]));
        assert!(!is_valid_block_command(&[5, 2, 0]));
        assert!(!is_valid_block_command(&[5, 3, 0, 0, 0]));
    }

    #[test]
    fn codes_come_from_the_right_bytes_and_only_from_valid_ones() {
        let expected = Codes {
            key: 0x0a,
            asc: 0x0d,
            ascq: 0x04,
        };
        assert_eq!(codes(&sense(), 0), Some(expected));
        assert_eq!(codes(&sense()[..7], 0), None);
        let mut f = [0u8; 18];
        (f[0], f[2], f[7], f[12], f[13]) = (0x70, 0xea, 10, 0x0d, 0x04);
        assert_eq!(codes(&f, 0), Some(expected));
        assert_eq!(
            codes(&f[..13], 0),
            Some(Codes {
                ascq: 0,
                ..expected
            })
        );
        f[7] = 4;
        assert_eq!(
            codes(&f, 0),
            Some(Codes {
                key: 0x0a,
                asc: 0,
                ascq: 0
            })
        );
        f[0] = 0x7f;
        assert_eq!(codes(&f, 0), None);
        assert!(codes(&f, 1).is_some());
    }

    #[test]
    fn converts_to_the_fixed_format() {
        let s = sense();
        let mut out = [0xffu8; 20];
        let to = out.as_mut_ptr() as PVOID;
        unsafe {
            assert_eq!(
                ScsiConvertToFixedSenseFormat(ptr(&s), s.len() as u8, to, 17),
                0
            );
            assert_eq!(out, [0xff; 20]);
            assert_eq!(
                ScsiConvertToFixedSenseFormat(ptr(&s), s.len() as u8, to, 20),
                1
            );
            assert_eq!(
                out,
                [0x70, 0, 0x0a, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0x0d, 4, 0, 0, 0, 0, 0, 0]
            );
            assert_eq!(
                ScsiConvertToFixedSenseFormat(to, 20, out.as_mut_ptr() as PVOID, 20),
                0
            );
        }
        let mut deferred = s;
        deferred[0] = 0x73;
        assert_eq!(to_fixed(&deferred).unwrap()[0], 0x71);
    }

    /// Whatever a device sends, nothing reads or goes on past the buffer.
    #[test]
    fn any_bytes_are_safe() {
        let mut state = 0x2545_f491u32;
        for _ in 0..200_000 {
            let mut next = || {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state as u8
            };
            let mut s: Vec<u8> = (0..1 + next() as usize % 64).map(|_| next()).collect();
            s[0] = 0x70 + s[0] % 4;
            codes(&s, 1);
            to_fixed(&s);
            let mut list = descriptors(&s).unwrap_or(&[]);
            while let Some(d) = next_descriptor(list, &[0, 5]) {
                is_valid_information(d);
                is_valid_block_command(d);
                list = d.get(2 + d[1] as usize..).unwrap_or(&[]);
            }
        }
    }
}
