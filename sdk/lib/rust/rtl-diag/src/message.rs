use crate::shim::*;
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::{STATUS_BUFFER_OVERFLOW, STATUS_INVALID_PARAMETER};
use ntkrnl_sys::ddk::{LDR_RESOURCE_INFO, LdrAccessResource, LdrFindResource_U, PIMAGE_RESOURCE_DATA_ENTRY, PMESSAGE_RESOURCE_DATA, PMESSAGE_RESOURCE_ENTRY, va_list};

// ---- file-scope preamble (translated) ----
// No translatable file-scope declarations.

#[no_mangle]
pub unsafe extern "system" fn RtlFindMessage(
    BaseAddress: PVOID,
    Type: ULONG,
    Language: ULONG,
    MessageId: ULONG,
    MessageResourceEntry: *mut PMESSAGE_RESOURCE_ENTRY,
) -> NTSTATUS {
    let mut ResourceInfo: LDR_RESOURCE_INFO = core::mem::zeroed();
    let mut ResourceDataEntry: PIMAGE_RESOURCE_DATA_ENTRY = core::ptr::null_mut();
    let mut MessageTable: PMESSAGE_RESOURCE_DATA = core::ptr::null_mut();
    let mut Status: NTSTATUS;
    let mut EntryOffset: ULONG = 0;
    let mut IdOffset: ULONG = 0;
    let mut MessageEntry: PMESSAGE_RESOURCE_ENTRY;
    let mut i: ULONG;

    ResourceInfo.Type = Type as _;
    ResourceInfo.Name = 1;
    ResourceInfo.Language = Language as _;

    Status = LdrFindResource_U(
        BaseAddress,
        &mut ResourceInfo,
        RESOURCE_DATA_LEVEL as ULONG,
        &mut ResourceDataEntry,
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    Status = LdrAccessResource(
        BaseAddress,
        ResourceDataEntry,
        &mut MessageTable as *mut PMESSAGE_RESOURCE_DATA as *mut PVOID,
        core::ptr::null_mut(),
    );
    if !NT_SUCCESS(Status) {
        return Status;
    }

    i = 0;
    while i < (*MessageTable).NumberOfBlocks {
        let block = (*MessageTable).Blocks.as_ptr().add(i as usize);
        if MessageId >= (*block).LowId && MessageId <= (*block).HighId {
            EntryOffset = (*block).OffsetToEntries;
            IdOffset = MessageId - (*block).LowId;
            break;
        }

        if MessageId < (*block).LowId {
            return STATUS_MESSAGE_NOT_FOUND;
        }

        i += 1;
    }

    let _ = EntryOffset;

    if (*MessageTable).NumberOfBlocks <= i {
        return STATUS_MESSAGE_NOT_FOUND;
    }

    let block = (*MessageTable).Blocks.as_ptr().add(i as usize);
    MessageEntry = (MessageTable as PUCHAR).add((*block).OffsetToEntries as usize)
        as PMESSAGE_RESOURCE_ENTRY;

    i = 0;
    while i < IdOffset {
        MessageEntry = (MessageEntry as PUCHAR).add((*MessageEntry).Length as usize)
            as PMESSAGE_RESOURCE_ENTRY;
        i += 1;
    }

    if !MessageResourceEntry.is_null() {
        core::ptr::write_volatile(MessageResourceEntry, MessageEntry);
    }

    STATUS_SUCCESS
}

// ---- RtlFormatMessageEx: Wine 11.0's, as ReactOS took it in 2dff17215f ----
//
// The formatter is safe code over slices: RtlFormatMessageEx turns the caller's pointers into
// a message slice and an output slice once, and hands the three things that must touch raw
// memory (the next va_arg, an array element, _snwprintf) in as closures.

const STATUS_OK: NTSTATUS = 0;
const SPACE_W: u16 = b' ' as u16;
const CR_W: u16 = b'\r' as u16;
const LF_W: u16 = b'\n' as u16;
const TAB_W: u16 = b'\t' as u16;
const CRLF_W: [u16; 2] = [CR_W, LF_W];

extern "C" {
    // The C calls _snwprintf with exactly five ULONG_PTR arguments; so does this.
    fn _snwprintf(buffer: *mut u16, count: usize, format: *const u16, ...) -> core::ffi::c_int;
}

struct FormatMessageArgs {
    last: i32,           // last used arg
    has_array: bool,     // args array
    has_list: bool,      // args va_list
    arglist: [u64; 102], // arguments fetched from va_list
}

/// The caller's arguments, reached only through these.
struct ArgSource<'a> {
    /// The next `va_arg`: 64 bits if asked, else pointer-sized.
    fetch: &'a mut dyn FnMut(bool) -> u64,
    /// Element `i` of the argument array.
    array_at: &'a mut dyn FnMut(usize) -> usize,
    /// `_snwprintf(dst, dst.len(), fmt, args[0..5])`.
    print: &'a mut dyn FnMut(&mut [u16], &[u16; 32], &[usize; 5]) -> i32,
}

