use crate::hnetcfg::apps::get_typeinfo;
// Deterministic UTF-16 literals, generated from the C by rustconv (--seal-wide); the model never saw the bytes.
use crate::prelude::*;
pub static RUSTCONV_WSTR_15B2EAAE75CD: [u16; 10] = [0x0065u16, 0x0072, 0x0072, 0x006F, 0x0072, 0x0043, 0x006F, 0x0064, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_1792EA8FD7A2: [u16; 18] = [
    0x0044u16, 0x0065, 0x006C, 0x0065, 0x0074, 0x0065, 0x0050, 0x006F, 0x0072, 0x0074,
    0x004D, 0x0061, 0x0070, 0x0070, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_24745D71677C: [u16; 12] = [
    0x0073u16, 0x0065, 0x0072, 0x0076, 0x0069, 0x0063, 0x0065, 0x0054, 0x0079, 0x0070,
    0x0065, 0x0000,
];
pub static RUSTCONV_WSTR_2DCC52DCE18F: [u16; 11] = [
    0x0063u16, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C, 0x0055, 0x0052, 0x004C,
    0x0000,
];
pub static RUSTCONV_WSTR_2F642FCCE4DA: [u16; 27] = [
    0x0047u16, 0x0065, 0x0074, 0x0047, 0x0065, 0x006E, 0x0065, 0x0072, 0x0069, 0x0063,
    0x0050, 0x006F, 0x0072, 0x0074, 0x004D, 0x0061, 0x0070, 0x0070, 0x0069, 0x006E,
    0x0067, 0x0045, 0x006E, 0x0074, 0x0072, 0x0079, 0x0000,
];
pub static RUSTCONV_WSTR_4F8320D91E97: [u16; 2] = [0x0030u16, 0x0000];
pub static RUSTCONV_WSTR_53B8D0B0DF4B: [u16; 4] = [0x0054u16, 0x0043, 0x0050, 0x0000];
pub static RUSTCONV_WSTR_60864AAE2645: [u16; 2] = [0x0031u16, 0x0000];
pub static RUSTCONV_WSTR_69A283E639E4: [u16; 3] = [0x0025u16, 0x0075, 0x0000];
pub static RUSTCONV_WSTR_86772793C9C5: [u16; 15] = [
    0x0041u16, 0x0064, 0x0064, 0x0050, 0x006F, 0x0072, 0x0074, 0x004D, 0x0061, 0x0070,
    0x0070, 0x0069, 0x006E, 0x0067, 0x0000,
];
pub static RUSTCONV_WSTR_96A296D224F2: [u16; 1] = [0x0000u16];
pub static RUSTCONV_WSTR_C68DDD38613C: [u16; 4] = [0x0055u16, 0x0044, 0x0050, 0x0000];
pub static RUSTCONV_WSTR_CD28B1A69262: [u16; 5] = [0x0074u16, 0x0072, 0x0075, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_DA5B461B9DEA: [u16; 5] = [0x0050u16, 0x004F, 0x0053, 0x0054, 0x0000];
pub static RUSTCONV_WSTR_DB700D117CCE: [u16; 8] = [0x0073u16, 0x0065, 0x0072, 0x0076, 0x0069, 0x0063, 0x0065, 0x0000];
pub static RUSTCONV_WSTR_DF5BDBEF022A: [u16; 20] = [
    0x004Eu16, 0x0065, 0x0077, 0x0050, 0x006F, 0x0072, 0x0074, 0x004D, 0x0061, 0x0070,
    0x0070, 0x0069, 0x006E, 0x0067, 0x0049, 0x006E, 0x0064, 0x0065, 0x0078, 0x0000,
];
pub static RUSTCONV_WSTR_EBF1AD9FDBC4: [u16; 9] = [0x0074u16, 0x0065, 0x0078, 0x0074, 0x002F, 0x0078, 0x006D, 0x006C, 0x0000];
pub static RUSTCONV_WSTR_F66FBD7C8B3C: [u16; 89] = [
    0x0053u16, 0x004F, 0x0041, 0x0050, 0x0041, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E,
    0x003A, 0x0020, 0x0022, 0x0075, 0x0072, 0x006E, 0x003A, 0x0073, 0x0063, 0x0068,
    0x0065, 0x006D, 0x0061, 0x0073, 0x002D, 0x0075, 0x0070, 0x006E, 0x0070, 0x002D,
    0x006F, 0x0072, 0x0067, 0x003A, 0x0073, 0x0065, 0x0072, 0x0076, 0x0069, 0x0063,
    0x0065, 0x003A, 0x0057, 0x0041, 0x004E, 0x0049, 0x0050, 0x0043, 0x006F, 0x006E,
    0x006E, 0x0065, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x003A, 0x0025, 0x0075,
    0x0023, 0x0025, 0x0073, 0x0022, 0x000D, 0x000A, 0x0043, 0x006F, 0x006E, 0x0074,
    0x0065, 0x006E, 0x0074, 0x002D, 0x0054, 0x0079, 0x0070, 0x0065, 0x003A, 0x0020,
    0x0074, 0x0065, 0x0078, 0x0074, 0x002F, 0x0078, 0x006D, 0x006C, 0x0000,
];
pub static RUSTCONV_WSTR_FD371B069EA3: [u16; 8] = [0x0068u16, 0x006E, 0x0065, 0x0074, 0x0063, 0x0066, 0x0067, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
pub static RUSTCONV_C2R_WSTR_1F5BE7D14E06: [u16; 18] = [
    0x004Eu16, 0x0065, 0x0077, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0061,
    0x006C, 0x0043, 0x006C, 0x0069, 0x0065, 0x006E, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_378D4F07C86D: [u16; 16] = [
    0x004Eu16, 0x0065, 0x0077, 0x0045, 0x0078, 0x0074, 0x0065, 0x0072, 0x006E, 0x0061,
    0x006C, 0x0050, 0x006F, 0x0072, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_3962173425C3: [u16; 14] = [
    0x004Eu16, 0x0065, 0x0077, 0x0052, 0x0065, 0x006D, 0x006F, 0x0074, 0x0065, 0x0048,
    0x006F, 0x0073, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_43722B33053F: [u16; 26] = [
    0x004Eu16, 0x0065, 0x0077, 0x0050, 0x006F, 0x0072, 0x0074, 0x004D, 0x0061, 0x0070,
    0x0070, 0x0069, 0x006E, 0x0067, 0x0044, 0x0065, 0x0073, 0x0063, 0x0072, 0x0069,
    0x0070, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_4AB48EDD34CC: [u16; 12] = [
    0x004Eu16, 0x0065, 0x0077, 0x0050, 0x0072, 0x006F, 0x0074, 0x006F, 0x0063, 0x006F,
    0x006C, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_753890857A6E: [u16; 11] = [
    0x004Eu16, 0x0065, 0x0077, 0x0045, 0x006E, 0x0061, 0x0062, 0x006C, 0x0065, 0x0064,
    0x0000,
];
pub static RUSTCONV_C2R_WSTR_B1C38FB443C9: [u16; 16] = [
    0x004Eu16, 0x0065, 0x0077, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0061,
    0x006C, 0x0050, 0x006F, 0x0072, 0x0074, 0x0000,
];
pub static RUSTCONV_C2R_WSTR_D926F7F8196E: [u16; 17] = [
    0x004Eu16, 0x0065, 0x0077, 0x004C, 0x0065, 0x0061, 0x0073, 0x0065, 0x0044, 0x0075,
    0x0072, 0x0061, 0x0074, 0x0069, 0x006F, 0x006E, 0x0000,
];

#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub refs: LONG,
    pub winsock_initialized: BOOL,
    pub locationW: [WCHAR; 256],
    pub session: HINTERNET,
    pub connection: HINTERNET,
    pub desc_urlpath: [WCHAR; 128],
    pub control_url: [WCHAR; 256],
    pub version: ::core::ffi::c_uint,
    pub mappings: *mut port_mapping,
    pub mapping_count: ::core::ffi::c_uint,
}

static mut upnp_gateway_connection: C2RustUnnamed_20 = C2RustUnnamed_20 {
    refs: 0,
    winsock_initialized: 0,
    locationW: [0; 256],
    session: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    connection: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
    desc_urlpath: [0; 128],
    control_url: [0; 256],
    version: 0,
    mappings: ::core::ptr::null::<port_mapping>() as *mut port_mapping,
    mapping_count: 0,
};

static mut upnp_gateway_connection_lock: SRWLOCK = _RTL_SRWLOCK {
    Ptr: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
};

const PORT_MAPPING_TEMPLATE_LEN: usize = 8;
static mut port_mapping_template: [xml_value_desc; PORT_MAPPING_TEMPLATE_LEN] = unsafe {
    [
        xml_value_desc {
            name: RUSTCONV_C2R_WSTR_3962173425C3.as_ptr() as *const WCHAR,
            value: ::core::ptr::null::<OLECHAR>() as *mut OLECHAR,
        },
        xml_value_desc {
            name: RUSTCONV_C2R_WSTR_378D4F07C86D.as_ptr() as *const WCHAR,
            value: ::core::ptr::null::<OLECHAR>() as *mut OLECHAR,
        },
        xml_value_desc {
            name: RUSTCONV_C2R_WSTR_4AB48EDD34CC.as_ptr() as *const WCHAR,
            value: ::core::ptr::null::<OLECHAR>() as *mut OLECHAR,
        },
        xml_value_desc {
            name: RUSTCONV_C2R_WSTR_B1C38FB443C9.as_ptr() as *const WCHAR,
            value: ::core::ptr::null::<OLECHAR>() as *mut OLECHAR,
        },
        xml_value_desc {
            name: RUSTCONV_C2R_WSTR_1F5BE7D14E06.as_ptr() as *const WCHAR,
            value: ::core::ptr::null::<OLECHAR>() as *mut OLECHAR,
        },
        xml_value_desc {
            name: RUSTCONV_C2R_WSTR_753890857A6E.as_ptr() as *const WCHAR,
            value: ::core::ptr::null::<OLECHAR>() as *mut OLECHAR,
        },
        xml_value_desc {
            name: RUSTCONV_C2R_WSTR_43722B33053F.as_ptr() as *const WCHAR,
            value: ::core::ptr::null::<OLECHAR>() as *mut OLECHAR,
        },
        xml_value_desc {
            name: RUSTCONV_C2R_WSTR_D926F7F8196E.as_ptr() as *const WCHAR,
            value: ::core::ptr::null::<OLECHAR>() as *mut OLECHAR,
        },
    ]
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct port_mapping {
    pub external_ip: BSTR,
    pub external: LONG,
    pub protocol: BSTR,
    pub internal: LONG,
    pub client: BSTR,
    pub enabled: VARIANT_BOOL,
    pub descr: BSTR,
}
pub type Pport_mapping = *mut port_mapping;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct xml_value_desc {
    pub name: *const WCHAR,
    pub value: BSTR,
}
pub type Pxml_value_desc = *mut xml_value_desc;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct static_port_mapping {
    pub IStaticPortMapping_iface: IStaticPortMapping,
    pub refs: LONG,
    pub data: port_mapping,
}
pub type Pstatic_port_mapping = *mut static_port_mapping;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct port_mapping_enum {
    pub IEnumVARIANT_iface: IEnumVARIANT,
    pub refs: LONG,
    pub index: u32,
}
pub type Pport_mapping_enum = *mut port_mapping_enum;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct static_port_mapping_collection {
    pub IStaticPortMappingCollection_iface: IStaticPortMappingCollection,
    pub refs: LONG,
}
pub type Pstatic_port_mapping_collection = *mut static_port_mapping_collection;

#[repr(C)]
pub struct fw_port {
    pub INetFwOpenPort_iface: INetFwOpenPort,
    pub refs: LONG,
    pub name: BSTR,
    pub protocol: NET_FW_IP_PROTOCOL,
    pub port: LONG,
}
pub type Pfw_port = *mut fw_port;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct fw_ports {
    pub INetFwOpenPorts_iface: INetFwOpenPorts,
    pub refs: LONG,
}
pub type Pfw_ports = *mut fw_ports;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct upnpnat {
    pub IUPnPNAT_iface: IUPnPNAT,
    pub ref_: LONG,
}
pub type Pupnpnat = *mut upnpnat;

pub const PM_EXTERNAL_IP: u32 = 0;
pub const PM_EXTERNAL: u32 = 1;
pub const PM_PROTOCOL: u32 = 2;
pub const PM_INTERNAL: u32 = 3;
pub const PM_CLIENT: u32 = 4;
pub const PM_ENABLED: u32 = 5;
pub const PM_DESC: u32 = 6;
pub const PM_LEASE_DURATION: u32 = 7;
pub const PM_LAST: u32 = 8;
pub const PM_REMOVE_PORT_LAST: u32 = PM_INTERNAL;

unsafe extern "C" fn free_port_mapping(mapping: *mut port_mapping) {
    SysFreeString((*mapping).external_ip);
    SysFreeString((*mapping).protocol);
    SysFreeString((*mapping).client);
    SysFreeString((*mapping).descr);
}

unsafe extern "C" fn free_mappings() {
    let mut i: ::core::ffi::c_uint;
    i = 0;
    while i < upnp_gateway_connection.mapping_count {
        free_port_mapping(upnp_gateway_connection.mappings.offset(i as isize) as *mut port_mapping);
        i = i.wrapping_add(1);
    }
    free(upnp_gateway_connection.mappings as *mut ::core::ffi::c_void);
    upnp_gateway_connection.mappings = ::core::ptr::null_mut::<port_mapping>();
    upnp_gateway_connection.mapping_count = 0;
}

unsafe extern "C" fn copy_port_mapping(
    dst: *mut port_mapping,
    src: *const port_mapping,
) -> BOOL {
    memset(
        dst as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<port_mapping>() as size_t,
    );

    if !(*src).external_ip.is_null() && {
        (*dst).external_ip = SysAllocString((*src).external_ip as *const OLECHAR);
        (*dst).external_ip.is_null()
    } {
        free_port_mapping(dst);
        return (FALSE) as BOOL;
    }
    if !(*src).protocol.is_null() && {
        (*dst).protocol = SysAllocString((*src).protocol as *const OLECHAR);
        (*dst).protocol.is_null()
    } {
        free_port_mapping(dst);
        return (FALSE) as BOOL;
    }
    if !(*src).client.is_null() && {
        (*dst).client = SysAllocString((*src).client as *const OLECHAR);
        (*dst).client.is_null()
    } {
        free_port_mapping(dst);
        return (FALSE) as BOOL;
    }
    if !(*src).descr.is_null() && {
        (*dst).descr = SysAllocString((*src).descr as *const OLECHAR);
        (*dst).descr.is_null()
    } {
        free_port_mapping(dst);
        return (FALSE) as BOOL;
    }

    (*dst).external = (*src).external;
    (*dst).internal = (*src).internal;
    (*dst).enabled = (*src).enabled;
    return (TRUE) as BOOL;
}

unsafe extern "C" fn parse_search_response(
    response: *mut ::core::ffi::c_char,
    locationW: *mut WCHAR,
    location_size: ::core::ffi::c_uint,
) -> BOOL {
    let mut saveptr: *mut ::core::ffi::c_char = core::ptr::null_mut();
    let mut tok: *mut ::core::ffi::c_char;
    let mut tok2: *mut ::core::ffi::c_char;
    let mut status: ::core::ffi::c_uint;

    tok = strtok_s(response, b"\n\0".as_ptr() as *const ::core::ffi::c_char, &mut saveptr);
    if tok.is_null() {
        return (FALSE) as BOOL;
    }

    /* HTTP/1.1 200 OK */
    tok2 = strtok(tok, b" \0".as_ptr() as *const ::core::ffi::c_char);
    if tok2.is_null() {
        return (FALSE) as BOOL;
    }
    tok2 = strtok(core::ptr::null_mut(), b" \0".as_ptr() as *const ::core::ffi::c_char);
    if tok2.is_null() {
        return (FALSE) as BOOL;
    }
    status = atoi(tok2) as ::core::ffi::c_uint;
    if status != HTTP_STATUS_OK {
        WARN!("status %u.\n", status);
        return (FALSE) as BOOL;
    }
    loop {
        tok = strtok_s(core::ptr::null_mut(), b"\n\0".as_ptr() as *const ::core::ffi::c_char, &mut saveptr);
        if tok.is_null() {
            break;
        }
        tok2 = strtok(tok, b" \0".as_ptr() as *const ::core::ffi::c_char);
        if tok2.is_null() {
            continue;
        }
        if stricmp(tok2, b"LOCATION:\0".as_ptr() as *const ::core::ffi::c_char) == 0 {
            tok2 = strtok(core::ptr::null_mut(), b" \r\0".as_ptr() as *const ::core::ffi::c_char);
            if tok2.is_null() {
                WARN!("Error parsing location.\n");
                return (FALSE) as BOOL;
            }
            return (MultiByteToWideChar(
                CP_UTF8,
                0,
                tok2,
                -(1),
                locationW,
                (location_size / 2) as i32,
            ) != 0) as BOOL;
        }
    }
    (FALSE as i32)
}

unsafe extern "C" fn parse_desc_xml(desc_xml: *const ::core::ffi::c_char) -> BOOL {
    static urn_wanipconnection: [u16; 46] = [
    0x0075u16, 0x0072, 0x006E, 0x003A, 0x0073, 0x0063, 0x0068, 0x0065, 0x006D, 0x0061,
    0x0073, 0x002D, 0x0075, 0x0070, 0x006E, 0x0070, 0x002D, 0x006F, 0x0072, 0x0067,
    0x003A, 0x0073, 0x0065, 0x0072, 0x0076, 0x0069, 0x0063, 0x0065, 0x003A, 0x0057,
    0x0041, 0x004E, 0x0049, 0x0050, 0x0043, 0x006F, 0x006E, 0x006E, 0x0065, 0x0063,
    0x0074, 0x0069, 0x006F, 0x006E, 0x003A, 0x0000,
];
    let mut control_url: [WCHAR; 256] = [0; 256];
    let mut service_type_matches: BOOL;
    let mut control_url_found: BOOL;
    let mut found: BOOL = (FALSE) as BOOL;
    let mut version: ::core::ffi::c_uint = 0;
    let mut node_type: XmlNodeType = core::mem::zeroed();
    let mut reader: *mut IXmlReader = core::mem::zeroed();
    let mut value: *const WCHAR = core::mem::zeroed();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut stream: *mut IStream;
    let mut hr: HRESULT;

    stream = SHCreateMemStream(
        desc_xml as *mut BYTE,
        strlen(desc_xml) as UINT + 1,
    ) as *mut IStream;
    if stream.is_null() {
        return (FALSE) as BOOL;
    }
    hr = CreateXmlReader(
        &raw const IID_IXmlReader,
        &raw mut reader as *mut *mut ::core::ffi::c_void,
        ::core::ptr::null_mut(),
    );
    if hr < 0 {
        IStream_Release(stream);
        return (FALSE) as BOOL;
    }
    hr = IXmlReader_SetInput(reader, stream as *mut IUnknown);
    if hr < 0 {
        // goto done
        ret = found;
        IXmlReader_Release(reader);
        IStream_Release(stream);
        return ret;
    }

    'done: {
        while IXmlReader_Read(reader, &raw mut node_type) >= 0
            && node_type != XmlNodeType_None
        {
            if node_type != XmlNodeType_Element {
                continue;
            }
            hr = IXmlReader_GetLocalName(reader, &raw mut value, ::core::ptr::null_mut());
            if hr < 0 {
                break 'done;
            }
            if wcsicmp(value, RUSTCONV_WSTR_DB700D117CCE.as_ptr()) != 0 {
                continue;
            }
            control_url_found = (FALSE) as BOOL;
            service_type_matches = (FALSE) as BOOL;
            while IXmlReader_Read(reader, &raw mut node_type) >= 0 {
                if node_type != XmlNodeType_Element && node_type != XmlNodeType_EndElement {
                    continue;
                }
                if IXmlReader_GetLocalName(reader, &raw mut value, ::core::ptr::null_mut())
                    < 0
                {
                    WARN!("IXmlReader_GetLocalName failed.\n");
                    break 'done;
                }
                if node_type == XmlNodeType_EndElement {
                    if wcsicmp(value, RUSTCONV_WSTR_DB700D117CCE.as_ptr()) == 0 {
                        break;
                    }
                    continue;
                }
                if wcsicmp(value, RUSTCONV_WSTR_24745D71677C.as_ptr()) == 0 {
                    if IXmlReader_Read(reader, &raw mut node_type) < 0 {
                        break 'done;
                    }
                    if node_type != XmlNodeType_Text {
                        break 'done;
                    }
                    if IXmlReader_GetValue(reader, &raw mut value, ::core::ptr::null_mut())
                        < 0
                    {
                        break 'done;
                    }
                    if wcsnicmp(
                        value,
                        urn_wanipconnection.as_ptr(),
                        (urn_wanipconnection.len() as usize - 1 as usize),
                    ) == 0
                    {
                        break;
                    }
                    version = _wtoi(
                        value.add(urn_wanipconnection.len() - 1),
                    ) as ::core::ffi::c_uint;
                    service_type_matches = (version >= 1) as BOOL;
                } else if wcsicmp(value, RUSTCONV_WSTR_2DCC52DCE18F.as_ptr()) == 0 {
                    if IXmlReader_Read(reader, &raw mut node_type) < 0 {
                        break 'done;
                    }
                    if node_type != XmlNodeType_Text {
                        break 'done;
                    }
                    if IXmlReader_GetValue(reader, &raw mut value, ::core::ptr::null_mut())
                        < 0
                    {
                        break 'done;
                    }
                    if wcslen(value) as usize + 1
                        > control_url.len()
                    {
                        break 'done;
                    }
                    wcscpy(control_url.as_mut_ptr(), value);
                    control_url_found = (TRUE) as BOOL;
                }
            }
            if service_type_matches != 0 && control_url_found != 0 {
                if found != 0 {
                    continue;
                }
                found = (TRUE) as BOOL;
                wcscpy(
                    upnp_gateway_connection.control_url.as_mut_ptr(),
                    control_url.as_ptr(),
                );
                upnp_gateway_connection.version = version;
            }
        }

        ret = found;
    }
    // done:
    IXmlReader_Release(reader);
    IStream_Release(stream);
    ret
}

unsafe extern "C" fn get_xml_elements(
    desc_xml: *const ::core::ffi::c_char,
    values: *mut xml_value_desc,
    value_count: ::core::ffi::c_uint,
) -> BOOL {
    let mut node_type: XmlNodeType = XmlNodeType_None;
    let mut reader: *mut IXmlReader = core::ptr::null_mut();
    let mut value: *const WCHAR = core::ptr::null();
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut stream: *mut IStream = core::ptr::null_mut();
    let mut i: ::core::ffi::c_uint;
    let mut hr: HRESULT;

    i = 0;
    while i < value_count {
        assert!(!(*values.offset(i as isize)).value.is_null() == false);
        i = i.wrapping_add(1);
    }

    stream = SHCreateMemStream(
        desc_xml as *mut BYTE,
        strlen(desc_xml).wrapping_add(1 as _) as UINT,
    ) as *mut IStream;
    if stream.is_null() {
        return (FALSE) as BOOL;
    }
    hr = CreateXmlReader(
        &raw const IID_IXmlReader,
        &raw mut reader as *mut *mut ::core::ffi::c_void,
        core::ptr::null_mut(),
    );
    if hr < 0 {
        IStream_Release(stream);
        return (FALSE) as BOOL;
    }
    hr = IXmlReader_SetInput(reader, stream as *mut IUnknown);
    if hr < 0 {
        // goto done
        return finish_xml_elements(ret, values, value_count, reader, stream);
    }

    'parse: loop {
        if !(IXmlReader_Read(reader, &raw mut node_type) >= 0
            && node_type != XmlNodeType_None)
        {
            break 'parse;
        }
        if node_type != XmlNodeType_Element {
            continue;
        }
        if IXmlReader_GetQualifiedName(reader, &raw mut value, core::ptr::null_mut()) < 0 {
            return finish_xml_elements(ret, values, value_count, reader, stream);
        }
        i = 0;
        while i < value_count {
            if wcsicmp(value, (*values.offset(i as isize)).name) == 0 {
                break;
            }
            i = i.wrapping_add(1);
        }
        if i == value_count {
            continue;
        }
        if IXmlReader_Read(reader, &raw mut node_type) < 0 {
            return finish_xml_elements(ret, values, value_count, reader, stream);
        }
        if node_type != XmlNodeType_Text {
            if node_type == XmlNodeType_EndElement {
                value = RUSTCONV_WSTR_96A296D224F2.as_ptr() as *const u16;
            } else {
                return finish_xml_elements(ret, values, value_count, reader, stream);
            }
        } else {
            if IXmlReader_GetValue(reader, &raw mut value, core::ptr::null_mut()) < 0 {
                return finish_xml_elements(ret, values, value_count, reader, stream);
            }
        }
        if !(*values.offset(i as isize)).value.is_null() {
            WARN!(
                "Duplicate value %s.\n",
                debugstr_w((*values.offset(i as isize)).name)
            );
            return finish_xml_elements(ret, values, value_count, reader, stream);
        }
        (*values.offset(i as isize)).value = SysAllocString(value);
        if (*values.offset(i as isize)).value.is_null() {
            return finish_xml_elements(ret, values, value_count, reader, stream);
        }
    }
    ret = (TRUE) as BOOL;

    finish_xml_elements(ret, values, value_count, reader, stream)
}

unsafe fn finish_xml_elements(
    ret: BOOL,
    values: *mut xml_value_desc,
    value_count: ::core::ffi::c_uint,
    reader: *mut IXmlReader,
    stream: *mut IStream,
) -> BOOL {
    if ret == 0 {
        let mut i: ::core::ffi::c_uint = 0;
        while i < value_count {
            SysFreeString((*values.offset(i as isize)).value);
            (*values.offset(i as isize)).value = core::ptr::null_mut();
            i = i.wrapping_add(1);
        }
    }
    IXmlReader_Release(reader);
    IStream_Release(stream);
    ret
}

unsafe extern "C" fn open_gateway_connection() -> BOOL {
    static timeout: ::core::ffi::c_int = 3000;

    let mut hostname: [WCHAR; 64] = [0; 64];
    let mut url: URL_COMPONENTS = core::mem::zeroed();

    memset(
        &raw mut url as *mut ::core::ffi::c_void,
        0,
        core::mem::size_of::<URL_COMPONENTS>() as size_t,
    );
    url.dwStructSize = core::mem::size_of::<URL_COMPONENTS>() as DWORD;
    url.lpszHostName = &raw mut hostname as *mut WCHAR as LPWSTR;
    url.dwHostNameLength = (core::mem::size_of::<[WCHAR; 64]>() as usize)
        .wrapping_div(core::mem::size_of::<WCHAR>() as usize) as DWORD;
    url.lpszUrlPath = &raw mut upnp_gateway_connection.desc_urlpath as *mut WCHAR as LPWSTR;
    url.dwUrlPathLength = (core::mem::size_of::<[WCHAR; 128]>() as usize)
        .wrapping_div(core::mem::size_of::<WCHAR>() as usize) as DWORD;

    if WinHttpCrackUrl(
        &raw mut upnp_gateway_connection.locationW as *mut WCHAR as LPCWSTR,
        0,
        0,
        &raw mut url,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    upnp_gateway_connection.session = WinHttpOpen(
        RUSTCONV_WSTR_FD371B069EA3.as_ptr(),
        WINHTTP_ACCESS_TYPE_NO_PROXY,
        core::ptr::null(),
        core::ptr::null(),
        0,
    );
    if upnp_gateway_connection.session.is_null() {
        return (FALSE) as BOOL;
    }
    if WinHttpSetTimeouts(
        upnp_gateway_connection.session,
        timeout,
        timeout,
        timeout,
        timeout,
    ) == 0
    {
        return (FALSE) as BOOL;
    }

    upnp_gateway_connection.connection = WinHttpConnect(
        upnp_gateway_connection.session,
        &raw mut hostname as *mut WCHAR as LPCWSTR,
        url.nPort,
        0,
    );
    if upnp_gateway_connection.connection.is_null() {
        WARN!("WinHttpConnect error %lu.\n", GetLastError());
        return (FALSE) as BOOL;
    }
    return (TRUE) as BOOL;
}

unsafe extern "C" fn get_control_url() -> BOOL {
    static mut accept_types: [*const u16; 2] = [RUSTCONV_WSTR_EBF1AD9FDBC4.as_ptr(), core::ptr::null()];
    let mut desc_xml_size: u32;
    let mut offset: u32;
    let mut size: DWORD;
    let mut status: DWORD = 0;
    let mut request: HINTERNET;
    let mut desc_xml: *mut i8;
    let mut ret: BOOL;

    request = WinHttpOpenRequest(
        upnp_gateway_connection.connection,
        core::ptr::null(),
        upnp_gateway_connection.desc_urlpath.as_ptr(),
        core::ptr::null(),
        core::ptr::null(),
        accept_types.as_mut_ptr(),
        0,
    );
    if request.is_null() {
        return (FALSE) as BOOL;
    }

    if WinHttpSendRequest(
        request,
        core::ptr::null(),
        0,
        core::ptr::null_mut(),
        0,
        0,
        0,
    ) == 0
    {
        WARN!("Error sending request %lu.\n", GetLastError());
        WinHttpCloseHandle(request);
        return (FALSE) as BOOL;
    }
    if WinHttpReceiveResponse(request, core::ptr::null_mut()) == 0 {
        WARN!("Error receiving response %lu.\n", GetLastError());
        WinHttpCloseHandle(request);
        return (FALSE) as BOOL;
    }
    size = core::mem::size_of::<DWORD>() as DWORD;
    if WinHttpQueryHeaders(
        request,
        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
        core::ptr::null(),
        &mut status as *mut DWORD as LPVOID,
        &mut size,
        core::ptr::null_mut(),
    ) == 0
        || status != HTTP_STATUS_OK
    {
        WARN!(
            "Error response from server, error %lu, http status %lu.\n",
            GetLastError(),
            status
        );
        WinHttpCloseHandle(request);
        return (FALSE) as BOOL;
    }
    desc_xml_size = 1024;
    desc_xml = malloc(desc_xml_size as usize) as *mut i8;
    offset = 0;
    while WinHttpReadData(
        request,
        desc_xml.add(offset as usize) as LPVOID,
        desc_xml_size - offset - 1,
        &mut size,
    ) != 0
        && size != 0
    {
        offset += size;
        if offset + 1 == desc_xml_size {
            let mut new: *mut i8;

            desc_xml_size *= 2;
            new = realloc(desc_xml as *mut core::ffi::c_void, desc_xml_size as usize) as *mut i8;
            if new.is_null() {
                ERR!("No memory.\n");
                break;
            }
            desc_xml = new;
        }
    }
    *desc_xml.add(offset as usize) = 0;
    WinHttpCloseHandle(request);
    ret = parse_desc_xml(desc_xml);
    free(desc_xml as *mut core::ffi::c_void);
    return ret;
}

unsafe extern "C" fn gateway_connection_cleanup() {
    TRACE!(".\n");
    free_mappings();
    WinHttpCloseHandle(upnp_gateway_connection.connection);
    WinHttpCloseHandle(upnp_gateway_connection.session);
    if upnp_gateway_connection.winsock_initialized != 0 {
        WSACleanup();
    }
    memset(
        core::ptr::addr_of_mut!(upnp_gateway_connection) as *mut core::ffi::c_void,
        0 as i32,
        core::mem::size_of_val(&*core::ptr::addr_of!(upnp_gateway_connection)),
    );
}

unsafe extern "C" fn request_service(
    function: *const WCHAR,
    request_param: *const xml_value_desc,
    request_param_count: ::core::ffi::c_uint,
    result: *mut xml_value_desc,
    result_count: ::core::ffi::c_uint,
    http_status: *mut DWORD,
    server_error_code_str: *mut BSTR,
) -> BOOL {
    static request_template_header: [u8; 260] = *b"<?xml version=\"1.0\"?>\r\n<SOAP-ENV:Envelope xmlns:SOAP-ENV=\"http://schemas.xmlsoap.org/soap/envelope/\" SOAP-ENV:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">\r\n  <SOAP-ENV:Body>\r\n    <m:%S xmlns:m=\"urn:schemas-upnp-org:service:WANIPConnection:%u\">\r\n\0";
    static request_template_footer: [u8; 56] = *b"    </m:%S>\r\n  </SOAP-ENV:Body>\r\n</SOAP-ENV:Envelope>\r\n\0";

    let mut request_data_size: ::core::ffi::c_uint;
    let mut request_len: ::core::ffi::c_uint;
    let mut offset: ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint;
    let mut reply_buffer_size: ::core::ffi::c_uint;
    let mut request_data: *mut ::core::ffi::c_char;
    let mut reply_buffer: *mut ::core::ffi::c_char = ::core::ptr::null_mut();
    let mut ptr: *mut ::core::ffi::c_char;
    let mut error_value_desc: xml_value_desc = core::mem::zeroed();
    let mut request_headers: [WCHAR; 1024] = [0; 1024];
    let mut request: HINTERNET = NULL;
    let mut ret: BOOL = (FALSE) as BOOL;
    let mut size: DWORD;

    *server_error_code_str = (NULL).cast();
    request_data_size = strlen(request_template_header.as_ptr() as *const ::core::ffi::c_char) as ::core::ffi::c_uint
        + strlen(request_template_footer.as_ptr() as *const ::core::ffi::c_char) as ::core::ffi::c_uint
        + 2 * wcslen(function as *const wchar_t) as ::core::ffi::c_uint
        + 9 /* version + zero terminator */;
    i = 0;
    while i < request_param_count {
        request_data_size += 13
            + 2 * wcslen((*request_param.offset(i as isize)).name as *const wchar_t) as ::core::ffi::c_uint
            + wcslen((*request_param.offset(i as isize)).value as *const wchar_t) as ::core::ffi::c_uint;
        i += 1;
    }
    request_data = malloc(request_data_size as size_t) as *mut ::core::ffi::c_char;
    if request_data.is_null() {
        return (FALSE) as BOOL;
    }

    request = WinHttpOpenRequest(
        upnp_gateway_connection.connection,
        RUSTCONV_WSTR_DA5B461B9DEA.as_ptr(),
        upnp_gateway_connection.control_url.as_ptr(),
        (NULL).cast_const().cast(),
        core::ptr::null(),
        core::ptr::null_mut(),
        0,
    );
    if request.is_null() {
        // goto done
        free(reply_buffer as *mut ::core::ffi::c_void);
        free(request_data as *mut ::core::ffi::c_void);
        WinHttpCloseHandle(request);
        return ret;
    }

    ptr = request_data;
    snprintf(
        ptr,
        request_data_size as size_t,
        request_template_header.as_ptr() as *const ::core::ffi::c_char,
        function,
        upnp_gateway_connection.version,
    );
    offset = strlen(ptr as *const ::core::ffi::c_char) as ::core::ffi::c_uint;
    ptr = ptr.offset(offset as isize);
    request_data_size -= offset;
    i = 0;
    while i < request_param_count {
        snprintf(
            ptr,
            request_data_size as size_t,
            b"      <%S>%S</%S>\r\n\0".as_ptr() as *const ::core::ffi::c_char,
            (*request_param.offset(i as isize)).name,
            (*request_param.offset(i as isize)).value,
            (*request_param.offset(i as isize)).name,
        );
        offset = strlen(ptr as *const ::core::ffi::c_char) as ::core::ffi::c_uint;
        ptr = ptr.offset(offset as isize);
        request_data_size -= offset;
        i += 1;
    }
    snprintf(
        ptr,
        request_data_size as size_t,
        request_template_footer.as_ptr() as *const ::core::ffi::c_char,
        function,
    );

    request_len = strlen(request_data as *const ::core::ffi::c_char) as ::core::ffi::c_uint;
    swprintf(
        request_headers.as_mut_ptr(),
        (ARRAY_SIZE!(request_headers)) as _,
        RUSTCONV_WSTR_F66FBD7C8B3C.as_ptr(),
        upnp_gateway_connection.version,
        function,
    );
    if WinHttpSendRequest(
        request,
        request_headers.as_ptr(),
        (1 as u32).wrapping_neg(),
        request_data as LPVOID,
        request_len,
        request_len,
        0,
    ) == 0
    {
        WARN!("Error sending request %lu.\n", GetLastError());
        // goto done
        free(reply_buffer as *mut ::core::ffi::c_void);
        free(request_data as *mut ::core::ffi::c_void);
        WinHttpCloseHandle(request);
        return ret;
    }
    if WinHttpReceiveResponse(request, NULL) == 0 {
        WARN!("Error receiving response %lu.\n", GetLastError());
        // goto done
        free(reply_buffer as *mut ::core::ffi::c_void);
        free(request_data as *mut ::core::ffi::c_void);
        WinHttpCloseHandle(request);
        return ret;
    }
    size = core::mem::size_of::<DWORD>() as DWORD;
    if WinHttpQueryHeaders(
        request,
        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
        (NULL).cast_const().cast(),
        http_status as LPVOID,
        &mut size,
        (NULL).cast(),
    ) == 0
        || *http_status != HTTP_STATUS_OK
    {
        if *http_status != HTTP_STATUS_SERVER_ERROR {
            ret = (TRUE) as BOOL;
            // goto done
            free(reply_buffer as *mut ::core::ffi::c_void);
            free(request_data as *mut ::core::ffi::c_void);
            WinHttpCloseHandle(request);
            return ret;
        }
    }

    offset = 0;
    reply_buffer_size = 1024;
    reply_buffer = malloc(reply_buffer_size as size_t) as *mut ::core::ffi::c_char;
    if reply_buffer.is_null() {
        // goto done
        free(reply_buffer as *mut ::core::ffi::c_void);
        free(request_data as *mut ::core::ffi::c_void);
        WinHttpCloseHandle(request);
        return ret;
    }
    loop {
        ret = WinHttpReadData(
            request,
            reply_buffer.offset(offset as isize) as LPVOID,
            (reply_buffer_size - offset - 1) as DWORD,
            &mut size,
        );
        if !(ret != 0 && size != 0) {
            break;
        }
        offset += size as ::core::ffi::c_uint;
        if offset + 1 == reply_buffer_size {
            let new: *mut ::core::ffi::c_char;
            reply_buffer_size *= 2;
            new = realloc(reply_buffer as *mut ::core::ffi::c_void, reply_buffer_size as size_t) as *mut ::core::ffi::c_char;
            if new.is_null() {
                // goto done
                free(reply_buffer as *mut ::core::ffi::c_void);
                free(request_data as *mut ::core::ffi::c_void);
                WinHttpCloseHandle(request);
                return ret;
            }
            reply_buffer = new;
        }
    }
    *reply_buffer.offset(offset as isize) = 0;

    if *http_status == HTTP_STATUS_OK {
        ret = get_xml_elements(reply_buffer, result, result_count);
    } else {
        error_value_desc.name = RUSTCONV_WSTR_15B2EAAE75CD.as_ptr();
        error_value_desc.value = (NULL).cast();
        ret = get_xml_elements(reply_buffer, &mut error_value_desc, 1);
        if ret != 0 {
            *server_error_code_str = error_value_desc.value;
        }
    }

    // done:
    free(reply_buffer as *mut ::core::ffi::c_void);
    free(request_data as *mut ::core::ffi::c_void);
    WinHttpCloseHandle(request);
    ret
}

unsafe extern "C" fn long_from_bstr(s: BSTR) -> LONG {
    if s.is_null() {
        return 0;
    }
    return _wtoi(s as *const wchar_t) as LONG;
}

unsafe extern "C" fn mapping_move_bstr(s: *mut BSTR) -> BSTR {
    let mut ret: BSTR;

    if !(*s).is_null() {
        ret = *s;
        *s = core::ptr::null_mut();
    } else {
        ret = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr() as *const OLECHAR);
        if ret.is_null() {
            ERR!("No memory.\n");
        }
    }
    return ret;
}

unsafe extern "C" fn update_mapping_list() {
    let mut mapping_desc: [xml_value_desc; PORT_MAPPING_TEMPLATE_LEN] = [xml_value_desc {
        name: ::core::ptr::null::<WCHAR>(),
        value: ::core::ptr::null_mut::<OLECHAR>(),
    }; PORT_MAPPING_TEMPLATE_LEN];
    let mut index_param: xml_value_desc = xml_value_desc {
        name: ::core::ptr::null::<WCHAR>(),
        value: ::core::ptr::null_mut::<OLECHAR>(),
    };
    let mut new_mappings: *mut port_mapping = ::core::ptr::null_mut::<port_mapping>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut index: ::core::ffi::c_uint = 0;
    let mut index_str: [WCHAR; 9] = [0; 9];
    let mut error_str: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut status: DWORD = 0;
    let mut ret: BOOL = 0;

    free_mappings();

    index_param.name = RUSTCONV_WSTR_DF5BDBEF022A.as_ptr();

    index = 0;
    loop
    {
        new_mappings = realloc(
            upnp_gateway_connection.mappings as *mut ::core::ffi::c_void,
            (index.wrapping_add(1) as size_t)
                .wrapping_mul(::core::mem::size_of::<port_mapping>() as size_t),
        ) as *mut port_mapping;
        if new_mappings.is_null() {
            break;
        }
        upnp_gateway_connection.mappings = new_mappings;

        memcpy(
            &raw mut mapping_desc as *mut xml_value_desc as *mut ::core::ffi::c_void,
            &raw mut port_mapping_template as *mut xml_value_desc as *const ::core::ffi::c_void,
            ::core::mem::size_of::<[xml_value_desc; PORT_MAPPING_TEMPLATE_LEN]>() as size_t,
        );
        swprintf(
            &raw mut index_str as *mut wchar_t,
            (::core::mem::size_of::<[WCHAR; 9]>() as size_t)
                .wrapping_div(::core::mem::size_of::<WCHAR>() as size_t),
            RUSTCONV_WSTR_69A283E639E4.as_ptr(),
            index,
        );
        index_param.value = SysAllocString(&raw mut index_str as *mut WCHAR);
        ret = request_service(
            RUSTCONV_WSTR_2F642FCCE4DA.as_ptr(),
            &raw mut index_param,
            1 as ::core::ffi::c_uint,
            &raw mut mapping_desc as *mut xml_value_desc,
            ARRAY_SIZE!(mapping_desc) as ::core::ffi::c_uint,
            &raw mut status,
            &raw mut error_str,
        );
        SysFreeString(index_param.value);
        if ret == 0 {
            break;
        }
        if status != HTTP_STATUS_OK as DWORD {
            if !error_str.is_null() {
                if long_from_bstr(error_str) != 713 as LONG {
                    WARN!(
                        "Server returned error %s.\n",
                        debugstr_w(error_str as *const WCHAR)
                    );
                }
                SysFreeString(error_str);
            }
            break;
        } else {
            let ref mut fresh15 = (*new_mappings.offset(index as isize)).external_ip;
            *fresh15 = mapping_move_bstr(
                &raw mut (*(&raw mut mapping_desc as *mut xml_value_desc)
                    .offset(PM_EXTERNAL_IP as isize))
                .value,
            );
            (*new_mappings.offset(index as isize)).external =
                long_from_bstr(mapping_desc[PM_EXTERNAL as usize].value);
            let ref mut fresh16 = (*new_mappings.offset(index as isize)).protocol;
            *fresh16 = mapping_move_bstr(
                &raw mut (*(&raw mut mapping_desc as *mut xml_value_desc)
                    .offset(PM_PROTOCOL as isize))
                .value,
            );
            (*new_mappings.offset(index as isize)).internal =
                long_from_bstr(mapping_desc[PM_INTERNAL as usize].value);
            let ref mut fresh17 = (*new_mappings.offset(index as isize)).client;
            *fresh17 = mapping_move_bstr(
                &raw mut (*(&raw mut mapping_desc as *mut xml_value_desc)
                    .offset(PM_CLIENT as isize))
                .value,
            );
            if !mapping_desc[PM_ENABLED as usize].value.is_null()
                && (wcsicmp(
                    mapping_desc[PM_ENABLED as usize].value as *const wchar_t,
                    RUSTCONV_WSTR_CD28B1A69262.as_ptr() as *const wchar_t,
                ) == 0
                    || long_from_bstr(mapping_desc[PM_ENABLED as usize].value) != 0)
            {
                (*new_mappings.offset(index as isize)).enabled = VARIANT_TRUE as VARIANT_BOOL;
            } else {
                (*new_mappings.offset(index as isize)).enabled = VARIANT_FALSE as VARIANT_BOOL;
            }
            let ref mut fresh18 = (*new_mappings.offset(index as isize)).descr;
            *fresh18 = mapping_move_bstr(
                &raw mut (*(&raw mut mapping_desc as *mut xml_value_desc)
                    .offset(PM_DESC as isize))
                .value,
            );

            for i_ in 0..0 {
                let _ = i_;
            }
            i = 0 as ::core::ffi::c_uint;
            while (i as usize) < ARRAY_SIZE!(mapping_desc) as usize {
                SysFreeString(mapping_desc[i as usize].value);
                i = i.wrapping_add(1);
            }
            upnp_gateway_connection.mappings = new_mappings;
            index = index.wrapping_add(1);
            upnp_gateway_connection.mapping_count = index;
        }
    }
}

unsafe extern "C" fn remove_port_mapping(port: LONG, protocol: BSTR) -> BOOL {
    let mut mapping_desc: [xml_value_desc; (PM_REMOVE_PORT_LAST) as _] = [xml_value_desc {
        name: ::core::ptr::null::<WCHAR>(),
        value: ::core::ptr::null_mut::<OLECHAR>(),
    }; (PM_REMOVE_PORT_LAST) as _];
    let mut status: DWORD = 0;
    let mut error_str: BSTR = ::core::ptr::null_mut::<OLECHAR>();
    let mut portW: [WCHAR; 6] = [0; 6];
    let mut ret: BOOL;

    AcquireSRWLockExclusive(&raw mut upnp_gateway_connection_lock);
    memcpy(
        (&raw mut mapping_desc as *mut xml_value_desc).cast(),
        &raw mut port_mapping_template as *mut xml_value_desc as *const ::core::ffi::c_void,
        ::core::mem::size_of_val(&mapping_desc) as size_t,
    );
    swprintf(
        &raw mut portW as *mut WCHAR,
        portW.len(),
        RUSTCONV_WSTR_69A283E639E4.as_ptr(),
        port,
    );
    mapping_desc[(PM_EXTERNAL_IP) as usize].value = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr());
    mapping_desc[(PM_EXTERNAL) as usize].value = SysAllocString(&raw mut portW as *mut WCHAR);
    mapping_desc[(PM_PROTOCOL) as usize].value = protocol;

    ret = request_service(
        RUSTCONV_WSTR_1792EA8FD7A2.as_ptr(),
        &raw mut mapping_desc as *mut xml_value_desc,
        PM_REMOVE_PORT_LAST,
        ::core::ptr::null_mut::<xml_value_desc>(),
        0,
        &raw mut status,
        &raw mut error_str,
    );
    if ret != 0 && status != HTTP_STATUS_OK {
        WARN!(
            "status %lu, server returned error %s.\n",
            status,
            debugstr_w(error_str)
        );
        SysFreeString(error_str);
        ret = (FALSE) as BOOL;
    } else if ret == 0 {
        WARN!("Request failed.\n");
    }
    update_mapping_list();
    ReleaseSRWLockExclusive(&raw mut upnp_gateway_connection_lock);

    SysFreeString(mapping_desc[(PM_EXTERNAL_IP) as usize].value);
    SysFreeString(mapping_desc[(PM_EXTERNAL) as usize].value);
    return ret;
}

unsafe extern "C" fn add_port_mapping(
    external: LONG,
    protocol: BSTR,
    internal: LONG,
    client: BSTR,
    enabled: VARIANT_BOOL,
    description: BSTR,
) -> BOOL {
    let mut mapping_desc: [xml_value_desc; (PM_LAST as _)] = [xml_value_desc {
        name: core::ptr::null(),
        value: core::ptr::null_mut(),
    }; (PM_LAST as _)];
    let mut externalW: [WCHAR; 6] = [0; 6];
    let mut internalW: [WCHAR; 6] = [0; 6];
    let mut status: DWORD = 0;
    let mut error_str: BSTR = core::mem::zeroed();
    let mut ret: BOOL;

    AcquireSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));
    memcpy(
        mapping_desc.as_mut_ptr() as *mut core::ffi::c_void,
        core::ptr::addr_of!(port_mapping_template) as *const core::ffi::c_void,
        core::mem::size_of_val(&mapping_desc),
    );
    swprintf(
        externalW.as_mut_ptr(),
        (ARRAY_SIZE!(externalW)) as _,
        RUSTCONV_WSTR_69A283E639E4.as_ptr(),
        external,
    );
    swprintf(
        internalW.as_mut_ptr(),
        (ARRAY_SIZE!(internalW)) as _,
        RUSTCONV_WSTR_69A283E639E4.as_ptr(),
        internal,
    );
    mapping_desc[(PM_EXTERNAL_IP) as usize].value = SysAllocString(RUSTCONV_WSTR_96A296D224F2.as_ptr());
    mapping_desc[(PM_EXTERNAL) as usize].value = SysAllocString(externalW.as_ptr());
    mapping_desc[(PM_PROTOCOL) as usize].value = protocol;
    mapping_desc[(PM_INTERNAL) as usize].value = SysAllocString(internalW.as_ptr());
    mapping_desc[(PM_CLIENT) as usize].value = client;
    mapping_desc[(PM_ENABLED) as usize].value = SysAllocString(if enabled != 0 {
        RUSTCONV_WSTR_60864AAE2645.as_ptr()
    } else {
        RUSTCONV_WSTR_4F8320D91E97.as_ptr()
    });
    mapping_desc[(PM_DESC) as usize].value = description;
    mapping_desc[(PM_LEASE_DURATION) as usize].value = SysAllocString(RUSTCONV_WSTR_4F8320D91E97.as_ptr());

    ret = request_service(
        RUSTCONV_WSTR_86772793C9C5.as_ptr(),
        mapping_desc.as_mut_ptr(),
        PM_LAST,
        core::ptr::null_mut(),
        0,
        core::ptr::addr_of_mut!(status),
        core::ptr::addr_of_mut!(error_str),
    );
    if ret != 0 && status != HTTP_STATUS_OK {
        WARN!(
            "status %lu, server returned error %s.\n",
            status,
            debugstr_w(error_str)
        );
        SysFreeString(error_str);
        ret = (FALSE) as BOOL;
    } else if ret == 0 {
        WARN!("Request failed.\n");
    }
    update_mapping_list();
    ReleaseSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));

    SysFreeString(mapping_desc[(PM_EXTERNAL_IP) as usize].value);
    SysFreeString(mapping_desc[(PM_EXTERNAL) as usize].value);
    SysFreeString(mapping_desc[(PM_INTERNAL) as usize].value);
    SysFreeString(mapping_desc[(PM_ENABLED) as usize].value);
    SysFreeString(mapping_desc[(PM_LEASE_DURATION) as usize].value);
    ret
}

unsafe extern "C" fn init_gateway_connection() -> BOOL {
    static upnp_search_request: [u8; 98] = *b"M-SEARCH * HTTP/1.1\r\nHOST:239.255.255.250:1900\r\nST:upnp:rootdevice\r\nMX:2\r\nMAN:\"ssdp:discover\"\r\n\r\n\0";

    let timeout: DWORD = 1000;
    let mut len: i32 = 0; // every path reaching `buffer[len]` assigned it (i < 2)
    let mut address_len: i32;
    let mut buffer: [i8; 2048] = [0; 2048];
    let mut addr: SOCKADDR_IN = core::mem::zeroed();
    let mut wsa_data: WSADATA = core::mem::zeroed();
    let mut i: u32;
    let mut s: SOCKET;

    upnp_gateway_connection.winsock_initialized = WSAStartup(
        MAKEWORD!(2, 2),
        &mut wsa_data,
    );
    s = socket((AF_INET as i32), (SOCK_DGRAM as i32), (IPPROTO_UDP) as i32);
    if s == !(0 as SOCKET) { // C: `== -1`, i.e. INVALID_SOCKET (SOCKET is unsigned)
        ERR!("Failed to create socket, error %u.\n", WSAGetLastError());
        return (FALSE) as BOOL;
    }
    if setsockopt(
        s,
        (SOL_SOCKET as i32),
        (SO_RCVTIMEO as i32),
        &timeout as *const DWORD as *const i8,
        core::mem::size_of::<DWORD>() as i32,
    ) == SOCKET_ERROR
    {
        ERR!("setsockopt(SO_RCVTIME0) failed, error %u.\n", WSAGetLastError());
        closesocket(s);
        return (FALSE) as BOOL;
    }
    addr.sin_family = (AF_INET as u16);
    addr.sin_port = htons(1900);
    addr.sin_addr.S_un.S_addr = inet_addr(b"239.255.255.250\0".as_ptr() as *const i8);
    if sendto(
        s,
        upnp_search_request.as_ptr() as *const i8,
        strlen(upnp_search_request.as_ptr() as *const i8) as i32,
        0,
        &mut addr as *mut SOCKADDR_IN as *mut SOCKADDR,
        core::mem::size_of::<SOCKADDR_IN>() as i32,
    ) == SOCKET_ERROR
    {
        ERR!("sendto failed, error %u\n", WSAGetLastError());
        closesocket(s);
        return (FALSE) as BOOL;
    }

    i = 0;
    while i < 2 {
        address_len = core::mem::size_of::<SOCKADDR_IN>() as i32;
        len = recvfrom(
            s,
            buffer.as_mut_ptr(),
            (buffer.len() as i32) - 1,
            0,
            &mut addr as *mut SOCKADDR_IN as *mut SOCKADDR,
            &mut address_len,
        );
        if len == -1 {
            if WSAGetLastError() != (WSAETIMEDOUT as i32) {
                WARN!("recvfrom error %u.\n", WSAGetLastError());
                closesocket(s);
                return (FALSE) as BOOL;
            }
        } else {
            break;
        }
        i += 1;
    }
    closesocket(s);
    if i == 2 {
        return (FALSE) as BOOL;
    }

    buffer[len as usize] = 0;
    if parse_search_response(
        buffer.as_mut_ptr(),
        upnp_gateway_connection.locationW.as_mut_ptr(),
        core::mem::size_of::<[WCHAR; 256]>() as u32,
    ) == 0
    {
        WARN!("Error parsing response.\n");
        return (FALSE) as BOOL;
    }

    if open_gateway_connection() == 0 {
        WARN!("Error opening gateway connection.\n");
        return (FALSE) as BOOL;
    }

    if get_control_url() == 0 {
        WARN!("Could not get_control URL.\n");
        gateway_connection_cleanup();
        return (FALSE) as BOOL;
    }

    update_mapping_list();
    return (TRUE) as BOOL;
}

unsafe extern "C" fn grab_gateway_connection() -> BOOL {
    AcquireSRWLockExclusive(&raw mut upnp_gateway_connection_lock);
    if upnp_gateway_connection.refs == 0 && init_gateway_connection() == 0 {
        gateway_connection_cleanup();
        ReleaseSRWLockExclusive(&raw mut upnp_gateway_connection_lock);
        return (FALSE) as BOOL;
    }
    upnp_gateway_connection.refs += 1;
    ReleaseSRWLockExclusive(&raw mut upnp_gateway_connection_lock);
    return (TRUE) as BOOL;
}

unsafe extern "C" fn release_gateway_connection() {
    AcquireSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));
    if !(upnp_gateway_connection.refs != 0) {
        ASSERT!("upnp_gateway_connection.refs");
    }
    upnp_gateway_connection.refs -= 1;
    if upnp_gateway_connection.refs == 0 {
        gateway_connection_cleanup();
    }
    ReleaseSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));
}

