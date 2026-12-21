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

/// One `va_arg(*list, T)` on a Windows `va_list` (a `char *`): every argument takes a
/// pointer-sized slot, and an 8-byte one takes two slots on i386.
#[inline]
unsafe fn va_next<T: Copy>(cursor: &mut *mut u8) -> T {
    const SLOT: usize = core::mem::size_of::<usize>();
    let v = core::ptr::read_unaligned(*cursor as *const T);
    *cursor = (*cursor).add((core::mem::size_of::<T>() + SLOT - 1) / SLOT * SLOT);
    v
}

struct FormatMessageArgs {
    last: i32,          // last used arg
    array: *const usize, // args array
    list: *mut va_list, // args va_list
    arglist: [u64; 102], // arguments fetched from va_list
}

/// Characters left between `buffer` and `end`.
#[inline]
fn room(buffer: *mut u16, end: *mut u16) -> usize {
    (end as usize).wrapping_sub(buffer as usize) / 2
}

unsafe fn add_chars(buffer: &mut *mut u16, end: *mut u16, str: *const u16, len: usize) -> NTSTATUS {
    if len > room(*buffer, end) {
        return STATUS_BUFFER_OVERFLOW;
    }
    core::ptr::copy_nonoverlapping(str, *buffer, len);
    *buffer = (*buffer).add(len);
    STATUS_OK
}

unsafe fn get_arg(mut nr: i32, args: &mut FormatMessageArgs, is64: bool) -> u64 {
    if nr == -1 {
        nr = args.last + 1;
    }
    while nr > args.last {
        let cursor = &mut *(args.list as *mut *mut u8);
        let v = if is64 { va_next::<u64>(cursor) } else { va_next::<usize>(cursor) as u64 };
        // Inserts run 1..=99 and a format takes at most two `*`, so 102 slots hold them all.
        if let Some(slot) = args.arglist.get_mut(args.last as usize) {
            *slot = v;
        }
        args.last += 1;
    }
    // The C returns arglist[nr - 1] even for nr 0 (a read before the array, never used).
    match usize::try_from(nr - 1) {
        Ok(i) => args.arglist.get(i).copied().unwrap_or(0),
        Err(_) => 0,
    }
}

/// `wcschr(L"0123456789 +-*#.", c)` for the characters before the closing `!`.
#[inline]
fn is_format_flag(c: u16) -> bool {
    matches!(c, 0x30..=0x39) || c == b' ' as u16 || c == b'+' as u16 || c == b'-' as u16
        || c == b'*' as u16 || c == b'#' as u16 || c == b'.' as u16
}

