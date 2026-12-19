use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut SDP_BASIC_TYPES: [[SDP_SPECIFICTYPE; 5]; 4] = [
    [SDP_ST_NONE; 5],
    [
        SDP_ST_UINT8,
        SDP_ST_UINT16,
        SDP_ST_UINT32,
        SDP_ST_UINT64,
        SDP_ST_UINT128,
    ],
    [
        SDP_ST_INT8,
        SDP_ST_INT16,
        SDP_ST_INT32,
        SDP_ST_INT64,
        SDP_ST_INT128,
    ],
    [
        SDP_ST_NONE,
        SDP_ST_UUID16,
        SDP_ST_UUID32,
        SDP_ST_NONE,
        SDP_ST_UUID128,
    ],
];

#[repr(C)]
#[derive(Copy, Clone)]
pub struct get_attr_value_data {
    pub attr_id: UINT16,
    pub attr_stream: *mut UINT8,
    pub stream_size: UINT32,
}

pub type Pget_attr_value_data = *mut get_attr_value_data;

pub const SDP_SIZE_DESC_1_BYTE: u32 = 0;
pub const SDP_SIZE_DESC_2_BYTES: u32 = 1;
pub const SDP_SIZE_DESC_4_BYTES: u32 = 2;
pub const SDP_SIZE_DESC_8_BYTES: u32 = 3;
pub const SDP_SIZE_DESC_16_BYTES: u32 = 4;
pub const SDP_SIZE_DESC_NEXT_UINT8: u32 = 5;
pub const SDP_SIZE_DESC_NEXT_UINT16: u32 = 6;
pub const SDP_SIZE_DESC_NEXT_UINT32: u32 = 7;

unsafe extern "C" fn bth_read_uint128(s: *mut BYTE, v: *mut SDP_ULARGE_INTEGER_16) {
    (*v).HighPart = BTH_READ_UINT64!(s);
    (*v).LowPart = BTH_READ_UINT64!(s.offset(8 as isize));
}

unsafe extern "C" fn data_elem_type(elem: BYTE) -> BYTE {
    return ((elem & 0xf8) >> 3) as BYTE;
}

unsafe extern "C" fn data_elem_size_desc(elem: BYTE) -> BYTE {
    return elem & 0x7;
}

unsafe extern "C" fn sdp_elem_read_var_size(stream: *mut BYTE, stream_size: ULONG, read: *mut SIZE_T, size_desc: BYTE, size: *mut UINT32) -> BOOL {
    match (size_desc) as u32 {
        SDP_SIZE_DESC_NEXT_UINT8 => {
            if (stream_size as usize) < core::mem::size_of::<UINT8>() { return (FALSE) as BOOL; }
            *size = *stream as UINT32;
            *read += core::mem::size_of::<UINT8>() as SIZE_T;
            return (TRUE) as BOOL;
        }
        SDP_SIZE_DESC_NEXT_UINT16 => {
            if (stream_size as usize) < core::mem::size_of::<UINT16>() { return (FALSE) as BOOL; }
            *size = BTH_READ_UINT16!(stream) as UINT32;
            *read += core::mem::size_of::<UINT16>() as SIZE_T;
            return (TRUE) as BOOL;
        }
        SDP_SIZE_DESC_NEXT_UINT32 => {
            if (stream_size as usize) < core::mem::size_of::<UINT32>() { return (FALSE) as BOOL; }
            *size = BTH_READ_UINT32!(stream) as UINT32;
            *read += core::mem::size_of::<UINT32>() as SIZE_T;
            return (TRUE) as BOOL;
        }
        _ => return (FALSE as i32),
    }
}