unsafe extern "C" fn find_port_mapping(
    port: LONG,
    protocol: BSTR,
    ret: *mut port_mapping,
) -> BOOL {
    let mut i: u32;
    let found: BOOL;

    AcquireSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));
    i = 0;
    while i < upnp_gateway_connection.mapping_count {
        if (*upnp_gateway_connection.mappings.offset(i as isize)).external == port
            && wcscmp(
                (*upnp_gateway_connection.mappings.offset(i as isize)).protocol as *const u16,
                protocol as *const u16,
            ) == 0
        {
            break;
        }
        i = i.wrapping_add(1);
    }
    found = (i < upnp_gateway_connection.mapping_count) as i32;
    if found != 0 {
        copy_port_mapping(
            ret,
            upnp_gateway_connection.mappings.offset(i as isize) as *const port_mapping,
        );
    }
    ReleaseSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));
    return found;
}

unsafe extern "C" fn get_port_mapping_range(index: u32, count: u32, ret: *mut port_mapping) -> u32 {
    let mut i: u32;

    AcquireSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));
    i = 0;
    while i < count && index + i < upnp_gateway_connection.mapping_count {
        if copy_port_mapping(
            ret.add(i as usize),
            upnp_gateway_connection.mappings.add((index + i) as usize),
        ) == 0
        {
            ERR!("No memory.\n");
            break;
        }
        i += 1;
    }
    ReleaseSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));

    i
}