fn add_chars(out: &mut [u16], pos: &mut usize, s: &[u16]) -> NTSTATUS {
    match out.get_mut(*pos..*pos + s.len()) {
        Some(dst) => {
            dst.copy_from_slice(s);
            *pos += s.len();
            STATUS_OK
        }
        None => STATUS_BUFFER_OVERFLOW,
    }
}

fn get_arg(mut nr: i32, a: &mut FormatMessageArgs, src: &mut ArgSource, is64: bool) -> u64 {
    if nr == -1 {
        nr = a.last + 1;
    }
    while nr > a.last {
        let v = (src.fetch)(is64);
        // Inserts run 1..=99 and a format takes at most two `*`, so 102 slots hold them all.
        if let Some(slot) = a.arglist.get_mut(a.last as usize) {
            *slot = v;
        }
        a.last += 1;
    }
    // The C returns arglist[nr - 1] even for nr 0 (a read before the array, never used).
    match usize::try_from(nr - 1) {
        Ok(i) => a.arglist.get(i).copied().unwrap_or(0),
        Err(_) => 0,
    }
}

/// `wcschr(L"0123456789 +-*#.", c)` for the characters before the closing `!`.
fn is_format_flag(c: u16) -> bool {
    matches!(c, 0x30..=0x39) || c == b' ' as u16 || c == b'+' as u16 || c == b'-' as u16
        || c == b'*' as u16 || c == b'#' as u16 || c == b'.' as u16
}

/// `msg` ends with its NUL; `*src` indexes the character after the insert number.
fn add_format(
    out: &mut [u16],
    pos: &mut usize,
    msg: &[u16],
    src: &mut usize,
    mut insert: i32,
    ansi: bool,
    a: &mut FormatMessageArgs,
    from: &mut ArgSource,
) -> NTSTATUS {
    let at = |i: usize| msg.get(i).copied().unwrap_or(0);
    let mut f = *src;
    let mut fmt = [0u16; 32];
    let mut p = 0usize;
    let mut args = [0usize; 5];
    let mut is_64 = false;
    let mut stars = 0;
    let mut nb_args = 0usize;

    fmt[p] = b'%' as u16;
    p += 1;

    let first = at(f);
    f += 1;
    if first == b'!' as u16 {
        let mut fend = f;
        while at(fend) != 0 && at(fend) != b'!' as u16 {
            fend += 1;
        }
        if at(fend) == 0 || fend - f > fmt.len() - 2 {
            return STATUS_INVALID_PARAMETER;
        }
        *src = fend + 1;

        while is_format_flag(at(f)) {
            if at(f) == b'*' as u16 {
                stars += 1;
            }
            fmt[p] = at(f);
            p += 1;
            f += 1;
        }
        if stars > 2 {
            return STATUS_INVALID_PARAMETER;
        }

        let c = at(f);
        if c == b'c' as u16 || c == b'C' as u16 || c == b's' as u16 || c == b'S' as u16 {
            if ansi {
                fmt[p] = c ^ (b's' - b'S') as u16;
                p += 1;
                f += 1;
            }
        } else if c == b'I' as u16 {
            if core::mem::size_of::<usize>() == 4 && at(f + 1) == b'6' as u16 && at(f + 2) == b'4' as u16 {
                is_64 = true;
            }
        }
        while f != fend {
            fmt[p] = at(f);
            p += 1;
            f += 1;
        }
    } else {
        // simple string
        fmt[p] = if ansi { b'S' as u16 } else { b's' as u16 };
        p += 1;
    }
    fmt[p] = 0;

    if a.has_list {
        get_arg(insert - 1, a, from, is_64); // make sure previous args have been fetched
        while stars > 0 {
            stars -= 1;
            args[nb_args] = get_arg(insert, a, from, false) as usize;
            nb_args += 1;
            insert = -1;
        }
        // replicate MS bug: drop an argument when using va_list with width/precision
        if insert == -1 {
            a.last -= 1;
        }
        let val = get_arg(insert, a, from, is_64);
        args[nb_args] = val as usize;
        nb_args += 1;
        args[nb_args] = (val >> 32) as usize;
    } else if a.has_array {
        args[nb_args] = (from.array_at)((insert - 1) as usize);
        nb_args += 1;
        if a.last < insert {
            a.last = insert;
        }
        // replicate MS bug: first arg is considered 64-bit, even if it's actually width or precision
        if is_64 {
            nb_args += 1;
        }
        while stars > 0 {
            stars -= 1;
            args[nb_args] = (from.array_at)(a.last as usize);
            a.last += 1;
            nb_args += 1;
        }
    } else {
        return STATUS_INVALID_PARAMETER;
    }

    let room = &mut out[*pos..];
    let count = room.len();
    let len = (from.print)(room, &fmt, &args);
    // The C tests only -1; any negative result, or one past the room given, is an overflow too.
    if len < 0 || len as usize > count {
        return STATUS_BUFFER_OVERFLOW;
    }
    *pos += len as usize;
    STATUS_OK
}