unsafe extern "C" fn sdp_read_specific_type(
    stream: *mut BYTE,
    stream_size: ULONG,
    st: SDP_SPECIFICTYPE,
    data: *mut SDP_ELEMENT_DATA,
    read: *mut SIZE_T,
) -> BOOL {
    match st as ::core::ffi::c_uint {
        SDP_ST_UINT8 | SDP_ST_INT8 => {
            if (stream_size as usize) < core::mem::size_of::<UINT8>() as usize {
                return (FALSE) as BOOL;
            }
            (*data).data.uint8 = *stream as UCHAR;
            *read = (*read as ::core::ffi::c_ulonglong)
                .wrapping_add(core::mem::size_of::<UINT8>() as usize as ::core::ffi::c_ulonglong)
                as SIZE_T as SIZE_T;
        }
        SDP_ST_UINT16 | SDP_ST_INT16 | SDP_ST_UUID16 => {
            if (stream_size as usize) < core::mem::size_of::<UINT16>() as usize {
                return (FALSE) as BOOL;
            }
            (*data).data.uint16 = BTH_READ_UINT16!(stream);
            *read = (*read as ::core::ffi::c_ulonglong)
                .wrapping_add(core::mem::size_of::<UINT16>() as usize as ::core::ffi::c_ulonglong)
                as SIZE_T as SIZE_T;
        }
        SDP_ST_UINT32 | SDP_ST_INT32 => {
            if (stream_size as usize) < core::mem::size_of::<UINT32>() as usize {
                return (FALSE) as BOOL;
            }
            (*data).data.uint32 = BTH_READ_UINT32!(stream);
            *read = (*read as ::core::ffi::c_ulonglong)
                .wrapping_add(core::mem::size_of::<UINT32>() as usize as ::core::ffi::c_ulonglong)
                as SIZE_T as SIZE_T;
        }
        SDP_ST_UINT64 | SDP_ST_INT64 => {
            if (stream_size as usize) < core::mem::size_of::<UINT64>() as usize {
                return (FALSE) as BOOL;
            }
            (*data).data.uint64 = BTH_READ_UINT64!(stream);
            *read = (*read as ::core::ffi::c_ulonglong)
                .wrapping_add(core::mem::size_of::<UINT64>() as usize as ::core::ffi::c_ulonglong)
                as SIZE_T as SIZE_T;
        }
        SDP_ST_UINT128 | SDP_ST_INT128 | SDP_ST_UUID128 => {
            if (stream_size as usize) < core::mem::size_of::<SDP_ULARGE_INTEGER_16>() as usize {
                return (FALSE) as BOOL;
            }
            bth_read_uint128(stream, core::ptr::addr_of_mut!((*data).data.uint128));
            *read = (*read as ::core::ffi::c_ulonglong)
                .wrapping_add(core::mem::size_of::<SDP_ULARGE_INTEGER_16>() as usize as ::core::ffi::c_ulonglong)
                as SIZE_T as SIZE_T;
        }
        _ => return (FALSE as i32),
    }

    return (TRUE) as BOOL;
}