unsafe extern "C" fn get_port_mapping_count() -> ::core::ffi::c_uint {
    let mut ret: ::core::ffi::c_uint;
    AcquireSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));
    ret = upnp_gateway_connection.mapping_count;
    ReleaseSRWLockExclusive(core::ptr::addr_of_mut!(upnp_gateway_connection_lock));
    return ret;
}

unsafe extern "C" fn is_valid_protocol(protocol: BSTR) -> BOOL {
    if protocol.is_null() {
        return (FALSE) as BOOL;
    }
    (wcscmp(protocol, RUSTCONV_WSTR_C68DDD38613C.as_ptr()) == 0 || wcscmp(protocol, RUSTCONV_WSTR_53B8D0B0DF4B.as_ptr()) == 0) as BOOL
}

unsafe extern "C" fn impl_from_IStaticPortMapping(iface: *mut IStaticPortMapping) -> *mut static_port_mapping {
    CONTAINING_RECORD!(iface, static_port_mapping, IStaticPortMapping_iface)
}
unsafe extern "system" fn static_port_mapping_AddRef(iface: *mut IStaticPortMapping) -> ULONG {
    let mut mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);
    return InterlockedIncrement(&raw mut (*mapping).refs as *mut LONG) as ULONG;
}

unsafe extern "system" fn static_port_mapping_Release(iface: *mut IStaticPortMapping) -> ULONG {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*mapping).refs));
    if refs == 0 {
        free_port_mapping(core::ptr::addr_of_mut!((*mapping).data));
        free(mapping as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn static_port_mapping_QueryInterface(
    iface: *mut IStaticPortMapping,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);
    if IsEqualGUID!(riid, &IID_IStaticPortMapping)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    IStaticPortMapping_AddRef(iface);
    S_OK
}
unsafe extern "system" fn static_port_mapping_GetTypeInfoCount(
    iface: *mut IStaticPortMapping,
    pctinfo: *mut UINT,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);

    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn static_port_mapping_GetTypeInfo(
    iface: *mut IStaticPortMapping,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);
    TRACE!("%p %u %lu %p\n", mapping, iTInfo, lcid, ppTInfo);
    return get_typeinfo(IStaticPortMapping_tid, ppTInfo);
}
unsafe extern "system" fn static_port_mapping_GetIDsOfNames(
    iface: *mut IStaticPortMapping,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IStaticPortMapping_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn static_port_mapping_Invoke(
    iface: *mut IStaticPortMapping,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p %ld %s %ld %d %p %p %p %p\n", mapping, dispIdMember, debugstr_guid(riid), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);

    hr = get_typeinfo(IStaticPortMapping_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*mapping).IStaticPortMapping_iface) as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn static_port_mapping_get_ExternalIPAddress(
    iface: *mut IStaticPortMapping,
    value: *mut BSTR,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);

    if value.is_null() {
        return E_POINTER;
    }
    *value = SysAllocString((*mapping).data.external_ip as *const OLECHAR);
    if !(*mapping).data.external_ip.is_null() && (*value).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}