unsafe fn add_format(
    buffer: &mut *mut u16,
    end: *mut u16,
    src: &mut *const u16,
    mut insert: i32,
    ansi: bool,
    args_data: &mut FormatMessageArgs,
) -> NTSTATUS {
    let mut format = *src;
    let mut fmt = [0u16; 32];
    let mut p = 0usize;
    let mut args = [0usize; 5];
    let mut is_64 = false;
    let mut stars = 0;
    let mut nb_args = 0usize;

    fmt[p] = b'%' as u16;
    p += 1;

    let first = *format;
    format = format.add(1);
    if first == b'!' as u16 {
        let mut fend = format;
        while *fend != 0 && *fend != b'!' as u16 {
            fend = fend.add(1);
        }
        if *fend == 0 || fend.offset_from(format) > (fmt.len() - 2) as isize {
            return STATUS_INVALID_PARAMETER;
        }
        *src = fend.add(1);

        while is_format_flag(*format) {
            if *format == b'*' as u16 {
                stars += 1;
            }
            fmt[p] = *format;
            p += 1;
            format = format.add(1);
        }
        if stars > 2 {
            return STATUS_INVALID_PARAMETER;
        }

        let c = *format;
        if c == b'c' as u16 || c == b'C' as u16 || c == b's' as u16 || c == b'S' as u16 {
            if ansi {
                fmt[p] = c ^ (b's' - b'S') as u16;
                p += 1;
                format = format.add(1);
            }
        } else if c == b'I' as u16 {
            if core::mem::size_of::<usize>() == 4 && *format.add(1) == b'6' as u16 && *format.add(2) == b'4' as u16 {
                is_64 = true;
            }
        }
        while format != fend {
            fmt[p] = *format;
            p += 1;
            format = format.add(1);
        }
    } else {
        // simple string
        fmt[p] = if ansi { b'S' as u16 } else { b's' as u16 };
        p += 1;
    }
    fmt[p] = 0;

    if !args_data.list.is_null() {
        get_arg(insert - 1, args_data, is_64); // make sure previous args have been fetched
        while stars > 0 {
            stars -= 1;
            args[nb_args] = get_arg(insert, args_data, false) as usize;
            nb_args += 1;
            insert = -1;
        }
        // replicate MS bug: drop an argument when using va_list with width/precision
        if insert == -1 {
            args_data.last -= 1;
        }
        let val = get_arg(insert, args_data, is_64);
        args[nb_args] = val as usize;
        nb_args += 1;
        args[nb_args] = (val >> 32) as usize;
    } else if !args_data.array.is_null() {
        args[nb_args] = *args_data.array.add((insert - 1) as usize);
        nb_args += 1;
        if args_data.last < insert {
            args_data.last = insert;
        }
        // replicate MS bug: first arg is considered 64-bit, even if it's actually width or precision
        if is_64 {
            nb_args += 1;
        }
        while stars > 0 {
            stars -= 1;
            args[nb_args] = *args_data.array.add(args_data.last as usize);
            args_data.last += 1;
            nb_args += 1;
        }
    } else {
        return STATUS_INVALID_PARAMETER;
    }

    let count = room(*buffer, end);
    let len = _snwprintf(*buffer, count, fmt.as_ptr(), args[0], args[1], args[2], args[3], args[4]);
    // The C tests only -1; any negative result, or one past the room given, is an overflow too.
    if len < 0 || len as usize > count {
        return STATUS_BUFFER_OVERFLOW;
    }
    *buffer = (*buffer).add(len as usize);
    STATUS_OK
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
    let width = MaxWidth as isize;
    let ignore_inserts = IgnoreInserts != 0;
    let ansi = ArgumentsAreAnsi != 0;
    let mut src: *const u16 = Message;
    let mut status: NTSTATUS;

    let start: *mut u16 = Buffer; // start of buffer
    let end: *mut u16 = Buffer.wrapping_add((BufferSize / 2) as usize); // end of buffer
    let mut buffer: *mut u16 = Buffer;
    let mut line: *mut u16 = Buffer; // start of last line
    let mut space: *mut u16 = core::ptr::null_mut(); // last space

    let mut args_data = FormatMessageArgs {
        last: 0,
        array: if ArgumentsAreAnArray != 0 { Arguments as *const usize } else { core::ptr::null() },
        list: if ArgumentsAreAnArray != 0 { core::ptr::null_mut() } else { Arguments },
        arglist: [0; 102],
    };

    while *src != 0 {
        let c = *src;
        if c == CR_W || c == LF_W {
            if c == CR_W && *src.add(1) == LF_W {
                src = src.add(1);
            }
            if width == 0 {
                status = add_chars(&mut buffer, end, CRLF_W.as_ptr(), 2);
                line = buffer;
                space = core::ptr::null_mut();
            } else {
                // a line break inside a width limit becomes a space
                space = buffer;
                status = add_chars(&mut buffer, end, &SPACE_W, 1);
            }
        } else if c == SPACE_W {
            space = buffer;
            status = add_chars(&mut buffer, end, &SPACE_W, 1);
        } else if c == TAB_W {
            if !space.is_null() && space == buffer.wrapping_sub(1) {
                space = buffer;
            }
            status = add_chars(&mut buffer, end, &TAB_W, 1);
        } else if c == b'%' as u16 {
            src = src.add(1);
            let d = *src;
            if d == 0 {
                return STATUS_INVALID_PARAMETER;
            } else if d == b't' as u16 && width == 0 {
                status = add_chars(&mut buffer, end, &TAB_W, 1);
            } else if d == b't' as u16 || d == b'n' as u16 {
                status = add_chars(&mut buffer, end, CRLF_W.as_ptr(), 2);
                line = buffer;
                space = core::ptr::null_mut();
            } else if d == b'r' as u16 {
                status = add_chars(&mut buffer, end, &CR_W, 1);
                line = buffer;
                space = core::ptr::null_mut();
            } else if d == b'0' as u16 {
                while *src.add(1) != 0 {
                    src = src.add(1);
                }
                status = STATUS_OK;
            } else if (b'1' as u16..=b'9' as u16).contains(&d) && !ignore_inserts {
                let mut nr = (d - b'0' as u16) as i32;
                src = src.add(1);
                if (b'0' as u16..=b'9' as u16).contains(&*src) {
                    nr = nr * 10 + (*src - b'0' as u16) as i32;
                    src = src.add(1);
                }
                status = add_format(&mut buffer, end, &mut src, nr, ansi, &mut args_data);
                src = src.sub(1);
            } else if ignore_inserts {
                status = add_chars(&mut buffer, end, src.sub(1), 2);
            } else {
                status = add_chars(&mut buffer, end, src, 1);
            }
        } else {
            status = add_chars(&mut buffer, end, src, 1);
        }

        if status != STATUS_OK {
            return status;
        }

        if width != 0 && buffer.offset_from(line) >= width {
            let mut diff: isize = 2;
            let next: *mut u16;

            if !space.is_null() {
                // split line at the last space
                next = space.add(1);
                while space > line && (*space.sub(1) == SPACE_W || *space.sub(1) == TAB_W) {
                    space = space.sub(1);
                }
                diff -= next.offset_from(space);
            } else {
                // split at the end of the buffer
                space = buffer;
                next = buffer;
            }

            if diff > 0 && end.offset_from(buffer) < diff {
                return STATUS_BUFFER_OVERFLOW;
            }
            core::ptr::copy(next, space.add(2), buffer.offset_from(next) as usize);
            buffer = buffer.offset(diff);
            core::ptr::copy_nonoverlapping(CRLF_W.as_ptr(), space, 2);
            line = space.add(2);
            space = core::ptr::null_mut();
        }
        src = src.add(1);
    }

    let nul: u16 = 0;
    status = add_chars(&mut buffer, end, &nul, 1);
    if status != STATUS_OK {
        return status;
    }

    // Wine stores through ReturnLength unconditionally; the parameter is OPTIONAL, so a
    // caller that passes NULL gets the formatted text instead of an access violation.
    if !ReturnLength.is_null() {
        *ReturnLength = (buffer.offset_from(start) as u32) * 2;
    }
    STATUS_SUCCESS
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