unsafe extern "C" fn sdp_read_element_data(
    mut stream: *mut BYTE,
    mut stream_size: ULONG,
    mut data: *mut SDP_ELEMENT_DATA,
    mut read: *mut SIZE_T,
) -> DWORD {
    let mut type_0: BYTE = 0;
    let mut size_desc: BYTE = 0;
    let mut elem: BYTE = 0;
    let mut st: SDP_SPECIFICTYPE = SDP_ST_NONE;
    if (stream_size as usize) < core::mem::size_of::<BYTE>() {
        return ERROR_INVALID_PARAMETER as DWORD;
    }
    elem = *stream;
    type_0 = data_elem_type(elem);
    size_desc = data_elem_size_desc(elem);

    stream = stream.offset(core::mem::size_of::<BYTE>() as isize);
    *read += core::mem::size_of::<BYTE>() as SIZE_T;
    stream_size -= core::mem::size_of::<BYTE>() as ULONG;

    memset(
        data as *mut core::ffi::c_void,
        0 as core::ffi::c_int,
        core::mem::size_of::<SDP_ELEMENT_DATA>() as size_t,
    );

    let t = type_0 as i32;
    if (t) as u32 == SDP_TYPE_NIL {
        if size_desc as i32 != 0 {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        (*data).type_ = type_0 as SDP_TYPE;
        (*data).specificType = SDP_ST_NONE;
    } else if (t) as u32 == SDP_TYPE_UINT
        || (t) as u32 == SDP_TYPE_INT
        || (t) as u32 == SDP_TYPE_UUID
    {
        if size_desc as i32 > (SDP_SIZE_DESC_16_BYTES as i32) {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        st = SDP_BASIC_TYPES[type_0 as usize][size_desc as usize];
        if st == SDP_ST_NONE {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        if sdp_read_specific_type(stream, stream_size, st, data, read) == 0 {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        (*data).type_ = type_0 as SDP_TYPE;
        (*data).specificType = st;
    } else if (t) as u32 == SDP_TYPE_BOOLEAN {
        if size_desc as i32 != (SDP_SIZE_DESC_1_BYTE as i32) {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        if (stream_size as usize) < core::mem::size_of::<BYTE>() {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        (*data).type_ = type_0 as SDP_TYPE;
        (*data).specificType = SDP_ST_NONE;
        (*data).data.booleanVal = *stream as UCHAR;
        *read += core::mem::size_of::<BYTE>() as SIZE_T;
    } else if (t) as u32 == SDP_TYPE_STRING
        || (t) as u32 == SDP_TYPE_URL
        || (t) as u32 == SDP_TYPE_SEQUENCE
        || (t) as u32 == SDP_TYPE_ALTERNATIVE
    {
        let mut elems_size: UINT32 = 0;
        let mut size_read: SIZE_T = 0 as SIZE_T;

        if !(size_desc as i32 >= (SDP_SIZE_DESC_NEXT_UINT8 as i32) && size_desc as i32 <= (SDP_SIZE_DESC_NEXT_UINT32 as i32)) {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        if sdp_elem_read_var_size(
            stream,
            stream_size,
            &raw mut size_read,
            size_desc,
            &raw mut elems_size,
        ) == 0
        {
            return ERROR_INVALID_PARAMETER as DWORD;
        }

        stream_size = (stream_size as SIZE_T).wrapping_sub(size_read) as ULONG;
        if (type_0 as i32) as u32 == SDP_TYPE_STRING || (type_0 as i32) as u32 == SDP_TYPE_URL {
            stream = stream.offset(size_read as isize);
        }

        if (stream_size as usize) < elems_size as usize {
            return ERROR_INVALID_PARAMETER as DWORD;
        }

        (*data).type_ = type_0 as SDP_TYPE;
        (*data).specificType = SDP_ST_NONE;
        if (type_0 as i32) as u32 == SDP_TYPE_STRING || (type_0 as i32) as u32 == SDP_TYPE_URL {
            (*data).data.string.value = stream;
            (*data).data.string.length = elems_size as ULONG;
        } else {
            /* For sequence and alternative containers, the stream should begin at the container
             * header. */
            (*data).data.sequence.value =
                stream.offset(-(core::mem::size_of::<BYTE>() as isize));
            (*data).data.sequence.length = (elems_size as SIZE_T)
                .wrapping_add(*read)
                .wrapping_add(size_read) as ULONG;
        }
        *read = (*read).wrapping_add(size_read.wrapping_add(elems_size as SIZE_T));
    } else {
        return ERROR_INVALID_PARAMETER as DWORD;
    }

    return ERROR_SUCCESS as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothSdpGetElementData(stream: *mut BYTE, stream_size: ULONG, data: *mut SDP_ELEMENT_DATA) -> DWORD {
    let mut read: SIZE_T = 0 as SIZE_T;


    TRACE!("(%p, %lu, %p)\n", stream, stream_size, data);
if stream.is_null() || (stream_size as usize) < core::mem::size_of::<BYTE>() || data.is_null() {
        return ERROR_INVALID_PARAMETER as DWORD;
    }

    return sdp_read_element_data(stream, stream_size, data, core::ptr::addr_of_mut!(read));
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothSdpGetContainerElementData(
    mut stream: *mut BYTE,
    mut stream_size: ULONG,
    mut handle: *mut HBLUETOOTH_CONTAINER_ELEMENT,
    mut data: *mut SDP_ELEMENT_DATA,
) -> DWORD {
    let mut cursor: *mut BYTE = core::ptr::null_mut::<BYTE>();
    let mut result: DWORD = 0;
    let mut read: SIZE_T = 0 as SIZE_T;
    WINE_TRACE!("(%p, %lu, %p, %p)\n", stream, stream_size, handle, data);
    if stream.is_null()
        || (stream_size as usize) < core::mem::size_of::<BYTE>() as usize
        || handle.is_null()
        || data.is_null()
    {
        return ERROR_INVALID_PARAMETER as DWORD;
    }
    cursor = *handle as *mut BYTE;
    if cursor.is_null() {
        let mut header: BYTE = 0;
        let mut type_0: BYTE = 0;
        let mut size_desc: BYTE = 0;
        let mut elems_size: UINT32 = 0 as UINT32;
        let mut read_0: SIZE_T = 0 as SIZE_T;
        header = *stream;
        type_0 = data_elem_type(header);
        size_desc = data_elem_size_desc(header);
        if type_0 as core::ffi::c_int != SDP_TYPE_SEQUENCE as core::ffi::c_int
            && type_0 as core::ffi::c_int != SDP_TYPE_ALTERNATIVE as core::ffi::c_int
        {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        if !(size_desc as core::ffi::c_int >= SDP_SIZE_DESC_NEXT_UINT8 as core::ffi::c_int
            && size_desc as core::ffi::c_int <= SDP_SIZE_DESC_NEXT_UINT32 as core::ffi::c_int)
        {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        stream = stream.offset(1);
        if sdp_elem_read_var_size(
            stream,
            stream_size,
            &raw mut read_0,
            size_desc,
            &raw mut elems_size,
        ) == 0
        {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        stream = stream.offset(read_0 as isize);
        stream_size = (stream_size as SIZE_T).wrapping_sub(read_0) as ULONG as ULONG;
    } else {
        if cursor < stream {
            return ERROR_INVALID_PARAMETER as DWORD;
        }
        if cursor == stream.offset(stream_size as isize) {
            return ERROR_NO_MORE_ITEMS as DWORD;
        }
        stream = cursor;
        stream_size = (stream_size as core::ffi::c_longlong
            - cursor.offset_from(stream) as core::ffi::c_longlong) as ULONG;
    }
    result = sdp_read_element_data(stream, stream_size, data, &raw mut read);
    if result != ERROR_SUCCESS as DWORD {
        return result;
    }
    stream = stream.offset(read as isize);
    WINE_TRACE!("handle=%p\n", stream);
    *handle = stream as HBLUETOOTH_CONTAINER_ELEMENT;
    return ERROR_SUCCESS as DWORD;
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothSdpEnumAttributes(
    stream: *mut BYTE,
    stream_size: ULONG,
    callback: PFN_BLUETOOTH_ENUM_ATTRIBUTES_CALLBACK,
    param: *mut core::ffi::c_void,
) -> BOOL {
    let mut data: SDP_ELEMENT_DATA = core::mem::zeroed();
    let mut result: DWORD = 0;
    let mut cursor: HBLUETOOTH_CONTAINER_ELEMENT = core::ptr::null_mut();

    TRACE!("(%p, %ld, %p, %p)\n", stream, stream_size, callback, param);
    if stream.is_null() || callback.is_none() {
        return (ERROR_INVALID_PARAMETER) as BOOL;
    }

    result = BluetoothSdpGetElementData(stream, stream_size, core::ptr::addr_of_mut!(data));
    if result != ERROR_SUCCESS {
        SetLastError(ERROR_INVALID_DATA);
        return (FALSE) as BOOL;
    }

    match data.type_ {
        SDP_TYPE_SEQUENCE | SDP_TYPE_ALTERNATIVE => {}
        _ => {
            SetLastError(ERROR_INVALID_DATA);
            return (FALSE) as BOOL;
        }
    }

    loop {
        let mut attrid: SDP_ELEMENT_DATA = core::mem::zeroed();
        let mut attr: SDP_ELEMENT_DATA = core::mem::zeroed();
        let mut raw_attr_stream: *mut BYTE = core::ptr::null_mut::<BYTE>();

        result = BluetoothSdpGetContainerElementData(
            data.data.sequence.value,
            data.data.sequence.length,
            core::ptr::addr_of_mut!(cursor),
            core::ptr::addr_of_mut!(attrid),
        );
        if result == ERROR_NO_MORE_ITEMS {
            return (TRUE) as BOOL;
        }
        if result != 0 || !SDP_ELEMENT_IS_ATTRID!(core::ptr::addr_of_mut!(attrid)) {
            SetLastError(ERROR_INVALID_DATA);
            return (FALSE) as BOOL;
        }

        raw_attr_stream = cursor as *mut BYTE;
        result = BluetoothSdpGetContainerElementData(
            data.data.sequence.value,
            data.data.sequence.length,
            core::ptr::addr_of_mut!(cursor),
            core::ptr::addr_of_mut!(attr),
        );
        if result != ERROR_SUCCESS {
            SetLastError(ERROR_INVALID_DATA);
            return (FALSE) as BOOL;
        }
        if (callback.unwrap_unchecked())(
            attrid.data.uint16 as ULONG,
            raw_attr_stream,
            (cursor as *mut BYTE).offset_from(raw_attr_stream) as ULONG,
            param,
        ) == 0
        {
            return (TRUE) as BOOL;
        }
    }
}

unsafe extern "system" fn get_attr_value_callback(
    attr_id: ULONG,
    stream: *mut BYTE,
    stream_size: ULONG,
    params: *mut ::core::ffi::c_void,
) -> BOOL {
    let args: *mut get_attr_value_data = params as *mut get_attr_value_data;
    if attr_id == (*args).attr_id as ULONG {
        (*args).attr_stream = stream;
        (*args).stream_size = stream_size;
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

#[no_mangle]
pub unsafe extern "system" fn BluetoothSdpGetAttributeValue(
    stream: *mut BYTE,
    stream_size: ULONG,
    attr_id: USHORT,
    data: *mut SDP_ELEMENT_DATA,
) -> DWORD {
    let mut args: get_attr_value_data = get_attr_value_data {
        attr_id: 0,
        attr_stream: core::ptr::null_mut(),
        stream_size: 0,
    };

    TRACE!("(%p %lu %u %p)\n", stream, stream_size, attr_id as u32, data);
    if stream.is_null() || data.is_null() {
        return ERROR_INVALID_PARAMETER as DWORD;
    }

    args.attr_id = attr_id;
    if BluetoothSdpEnumAttributes(
        stream,
        stream_size,
        Some(
            get_attr_value_callback,
        ),
        core::ptr::addr_of_mut!(args) as *mut core::ffi::c_void,
    ) == 0
    {
        return ERROR_INVALID_PARAMETER as DWORD;
    }
    if args.attr_stream.is_null() {
        return ERROR_FILE_NOT_FOUND as DWORD;
    }

    BluetoothSdpGetElementData(args.attr_stream, args.stream_size, data)
}