unsafe extern "system" fn static_port_mapping_get_ExternalPort(
    iface: *mut IStaticPortMapping,
    value: *mut LONG,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);

    if value.is_null() {
        return E_POINTER;
    }
    *value = (*mapping).data.external;
    return S_OK;
}

unsafe extern "system" fn static_port_mapping_get_InternalPort(
    iface: *mut IStaticPortMapping,
    value: *mut LONG,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);

    if value.is_null() {
        return E_POINTER;
    }
    *value = (*mapping).data.internal;
    return S_OK;
}
unsafe extern "system" fn static_port_mapping_get_Protocol(
    mut iface: *mut IStaticPortMapping,
    mut value: *mut BSTR,
) -> HRESULT {
    let mut mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);
    if value.is_null() { return E_POINTER; }
    *value = SysAllocString((*mapping).data.protocol as *const OLECHAR);
    if !(*mapping).data.protocol.is_null() && (*value).is_null() { return E_OUTOFMEMORY; }
    return S_OK;
}
unsafe extern "system" fn static_port_mapping_get_InternalClient(
    iface: *mut IStaticPortMapping,
    value: *mut BSTR,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);

    if value.is_null() {
        return E_POINTER;
    }
    *value = SysAllocString((*mapping).data.client as *const OLECHAR);
    if !(*mapping).data.client.is_null() && (*value).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}