/// The formatter proper, on the message (with its NUL) and the output buffer.
fn format_message(
    msg: &[u16],
    width: usize,
    ignore_inserts: bool,
    ansi: bool,
    a: &mut FormatMessageArgs,
    from: &mut ArgSource,
    out: &mut [u16],
) -> Result<usize, NTSTATUS> {
    let at = |i: usize| msg.get(i).copied().unwrap_or(0);
    let mut src = 0usize;
    let mut pos = 0usize; // end of what is written
    let mut line = 0usize; // start of last line
    let mut space: Option<usize> = None; // last space
    let mut status: NTSTATUS;

    while at(src) != 0 {
        let c = at(src);
        if c == CR_W || c == LF_W {
            if c == CR_W && at(src + 1) == LF_W {
                src += 1;
            }
            if width == 0 {
                status = add_chars(out, &mut pos, &CRLF_W);
                line = pos;
                space = None;
            } else {
                // a line break inside a width limit becomes a space
                space = Some(pos);
                status = add_chars(out, &mut pos, &[SPACE_W]);
            }
        } else if c == SPACE_W {
            space = Some(pos);
            status = add_chars(out, &mut pos, &[SPACE_W]);
        } else if c == TAB_W {
            if pos > 0 && space == Some(pos - 1) {
                space = Some(pos);
            }
            status = add_chars(out, &mut pos, &[TAB_W]);
        } else if c == b'%' as u16 {
            src += 1;
            let d = at(src);
            if d == 0 {
                return Err(STATUS_INVALID_PARAMETER);
            } else if d == b't' as u16 && width == 0 {
                status = add_chars(out, &mut pos, &[TAB_W]);
            } else if d == b't' as u16 || d == b'n' as u16 {
                status = add_chars(out, &mut pos, &CRLF_W);
                line = pos;
                space = None;
            } else if d == b'r' as u16 {
                status = add_chars(out, &mut pos, &[CR_W]);
                line = pos;
                space = None;
            } else if d == b'0' as u16 {
                while at(src + 1) != 0 {
                    src += 1;
                }
                status = STATUS_OK;
            } else if (b'1' as u16..=b'9' as u16).contains(&d) && !ignore_inserts {
                let mut nr = (d - b'0' as u16) as i32;
                src += 1;
                if (b'0' as u16..=b'9' as u16).contains(&at(src)) {
                    nr = nr * 10 + (at(src) - b'0' as u16) as i32;
                    src += 1;
                }
                status = add_format(out, &mut pos, msg, &mut src, nr, ansi, a, from);
                src -= 1;
            } else if ignore_inserts {
                status = add_chars(out, &mut pos, &[b'%' as u16, d]);
            } else {
                status = add_chars(out, &mut pos, &[d]);
            }
        } else {
            status = add_chars(out, &mut pos, &[c]);
        }

        if status != STATUS_OK {
            return Err(status);
        }

        if width != 0 && pos - line >= width {
            let mut diff: isize = 2;
            let next: usize;
            let mut sp: usize;

            if let Some(s) = space {
                // split line at the last space
                next = s + 1;
                sp = s;
                while sp > line && (out[sp - 1] == SPACE_W || out[sp - 1] == TAB_W) {
                    sp -= 1;
                }
                diff -= (next - sp) as isize;
            } else {
                // split at the end of the buffer
                sp = pos;
                next = pos;
            }

            if diff > 0 && ((out.len() - pos) as isize) < diff {
                return Err(STATUS_BUFFER_OVERFLOW);
            }
            out.copy_within(next..pos, sp + 2);
            pos = (pos as isize + diff) as usize;
            out[sp..sp + 2].copy_from_slice(&CRLF_W);
            line = sp + 2;
            space = None;
        }
        src += 1;
    }

    status = add_chars(out, &mut pos, &[0]);
    if status != STATUS_OK {
        return Err(status);
    }
    Ok(pos)
}

