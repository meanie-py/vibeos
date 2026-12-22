//! WoW64 marshalling for raw input and the mouse move history: the calls whose cbSize argument
//! names a structure that holds a handle or a ULONG_PTR.
//!
//! Each function takes the guest's arguments as host addresses and the win32k call to make.
//! A guest that states its own size gets the host's; one that states the host's gets 0, so
//! win32k still refuses it; any other value passes through and is refused too. Null pointers
//! pass through, since win32k picks the error for them.
//!
//! GetRawInputBuffer is not here to be converted: Windows hands a WoW64 process the 64-bit
//! records (Wine's test_GetRawInputBuffer), so only its size argument changes.

use core::ffi::c_void;
use core::mem::size_of;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct RawInputDevice32 {
    pub usage_page: u16,
    pub usage: u16,
    pub flags: u32,
    pub target: u32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct RawInputDevice64 {
    pub usage_page: u16,
    pub usage: u16,
    pub flags: u32,
    pub target: u64,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct DeviceListEntry32 {
    pub device: u32,
    pub kind: u32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct DeviceListEntry64 {
    pub device: u64,
    pub kind: u32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct MouseMovePoint32 {
    pub x: i32,
    pub y: i32,
    pub time: u32,
    pub extra: u32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct MouseMovePoint64 {
    pub x: i32,
    pub y: i32,
    pub time: u32,
    pub extra: u64,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct RawInputHeader32 {
    pub kind: u32,
    pub size: u32,
    pub device: u32,
    pub wparam: u32,
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub(crate) struct RawInputHeader64 {
    pub kind: u32,
    pub size: u32,
    pub device: u64,
    pub wparam: u64,
}

// The Windows SDK's sizes for each side.
const _: () = {
    assert!(size_of::<RawInputDevice32>() == 12 && size_of::<RawInputDevice64>() == 16);
    assert!(size_of::<DeviceListEntry32>() == 8 && size_of::<DeviceListEntry64>() == 16);
    assert!(size_of::<MouseMovePoint32>() == 16 && size_of::<MouseMovePoint64>() == 24);
    assert!(size_of::<RawInputHeader32>() == 16 && size_of::<RawInputHeader64>() == 24);
};

const FAILED: u32 = u32::MAX;
const HEADER32: usize = size_of::<RawInputHeader32>();
const HEADER64: usize = size_of::<RawInputHeader64>();
/// What the two headers differ by. The data after them (RAWMOUSE, RAWKEYBOARD, RAWHID) holds
/// no pointers and is the same on both sides.
const HEADER_SHRINK: u32 = (HEADER64 - HEADER32) as u32;
const RID_INPUT: u32 = 0x1000_0003;

/// Entries converted on this frame: win32k registers two devices, lists one node per opened
/// device, and answers at most 64 mouse points.
const MAX_ENTRIES: usize = 64;

pub(crate) fn host_size<G, H>(guest: u32) -> u32 {
    if guest as usize == size_of::<G>() {
        size_of::<H>() as u32
    } else if guest as usize == size_of::<H>() {
        0
    } else {
        guest
    }
}

/// Handles widen as signed values, like every other in this layer.
fn wide(handle: u32) -> u64 {
    handle as i32 as i64 as u64
}

/// NtUserRegisterRawInputDevices, `count` read from the guest array in pieces of MAX_ENTRIES.
///
/// # Safety
/// `devices` is null or `count` readable guest entries.
pub(crate) unsafe fn register_devices(
    devices: *const RawInputDevice32,
    count: u32,
    size: u32,
    mut call: impl FnMut(*const RawInputDevice64, u32, u32) -> i32,
) -> i32 {
    let host = host_size::<RawInputDevice32, RawInputDevice64>(size);
    if devices.is_null() || count == 0 || size as usize != size_of::<RawInputDevice32>() {
        return call(devices.cast(), count, host);
    }
    let mut done = 0;
    while done < count {
        let part = (count - done).min(MAX_ENTRIES as u32);
        let mut wide_devices = [RawInputDevice64::default(); MAX_ENTRIES];
        for (i, out) in wide_devices[..part as usize].iter_mut().enumerate() {
            // SAFETY: done + i < count, and the caller vouches for count entries.
            let d = unsafe { devices.add(done as usize + i).read_unaligned() };
            *out = RawInputDevice64 { usage_page: d.usage_page, usage: d.usage, flags: d.flags, target: wide(d.target) };
        }
        let ok = call(wide_devices.as_ptr(), part, host);
        if ok == 0 {
            return ok;
        }
        done += part;
    }
    1
}

/// The "list, its count in and out, entry size" shape of NtUserGetRegisteredRawInputDevices
/// and NtUserGetRawInputDeviceList.
unsafe fn read_list<G: Copy, H: Copy + Default>(
    list: *mut G,
    count: *mut u32,
    size: u32,
    narrow: impl Fn(H) -> G,
    call: impl FnOnce(*mut H, *mut u32, u32) -> u32,
) -> u32 {
    let host = host_size::<G, H>(size);
    if list.is_null() || count.is_null() || size as usize != size_of::<G>() {
        return call(list.cast(), count, host);
    }
    let mut entries = [H::default(); MAX_ENTRIES];
    // SAFETY: count is not null, so it is the guest's count (caller).
    let asked = unsafe { count.read_unaligned() };
    // A count win32k refuses outright still reaches it; any other is cut to this frame's.
    let given = if asked as usize > u32::MAX as usize / size_of::<H>() { asked } else { asked.min(MAX_ENTRIES as u32) };
    let mut told = given;
    let got = call(entries.as_mut_ptr(), &mut told, host);
    if told != given {
        // SAFETY: as the read above.
        unsafe { count.write_unaligned(told) };
    }
    if got != FAILED {
        for (i, &entry) in entries.iter().take(got as usize).enumerate() {
            // SAFETY: win32k returns no more entries than the count it was given, which is at
            // most the guest's.
            unsafe { list.add(i).write_unaligned(narrow(entry)) };
        }
    }
    got
}

/// NtUserGetRegisteredRawInputDevices.
///
/// # Safety
/// `list` and `count` are null or the guest's buffers, `list` holding `*count` entries.
pub(crate) unsafe fn registered_devices(
    list: *mut RawInputDevice32,
    count: *mut u32,
    size: u32,
    call: impl FnOnce(*mut RawInputDevice64, *mut u32, u32) -> u32,
) -> u32 {
    let narrow = |d: RawInputDevice64| RawInputDevice32 {
        usage_page: d.usage_page,
        usage: d.usage,
        flags: d.flags,
        target: d.target as u32,
    };
    // SAFETY: the same contract.
    unsafe { read_list(list, count, size, narrow, call) }
}

/// NtUserGetRawInputDeviceList.
///
/// # Safety
/// As `registered_devices`.
pub(crate) unsafe fn device_list(
    list: *mut DeviceListEntry32,
    count: *mut u32,
    size: u32,
    call: impl FnOnce(*mut DeviceListEntry64, *mut u32, u32) -> u32,
) -> u32 {
    let narrow = |d: DeviceListEntry64| DeviceListEntry32 { device: d.device as u32, kind: d.kind };
    // SAFETY: the same contract.
    unsafe { read_list(list, count, size, narrow, call) }
}

/// NtUserGetMouseMovePointsEx.
///
/// # Safety
/// `point` is null or readable, and `out` null or room for `count` guest points.
pub(crate) unsafe fn mouse_move_points(
    size: u32,
    point: *const MouseMovePoint32,
    out: *mut MouseMovePoint32,
    count: i32,
    call: impl FnOnce(u32, *const MouseMovePoint64, *mut MouseMovePoint64, i32) -> i32,
) -> i32 {
    let host = host_size::<MouseMovePoint32, MouseMovePoint64>(size);
    if point.is_null() || size as usize != size_of::<MouseMovePoint32>() {
        return call(host, point.cast(), out.cast(), count);
    }
    // SAFETY: not null, so readable (caller).
    let p = unsafe { point.read_unaligned() };
    let wide_point = MouseMovePoint64 { x: p.x, y: p.y, time: p.time, extra: p.extra as u64 };
    let mut points = [MouseMovePoint64::default(); MAX_ENTRIES];
    // win32k refuses a count over 64 before it touches the buffer.
    let got = call(host, &wide_point, if out.is_null() { core::ptr::null_mut() } else { points.as_mut_ptr() }, count);
    if got > 0 && !out.is_null() {
        for (i, p) in points.iter().take(got as usize).enumerate() {
            let narrow = MouseMovePoint32 { x: p.x, y: p.y, time: p.time, extra: p.extra as u32 };
            // SAFETY: win32k returns at most count points, which out has room for (caller).
            unsafe { out.add(i).write_unaligned(narrow) };
        }
    }
    got
}

/// Room for one 64-bit packet. win32k's are at most a RAWINPUT, 48 bytes.
#[repr(C, align(8))]
struct Packet([u8; 256]);

/// NtUserGetRawInputData. Windows takes either header size from a WoW64 process, and answers
/// with the 32-bit packet for both.
///
/// # Safety
/// `size` is null or the guest's byte count, and `data` null or that many writable bytes.
pub(crate) unsafe fn input_data(
    command: u32,
    data: *mut u8,
    size: *mut u32,
    header: u32,
    mut call: impl FnMut(*mut c_void, *mut u32, u32) -> u32,
) -> u32 {
    if size.is_null() || !matches!(header as usize, HEADER32 | HEADER64) {
        return call(data.cast(), size, header);
    }
    if data.is_null() {
        let mut needed = 0;
        let got = call(core::ptr::null_mut(), &mut needed, HEADER64 as u32);
        if got != FAILED {
            // SAFETY: size is not null (checked above).
            unsafe { size.write_unaligned(needed.saturating_sub(HEADER_SHRINK)) };
        }
        return got;
    }
    let mut packet = Packet([0; 256]);
    let mut room = packet.0.len() as u32;
    let got = call(packet.0.as_mut_ptr().cast(), &mut room, HEADER64 as u32);
    if got == FAILED || (got as usize) < HEADER64 || got as usize > packet.0.len() {
        return FAILED;
    }
    let needed = got - HEADER_SHRINK;
    // SAFETY: size is not null (checked above).
    if unsafe { size.read_unaligned() } < needed {
        // Ask again with no room, so that win32k sets the last error.
        let mut none = 0;
        call(packet.0.as_mut_ptr().cast(), &mut none, HEADER64 as u32);
        // SAFETY: as above.
        unsafe { size.write_unaligned(needed) };
        return FAILED;
    }
    // SAFETY: Packet is 8-aligned and larger than the header.
    let h = unsafe { packet.0.as_ptr().cast::<RawInputHeader64>().read() };
    let narrow = RawInputHeader32 {
        kind: h.kind,
        size: h.size.saturating_sub(HEADER_SHRINK),
        device: h.device as u32,
        wparam: h.wparam as u32,
    };
    // SAFETY: data has `*size >= needed >= 16` bytes (checked above).
    unsafe { data.cast::<RawInputHeader32>().write_unaligned(narrow) };
    if command == RID_INPUT {
        // SAFETY: got <= the packet's size, and data has room for needed = got - 8 bytes.
        unsafe {
            core::ptr::copy_nonoverlapping(
                packet.0.as_ptr().add(HEADER64),
                data.add(HEADER32),
                needed as usize - HEADER32,
            );
        }
    }
    needed
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    #[test]
    fn only_the_guests_own_size_becomes_the_hosts() {
        assert_eq!(host_size::<RawInputHeader32, RawInputHeader64>(16), 24);
        // The host's size from a 32-bit caller is a wrong size, and must stay one.
        assert_eq!(host_size::<RawInputHeader32, RawInputHeader64>(24), 0);
        assert_eq!(host_size::<RawInputHeader32, RawInputHeader64>(17), 17);
    }

    #[test]
    fn registering_widens_every_entry_even_past_one_frame() {
        let guest: Vec<_> = (0..70)
            .map(|i| RawInputDevice32 { usage_page: 1, usage: i, flags: 0x100, target: 0x10000 + i as u32 })
            .collect();
        let mut seen = Vec::new();
        let ok = unsafe {
            register_devices(guest.as_ptr(), 70, 12, |p, n, cb| {
                assert_eq!(cb, 16);
                seen.extend_from_slice(core::slice::from_raw_parts(p, n as usize));
                1
            })
        };
        assert_eq!((ok, seen.len()), (1, 70));
        assert!(seen.iter().zip(&guest).all(|(h, g)| (h.usage, h.flags, h.target) == (g.usage, g.flags, g.target as u64)));
        // A wrong size and a null list go to win32k as they are.
        unsafe {
            assert_eq!(register_devices(guest.as_ptr(), 1, 13, |p, _, cb| (p == guest.as_ptr().cast() && cb == 13) as i32), 1);
            assert_eq!(register_devices(core::ptr::null(), 0, 12, |p, _, cb| (p.is_null() && cb == 16) as i32), 1);
        }
    }

    #[test]
    fn a_list_comes_back_narrow_and_no_wider_than_the_guests_buffer() {
        let canary = DeviceListEntry32 { device: 0xAAAA_AAAA, kind: 0xAAAA_AAAA };
        let mut list = [canary; 3];
        let mut count = 3;
        let got = unsafe {
            device_list(list.as_mut_ptr(), &mut count, 8, |p, n, cb| {
                assert_eq!((cb, *n), (16, 3));
                *p = DeviceListEntry64 { device: 0x10001, kind: 1 };
                *p.add(1) = DeviceListEntry64 { device: 0x20001, kind: 0 };
                2
            })
        };
        assert_eq!((got, count), (2, 3));
        assert_eq!(list[..2], [DeviceListEntry32 { device: 0x10001, kind: 1 }, DeviceListEntry32 { device: 0x20001, kind: 0 }]);
        assert_eq!(list[2], canary);
        // Too small: the needed count comes back and nothing is written.
        let (mut list, mut count) = ([canary; 1], 1);
        let got = unsafe { device_list(list.as_mut_ptr(), &mut count, 8, |_, n, _| { *n = 2; FAILED }) };
        assert_eq!((got, count, list[0]), (FAILED, 2, canary));
    }

    #[test]
    fn mouse_points_convert_both_ways_and_stay_in_bounds() {
        let point = MouseMovePoint32 { x: -5, y: 7, time: 9, extra: 0xcafe_cafe };
        let canary = MouseMovePoint32 { x: 1, y: 1, time: 1, extra: 1 };
        let mut out = [canary; 3];
        let got = unsafe {
            mouse_move_points(16, &point, out.as_mut_ptr(), 2, |cb, p, o, n| {
                assert_eq!((cb, n, *p), (24, 2, MouseMovePoint64 { x: -5, y: 7, time: 9, extra: 0xcafe_cafe }));
                *o = *p;
                *o.add(1) = MouseMovePoint64 { x: 3, y: 4, time: 8, extra: 0 };
                2
            })
        };
        assert_eq!((got, out), (2, [point, MouseMovePoint32 { x: 3, y: 4, time: 8, extra: 0 }, canary]));
        // A null output buffer stays null, so win32k can refuse it.
        unsafe { mouse_move_points(16, &point, core::ptr::null_mut(), 2, |_, _, o, _| { assert!(o.is_null()); -1 }) };
    }

    /// A stand-in for win32k: a 40-byte keyboard packet.
    #[allow(unsafe_op_in_unsafe_fn)]
    unsafe fn keyboard_packet(p: *mut c_void, size: *mut u32, header: u32, command: u32) -> u32 {
        let whole = if command == RID_INPUT { 40 } else { 24 };
        if header != 24 {
            return FAILED;
        }
        if p.is_null() {
            *size = whole;
            return 0;
        }
        if *size < whole {
            *size = whole;
            return FAILED;
        }
        p.cast::<RawInputHeader64>().write(RawInputHeader64 { kind: 1, size: 40, device: 0x20001, wparam: 1 });
        if command == RID_INPUT {
            p.cast::<u8>().add(24).write_bytes(0x5A, 16);
        }
        whole
    }

    #[test]
    fn packet_data_has_the_32_bit_header_and_size() {
        for header in [16, 24] {
            let mut buffer = [0xAAu8; 48];
            let mut size = 32;
            let got = unsafe { input_data(RID_INPUT, buffer.as_mut_ptr(), &mut size, header, |p, s, h| keyboard_packet(p, s, h, RID_INPUT)) };
            assert_eq!((got, size), (32, 32));
            let head = unsafe { buffer.as_ptr().cast::<RawInputHeader32>().read_unaligned() };
            assert_eq!(head, RawInputHeader32 { kind: 1, size: 32, device: 0x20001, wparam: 1 });
            assert!(buffer[16..32].iter().all(|&b| b == 0x5A) && buffer[32..].iter().all(|&b| b == 0xAA));
        }
    }

    #[test]
    fn packet_sizes_and_errors_are_the_guests() {
        const RID_HEADER: u32 = 0x1000_0005;
        let mut size = 0;
        unsafe {
            assert_eq!(input_data(RID_INPUT, core::ptr::null_mut(), &mut size, 16, |p, s, h| keyboard_packet(p, s, h, RID_INPUT)), 0);
            assert_eq!(size, 32);
            // Header only: 16 bytes written, not one more.
            let mut buffer = [0xAAu8; 24];
            size = 16;
            assert_eq!(input_data(RID_HEADER, buffer.as_mut_ptr(), &mut size, 16, |p, s, h| keyboard_packet(p, s, h, RID_HEADER)), 16);
            assert!(buffer[16..].iter().all(|&b| b == 0xAA));
            // One byte short: refused, the need reported, the buffer untouched.
            let mut buffer = [0xAAu8; 48];
            size = 31;
            assert_eq!(input_data(RID_INPUT, buffer.as_mut_ptr(), &mut size, 16, |p, s, h| keyboard_packet(p, s, h, RID_INPUT)), FAILED);
            assert_eq!(size, 32);
            assert!(buffer.iter().all(|&b| b == 0xAA));
            // A wrong header size is win32k's to refuse.
            assert_eq!(input_data(RID_INPUT, buffer.as_mut_ptr(), &mut size, 17, |p, s, h| keyboard_packet(p, s, h, RID_INPUT)), FAILED);
        }
    }
}