unsafe extern "system" fn static_port_mapping_get_Enabled(
    iface: *mut IStaticPortMapping,
    value: *mut VARIANT_BOOL,
) -> HRESULT {
    let mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);

    if value.is_null() {
        return E_POINTER;
    }
    *value = (*mapping).data.enabled;
    return S_OK;
}
unsafe extern "system" fn static_port_mapping_get_Description(
    mut iface: *mut IStaticPortMapping,
    mut value: *mut BSTR,
) -> HRESULT {
    let mut mapping: *mut static_port_mapping = impl_from_IStaticPortMapping(iface);

    if value.is_null() {
        return E_POINTER;
    }
    *value = SysAllocString((*mapping).data.descr as *const OLECHAR);
    if !(*mapping).data.descr.is_null() && (*value).is_null() {
        return E_OUTOFMEMORY;
    }
    return S_OK;
}
unsafe extern "system" fn static_port_mapping_EditInternalClient(
    iface: *mut IStaticPortMapping,
    value: BSTR,
) -> HRESULT {
    FIXME!("iface %p, value %s stub.\n", iface, debugstr_w(value));
    E_NOTIMPL
}
unsafe extern "system" fn static_port_mapping_Enable(
    iface: *mut IStaticPortMapping,
    value: VARIANT_BOOL,
) -> HRESULT {
    FIXME!("iface %p, value %d stub.\n", iface, value as core::ffi::c_int);
    E_NOTIMPL
}
unsafe extern "system" fn static_port_mapping_EditDescription(
    iface: *mut IStaticPortMapping,
    value: BSTR,
) -> HRESULT {
    FIXME!("iface %p, value %s stub.\n", iface, debugstr_w(value));
    E_NOTIMPL
}
unsafe extern "system" fn static_port_mapping_EditInternalPort(
    iface: *mut IStaticPortMapping,
    value: LONG,
) -> HRESULT {
    FIXME!("iface %p, value %ld stub.\n", iface, value);
    E_NOTIMPL
}

unsafe extern "C" fn static_port_mapping_create(
    mapping_data: *const port_mapping,
    ret: *mut *mut IStaticPortMapping,
) -> HRESULT {
    let mut mapping: *mut static_port_mapping = core::ptr::null_mut();
    mapping = calloc(1, core::mem::size_of::<static_port_mapping>()) as *mut static_port_mapping;
    if mapping.is_null() {
        return E_OUTOFMEMORY;
    }
    (*mapping).refs = 1;
    (*mapping).IStaticPortMapping_iface.lpVtbl = &raw const static_port_mapping_vtbl;
    (*mapping).data = *mapping_data;
    *ret = &raw mut (*mapping).IStaticPortMapping_iface;
    return S_OK;
}
unsafe extern "C" fn impl_from_IEnumVARIANT(iface: *mut IEnumVARIANT) -> *mut port_mapping_enum {
    CONTAINING_RECORD!(iface, port_mapping_enum, IEnumVARIANT_iface)
}