#[no_mangle]
pub unsafe extern "system" fn RtlFormatMessageEx(
    Message: PWSTR,
    MaxWidth: u32,
    IgnoreInserts: u8,
    ArgumentsAreAnsi: u8,
    ArgumentsAreAnArray: u8,
    Arguments: *mut va_list,
    Buffer: PWSTR,
    BufferSize: u32,
    ReturnLength: *mut u32,
    Flags: u32,
) -> i32 {
    // The message, NUL included.
    let mut n = 0usize;
    while *Message.add(n) != 0 {
        n += 1;
    }
    let msg = core::slice::from_raw_parts(Message as *const u16, n + 1);
    let out: &mut [u16] = if Buffer.is_null() {
        &mut []
    } else {
        core::slice::from_raw_parts_mut(Buffer, (BufferSize / 2) as usize)
    };

    let is_array = ArgumentsAreAnArray != 0;
    let list = if is_array { core::ptr::null_mut() } else { Arguments };
    let array = if is_array { Arguments as *const usize } else { core::ptr::null() };

    // A Windows va_list is a `char *`: every argument takes a pointer-sized slot, and an
    // 8-byte one takes two slots on i386.
    let mut fetch = |is64: bool| -> u64 {
        const SLOT: usize = core::mem::size_of::<usize>();
        let cursor = &mut *(list as *mut *mut u8);
        let (v, size) = if is64 {
            (core::ptr::read_unaligned(*cursor as *const u64), 8)
        } else {
            (core::ptr::read_unaligned(*cursor as *const usize) as u64, SLOT)
        };
        *cursor = (*cursor).add((size + SLOT - 1) / SLOT * SLOT);
        v
    };
    let mut array_at = |i: usize| -> usize { *array.add(i) };
    let mut print = |dst: &mut [u16], fmt: &[u16; 32], a: &[usize; 5]| -> i32 {
        _snwprintf(dst.as_mut_ptr(), dst.len(), fmt.as_ptr(), a[0], a[1], a[2], a[3], a[4])
    };
    let mut from = ArgSource { fetch: &mut fetch, array_at: &mut array_at, print: &mut print };
    let mut args_data = FormatMessageArgs {
        last: 0,
        has_array: !array.is_null(),
        has_list: !list.is_null(),
        arglist: [0; 102],
    };

    match format_message(
        msg,
        MaxWidth as usize,
        IgnoreInserts != 0,
        ArgumentsAreAnsi != 0,
        &mut args_data,
        &mut from,
        out,
    ) {
        Ok(written) => {
            // Wine stores through ReturnLength unconditionally; the parameter is OPTIONAL,
            // so a caller that passes NULL gets the formatted text instead of a fault.
            if !ReturnLength.is_null() {
                *ReturnLength = (written * 2) as u32;
            }
            STATUS_SUCCESS
        }
        Err(status) => status,
    }
}

#[no_mangle]
pub unsafe extern "system" fn RtlFormatMessage(
    Message: PWSTR,
    MaxWidth: u32,
    IgnoreInserts: u8,
    ArgumentsAreAnsi: u8,
    ArgumentsAreAnArray: u8,
    Arguments: *mut va_list,
    Buffer: PWSTR,
    BufferSize: u32,
    ReturnLength: *mut u32,
) -> i32 {
    RtlFormatMessageEx(
        Message,
        MaxWidth,
        IgnoreInserts,
        ArgumentsAreAnsi,
        ArgumentsAreAnArray,
        Arguments,
        Buffer,
        BufferSize,
        ReturnLength,
        0,
    )
}