unsafe extern "system" fn port_mapping_enum_AddRef(iface: *mut IEnumVARIANT) -> ULONG {
    let mapping_enum: *mut port_mapping_enum = impl_from_IEnumVARIANT(iface);
    return InterlockedIncrement(&raw mut (*mapping_enum).refs as *mut LONG) as ULONG;
}
unsafe extern "system" fn port_mapping_enum_Release(iface: *mut IEnumVARIANT) -> ULONG {
    let mapping_enum: *mut port_mapping_enum = impl_from_IEnumVARIANT(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*mapping_enum).refs as *mut ::core::ffi::c_long) as LONG;
    if refs == 0 {
        free(mapping_enum as *mut ::core::ffi::c_void);
        release_gateway_connection();
    }
    return refs as ULONG;
}
unsafe extern "system" fn port_mapping_enum_QueryInterface(
    iface: *mut IEnumVARIANT,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let mapping_enum: *mut port_mapping_enum = impl_from_IEnumVARIANT(iface);
    WINE_TRACE!("%p %s %p\n", mapping_enum, debugstr_guid(riid as *const _GUID), ppvObject);
    if IsEqualGUID!(riid, core::ptr::addr_of!(IID_IEnumVARIANT))
        || IsEqualGUID!(riid, core::ptr::addr_of!(IID_IUnknown))
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        WINE_FIXME!("interface %s not implemented\n", debugstr_guid(riid as *const _GUID));
        return E_NOINTERFACE;
    }
    IEnumVARIANT_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn port_mapping_enum_Next(
    iface: *mut IEnumVARIANT,
    celt: ULONG,
    var: *mut VARIANT,
    fetched: *mut ULONG,
) -> HRESULT {
    let mapping_enum: *mut port_mapping_enum = impl_from_IEnumVARIANT(iface);
    let mut data: *mut port_mapping;
    let mut pm: *mut IStaticPortMapping = core::ptr::null_mut::<IStaticPortMapping>();
    let mut i: ::core::ffi::c_uint;
    let mut count: ::core::ffi::c_uint;
    let mut ret: HRESULT;

    if !fetched.is_null() {
        *fetched = 0;
    }
    if celt == 0 {
        return S_OK;
    }
    if var.is_null() {
        return E_POINTER;
    }

    data = calloc(
        1,
        (celt as usize).wrapping_mul(core::mem::size_of::<port_mapping>()),
    ) as *mut port_mapping;
    if data.is_null() {
        return E_OUTOFMEMORY;
    }
    count = get_port_mapping_range((*mapping_enum).index, celt as ::core::ffi::c_uint, data);

    i = 0;
    while i < count {
        if static_port_mapping_create(data.offset(i as isize) as *mut port_mapping, &raw mut pm)
            < 0
        {
            break;
        }

        (*var.offset(i as isize)).n1.n2.vt = VT_DISPATCH;
        let fresh = &raw mut (*var.offset(i as isize)).n1.n2.n3.pdispVal;
        *fresh = pm as *mut IDispatch;
        i = i.wrapping_add(1);
    }
    (*mapping_enum).index = (*mapping_enum).index.wrapping_add(i);
    if !fetched.is_null() {
        *fetched = i as ULONG;
    }
    ret = if (i as ULONG) < celt {
        S_FALSE
    } else {
        S_OK
    };
    while i < count {
        free_port_mapping(data.offset(i as isize) as *mut port_mapping);
        VariantInit(var.offset(i as isize) as *mut VARIANT);
        i = i.wrapping_add(1);
    }
    while (i as ULONG) < celt {
        VariantInit(var.offset(i as isize) as *mut VARIANT);
        i = i.wrapping_add(1);
    }

    free(data as *mut ::core::ffi::c_void);
    return ret;
}

unsafe extern "system" fn port_mapping_enum_Skip(iface: *mut IEnumVARIANT, celt: ULONG) -> HRESULT {
    let mapping_enum: *mut port_mapping_enum = impl_from_IEnumVARIANT(iface);
    let count: u32 = get_port_mapping_count();

    (*mapping_enum).index = (*mapping_enum).index.wrapping_add(celt);
    return if (*mapping_enum).index <= count {
        S_OK
    } else {
        S_FALSE
    };
}
unsafe extern "system" fn port_mapping_enum_Reset(iface: *mut IEnumVARIANT) -> HRESULT {
    let mapping_enum: *mut port_mapping_enum = impl_from_IEnumVARIANT(iface);

    (*mapping_enum).index = 0;
    return S_OK;
}
unsafe extern "system" fn port_mapping_enum_Clone(
    mut iface: *mut IEnumVARIANT,
    mut ret: *mut *mut IEnumVARIANT,
) -> HRESULT {
    let mut mapping_enum: *mut port_mapping_enum = impl_from_IEnumVARIANT(iface);
    let mut hr: HRESULT = 0;

    if ret.is_null() {
        return E_POINTER;
    }
    *ret = ::core::ptr::null_mut::<IEnumVARIANT>();
    hr = create_port_mapping_enum(ret as *mut *mut IUnknown);
    if hr < 0 {
        return hr;
    }
    (*impl_from_IEnumVARIANT(*ret)).index = (*mapping_enum).index;
    return S_OK;
}

unsafe extern "C" fn create_port_mapping_enum(ret: *mut *mut IUnknown) -> HRESULT {
    let mut mapping_enum: *mut port_mapping_enum = core::ptr::null_mut::<port_mapping_enum>();
    mapping_enum = calloc(
        1 as size_t,
        core::mem::size_of::<port_mapping_enum>() as size_t,
    ) as *mut port_mapping_enum;
    if mapping_enum.is_null() {
        return E_OUTOFMEMORY;
    }
    grab_gateway_connection();
    (*mapping_enum).refs = 1;
    (*mapping_enum).IEnumVARIANT_iface.lpVtbl = &raw const port_mapping_enum_vtbl;
    (*mapping_enum).index = 0;
    *ret = &raw mut (*mapping_enum).IEnumVARIANT_iface as *mut IUnknown;
    return S_OK;
}

unsafe extern "C" fn impl_from_IStaticPortMappingCollection(
    iface: *mut IStaticPortMappingCollection,
) -> *mut static_port_mapping_collection {
    CONTAINING_RECORD!(iface, static_port_mapping_collection, IStaticPortMappingCollection_iface)
}

unsafe extern "system" fn static_ports_AddRef(iface: *mut IStaticPortMappingCollection) -> ULONG {
    let ports: *mut static_port_mapping_collection = impl_from_IStaticPortMappingCollection(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*ports).refs)) as ULONG;
}

unsafe extern "system" fn static_ports_Release(iface: *mut IStaticPortMappingCollection) -> ULONG {
    let ports: *mut static_port_mapping_collection = impl_from_IStaticPortMappingCollection(iface);
    let refs: LONG = InterlockedDecrement(core::ptr::addr_of_mut!((*ports).refs) as *mut core::ffi::c_long) as LONG;
    if refs == 0 {
        release_gateway_connection();
        free(ports as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}
unsafe extern "system" fn static_ports_QueryInterface(
    iface: *mut IStaticPortMappingCollection,
    riid: *const IID,
    ppvObject: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let ports: *mut static_port_mapping_collection = impl_from_IStaticPortMappingCollection(iface);

    if IsEqualGUID!(riid, &raw const IID_IStaticPortMappingCollection)
        || IsEqualGUID!(riid, &raw const IID_IDispatch)
        || IsEqualGUID!(riid, &raw const IID_IUnknown)
    {
        *ppvObject = iface as *mut ::core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    IStaticPortMappingCollection_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn static_ports_GetTypeInfoCount(
    iface: *mut IStaticPortMappingCollection,
    pctinfo: *mut UINT,
) -> HRESULT {
    let ports: *mut static_port_mapping_collection = impl_from_IStaticPortMappingCollection(iface);

    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn static_ports_GetTypeInfo(
    iface: *mut IStaticPortMappingCollection,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let ports: *mut static_port_mapping_collection = impl_from_IStaticPortMappingCollection(iface);
    let _ = (iTInfo, lcid, ports);
    return get_typeinfo(IStaticPortMappingCollection_tid, ppTInfo);
}
unsafe extern "system" fn static_ports_GetIDsOfNames(
    iface: *mut IStaticPortMappingCollection,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let ports: *mut static_port_mapping_collection = impl_from_IStaticPortMappingCollection(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT = 0;

    hr = get_typeinfo(IStaticPortMappingCollection_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn static_ports_Invoke(
    iface: *mut IStaticPortMappingCollection,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let ports: *mut static_port_mapping_collection = impl_from_IStaticPortMappingCollection(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IStaticPortMappingCollection_tid, &mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*ports).IStaticPortMappingCollection_iface) as *mut _,
            dispIdMember,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn static_ports__NewEnum(
    iface: *mut IStaticPortMappingCollection,
    ret: *mut *mut IUnknown,
) -> HRESULT {
    WINE_TRACE!("iface %p, ret %p.\n", iface, ret);
    if ret.is_null() {
        return E_POINTER;
    }
    *ret = core::ptr::null_mut::<IUnknown>();
    return create_port_mapping_enum(ret);
}
unsafe extern "system" fn static_ports_get_Item(
    iface: *mut IStaticPortMappingCollection,
    port: LONG,
    protocol: BSTR,
    mapping: *mut *mut IStaticPortMapping,
) -> HRESULT {
    TRACE!("iface %p, port %ld, protocol %s.\n", iface, port, debugstr_w(protocol));
    let mut mapping_data: port_mapping = port_mapping {
        external_ip: core::ptr::null_mut(),
        external: 0,
        protocol: core::ptr::null_mut(),
        internal: 0,
        client: core::ptr::null_mut(),
        enabled: 0,
        descr: core::ptr::null_mut(),
    };
    let mut ret: HRESULT;

    DPRINT1!("iface {:p}, port {}, protocol {}.\n", iface, port, debugstr_w(protocol as *const WCHAR));

    if mapping.is_null() {
        return E_POINTER;
    }
    *mapping = core::ptr::null_mut();
    if ((is_valid_protocol(protocol)) == 0) {
        return E_INVALIDARG;
    }
    if port < 0 || port > 65535 {
        return E_INVALIDARG;
    }

    if ((find_port_mapping(port, protocol, &mut mapping_data)) == 0) {
        return HRESULT_FROM_WIN32!(ERROR_FILE_NOT_FOUND);
    }
    ret = static_port_mapping_create(&mut mapping_data, mapping);
    if ret < 0 {
        free_port_mapping(&mut mapping_data);
    }
    ret
}
unsafe extern "system" fn static_ports_get_Count(
    iface: *mut IStaticPortMappingCollection,
    count: *mut LONG,
) -> HRESULT {
    TRACE!("iface %p, count %p.\n", iface, count);
    if count.is_null() {
        return E_POINTER;
    }
    *count = get_port_mapping_count() as LONG;
    return S_OK;
}
unsafe extern "system" fn static_ports_Remove(
    iface: *mut IStaticPortMappingCollection,
    port: LONG,
    protocol: BSTR,
) -> HRESULT {
    TRACE!("iface %p, port %ld, protocol %s.\n", iface, port, debugstr_w(protocol));
    if !(is_valid_protocol(protocol) != 0) {
        return E_INVALIDARG;
    }
    if port < 0 || port > 65535 {
        return E_INVALIDARG;
    }

    if !(remove_port_mapping(port, protocol) != 0) {
        return E_FAIL;
    }

    S_OK
}

unsafe extern "system" fn static_ports_Add(
    iface: *mut IStaticPortMappingCollection,
    external: LONG,
    protocol: BSTR,
    internal: LONG,
    client: BSTR,
    enabled: VARIANT_BOOL,
    description: BSTR,
    mapping: *mut *mut IStaticPortMapping,
) -> HRESULT {
    let mut mapping_data: port_mapping = port_mapping {
        external_ip: core::ptr::null_mut::<OLECHAR>(),
        external: 0,
        protocol: core::ptr::null_mut::<OLECHAR>(),
        internal: 0,
        client: core::ptr::null_mut::<OLECHAR>(),
        enabled: 0,
        descr: core::ptr::null_mut::<OLECHAR>(),
    };
    let mut ret: HRESULT;

    TRACE!(
        "iface %p, external %ld, protocol %s, internal %ld, client %s, enabled %d, description %s, mapping %p.\n",
        iface,
        external,
        debugstr_w(protocol as *const WCHAR),
        internal,
        debugstr_w(client as *const WCHAR),
        enabled as i32,
        debugstr_w(description as *const WCHAR),
        mapping
    );

    if mapping.is_null() {
        return E_POINTER;
    }
    *mapping = core::ptr::null_mut();

    if is_valid_protocol(protocol) == 0 {
        return E_INVALIDARG;
    }
    if external < 0 || external > 65535 {
        return E_INVALIDARG;
    }
    if internal < 0 || internal > 65535 {
        return E_INVALIDARG;
    }
    if client.is_null() || description.is_null() {
        return E_INVALIDARG;
    }

    if add_port_mapping(external, protocol, internal, client, enabled, description) == 0 {
        return E_FAIL;
    }

    mapping_data.external_ip = core::ptr::null_mut::<OLECHAR>();
    mapping_data.external = external;
    mapping_data.protocol = SysAllocString(protocol as *const OLECHAR);
    mapping_data.internal = internal;
    mapping_data.client = SysAllocString(client as *const OLECHAR);
    mapping_data.enabled = enabled;
    mapping_data.descr = SysAllocString(description as *const OLECHAR);
    if mapping_data.protocol.is_null()
        || mapping_data.client.is_null()
        || mapping_data.descr.is_null()
    {
        free_port_mapping(&mut mapping_data);
        return E_OUTOFMEMORY;
    }
    ret = static_port_mapping_create(&mut mapping_data, mapping);
    if ret < 0 {
        free_port_mapping(&mut mapping_data);
    }
    ret
}

unsafe extern "C" fn static_port_mapping_collection_create(
    object: *mut *mut IStaticPortMappingCollection,
) -> HRESULT {
    let mut ports: *mut static_port_mapping_collection = core::ptr::null_mut();

    if object.is_null() {
        return E_POINTER;
    }
    if grab_gateway_connection() == 0 {
        *object = core::ptr::null_mut();
        return S_OK;
    }
    ports = calloc(
        1,
        core::mem::size_of::<static_port_mapping_collection>(),
    ) as *mut static_port_mapping_collection;
    if ports.is_null() {
        release_gateway_connection();
        return E_OUTOFMEMORY;
    }
    (*ports).refs = 1;
    (*ports).IStaticPortMappingCollection_iface.lpVtbl = core::ptr::addr_of!(static_ports_vtbl);
    *object = core::ptr::addr_of_mut!((*ports).IStaticPortMappingCollection_iface);
    return S_OK;
}

unsafe extern "C" fn impl_from_INetFwOpenPort(iface: *mut INetFwOpenPort) -> *mut fw_port {
    CONTAINING_RECORD!(iface, fw_port, INetFwOpenPort_iface)
}

unsafe extern "system" fn fw_port_AddRef(iface: *mut INetFwOpenPort) -> ULONG {
    let fw_port: *mut fw_port = impl_from_INetFwOpenPort(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*fw_port).refs)) as ULONG;
}

unsafe extern "system" fn fw_port_Release(iface: *mut INetFwOpenPort) -> ULONG {
    let fw_port: *mut fw_port = impl_from_INetFwOpenPort(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*fw_port).refs as *mut LONG);
    if refs == 0 {
        SysFreeString((*fw_port).name);
        free(fw_port as *mut core::ffi::c_void);
    }
    return refs as ULONG;
}

unsafe extern "system" fn fw_port_QueryInterface(
    iface: *mut INetFwOpenPort,
    riid: REFIID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    if IsEqualGUID!(riid, &IID_INetFwOpenPort)
        || IsEqualGUID!(riid, &IID_IDispatch)
        || IsEqualGUID!(riid, &IID_IUnknown)
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwOpenPort_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn fw_port_GetTypeInfoCount(
    iface: *mut INetFwOpenPort,
    pctinfo: *mut UINT,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn fw_port_GetTypeInfo(
    iface: *mut INetFwOpenPort,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    return get_typeinfo(INetFwOpenPort_tid, ppTInfo);
}
unsafe extern "system" fn fw_port_GetIDsOfNames(
    iface: *mut INetFwOpenPort,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwOpenPort_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn fw_port_Invoke(
    iface: *mut INetFwOpenPort,
    dispIdMember: DISPID,
    riid: REFIID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    WINE_TRACE!("%p %ld %s %ld %d %p %p %p %p\n", This, dispIdMember, debugstr_guid(riid), lcid, wFlags as i32, pDispParams, pVarResult, pExcepInfo, puArgErr);

    hr = get_typeinfo(INetFwOpenPort_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*This).INetFwOpenPort_iface) as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn fw_port_get_Name(
    iface: *mut INetFwOpenPort,
    name: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    WINE_FIXME!("%p %p\n", This, name);
    return E_NOTIMPL;
}
unsafe extern "system" fn fw_port_put_Name(iface: *mut INetFwOpenPort, mut name: BSTR) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    if {
        let __dbch = __wine_dbch___default;
        (*__dbch).flags & (1 << __WINE_DBCL_TRACE) != 0
    } {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_TRACE;
        ros_dbg_log(
            __dbcl,
            __dbch,
            b"dll/win32/hnetcfg/port.c\0".as_ptr() as *const ::core::ffi::c_char,
            b"fw_port_put_Name\0".as_ptr() as *const ::core::ffi::c_char,
            1741 as ::core::ffi::c_int,
            b"%p %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            This,
            debugstr_w(name as *const WCHAR),
        );
    }

    name = SysAllocString(name as *const OLECHAR);
    if name.is_null() {
        return E_OUTOFMEMORY;
    }

    SysFreeString((*This).name);
    (*This).name = name;
    return S_OK;
}

unsafe extern "system" fn fw_port_get_IpVersion(
    iface: *mut INetFwOpenPort,
    ipVersion: *mut NET_FW_IP_VERSION,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_port_put_IpVersion(
    iface: *mut INetFwOpenPort,
    ipVersion: NET_FW_IP_VERSION,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_port_get_Protocol(
    iface: *mut INetFwOpenPort,
    ipProtocol: *mut NET_FW_IP_PROTOCOL,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn fw_port_put_Protocol(
    iface: *mut INetFwOpenPort,
    ipProtocol: NET_FW_IP_PROTOCOL,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    if ipProtocol as u32 != NET_FW_IP_PROTOCOL_TCP && ipProtocol as u32 != NET_FW_IP_PROTOCOL_UDP {
        return E_INVALIDARG;
    }

    (*This).protocol = ipProtocol;
    return S_OK;
}

unsafe extern "system" fn fw_port_get_Port(
    iface: *mut INetFwOpenPort,
    portNumber: *mut LONG,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    E_NOTIMPL
}

unsafe extern "system" fn fw_port_put_Port(
    iface: *mut INetFwOpenPort,
    portNumber: LONG,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    (*This).port = portNumber;
    return S_OK;
}

unsafe extern "system" fn fw_port_get_Scope(
    iface: *mut INetFwOpenPort,
    scope: *mut NET_FW_SCOPE,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    return E_NOTIMPL;
}

unsafe extern "system" fn fw_port_put_Scope(
    iface: *mut INetFwOpenPort,
    scope: NET_FW_SCOPE,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);
    let _ = scope;
    return E_NOTIMPL;
}
unsafe extern "system" fn fw_port_get_RemoteAddresses(
    iface: *mut INetFwOpenPort,
    remoteAddrs: *mut BSTR,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn fw_port_put_RemoteAddresses(
    iface: *mut INetFwOpenPort,
    remoteAddrs: BSTR,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);
    if (*__wine_dbch___default).flags as i32
        & (1 as i32) << __WINE_DBCL_FIXME as i32
        != 0
    {
        let __dbch: *mut __wine_debug_channel = __wine_dbch___default;
        let __dbcl: __wine_debug_class = __WINE_DBCL_FIXME;
        FIXME!(
            "%p %s\n",
            This,
            debugstr_w(remoteAddrs as *const WCHAR),
        );
    }
    E_NOTIMPL
}
unsafe extern "system" fn fw_port_get_Enabled(
    iface: *mut INetFwOpenPort,
    enabled: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    *enabled = VARIANT_TRUE;
    return S_OK;
}
unsafe extern "system" fn fw_port_put_Enabled(
    iface: *mut INetFwOpenPort,
    enabled: VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);
    let _ = This;
    S_OK
}
unsafe extern "system" fn fw_port_get_BuiltIn(
    iface: *mut INetFwOpenPort,
    builtIn: *mut VARIANT_BOOL,
) -> HRESULT {
    let This: *mut fw_port = impl_from_INetFwOpenPort(iface);

    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn NetFwOpenPort_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    let mut fp: *mut fw_port = core::ptr::null_mut::<fw_port>();

    fp = malloc(core::mem::size_of::<fw_port>() as usize) as *mut fw_port;
    if fp.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fp).INetFwOpenPort_iface.lpVtbl = &raw const fw_port_vtbl as *const INetFwOpenPortVtbl;
    (*fp).refs = 1;
    (*fp).name = core::ptr::null_mut();
    (*fp).protocol = NET_FW_IP_PROTOCOL_TCP;
    (*fp).port = 0;

    *ppObj = &raw mut (*fp).INetFwOpenPort_iface as LPVOID;

    return S_OK;
}

unsafe extern "C" fn impl_from_INetFwOpenPorts(iface: *mut INetFwOpenPorts) -> *mut fw_ports {
    return CONTAINING_RECORD!(iface, fw_ports, INetFwOpenPorts_iface);
}
unsafe extern "system" fn fw_ports_AddRef(iface: *mut INetFwOpenPorts) -> ULONG {
    let fw_ports: *mut fw_ports = impl_from_INetFwOpenPorts(iface);
    return InterlockedIncrement(&raw mut (*fw_ports).refs as *mut LONG) as ULONG;
}

unsafe extern "system" fn fw_ports_Release(iface: *mut INetFwOpenPorts) -> ULONG {
    let fw_ports: *mut fw_ports = impl_from_INetFwOpenPorts(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*fw_ports).refs as *mut ::core::ffi::c_long) as LONG;
    if refs == 0 {
        free(fw_ports as *mut ::core::ffi::c_void);
    }
    return refs as ULONG;
}
unsafe extern "system" fn fw_ports_QueryInterface(
    iface: *mut INetFwOpenPorts,
    riid: *const IID,
    ppvObject: *mut *mut core::ffi::c_void,
) -> HRESULT {
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);

    if IsEqualGUID!(riid, &raw const IID_INetFwOpenPorts) != false
        || IsEqualGUID!(riid, &raw const IID_IDispatch) != false
        || IsEqualGUID!(riid, &raw const IID_IUnknown) != false
    {
        *ppvObject = iface as *mut core::ffi::c_void;
    } else {
        return E_NOINTERFACE;
    }
    INetFwOpenPorts_AddRef(iface);
    S_OK
}
unsafe extern "system" fn fw_ports_GetTypeInfoCount(iface: *mut INetFwOpenPorts, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);

    *pctinfo = 1;
    return S_OK;
}

unsafe extern "system" fn fw_ports_GetTypeInfo(
    iface: *mut INetFwOpenPorts,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);

    return get_typeinfo(INetFwOpenPorts_tid, ppTInfo);
}
unsafe extern "system" fn fw_ports_GetIDsOfNames(
    iface: *mut INetFwOpenPorts,
    riid: *const IID,
    rgszNames: *mut LPOLESTR,
    cNames: UINT,
    lcid: LCID,
    rgDispId: *mut DISPID,
) -> HRESULT {
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwOpenPorts_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn fw_ports_Invoke(
    iface: *mut INetFwOpenPorts,
    dispIdMember: DISPID,
    riid: *const IID,
    lcid: LCID,
    wFlags: WORD,
    pDispParams: *mut DISPPARAMS,
    pVarResult: *mut VARIANT,
    pExcepInfo: *mut EXCEPINFO,
    puArgErr: *mut UINT,
) -> HRESULT {
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut::<ITypeInfo>();
    let mut hr: HRESULT;

    hr = get_typeinfo(INetFwOpenPorts_tid, &mut typeinfo);
    if ((hr) >= 0) {
        hr = ITypeInfo_Invoke(
            typeinfo,
            core::ptr::addr_of_mut!((*This).INetFwOpenPorts_iface) as PVOID,
            dispIdMember as MEMBERID,
            wFlags,
            pDispParams,
            pVarResult,
            pExcepInfo,
            puArgErr,
        );
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn fw_ports_get_Count(
    iface: *mut INetFwOpenPorts,
    count: *mut LONG,
) -> HRESULT {
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);

    *count = 0 as LONG;
    return S_OK;
}
unsafe extern "system" fn fw_ports_Add(
    iface: *mut INetFwOpenPorts,
    port: *mut INetFwOpenPort,
) -> HRESULT {
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);

    WINE_FIXME!("%p, %p\n", This, port);
    return S_OK;
}

unsafe extern "system" fn fw_ports_Remove(
    iface: *mut INetFwOpenPorts,
    portNumber: LONG,
    ipProtocol: NET_FW_IP_PROTOCOL,
) -> HRESULT {
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);

    return E_NOTIMPL;
}
unsafe extern "system" fn fw_ports_Item(
    iface: *mut INetFwOpenPorts,
    portNumber: LONG,
    ipProtocol: NET_FW_IP_PROTOCOL,
    openPort: *mut *mut INetFwOpenPort,
) -> HRESULT {
    let mut hr: HRESULT;
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);

    hr = NetFwOpenPort_create(core::ptr::null_mut(), openPort as *mut LPVOID);
    if hr >= 0 {
        INetFwOpenPort_put_Protocol(*openPort, ipProtocol);
        INetFwOpenPort_put_Port(*openPort, portNumber);
    }
    return hr;
}

unsafe extern "system" fn fw_ports_get__NewEnum(
    iface: *mut INetFwOpenPorts,
    newEnum: *mut *mut IUnknown,
) -> HRESULT {
    let This: *mut fw_ports = impl_from_INetFwOpenPorts(iface);
    let _ = This;
    return E_NOTIMPL;
}
#[no_mangle]
pub unsafe extern "C" fn NetFwOpenPorts_create(pUnkOuter: *mut IUnknown, ppObj: *mut LPVOID) -> HRESULT {
    TRACE!("(%p,%p)\n", pUnkOuter, ppObj);
    let mut fp: *mut fw_ports;

    fp = malloc(core::mem::size_of::<fw_ports>()) as *mut fw_ports;
    if fp.is_null() {
        return E_OUTOFMEMORY;
    }

    (*fp).INetFwOpenPorts_iface.lpVtbl = &raw const fw_ports_vtbl as *const INetFwOpenPortsVtbl;
    (*fp).refs = 1;

    *ppObj = &raw mut (*fp).INetFwOpenPorts_iface as LPVOID;

    return S_OK;
}

unsafe extern "C" fn impl_from_IUPnPNAT(iface: *mut IUPnPNAT) -> *mut upnpnat {
    return CONTAINING_RECORD!(iface, upnpnat, IUPnPNAT_iface);
}

unsafe extern "system" fn upnpnat_QueryInterface(iface: *mut IUPnPNAT, riid: REFIID, object: *mut *mut core::ffi::c_void) -> HRESULT {
    let mut This: *mut upnpnat = impl_from_IUPnPNAT(iface);
    let _ = This;

    if IsEqualGUID!(riid, &IID_IUPnPNAT) ||
        IsEqualGUID!(riid, &IID_IDispatch) ||
        IsEqualGUID!(riid, &IID_IUnknown)
    {
        *object = iface as *mut core::ffi::c_void;
    }
    else if IsEqualGUID!(riid, &IID_IProvideClassInfo)
    {
        return E_NOINTERFACE;
    }
    else
    {
        return E_NOINTERFACE;
    }
    IUPnPNAT_AddRef(iface);
    return S_OK;
}

unsafe extern "system" fn upnpnat_AddRef(iface: *mut IUPnPNAT) -> ULONG {
    let This: *mut upnpnat = impl_from_IUPnPNAT(iface);
    return InterlockedIncrement(core::ptr::addr_of_mut!((*This).ref_) as *mut LONG) as ULONG;
}
unsafe extern "system" fn upnpnat_Release(iface: *mut IUPnPNAT) -> ULONG {
    let This: *mut upnpnat = impl_from_IUPnPNAT(iface);
    let refs: LONG = InterlockedDecrement(&raw mut (*This).ref_ as *mut ::core::ffi::c_long) as LONG;
    if refs == 0 {
        free(This as *mut ::core::ffi::c_void);
    }
    return refs as ULONG;
}
unsafe extern "system" fn upnpnat_GetTypeInfoCount(iface: *mut IUPnPNAT, pctinfo: *mut UINT) -> HRESULT {
    let This: *mut upnpnat = impl_from_IUPnPNAT(iface);

    *pctinfo = 1;
    return S_OK;
}
unsafe extern "system" fn upnpnat_GetTypeInfo(
    iface: *mut IUPnPNAT,
    iTInfo: UINT,
    lcid: LCID,
    ppTInfo: *mut *mut ITypeInfo,
) -> HRESULT {
    let mut This: *mut upnpnat = impl_from_IUPnPNAT(iface);
    TRACE!("%p %u %lu %p\n", This, iTInfo, lcid, ppTInfo);
    return get_typeinfo(IUPnPNAT_tid, ppTInfo);
}

unsafe extern "system" fn upnpnat_GetIDsOfNames(iface: *mut IUPnPNAT, riid: REFIID, rgszNames: *mut LPOLESTR, cNames: UINT, lcid: LCID, rgDispId: *mut DISPID) -> HRESULT {
    let This: *mut upnpnat = impl_from_IUPnPNAT(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IUPnPNAT_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_GetIDsOfNames(typeinfo, rgszNames, cNames, rgDispId);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}

unsafe extern "system" fn upnpnat_Invoke(iface: *mut IUPnPNAT, dispIdMember: DISPID, riid: *const IID, lcid: LCID, wFlags: WORD, pDispParams: *mut DISPPARAMS, pVarResult: *mut VARIANT, pExcepInfo: *mut EXCEPINFO, puArgErr: *mut UINT) -> HRESULT {
    let This: *mut upnpnat = impl_from_IUPnPNAT(iface);
    let mut typeinfo: *mut ITypeInfo = core::ptr::null_mut();
    let mut hr: HRESULT;

    hr = get_typeinfo(IUPnPNAT_tid, &mut typeinfo);
    if hr >= 0 {
        hr = ITypeInfo_Invoke(typeinfo, (core::ptr::addr_of_mut!((*This).IUPnPNAT_iface)).cast(), dispIdMember, wFlags, pDispParams, pVarResult, pExcepInfo, puArgErr);
        ITypeInfo_Release(typeinfo);
    }
    return hr;
}
unsafe extern "system" fn upnpnat_get_StaticPortMappingCollection(iface: *mut IUPnPNAT, collection: *mut *mut IStaticPortMappingCollection) -> HRESULT {
    let This: *mut upnpnat = impl_from_IUPnPNAT(iface);

    return static_port_mapping_collection_create(collection);
}

unsafe extern "system" fn upnpnat_get_DynamicPortMappingCollection(iface: *mut IUPnPNAT, collection: *mut *mut IDynamicPortMappingCollection) -> HRESULT {
    let This: *mut upnpnat = impl_from_IUPnPNAT(iface);
    if !collection.is_null() {
        *collection = core::ptr::null_mut();
    }
    return E_NOTIMPL;
}

unsafe extern "system" fn upnpnat_get_NATEventManager(iface: *mut IUPnPNAT, manager: *mut *mut INATEventManager) -> HRESULT {
    let This: *mut upnpnat = impl_from_IUPnPNAT(iface);
    if !manager.is_null() {
        *manager = core::ptr::null_mut();
    }
    E_NOTIMPL
}
#[no_mangle]
pub unsafe extern "C" fn IUPnPNAT_create(outer: *mut IUnknown, object: *mut *mut ::core::ffi::c_void) -> HRESULT {
    TRACE!("(%p,%p)\n", outer, object);
    let mut nat: *mut upnpnat;

    nat = malloc(core::mem::size_of::<upnpnat>()) as *mut upnpnat;
    if nat.is_null() {
        return E_OUTOFMEMORY;
    }

    (*nat).IUPnPNAT_iface.lpVtbl = core::ptr::addr_of!(upnpnat_vtbl);
    (*nat).ref_ = 1;

    *object = core::ptr::addr_of_mut!((*nat).IUPnPNAT_iface) as *mut core::ffi::c_void;

    return S_OK;
}

// COM vtable tables — generated from port.c by vtbl_gen.py
/// port.c:1129 `static const IStaticPortMappingVtbl static_port_mapping_vtbl`  (slot order: rust:types_amd64.rs)
pub static static_port_mapping_vtbl: IStaticPortMappingVtbl = IStaticPortMappingVtbl {
    QueryInterface: Some(static_port_mapping_QueryInterface),
    AddRef: Some(static_port_mapping_AddRef),
    Release: Some(static_port_mapping_Release),
    GetTypeInfoCount: Some(static_port_mapping_GetTypeInfoCount),
    GetTypeInfo: Some(static_port_mapping_GetTypeInfo),
    GetIDsOfNames: Some(static_port_mapping_GetIDsOfNames),
    Invoke: Some(static_port_mapping_Invoke),
    get_ExternalIPAddress: Some(static_port_mapping_get_ExternalIPAddress),
    get_ExternalPort: Some(static_port_mapping_get_ExternalPort),
    get_InternalPort: Some(static_port_mapping_get_InternalPort),
    get_Protocol: Some(static_port_mapping_get_Protocol),
    get_InternalClient: Some(static_port_mapping_get_InternalClient),
    get_Enabled: Some(static_port_mapping_get_Enabled),
    get_Description: Some(static_port_mapping_get_Description),
    EditInternalClient: Some(static_port_mapping_EditInternalClient),
    Enable: Some(static_port_mapping_Enable),
    EditDescription: Some(static_port_mapping_EditDescription),
    EditInternalPort: Some(static_port_mapping_EditInternalPort),
};

/// port.c:1296 `static const IEnumVARIANTVtbl port_mapping_enum_vtbl`  (slot order: com-sys/bindgen_i386.rs)
pub static port_mapping_enum_vtbl: IEnumVARIANTVtbl = IEnumVARIANTVtbl {
    QueryInterface: Some(port_mapping_enum_QueryInterface),
    AddRef: Some(port_mapping_enum_AddRef),
    Release: Some(port_mapping_enum_Release),
    Next: Some(port_mapping_enum_Next),
    Skip: Some(port_mapping_enum_Skip),
    Reset: Some(port_mapping_enum_Reset),
    Clone: Some(port_mapping_enum_Clone),
};

/// port.c:1555 `static const IStaticPortMappingCollectionVtbl static_ports_vtbl`  (slot order: rust:types_amd64.rs)
pub static static_ports_vtbl: IStaticPortMappingCollectionVtbl = IStaticPortMappingCollectionVtbl {
    QueryInterface: Some(static_ports_QueryInterface),
    AddRef: Some(static_ports_AddRef),
    Release: Some(static_ports_Release),
    GetTypeInfoCount: Some(static_ports_GetTypeInfoCount),
    GetTypeInfo: Some(static_ports_GetTypeInfo),
    GetIDsOfNames: Some(static_ports_GetIDsOfNames),
    Invoke: Some(static_ports_Invoke),
    get__NewEnum: Some(static_ports__NewEnum),
    get_Item: Some(static_ports_get_Item),
    get_Count: Some(static_ports_get_Count),
    Remove: Some(static_ports_Remove),
    Add: Some(static_ports_Add),
};

/// port.c:1889 `static const INetFwOpenPortVtbl fw_port_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_port_vtbl: INetFwOpenPortVtbl = INetFwOpenPortVtbl {
    QueryInterface: Some(fw_port_QueryInterface),
    AddRef: Some(fw_port_AddRef),
    Release: Some(fw_port_Release),
    GetTypeInfoCount: Some(fw_port_GetTypeInfoCount),
    GetTypeInfo: Some(fw_port_GetTypeInfo),
    GetIDsOfNames: Some(fw_port_GetIDsOfNames),
    Invoke: Some(fw_port_Invoke),
    get_Name: Some(fw_port_get_Name),
    put_Name: Some(fw_port_put_Name),
    get_IpVersion: Some(fw_port_get_IpVersion),
    put_IpVersion: Some(fw_port_put_IpVersion),
    get_Protocol: Some(fw_port_get_Protocol),
    put_Protocol: Some(fw_port_put_Protocol),
    get_Port: Some(fw_port_get_Port),
    put_Port: Some(fw_port_put_Port),
    get_Scope: Some(fw_port_get_Scope),
    put_Scope: Some(fw_port_put_Scope),
    get_RemoteAddresses: Some(fw_port_get_RemoteAddresses),
    put_RemoteAddresses: Some(fw_port_put_RemoteAddresses),
    get_Enabled: Some(fw_port_get_Enabled),
    put_Enabled: Some(fw_port_put_Enabled),
    get_BuiltIn: Some(fw_port_get_BuiltIn),
};

/// port.c:2128 `static const INetFwOpenPortsVtbl fw_ports_vtbl`  (slot order: rust:types_amd64.rs)
pub static fw_ports_vtbl: INetFwOpenPortsVtbl = INetFwOpenPortsVtbl {
    QueryInterface: Some(fw_ports_QueryInterface),
    AddRef: Some(fw_ports_AddRef),
    Release: Some(fw_ports_Release),
    GetTypeInfoCount: Some(fw_ports_GetTypeInfoCount),
    GetTypeInfo: Some(fw_ports_GetTypeInfo),
    GetIDsOfNames: Some(fw_ports_GetIDsOfNames),
    Invoke: Some(fw_ports_Invoke),
    get_Count: Some(fw_ports_get_Count),
    Add: Some(fw_ports_Add),
    Remove: Some(fw_ports_Remove),
    Item: Some(fw_ports_Item),
    get__NewEnum: Some(fw_ports_get__NewEnum),
};

/// port.c:2299 `static const IUPnPNATVtbl upnpnat_vtbl`  (slot order: rust:types_amd64.rs)
pub static upnpnat_vtbl: IUPnPNATVtbl = IUPnPNATVtbl {
    QueryInterface: Some(upnpnat_QueryInterface),
    AddRef: Some(upnpnat_AddRef),
    Release: Some(upnpnat_Release),
    GetTypeInfoCount: Some(upnpnat_GetTypeInfoCount),
    GetTypeInfo: Some(upnpnat_GetTypeInfo),
    GetIDsOfNames: Some(upnpnat_GetIDsOfNames),
    Invoke: Some(upnpnat_Invoke),
    get_StaticPortMappingCollection: Some(upnpnat_get_StaticPortMappingCollection),
    get_DynamicPortMappingCollection: Some(upnpnat_get_DynamicPortMappingCollection),
    get_NATEventManager: Some(upnpnat_get_NATEventManager),
};
