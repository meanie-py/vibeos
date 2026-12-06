use crate::rpcrt4::cstub::CStdStubBuffer_GetServerInfo;
use crate::rpcrt4::ndr_marshall::ComplexStructSize;
use crate::rpcrt4::rpcrt4_main::I_RpcAllocate;
use crate::rpcrt4::rpc_message::I_RpcAsyncSetHandle;
use crate::rpcrt4::rpcrt4_main::I_RpcFree;
use crate::rpcrt4::rpc_message::I_RpcGetBuffer;
use crate::rpcrt4::rpc_server::I_RpcGetCurrentCallHandle;
use crate::rpcrt4::rpc_message::I_RpcReceive;
use crate::rpcrt4::rpc_message::I_RpcSend;
use crate::rpcrt4::ndr_contexthandle::NDRCContextBinding;
use crate::rpcrt4::ndr_marshall::NdrAllocate;
use crate::rpcrt4::ndr_marshall::NdrClearOutParameters;
use crate::rpcrt4::ndr_clientserver::NdrClientInitializeNew;
use crate::rpcrt4::ndr_marshall::NdrContextHandleInitialize;
use crate::rpcrt4::ndr_marshall::NdrConvert;
use crate::rpcrt4::ndr_marshall::NdrCorrelationFree;
use crate::rpcrt4::ndr_marshall::NdrCorrelationInitialize;
use crate::rpcrt4::ndr_clientserver::NdrFreeBuffer;
use crate::rpcrt4::ndr_fullpointer::NdrFullPointerXlatFree;
use crate::rpcrt4::ndr_fullpointer::NdrFullPointerXlatInit;
use crate::rpcrt4::ndr_clientserver::NdrGetBuffer;
use crate::rpcrt4::ndr_clientserver::NdrMapCommAndFaultStatus;
use crate::rpcrt4::cproxy::NdrProxyErrorHandler;
use crate::rpcrt4::cproxy::NdrProxyFreeBuffer;
use crate::rpcrt4::cproxy::NdrProxyGetBuffer;
use crate::rpcrt4::cproxy::NdrProxyInitialize;
use crate::rpcrt4::cproxy::NdrProxySendReceive;
use crate::rpcrt4::ndr_clientserver::NdrSendReceive;
use crate::rpcrt4::ndr_clientserver::NdrServerInitializeNew;
use crate::rpcrt4::cstub::NdrStubGetBuffer;
use crate::rpcrt4::cstub::NdrStubInitialize;
use crate::rpcrt4::rpc_async::RpcAsyncInitializeHandle;
use crate::rpcrt4::rpcrt4_main::RpcRaiseException;
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
// @c2rust file-scope data (compiler-exact tables/statics)
static mut ndr_syntax_id: RPC_SYNTAX_IDENTIFIER = _RPC_SYNTAX_IDENTIFIER {
    SyntaxGUID: _GUID {
        Data1: 0x8a885d04 as ::core::ffi::c_uint,
        Data2: 0x1ceb as ::core::ffi::c_ushort,
        Data3: 0x11c9 as ::core::ffi::c_ushort,
        Data4: [
            0x9f as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0xe8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0x8 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0x2b as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0x10 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0x48 as ::core::ffi::c_int as ::core::ffi::c_uchar,
            0x60 as ::core::ffi::c_int as ::core::ffi::c_uchar,
        ],
    },
    SyntaxVersion: _RPC_VERSION {
        MajorVersion: 2 as ::core::ffi::c_ushort,
        MinorVersion: 0 as ::core::ffi::c_ushort,
    },
};

pub const NDR_TABLE_MASK: u32 = 127;

#[repr(C)]
pub struct ndr_client_call_ctx {
    pub stub_msg: *mut MIDL_STUB_MESSAGE,
    pub Oif_flags: INTERPRETER_OPT_FLAGS,
    pub ext_flags: INTERPRETER_OPT_FLAGS2,
    pub proc_header: *const NDR_PROC_HEADER,
    pub This: *mut core::ffi::c_void,
    pub handle_format: PFORMAT_STRING,
    pub hbinding: handle_t,
}
unsafe extern "C" fn is_oicf_stubdesc(pStubDesc: PMIDL_STUB_DESC) -> BOOL {
    return ((*pStubDesc).Version >= 0x20000 as ULONG) as BOOL;
}

unsafe extern "C" fn call_buffer_sizer(pStubMsg: PMIDL_STUB_MESSAGE, mut pMemory: *mut u8, param: *const NDR_PARAM_OIF) {
    let mut pFormat: PFORMAT_STRING = core::ptr::null_mut();
    let mut m: NDR_BUFFERSIZE = None;
    if core::ptr::addr_of!((*param).attr).read_unaligned().IsBasetype() != 0 {
        pFormat = core::ptr::addr_of!((*param).u.type_format_char) as PFORMAT_STRING;
        if core::ptr::addr_of!((*param).attr).read_unaligned().IsSimpleRef() != 0 {
            pMemory = *(pMemory as *mut *mut u8);
        }
    } else {
        pFormat = (*(*pStubMsg).StubDesc).pFormatTypes.offset((*param).u.type_offset as isize) as PFORMAT_STRING;
        if core::ptr::addr_of!((*param).attr).read_unaligned().IsByValue() == 0 {
            pMemory = *(pMemory as *mut *mut u8);
        }
    }
    m = *(core::ptr::addr_of!(NdrBufferSizer) as *const NDR_BUFFERSIZE).offset(
        (*pFormat.offset(0 as isize) as i32 & (NDR_TABLE_MASK as i32)) as isize,
    );
    if m.is_some() {
        let m = m.unwrap_unchecked();
        m(pStubMsg, pMemory, pFormat);
    } else {
        FIXME!(
            "format type 0x%x not implemented\n",
            *pFormat.offset(0) as i32
        );
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }
}

unsafe extern "C" fn call_marshaller(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut param: *const NDR_PARAM_OIF,
) -> *mut ::core::ffi::c_uchar {
    let mut pFormat: PFORMAT_STRING = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut m: NDR_MARSHALL = None;
    if (&raw const (*param).attr).read_unaligned().IsBasetype() != 0 {
        pFormat = &raw const (*param).u.type_format_char as PFORMAT_STRING;
        if (&raw const (*param).attr).read_unaligned().IsSimpleRef() != 0 {
            pMemory = *(pMemory as *mut *mut ::core::ffi::c_uchar);
        }
    } else {
        pFormat = (*(*pStubMsg).StubDesc)
            .pFormatTypes
            .offset((*param).u.type_offset as isize)
            as *const ::core::ffi::c_uchar as PFORMAT_STRING;
        if (&raw const (*param).attr).read_unaligned().IsByValue() == 0 {
            pMemory = *(pMemory as *mut *mut ::core::ffi::c_uchar);
        }
    }
    m = *(&raw const NdrMarshaller as *const NDR_MARSHALL).offset(
        (*pFormat.offset(0 as isize) as ::core::ffi::c_int
            & (NDR_TABLE_MASK as i32)) as isize,
    );
    if let Some(m) = m {
        return m(pStubMsg, pMemory, pFormat);
    } else {
        WINE_FIXME!("format type 0x%x not implemented\n", *pFormat.offset(0 as isize) as ::core::ffi::c_int);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
        return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
}

unsafe extern "C" fn call_unmarshaller(
    pStubMsg: PMIDL_STUB_MESSAGE,
    mut ppMemory: *mut *mut ::core::ffi::c_uchar,
    param: *const NDR_PARAM_OIF,
    fMustAlloc: ::core::ffi::c_uchar,
) -> *mut ::core::ffi::c_uchar {
    let mut pFormat: PFORMAT_STRING = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut m: NDR_UNMARSHALL = None;
    if (&raw const (*param).attr).read_unaligned().IsBasetype() != 0 {
        pFormat = &raw const (*param).u.type_format_char as PFORMAT_STRING;
        if (&raw const (*param).attr).read_unaligned().IsSimpleRef() != 0 {
            ppMemory = *ppMemory as *mut *mut ::core::ffi::c_uchar;
        }
    } else {
        pFormat = (*(*pStubMsg).StubDesc)
            .pFormatTypes
            .offset((*param).u.type_offset as isize)
            as *const ::core::ffi::c_uchar as PFORMAT_STRING;
        if (&raw const (*param).attr).read_unaligned().IsByValue() == 0 {
            ppMemory = *ppMemory as *mut *mut ::core::ffi::c_uchar;
        }
    }
    m = *(&raw const NdrUnmarshaller as *const NDR_UNMARSHALL).offset(
        (*pFormat.offset(0 as isize) as ::core::ffi::c_int
            & (NDR_TABLE_MASK as i32)) as isize,
    );
    if m.is_some() {
        return (m.unwrap_unchecked())(pStubMsg, ppMemory, pFormat, fMustAlloc);
    } else {
        WINE_FIXME!("format type 0x%x not implemented\n", *pFormat.offset(0 as isize) as ::core::ffi::c_int);
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
        return ::core::ptr::null_mut::<::core::ffi::c_uchar>();
    }
}

unsafe extern "C" fn call_freer(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pMemory: *mut ::core::ffi::c_uchar,
    mut param: *const NDR_PARAM_OIF,
) {
    let mut pFormat: PFORMAT_STRING = ::core::ptr::null::<::core::ffi::c_uchar>();
    let mut m: NDR_FREE = None;
    let attr = ::core::ptr::read_unaligned(::core::ptr::addr_of!((*param).attr));
    if attr.IsBasetype() != 0 {
        return;
    }
    pFormat = (*(*pStubMsg).StubDesc)
        .pFormatTypes
        .offset((*param).u.type_offset as isize) as *const ::core::ffi::c_uchar
        as PFORMAT_STRING;
    if attr.IsByValue() == 0 {
        pMemory = *(pMemory as *mut *mut ::core::ffi::c_uchar);
    }
    m = *(&raw const NdrFreer as *const NDR_FREE).offset(
        (*pFormat.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & (NDR_TABLE_MASK as i32)) as isize,
    );
    if let Some(m) = m {
        m(pStubMsg, pMemory, pFormat);
    }
}

unsafe extern "C" fn calc_arg_size(pStubMsg: *mut MIDL_STUB_MESSAGE, mut pFormat: PFORMAT_STRING) -> DWORD {
    let mut size: DWORD = 0;
    match (*pFormat) as u32 {
        FC_RP => {
            if (*pFormat.offset(1 as isize) as i32 & FC_SIMPLE_POINTER as i32) != 0 {
                size = 0 as DWORD;
            } else {
                size = calc_arg_size(
                    pStubMsg,
                    pFormat
                        .offset(2 as isize)
                        .offset(*(pFormat.offset(2 as isize) as *const SHORT) as isize),
                );
            }
        }
        FC_STRUCT | FC_PSTRUCT => {
            size = (*(pFormat.offset(2 as isize) as *const WORD)) as DWORD;
        }
        FC_BOGUS_STRUCT => {
            size = (*(pFormat.offset(2 as isize) as *const WORD)) as DWORD;
            if *(pFormat.offset(4 as isize) as *const WORD) != 0 {
                FIXME!("Unhandled conformant description\n");
            }
        }
        FC_CARRAY | FC_CVARRAY => {
            size = (*(pFormat.offset(2 as isize) as *const WORD)) as DWORD;
            ComputeConformance(
                pStubMsg,
                core::ptr::null_mut(),
                pFormat.offset(4 as isize),
                0,
            );
            size = size.wrapping_mul((*pStubMsg).MaxCount as DWORD);
        }
        FC_SMFARRAY | FC_SMVARRAY => {
            size = (*(pFormat.offset(2 as isize) as *const WORD)) as DWORD;
        }
        FC_LGFARRAY | FC_LGVARRAY => {
            size = *(pFormat.offset(2 as isize) as *const DWORD);
        }
        FC_BOGUS_ARRAY => {
            pFormat = ComputeConformance(
                pStubMsg,
                core::ptr::null_mut(),
                pFormat.offset(4 as isize),
                (*(pFormat.offset(2 as isize) as *const WORD)) as ULONG,
            );
            pFormat = ComputeVariance(
                pStubMsg,
                core::ptr::null_mut(),
                pFormat,
                (*pStubMsg).MaxCount as ULONG,
            );
            size = ComplexStructSize(pStubMsg, pFormat) as DWORD;
            size = size.wrapping_mul((*pStubMsg).MaxCount as DWORD);
        }
        FC_USER_MARSHAL => {
            size = (*(pFormat.offset(4 as isize) as *const WORD)) as DWORD;
        }
        FC_CSTRING => {
            size = (*(pFormat.offset(2 as isize) as *const WORD)) as DWORD;
        }
        FC_WSTRING => {
            size = ((*(pFormat.offset(2 as isize) as *const WORD)) as usize)
                .wrapping_mul(core::mem::size_of::<WCHAR>()) as DWORD;
        }
        FC_C_CSTRING | FC_C_WSTRING => {
            if (*pFormat) as u32 == FC_C_CSTRING {
                size = core::mem::size_of::<CHAR>() as DWORD;
            } else {
                size = core::mem::size_of::<WCHAR>() as DWORD;
            }
            if *pFormat.offset(1 as isize) as i32 == FC_STRING_SIZED as i32 {
                ComputeConformance(
                    pStubMsg,
                    core::ptr::null_mut(),
                    pFormat.offset(2 as isize),
                    0,
                );
            } else {
                (*pStubMsg).MaxCount = 0 as ULONG_PTR;
            }
            size = size.wrapping_mul((*pStubMsg).MaxCount as DWORD);
        }
        FC_NON_ENCAPSULATED_UNION => {
            let offset: DWORD = (*(pFormat
                .offset(6 as isize)
                .offset((*pStubMsg).CorrDespIncrement as isize) as *const WORD)) as DWORD;
            size = (*(pFormat
                .offset(8 as isize)
                .offset((*pStubMsg).CorrDespIncrement as isize)
                .offset(offset as isize) as *const WORD)) as DWORD;
        }
        FC_UP | FC_OP | FC_FP | FC_IP => {
            size = core::mem::size_of::<*mut core::ffi::c_void>() as DWORD;
        }
        _ => {
            FIXME!("Unhandled type %02x\n", *pFormat as i32);
            size = core::mem::size_of::<*mut core::ffi::c_void>() as DWORD;
        }
    }
    return size;
}

#[no_mangle]
pub unsafe extern "system" fn NdrRpcSmSetClientToOsf(pMessage: PMIDL_STUB_MESSAGE) {}

unsafe extern "C" fn debugstr_PROC_PF(param_attributes: PARAM_ATTRIBUTES) -> *const core::ffi::c_char {
    let mut buffer: [core::ffi::c_char; 160] = [0; 160];

    buffer[0] = 0;
    if param_attributes.MustSize() != 0 {
        strcat(buffer.as_mut_ptr(), b" MustSize\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.MustFree() != 0 {
        strcat(buffer.as_mut_ptr(), b" MustFree\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.IsPipe() != 0 {
        strcat(buffer.as_mut_ptr(), b" IsPipe\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.IsIn() != 0 {
        strcat(buffer.as_mut_ptr(), b" IsIn\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.IsOut() != 0 {
        strcat(buffer.as_mut_ptr(), b" IsOut\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.IsReturn() != 0 {
        strcat(buffer.as_mut_ptr(), b" IsReturn\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.IsBasetype() != 0 {
        strcat(buffer.as_mut_ptr(), b" IsBasetype\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.IsByValue() != 0 {
        strcat(buffer.as_mut_ptr(), b" IsByValue\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.IsSimpleRef() != 0 {
        strcat(buffer.as_mut_ptr(), b" IsSimpleRef\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.IsDontCallFreeInst() != 0 {
        strcat(buffer.as_mut_ptr(), b" IsDontCallFreeInst\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.SaveForAsyncFinish() != 0 {
        strcat(buffer.as_mut_ptr(), b" SaveForAsyncFinish\0".as_ptr() as *const core::ffi::c_char);
    }
    if param_attributes.ServerAllocSize() != 0 {
        sprintf(
            buffer.as_mut_ptr().offset(strlen(buffer.as_mut_ptr()) as isize),
            b" ServerAllocSize = %d\0".as_ptr() as *const core::ffi::c_char,
            (param_attributes.ServerAllocSize() as core::ffi::c_int) * 8,
        );
    }
    return if buffer[0] != 0 {
        wine_dbg_sprintf(
            b"%s\0".as_ptr() as *const core::ffi::c_char,
            buffer.as_mut_ptr().offset(1 as isize),
        )
    } else {
        b"\0".as_ptr() as *const core::ffi::c_char
    };
}

unsafe extern "C" fn debugstr_INTERPRETER_OPT_FLAGS(Oi2Flags: INTERPRETER_OPT_FLAGS) -> *const core::ffi::c_char {
    let mut buffer: [core::ffi::c_char; 160] = [0; 160];

    buffer[0 as usize] = 0 as core::ffi::c_char;
    if Oi2Flags.ServerMustSize() != 0 {
        strcat(
            core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char,
            b" ServerMustSize\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    if Oi2Flags.ClientMustSize() != 0 {
        strcat(
            core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char,
            b" ClientMustSize\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    if Oi2Flags.HasReturn() != 0 {
        strcat(
            core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char,
            b" HasReturn\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    if Oi2Flags.HasPipes() != 0 {
        strcat(
            core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char,
            b" HasPipes\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    if Oi2Flags.Unused() != 0 {
        strcat(
            core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char,
            b" Unused\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    if Oi2Flags.HasAsyncUuid() != 0 {
        strcat(
            core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char,
            b" HasAsyncUuid\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    if Oi2Flags.HasExtensions() != 0 {
        strcat(
            core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char,
            b" HasExtensions\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    if Oi2Flags.HasAsyncHandle() != 0 {
        strcat(
            core::ptr::addr_of_mut!(buffer) as *mut core::ffi::c_char,
            b" HasAsyncHandle\0".as_ptr() as *const core::ffi::c_char,
        );
    }
    return if buffer[0 as usize] as core::ffi::c_int != 0 {
        wine_dbg_sprintf(
            b"%s\0".as_ptr() as *const core::ffi::c_char,
            (buffer.as_mut_ptr() as *mut core::ffi::c_char).add(1), // buffer + 1: skip the leading space
        )
    } else {
        b"\0".as_ptr() as *const core::ffi::c_char
    };
}

unsafe extern "C" fn get_handle_desc_size(proc_header: *const NDR_PROC_HEADER, format: PFORMAT_STRING) -> usize {
    if (*proc_header).handle_type == 0 {
        if *format as ::core::ffi::c_int == FC_BIND_PRIMITIVE as ::core::ffi::c_int {
            return ::core::mem::size_of::<NDR_EHD_PRIMITIVE>() as usize;
        } else if *format as ::core::ffi::c_int == FC_BIND_GENERIC as ::core::ffi::c_int {
            return ::core::mem::size_of::<NDR_EHD_GENERIC>() as usize;
        } else if *format as ::core::ffi::c_int == FC_BIND_CONTEXT as ::core::ffi::c_int {
            return ::core::mem::size_of::<NDR_EHD_CONTEXT>() as usize;
        }
    }
    return 0 as usize;
}

unsafe extern "C" fn client_get_handle(
    pStubMsg: *const MIDL_STUB_MESSAGE,
    pProcHeader: *const NDR_PROC_HEADER,
    pFormat: PFORMAT_STRING,
) -> handle_t {
    /* binding */
    match ((*pProcHeader).handle_type) as u32 {
        /* explicit binding: parse additional section */
        0 => {
            match (*pFormat) as u32 {
                FC_BIND_PRIMITIVE => {
                    /* explicit primitive */
                    let pDesc: *const NDR_EHD_PRIMITIVE = pFormat as *const NDR_EHD_PRIMITIVE;
                    if (*pDesc).flag != 0 {
                        /* pointer to binding */
                        return **(ARG_FROM_OFFSET!((*pStubMsg).StackTop, (*pDesc).offset as isize)
                            as *mut *mut handle_t);
                    } else {
                        return *(ARG_FROM_OFFSET!((*pStubMsg).StackTop, (*pDesc).offset as isize)
                            as *mut handle_t);
                    }
                }
                FC_BIND_GENERIC => {
                    /* explicit generic */
                    let pDesc: *const NDR_EHD_GENERIC = pFormat as *const NDR_EHD_GENERIC;
                    let mut pObject: *mut core::ffi::c_void = core::ptr::null_mut();
                    let mut pArg: *mut core::ffi::c_void = core::ptr::null_mut();
                    let mut pGenPair: *const GENERIC_BINDING_ROUTINE_PAIR = core::ptr::null();

                    if ((*pDesc).flag_and_size & (HANDLE_PARAM_IS_VIA_PTR as u8)) != 0 {
                        pArg = *(ARG_FROM_OFFSET!((*pStubMsg).StackTop, (*pDesc).offset as isize)
                            as *mut *mut core::ffi::c_void);
                    } else {
                        pArg = ARG_FROM_OFFSET!((*pStubMsg).StackTop, (*pDesc).offset as isize)
                            as *mut core::ffi::c_void;
                    }
                    memcpy(
                        core::ptr::addr_of_mut!(pObject) as *mut core::ffi::c_void,
                        pArg,
                        ((*pDesc).flag_and_size & 0xf) as usize,
                    );
                    pGenPair = (*(*pStubMsg).StubDesc)
                        .aGenericBindingRoutinePairs
                        .offset((*pDesc).binding_routine_pair_index as isize);
                    return (*pGenPair).pfnBind.unwrap_unchecked()(pObject);
                }
                FC_BIND_CONTEXT => {
                    /* explicit context */
                    let pDesc: *const NDR_EHD_CONTEXT = pFormat as *const NDR_EHD_CONTEXT;
                    let mut context_handle: NDR_CCONTEXT = core::ptr::null_mut();

                    if ((*pDesc).flags & (HANDLE_PARAM_IS_VIA_PTR as u8)) != 0 {
                        context_handle = **(ARG_FROM_OFFSET!((*pStubMsg).StackTop, (*pDesc).offset as isize)
                            as *mut *mut NDR_CCONTEXT);
                    } else {
                        context_handle = *(ARG_FROM_OFFSET!((*pStubMsg).StackTop, (*pDesc).offset as isize)
                            as *mut NDR_CCONTEXT);
                    }

                    if !context_handle.is_null() {
                        return NDRCContextBinding(context_handle);
                    } else if ((*pDesc).flags & (NDR_CONTEXT_HANDLE_CANNOT_BE_NULL as u8)) != 0 {
                        ERR!("null context handle isn't allowed\n");
                        RpcRaiseException((RPC_X_SS_IN_NULL_CONTEXT) as RPC_STATUS);
                    }
                    /* FIXME: should we store this structure in stubMsg.pContext? */
                    return core::ptr::null_mut();
                }
                _ => {
                    ERR!(
                        "bad explicit binding handle type (0x%02x)\n",
                        (*pProcHeader).handle_type as core::ffi::c_uint
                    );
                    RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
                }
            }
        }
        /* implicit generic */
        FC_BIND_GENERIC => {
            FIXME!("FC_BIND_GENERIC\n");
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS); /* FIXME: remove when implemented */
        }
        /* implicit primitive */
        FC_BIND_PRIMITIVE => {
            TRACE!("Implicit primitive handle\n");
            return *(*(*pStubMsg).StubDesc).IMPLICIT_HANDLE_INFO.pPrimitiveHandle;
        }
        /* implicit callback */
        FC_CALLBACK_HANDLE => {
            TRACE!("FC_CALLBACK_HANDLE\n");
            /* server calls callback procedures only in response to remote call, and most recent
               binding handle is used. Calling back to a client can potentially result in another
               callback with different current handle. */
            return I_RpcGetCurrentCallHandle();
        }
        /* implicit auto handle */
        FC_AUTO_HANDLE => {
            /* strictly speaking, it isn't necessary to set hBinding here
             * since it isn't actually used (hence the automatic in its name),
             * but then why does MIDL generate a valid entry in the
             * MIDL_STUB_DESC for it? */
            TRACE!("Implicit auto handle\n");
            return *(*(*pStubMsg).StubDesc).IMPLICIT_HANDLE_INFO.pAutoHandle;
        }
        _ => {
            ERR!(
                "bad implicit binding handle type (0x%02x)\n",
                (*pProcHeader).handle_type as core::ffi::c_uint
            );
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
        }
    }
    return core::ptr::null_mut();
}

unsafe extern "C" fn client_free_handle(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pProcHeader: *const NDR_PROC_HEADER,
    pFormat: PFORMAT_STRING,
    hBinding: handle_t,
) {
    /* binding */
    match ((*pProcHeader).handle_type as i32) as u32 {
        /* explicit binding: parse additional section */
        0 => match (*pFormat as i32) as u32 {
            FC_BIND_GENERIC => {
                /* explicit generic */
                let pDesc: *const NDR_EHD_GENERIC = pFormat as *const NDR_EHD_GENERIC;
                let mut pObject: *mut core::ffi::c_void = core::ptr::null_mut();
                let mut pArg: *mut core::ffi::c_void;
                let mut pGenPair: *const GENERIC_BINDING_ROUTINE_PAIR;

                if ((*pDesc).flag_and_size as i32 & (HANDLE_PARAM_IS_VIA_PTR as i32)) != 0 {
                    pArg = *(ARG_FROM_OFFSET!((*pStubMsg).StackTop, (*pDesc).offset)
                        as *mut *mut core::ffi::c_void);
                } else {
                    pArg = ARG_FROM_OFFSET!((*pStubMsg).StackTop, (*pDesc).offset)
                        as *mut core::ffi::c_void;
                }
                memcpy(
                    core::ptr::addr_of_mut!(pObject) as *mut core::ffi::c_void,
                    pArg,
                    ((*pDesc).flag_and_size as usize) & 0xf,
                );
                pGenPair = (*(*pStubMsg).StubDesc)
                    .aGenericBindingRoutinePairs
                    .offset((*pDesc).binding_routine_pair_index as isize);
                if !hBinding.is_null() {
                    ((*pGenPair).pfnUnbind.unwrap_unchecked())(pObject, (hBinding).cast());
                }
            }
            FC_BIND_CONTEXT | FC_BIND_PRIMITIVE => {
                /* explicit context / explicit primitive */
            }
            _ => {
                ERR!(
                    "bad explicit binding handle type (0x%02x)\n",
                    (*pProcHeader).handle_type as i32
                );
                RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
            }
        },
        FC_BIND_GENERIC => {
            /* implicit generic */
            FIXME!("FC_BIND_GENERIC\n");
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS); /* FIXME: remove when implemented */
        }
        FC_CALLBACK_HANDLE | FC_BIND_PRIMITIVE | FC_AUTO_HANDLE => {
            /* implicit callback / implicit primitive / implicit auto handle */
        }
        _ => {
            ERR!(
                "bad implicit binding handle type (0x%02x)\n",
                (*pProcHeader).handle_type as i32
            );
            RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
        }
    }
}

unsafe extern "C" fn param_needs_alloc(mut attr: PARAM_ATTRIBUTES) -> BOOL {
    return (attr.IsOut() as ::core::ffi::c_int != 0
        && attr.IsIn() == 0
        && attr.IsBasetype() == 0
        && attr.IsByValue() == 0) as ::core::ffi::c_int;
}

unsafe extern "C" fn param_is_out_basetype(attr: PARAM_ATTRIBUTES) -> BOOL {
    return (attr.IsOut() as i32 != 0
        && attr.IsIn() as i32 == 0
        && attr.IsBasetype() as i32 != 0
        && attr.IsSimpleRef() as i32 != 0) as i32;
}

unsafe extern "C" fn basetype_arg_size(fc: u8) -> size_t {
    match (fc) as u32 {
        FC_BYTE | FC_CHAR | FC_SMALL | FC_USMALL => {
            return ::core::mem::size_of::<core::ffi::c_char>() as size_t;
        }
        FC_WCHAR | FC_SHORT | FC_USHORT => {
            return ::core::mem::size_of::<core::ffi::c_short>() as size_t;
        }
        FC_LONG | FC_ULONG | FC_ENUM16 | FC_ENUM32 | FC_ERROR_STATUS_T => {
            return ::core::mem::size_of::<core::ffi::c_int>() as size_t;
        }
        FC_FLOAT => {
            return ::core::mem::size_of::<core::ffi::c_float>() as size_t;
        }
        FC_HYPER => {
            return ::core::mem::size_of::<LONGLONG>() as size_t;
        }
        FC_DOUBLE => {
            return ::core::mem::size_of::<core::ffi::c_double>() as size_t;
        }
        FC_INT3264 | FC_UINT3264 => {
            return ::core::mem::size_of::<INT_PTR>() as size_t;
        }
        _ => {
            FIXME!("Unhandled basetype %#x.\n", fc as core::ffi::c_uint);
            return 0 as size_t;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn client_do_args(
    mut pStubMsg: PMIDL_STUB_MESSAGE,
    mut pFormat: PFORMAT_STRING,
    mut phase: stubless_phase,
    mut fpu_args: BOOLEAN,
    mut number_of_params: ::core::ffi::c_ushort,
    mut pRetVal: *mut ::core::ffi::c_uchar,
) {
    let mut params: *const NDR_PARAM_OIF = pFormat as *const NDR_PARAM_OIF;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < number_of_params as ::core::ffi::c_uint {
        let attr = (*params.offset(i as isize)).attr;
        let mut pArg: *mut ::core::ffi::c_uchar = (*pStubMsg)
            .StackTop
            .offset((*params.offset(i as isize)).stack_offset as ::core::ffi::c_int as isize);
        let mut pTypeFormat: PFORMAT_STRING = (*(*pStubMsg).StubDesc)
            .pFormatTypes
            .offset((*params.offset(i as isize)).u.type_offset as isize)
            as *const ::core::ffi::c_uchar;
        if cfg!(not(target_arch = "x86")) {
            let mut f: f32 = 0.0;
            if attr.IsBasetype() as ::core::ffi::c_int != 0
                && (*params.offset(i as isize)).u.type_format_char as ::core::ffi::c_int
                    == FC_FLOAT as ::core::ffi::c_int
                && attr.IsSimpleRef() as ::core::ffi::c_int == 0
                && fpu_args == 0
            {
                f = *(pArg as *mut f64) as f32;
                pArg = core::ptr::addr_of_mut!(f) as *mut ::core::ffi::c_uchar;
            }
        }
        WINE_TRACE!("param[%d]: %p type %02x %s\n", i, pArg, if attr.IsBasetype() as ::core::ffi::c_int != 0 { (*params.offset(i as isize)).u.type_format_char as ::core::ffi::c_int } else { *pTypeFormat as ::core::ffi::c_int }, debugstr_PROC_PF(attr));
        match phase as ::core::ffi::c_uint {
            STUBLESS_INITOUT => {
                if !(*(pArg as *mut *mut ::core::ffi::c_uchar)).is_null() {
                    if param_needs_alloc(attr) != 0 {
                        memset(
                            *(pArg as *mut *mut ::core::ffi::c_uchar) as *mut ::core::ffi::c_void,
                            0 as ::core::ffi::c_int,
                            calc_arg_size(pStubMsg as *mut MIDL_STUB_MESSAGE, pTypeFormat)
                                as size_t,
                        );
                    } else if param_is_out_basetype(attr) != 0 {
                        memset(
                            *(pArg as *mut *mut ::core::ffi::c_uchar) as *mut ::core::ffi::c_void,
                            0 as ::core::ffi::c_int,
                            basetype_arg_size((*params.offset(i as isize)).u.type_format_char),
                        );
                    }
                }
            }
            STUBLESS_CALCSIZE => {
                if attr.IsSimpleRef() as ::core::ffi::c_int != 0
                    && (*(pArg as *mut *mut ::core::ffi::c_uchar)).is_null()
                {
                    RpcRaiseException(RPC_X_NULL_REF_POINTER as RPC_STATUS);
                }
                if attr.IsIn() != 0 {
                    call_buffer_sizer(
                        pStubMsg,
                        pArg,
                        params.offset(i as isize) as *const NDR_PARAM_OIF,
                    );
                }
            }
            STUBLESS_MARSHAL => {
                if attr.IsIn() != 0 {
                    call_marshaller(
                        pStubMsg,
                        pArg,
                        params.offset(i as isize) as *const NDR_PARAM_OIF,
                    );
                }
            }
            STUBLESS_UNMARSHAL => {
                if attr.IsOut() != 0 {
                    if attr.IsReturn() as ::core::ffi::c_int != 0
                        && !pRetVal.is_null()
                    {
                        pArg = pRetVal;
                    }
                    call_unmarshaller(
                        pStubMsg,
                        core::ptr::addr_of_mut!(pArg),
                        params.offset(i as isize) as *const NDR_PARAM_OIF,
                        0 as ::core::ffi::c_uchar,
                    );
                }
            }
            STUBLESS_FREE => {
                if attr.IsBasetype() == 0
                    && attr.IsOut() as ::core::ffi::c_int != 0
                    && attr.IsByValue() == 0
                {
                    NdrClearOutParameters(
                        pStubMsg,
                        pTypeFormat,
                        *(pArg as *mut *mut ::core::ffi::c_uchar) as *mut ::core::ffi::c_void,
                    );
                }
            }
            _ => {
                RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
            }
        }
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" fn type_stack_size(fc: u8) -> u32 {
    match (fc) as u32 {
        FC_BYTE
        | FC_CHAR
        | FC_SMALL
        | FC_USMALL
        | FC_WCHAR
        | FC_SHORT
        | FC_USHORT
        | FC_LONG
        | FC_ULONG
        | FC_INT3264
        | FC_UINT3264
        | FC_ENUM16
        | FC_ENUM32
        | FC_FLOAT
        | FC_ERROR_STATUS_T
        | FC_IGNORE => {
            return core::mem::size_of::<*mut core::ffi::c_void>() as u32;
        }
        FC_DOUBLE => {
            return core::mem::size_of::<f64>() as u32;
        }
        FC_HYPER => {
            return core::mem::size_of::<ULONGLONG>() as u32;
        }
        _ => {
            ERR!("invalid base type 0x%x\n", fc as core::ffi::c_uint);
            RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
            0
        }
    }
}

unsafe extern "C" fn is_by_value(format: PFORMAT_STRING) -> BOOL {
    match (*format as i32) as u32 {
        FC_USER_MARSHAL | FC_STRUCT | FC_PSTRUCT | FC_CSTRUCT | FC_CPSTRUCT | FC_CVSTRUCT | FC_BOGUS_STRUCT => {
            return (TRUE) as BOOL;
        }
        _ => {
            return (FALSE) as BOOL;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn convert_old_args(
    pStubMsg: PMIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
    stack_size: ::core::ffi::c_uint,
    object_proc: BOOL,
    buffer: *mut ::core::ffi::c_void,
    size: ::core::ffi::c_uint,
    count: *mut ::core::ffi::c_uint,
) -> PFORMAT_STRING {
    let mut pFormat = pFormat;
    let args: *mut NDR_PARAM_OIF = buffer as *mut NDR_PARAM_OIF;
    let mut i: ::core::ffi::c_uint = 0;
    let mut stack_offset: ::core::ffi::c_uint = if object_proc != 0 {
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ::core::ffi::c_uint
    } else {
        0 as ::core::ffi::c_uint
    };

    i = 0 as ::core::ffi::c_uint;
    while stack_offset < stack_size {
        let param: *const NDR_PARAM_OI_BASETYPE = pFormat as *const NDR_PARAM_OI_BASETYPE;
        let other: *const NDR_PARAM_OI_OTHER = pFormat as *const NDR_PARAM_OI_OTHER;

        if (i as usize).wrapping_add(1 as usize)
            > (size as usize).wrapping_div(::core::mem::size_of::<NDR_PARAM_OIF>() as usize)
        {
            WINE_FIXME!("%u args not supported\n", i);
            RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
        }

        (*args.offset(i as isize)).stack_offset = stack_offset as ::core::ffi::c_ushort;
        memset(
            &raw mut (*args.offset(i as isize)).attr as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<PARAM_ATTRIBUTES>() as size_t,
        );

        let mut attr: PARAM_ATTRIBUTES =
            (&raw const (*args.offset(i as isize)).attr).read_unaligned();

        match ((*param).param_direction as ::core::ffi::c_int) as u32 {
            FC_IN_PARAM_BASETYPE => {
                attr.set_IsIn(1 as ::core::ffi::c_ushort);
                attr.set_IsBasetype(1 as ::core::ffi::c_ushort);
            }
            FC_RETURN_PARAM_BASETYPE => {
                attr.set_IsOut(1 as ::core::ffi::c_ushort);
                attr.set_IsReturn(1 as ::core::ffi::c_ushort);
                attr.set_IsBasetype(1 as ::core::ffi::c_ushort);
            }
            FC_IN_PARAM => {
                attr.set_IsIn(1 as ::core::ffi::c_ushort);
                attr.set_MustFree(1 as ::core::ffi::c_ushort);
            }
            FC_IN_PARAM_NO_FREE_INST => {
                attr.set_IsIn(1 as ::core::ffi::c_ushort);
                attr.set_IsDontCallFreeInst(1 as ::core::ffi::c_ushort);
            }
            FC_IN_OUT_PARAM => {
                attr.set_IsIn(1 as ::core::ffi::c_ushort);
                attr.set_IsOut(1 as ::core::ffi::c_ushort);
                attr.set_MustFree(1 as ::core::ffi::c_ushort);
            }
            FC_OUT_PARAM => {
                attr.set_IsOut(1 as ::core::ffi::c_ushort);
            }
            FC_RETURN_PARAM => {
                attr.set_IsOut(1 as ::core::ffi::c_ushort);
                attr.set_IsReturn(1 as ::core::ffi::c_ushort);
            }
            _ => {}
        }

        (&raw mut (*args.offset(i as isize)).attr).write_unaligned(attr);

        if attr.IsBasetype() != 0 {
            (*args.offset(i as isize)).u.type_format_char = (*param).type_format_char;
            stack_offset = stack_offset
                .wrapping_add(type_stack_size((*param).type_format_char));
            pFormat = pFormat.offset(
                ::core::mem::size_of::<NDR_PARAM_OI_BASETYPE>() as usize as isize,
            );
        } else {
            (*args.offset(i as isize)).u.type_offset = (*other).type_offset;
            attr.set_IsByValue(is_by_value(
                (*(*pStubMsg).StubDesc)
                    .pFormatTypes
                    .offset((*other).type_offset as isize)
                    as PFORMAT_STRING,
            ) as ::core::ffi::c_ushort);
            (&raw mut (*args.offset(i as isize)).attr).write_unaligned(attr);
            stack_offset = stack_offset.wrapping_add(
                ((*other).stack_size as usize)
                    .wrapping_mul(::core::mem::size_of::<*mut ::core::ffi::c_void>() as usize)
                    as ::core::ffi::c_uint,
            );
            pFormat = pFormat.offset(
                ::core::mem::size_of::<NDR_PARAM_OI_OTHER>() as usize as isize,
            );
        }
        i = i.wrapping_add(1);
    }
    *count = i;
    return args as PFORMAT_STRING;
}

unsafe extern "system" fn ndr_client_call_finally(normal: BOOL, arg: *mut ::core::ffi::c_void) {
    let ctx: *mut ndr_client_call_ctx = arg as *mut ndr_client_call_ctx;

    if (*ctx).ext_flags.HasNewCorrDesc() != 0 {
        /* free extra correlation package */
        NdrCorrelationFree((*ctx).stub_msg as PMIDL_STUB_MESSAGE);
    }

    if (*ctx).Oif_flags.HasPipes() != 0 {
        /* NdrPipesDone(...) */
    }

    /* free the full pointer translation tables */
    if (*(*ctx).proc_header).Oi_flags as ::core::ffi::c_int & (Oi_FULL_PTR_USED as i32) != 0 {
        NdrFullPointerXlatFree((*(*ctx).stub_msg).FullPtrXlatTables as PFULL_PTR_XLAT_TABLES);
    }

    /* free marshalling buffer */
    if (*(*ctx).proc_header).Oi_flags as ::core::ffi::c_int & (Oi_OBJECT_PROC as i32) != 0 {
        NdrProxyFreeBuffer((*ctx).This, (*ctx).stub_msg as PMIDL_STUB_MESSAGE);
    } else {
        NdrFreeBuffer((*ctx).stub_msg as PMIDL_STUB_MESSAGE);
        client_free_handle(
            (*ctx).stub_msg as PMIDL_STUB_MESSAGE,
            (*ctx).proc_header,
            (*ctx).handle_format,
            (*ctx).hbinding,
        );
    }
}

unsafe extern "C" fn ndr_client_call(
    stub_desc: *const MIDL_STUB_DESC,
    format: PFORMAT_STRING,
    handle_format: PFORMAT_STRING,
    stack_top: *mut *mut ::core::ffi::c_void,
    fpu_args: BOOLEAN,
    stub_msg: *mut MIDL_STUB_MESSAGE,
    procedure_number: ::core::ffi::c_ushort,
    stack_size: ::core::ffi::c_ushort,
    number_of_params: ::core::ffi::c_uint,
    Oif_flags: INTERPRETER_OPT_FLAGS,
    ext_flags: INTERPRETER_OPT_FLAGS2,
    proc_header: *const NDR_PROC_HEADER,
) -> LONG_PTR {
    let mut finally_ctx: ndr_client_call_ctx = core::mem::zeroed();
    let mut rpc_msg: RPC_MESSAGE = core::mem::zeroed();
    let mut hbinding: handle_t = core::ptr::null_mut();
    /* the value to return to the client from the remote procedure */
    let mut retval: LONG_PTR = 0 as LONG_PTR;
    /* the pointer to the object when in OLE mode */
    let mut This: *mut ::core::ffi::c_void = core::ptr::null_mut();
    /* correlation cache */
    let mut NdrCorrCache: [ULONG_PTR; 256] = [0; 256];

    /* create the full pointer translation tables, if requested */
    if (*proc_header).Oi_flags as ::core::ffi::c_int & (Oi_FULL_PTR_USED as i32) != 0 {
        (*stub_msg).FullPtrXlatTables =
            NdrFullPointerXlatInit(0, XLAT_CLIENT) as *mut _FULL_PTR_XLAT_TABLES;
    }

    if (*proc_header).Oi_flags as ::core::ffi::c_int & (Oi_OBJECT_PROC as i32) != 0 {
        /* object is always the first argument */
        This = *stack_top.offset(0 as isize);
        NdrProxyInitialize(
            This,
            core::ptr::addr_of_mut!(rpc_msg),
            stub_msg as PMIDL_STUB_MESSAGE,
            stub_desc as PMIDL_STUB_DESC,
            procedure_number as ::core::ffi::c_uint,
        );
    }

    finally_ctx.stub_msg = stub_msg;
    finally_ctx.Oif_flags = Oif_flags;
    finally_ctx.ext_flags = ext_flags;
    finally_ctx.proc_header = proc_header;
    finally_ctx.This = This;
    finally_ctx.handle_format = handle_format;
    finally_ctx.hbinding = hbinding;

    // __TRY { body } __FINALLY_CTX(ndr_client_call_finally, &finally_ctx): the buffer, the
    // binding handle and the full-pointer tables are released on BOTH paths -- when the
    // call raises (comm failure, server fault), the cleanup runs as the exception unwinds
    // to the caller's __EXCEPT in NdrpClientCall2, exactly as in the C.
    ntdll_sys::seh::try_finally(
        &mut retval,
        |retval| {
            let retval: *mut LONG_PTR = retval;
        if (*proc_header).Oi_flags as ::core::ffi::c_int & (Oi_OBJECT_PROC as i32) == 0 {
            NdrClientInitializeNew(
                core::ptr::addr_of_mut!(rpc_msg),
                stub_msg as PMIDL_STUB_MESSAGE,
                stub_desc as PMIDL_STUB_DESC,
                procedure_number as ::core::ffi::c_uint,
            );
        }

        (*stub_msg).StackTop = stack_top as *mut ::core::ffi::c_uchar;

        /* we only need a handle if this isn't an object method */
        if (*proc_header).Oi_flags as ::core::ffi::c_int & (Oi_OBJECT_PROC as i32) == 0 {
            hbinding = client_get_handle(stub_msg, proc_header, handle_format);
        }

        (*stub_msg).BufferLength = 0 as ULONG;

        /* store the RPC flags away */
        if (*proc_header).Oi_flags as ::core::ffi::c_int & (Oi_HAS_RPCFLAGS as i32) != 0 {
            rpc_msg.RpcFlags =
                (*(proc_header as *const NDR_PROC_HEADER_RPC)).rpc_flags as ULONG;
        }

        /* use alternate memory allocation routines */
        if (*proc_header).Oi_flags as ::core::ffi::c_int & (Oi_RPCSS_ALLOC_USED as i32) != 0 {
            NdrRpcSmSetClientToOsf(stub_msg as PMIDL_STUB_MESSAGE);
        }

        if Oif_flags.HasPipes() != 0 {
            RpcRaiseException(RPC_X_WRONG_STUB_VERSION as RPC_STATUS); /* FIXME: remove when implemented */
            /* init pipes package */
            /* NdrPipesInitialize(...) */
        }

        if ext_flags.HasNewCorrDesc() != 0 {
            /* initialize extra correlation package */
            NdrCorrelationInitialize(
                stub_msg as PMIDL_STUB_MESSAGE,
                core::ptr::addr_of_mut!(NdrCorrCache) as *mut ULONG_PTR as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<[ULONG_PTR; 256]>() as ULONG,
                0 as ULONG,
            );
            if ext_flags.Unused() as ::core::ffi::c_int & 0x2 as ::core::ffi::c_int != 0 {
                /* has range on conformance */
                (*stub_msg).CorrDespIncrement = 12 as ::core::ffi::c_uchar;
            }
        }

        /* order of phases:
         * 1. INITOUT - zero [out] parameters (proxies only)
         * 2. CALCSIZE - calculate the buffer size
         * 3. GETBUFFER - allocate the buffer
         * 4. MARSHAL - marshal [in] params into the buffer
         * 5. SENDRECEIVE - send/receive buffer
         * 6. UNMARSHAL - unmarshal [out] params from buffer
         * 7. FREE - clear [out] parameters (for proxies, and only on error)
         */

        /* 1. INITOUT */
        if (*proc_header).Oi_flags as ::core::ffi::c_int & (Oi_OBJECT_PROC as i32) != 0 {
            TRACE!("INITOUT\n");
            client_do_args(
                stub_msg as PMIDL_STUB_MESSAGE,
                format,
                STUBLESS_INITOUT,
                fpu_args,
                number_of_params as ::core::ffi::c_ushort,
                retval as *mut ::core::ffi::c_uchar,
            );
        }

        /* 2. CALCSIZE */
        TRACE!("CALCSIZE\n");
        client_do_args(
            stub_msg as PMIDL_STUB_MESSAGE,
            format,
            STUBLESS_CALCSIZE,
            fpu_args,
            number_of_params as ::core::ffi::c_ushort,
            retval as *mut ::core::ffi::c_uchar,
        );

        /* 3. GETBUFFER */
        TRACE!("GETBUFFER\n");
        if (*proc_header).Oi_flags as ::core::ffi::c_int & (Oi_OBJECT_PROC as i32) != 0 {
            NdrProxyGetBuffer(This, stub_msg as PMIDL_STUB_MESSAGE);
        } else if Oif_flags.HasPipes() != 0 {
            FIXME!("pipes not supported yet\n");
        } else if ((*proc_header).handle_type as ::core::ffi::c_int) as u32 == FC_AUTO_HANDLE {
            FIXME!("using auto handle - call NdrNsGetBuffer when it gets implemented\n");
        } else {
            NdrGetBuffer(
                stub_msg as PMIDL_STUB_MESSAGE,
                (*stub_msg).BufferLength,
                hbinding as RPC_BINDING_HANDLE,
            );
        }

        /* 4. MARSHAL */
        TRACE!("MARSHAL\n");
        client_do_args(
            stub_msg as PMIDL_STUB_MESSAGE,
            format,
            STUBLESS_MARSHAL,
            fpu_args,
            number_of_params as ::core::ffi::c_ushort,
            retval as *mut ::core::ffi::c_uchar,
        );

        /* 5. SENDRECEIVE */
        TRACE!("SENDRECEIVE\n");
        if (*proc_header).Oi_flags as ::core::ffi::c_int & (Oi_OBJECT_PROC as i32) != 0 {
            NdrProxySendReceive(This, stub_msg as PMIDL_STUB_MESSAGE);
        } else if Oif_flags.HasPipes() != 0 {
            /* NdrPipesSendReceive(...) */
            FIXME!("pipes not supported yet\n");
        } else if ((*proc_header).handle_type as ::core::ffi::c_int) as u32 == FC_AUTO_HANDLE {
            FIXME!("using auto handle - call NdrNsSendReceive when it gets implemented\n");
        } else {
            NdrSendReceive(stub_msg as PMIDL_STUB_MESSAGE, (*stub_msg).Buffer);
        }

        /* convert strings, floating point values and endianness into our
         * preferred format */
        if (rpc_msg.DataRepresentation as ::core::ffi::c_ulong & 0x0000FFFF as ::core::ffi::c_ulong)
            != NDR_LOCAL_DATA_REPRESENTATION
        {
            NdrConvert(stub_msg as PMIDL_STUB_MESSAGE, format);
        }

        /* 6. UNMARSHAL */
        TRACE!("UNMARSHAL\n");
        client_do_args(
            stub_msg as PMIDL_STUB_MESSAGE,
            format,
            STUBLESS_UNMARSHAL,
            fpu_args,
            number_of_params as ::core::ffi::c_ushort,
            retval as *mut ::core::ffi::c_uchar,
        );
        },
        |_, abnormal| {
            ndr_client_call_finally((!abnormal) as BOOL, core::ptr::addr_of_mut!(finally_ctx) as *mut ::core::ffi::c_void);
        },
    );

    return retval;
}

/// `ntdll_sys::seh::try_except_all` (the C's `__EXCEPT_ALL`), whose filter also ERR-logs a
/// hardware fault's code and address. Divergence, logging only: the catch turns the fault
/// into the call's return value (`NdrProxyErrorHandler(0xc0000005)` for an object proxy),
/// after which nothing records where it happened. RPC raises stay quiet.
unsafe fn client_call_caught<T, F: FnOnce() -> T>(f: F) -> Result<T, NTSTATUS> {
    let mut out = core::mem::MaybeUninit::<T>::uninit();
    ntdll_sys::seh::try_except(
        &mut out,
        |o| {
            o.write(f());
        },
        |_, pointers| {
            let rec = (*(pointers as *mut EXCEPTION_POINTERS)).ExceptionRecord;
            if (*rec).ExceptionCode as u32 >= 0xC000_0000 {
                ERR!(
                    "client call faulted: code 0x%08lx at %p\n",
                    (*rec).ExceptionCode as u32,
                    (*rec).ExceptionAddress
                );
            }
            EXCEPTION_EXECUTE_HANDLER as i32
        },
    )?;
    // Ok means the body returned, and its last act was the write.
    Ok(out.assume_init())
}


#[no_mangle]
pub unsafe extern "system" fn NdrpClientCall2(
    mut pStubDesc: PMIDL_STUB_DESC,
    mut pFormat: PFORMAT_STRING,
    mut stack_top: *mut *mut core::ffi::c_void,
    mut fpu_args: BOOLEAN,
) -> LONG_PTR {
    /* pointer to start of stack where arguments start */
    let mut stubMsg: MIDL_STUB_MESSAGE = core::mem::zeroed();
    /* procedure number */
    let mut procedure_number: u16;
    /* size of stack */
    let mut stack_size: u16;
    /* number of parameters. optional for client to give it to us */
    let mut number_of_params: u32 = 0;
    /* cache of Oif_flags from v2 procedure header */
    let mut Oif_flags: INTERPRETER_OPT_FLAGS = core::mem::zeroed();
    /* cache of extension flags from NDR_PROC_HEADER_EXTS */
    let mut ext_flags: INTERPRETER_OPT_FLAGS2 = core::mem::zeroed();
    /* header for procedure string */
    let mut pProcHeader: *const NDR_PROC_HEADER = pFormat.offset(0 as isize)
        as *const NDR_PROC_HEADER
        as *const NDR_PROC_HEADER;
    /* the value to return to the client from the remote procedure */
    let mut RetVal: LONG_PTR = 0 as LONG_PTR;
    let mut pHandleFormat: PFORMAT_STRING = pFormat;
    let mut old_args: [NDR_PARAM_OIF; 256] = core::mem::zeroed();

    if ((*pProcHeader).Oi_flags as i32 & (Oi_HAS_RPCFLAGS as i32)) != 0
    {
        let header_rpc = pFormat.offset(0 as isize) as *const NDR_PROC_HEADER_RPC;
        stack_size = (*header_rpc).stack_size;
        procedure_number = (*header_rpc).proc_num;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER_RPC>() as isize);
    }
    else
    {
        stack_size = (*pProcHeader).stack_size;
        procedure_number = (*pProcHeader).proc_num;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER>() as isize);
    }

    pHandleFormat = pFormat;

    /* we only need a handle if this isn't an object method */
    if ((*pProcHeader).Oi_flags as i32 & (Oi_OBJECT_PROC as i32)) == 0
    {
        pFormat = pFormat.offset(get_handle_desc_size(pProcHeader, pFormat) as isize);
    }

    if is_oicf_stubdesc(pStubDesc) != 0  /* -Oicf format */
    {
        let pOIFHeader: *const NDR_PROC_PARTIAL_OIF_HEADER = pFormat as *const NDR_PROC_PARTIAL_OIF_HEADER;

        Oif_flags = (*pOIFHeader).Oi2Flags;
        number_of_params = (*pOIFHeader).number_of_params as u32;

        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_PARTIAL_OIF_HEADER>() as isize);

        if Oif_flags.HasExtensions() != 0
        {
            let pExtensions: *const NDR_PROC_HEADER_EXTS = pFormat as *const NDR_PROC_HEADER_EXTS;
            ext_flags = (*pExtensions).Flags2;
            pFormat = pFormat.offset((*pExtensions).Size as isize);
        }
    }
    else
    {
        pFormat = convert_old_args(
            core::ptr::addr_of_mut!(stubMsg),
            pFormat,
            stack_size as u32,
            ((*pProcHeader).Oi_flags as i32 & (Oi_OBJECT_PROC as i32)) as BOOL,
            core::ptr::addr_of_mut!(old_args) as *mut core::ffi::c_void,
            core::mem::size_of::<[NDR_PARAM_OIF; 256]>() as u32,
            core::ptr::addr_of_mut!(number_of_params),
        );
    }

    if ((*pProcHeader).Oi_flags as i32 & (Oi_OBJECT_PROC as i32)) != 0
    {
        // __TRY { RetVal = ndr_client_call(..) } __EXCEPT_ALL { .. }: a raise inside the
        // call (comm failure, server fault, unmarshal error) lands here, as in the C.
        match client_call_caught(|| ndr_client_call(
                pStubDesc as *const MIDL_STUB_DESC,
                pFormat,
                pHandleFormat,
                stack_top,
                fpu_args,
                core::ptr::addr_of_mut!(stubMsg),
                procedure_number,
                stack_size,
                number_of_params,
                Oif_flags,
                ext_flags,
                pProcHeader,
            )) {
            Ok(v) => RetVal = v,
            Err(code) => {
            /* 7. FREE */
            ros_dbg_log(
                __WINE_DBCL_TRACE,
                __wine_dbch___default,
                b"dll/win32/rpcrt4/ndr_stubless.c\0" as *const u8 as *const core::ffi::c_char,
                b"NdrpClientCall2\0" as *const u8 as *const core::ffi::c_char,
                940 as core::ffi::c_int,
                b"FREE\n\0" as *const u8 as *const core::ffi::c_char,
            );
            stubMsg.StackTop = stack_top as *mut u8;
            client_do_args(
                core::ptr::addr_of_mut!(stubMsg),
                pFormat,
                STUBLESS_FREE,
                fpu_args,
                number_of_params as u16,
                core::ptr::addr_of_mut!(RetVal) as *mut u8,
            );
            RetVal = NdrProxyErrorHandler(code as _) as LONG_PTR;
            }
        }
    }
    else if (*pProcHeader).Oi_flags as i32 & (Oi_HAS_COMM_OR_FAULT as i32) != 0
    {
        // __TRY { RetVal = ndr_client_call(..) } __EXCEPT_ALL { .. }: a raise inside the
        // call (comm failure, server fault, unmarshal error) lands here, as in the C.
        match client_call_caught(|| ndr_client_call(
                pStubDesc as *const MIDL_STUB_DESC,
                pFormat,
                pHandleFormat,
                stack_top,
                fpu_args,
                core::ptr::addr_of_mut!(stubMsg),
                procedure_number,
                stack_size,
                number_of_params,
                Oif_flags,
                ext_flags,
                pProcHeader,
            )) {
            Ok(v) => RetVal = v,
            Err(code) => {
            let comm_fault_offsets: *const COMM_FAULT_OFFSETS =
                (*pStubDesc).CommFaultOffsets.offset(procedure_number as isize);
            let mut comm_status: *mut ULONG;
            let mut fault_status: *mut ULONG;

            if (*comm_fault_offsets).CommOffset as i32 == -(1)
            {
                comm_status = core::ptr::addr_of_mut!(RetVal) as *mut ULONG;
            }
            else if (*comm_fault_offsets).CommOffset as i32 >= 0
            {
                comm_status = *(ARG_FROM_OFFSET!(
                    stubMsg.StackTop,
                    (*comm_fault_offsets).CommOffset as isize,
                ) as *mut *mut ULONG);
            }
            else
            {
                comm_status = core::ptr::null_mut();
            }

            if (*comm_fault_offsets).FaultOffset as i32 == -(1)
            {
                fault_status = core::ptr::addr_of_mut!(RetVal) as *mut ULONG;
            }
            else if (*comm_fault_offsets).FaultOffset as i32 >= 0
            {
                fault_status = *(ARG_FROM_OFFSET!(
                    stubMsg.StackTop,
                    (*comm_fault_offsets).FaultOffset as isize,
                ) as *mut *mut ULONG);
            }
            else
            {
                fault_status = core::ptr::null_mut();
            }

            NdrMapCommAndFaultStatus(
                core::ptr::addr_of_mut!(stubMsg),
                comm_status,
                fault_status,
                code as _,
            );
            }
        }
    }
    else
    {
        RetVal = ndr_client_call(
            pStubDesc as *const MIDL_STUB_DESC,
            pFormat,
            pHandleFormat,
            stack_top,
            fpu_args,
            core::ptr::addr_of_mut!(stubMsg),
            procedure_number,
            stack_size,
            number_of_params,
            Oif_flags,
            ext_flags,
            pProcHeader,
        );
    }

    return RetVal;
}

unsafe extern "C" fn stub_do_args(
    pStubMsg: *mut MIDL_STUB_MESSAGE,
    pFormat: PFORMAT_STRING,
    phase: stubless_phase,
    number_of_params: ::core::ffi::c_ushort,
) -> *mut LONG_PTR {
    let params: *const NDR_PARAM_OIF = pFormat as *const NDR_PARAM_OIF;
    let mut i: ::core::ffi::c_uint;
    let mut retval_ptr: *mut LONG_PTR = ::core::ptr::null_mut::<LONG_PTR>();

    i = 0 as ::core::ffi::c_uint;
    while i < number_of_params as ::core::ffi::c_uint {
        let mut pArg: *mut ::core::ffi::c_uchar = (*pStubMsg)
            .StackTop
            .offset((*params.offset(i as isize)).stack_offset as ::core::ffi::c_int as isize);
        let pTypeFormat: *const ::core::ffi::c_uchar = (*(*pStubMsg).StubDesc)
            .pFormatTypes
            .offset((*params.offset(i as isize)).u.type_offset as isize)
            as *const ::core::ffi::c_uchar;

        match phase as ::core::ffi::c_uint {
            STUBLESS_MARSHAL => {
                if { (*params.offset(i as isize)).attr }.IsOut() as ::core::ffi::c_int != 0
                    || { (*params.offset(i as isize)).attr }.IsReturn() as ::core::ffi::c_int != 0
                {
                    call_marshaller(
                        pStubMsg as PMIDL_STUB_MESSAGE,
                        pArg,
                        params.offset(i as isize) as *const NDR_PARAM_OIF,
                    );
                }
            }
            STUBLESS_MUSTFREE => {
                if { (*params.offset(i as isize)).attr }.MustFree() != 0 {
                    call_freer(
                        pStubMsg as PMIDL_STUB_MESSAGE,
                        pArg,
                        params.offset(i as isize) as *const NDR_PARAM_OIF,
                    );
                }
            }
            STUBLESS_FREE => {
                if { (*params.offset(i as isize)).attr }.ServerAllocSize() != 0 {
                    free(*(pArg as *mut *mut ::core::ffi::c_void));
                } else if param_needs_alloc((*params.offset(i as isize)).attr) != 0
                    && ({ (*params.offset(i as isize)).attr }.MustFree() == 0
                        || { (*params.offset(i as isize)).attr }.IsSimpleRef() as ::core::ffi::c_int
                            != 0)
                {
                    if *pTypeFormat as ::core::ffi::c_int != FC_BIND_CONTEXT as ::core::ffi::c_int {
                        (*pStubMsg).pfnFree.unwrap_unchecked()(
                            *(pArg as *mut *mut ::core::ffi::c_void),
                        );
                    }
                }
            }
            STUBLESS_INITOUT => {
                if param_needs_alloc((*params.offset(i as isize)).attr) != 0
                    && { (*params.offset(i as isize)).attr }.ServerAllocSize() == 0
                {
                    if *pTypeFormat as ::core::ffi::c_int == FC_BIND_CONTEXT as ::core::ffi::c_int {
                        let ctxt: NDR_SCONTEXT = NdrContextHandleInitialize(
                            pStubMsg as PMIDL_STUB_MESSAGE,
                            pTypeFormat as PFORMAT_STRING,
                        );
                        *(pArg as *mut *mut ::core::ffi::c_void) = NDRSContextValue!(ctxt) as *mut ::core::ffi::c_void;
                        if { (*params.offset(i as isize)).attr }.IsReturn() != 0 {
                            retval_ptr = NDRSContextValue!(ctxt) as *mut LONG_PTR;
                        }
                    } else {
                        let size: DWORD = calc_arg_size(
                            pStubMsg,
                            pTypeFormat as PFORMAT_STRING,
                        );
                        if size != 0 {
                            *(pArg as *mut *mut ::core::ffi::c_void) =
                                NdrAllocate(pStubMsg as PMIDL_STUB_MESSAGE, size as SIZE_T);
                            memset(
                                *(pArg as *mut *mut ::core::ffi::c_void),
                                0 as ::core::ffi::c_int,
                                size as size_t,
                            );
                        }
                    }
                }
                if retval_ptr.is_null()
                    && { (*params.offset(i as isize)).attr }.IsReturn() as ::core::ffi::c_int != 0
                {
                    retval_ptr = pArg as *mut LONG_PTR;
                }
            }
            STUBLESS_UNMARSHAL => {
                if { (*params.offset(i as isize)).attr }.ServerAllocSize() != 0 {
                    *(pArg as *mut *mut ::core::ffi::c_void) = calloc(
                        ({ (*params.offset(i as isize)).attr }.ServerAllocSize() as size_t) as _,
                        (8 as size_t) as _,
                    );
                }

                if { (*params.offset(i as isize)).attr }.IsIn() != 0 {
                    call_unmarshaller(
                        pStubMsg as PMIDL_STUB_MESSAGE,
                        core::ptr::addr_of_mut!(pArg),
                        params.offset(i as isize) as *const NDR_PARAM_OIF,
                        0 as ::core::ffi::c_uchar,
                    );
                }
            }
            STUBLESS_CALCSIZE => {
                if { (*params.offset(i as isize)).attr }.IsOut() as ::core::ffi::c_int != 0
                    || { (*params.offset(i as isize)).attr }.IsReturn() as ::core::ffi::c_int != 0
                {
                    call_buffer_sizer(
                        pStubMsg as PMIDL_STUB_MESSAGE,
                        pArg,
                        params.offset(i as isize) as *const NDR_PARAM_OIF,
                    );
                }
            }
            _ => {
                RpcRaiseException(RPC_S_INTERNAL_ERROR as RPC_STATUS);
            }
        }

        i = i.wrapping_add(1);
    }
    return retval_ptr;
}

#[no_mangle]
pub unsafe extern "system" fn NdrStubCall2(
    pThis: *mut IRpcStubBuffer,
    pChannel: *mut IRpcChannelBuffer,
    pRpcMsg: PRPC_MESSAGE,
    pdwStubPhase: *mut DWORD,
) -> LONG {
    let mut pServerInfo: *const MIDL_SERVER_INFO = core::ptr::null();
    let mut pStubDesc: *const MIDL_STUB_DESC = core::ptr::null();
    let mut pFormat: PFORMAT_STRING = core::ptr::null();
    let mut stubMsg: MIDL_STUB_MESSAGE = core::mem::zeroed();
    /* pointer to start of stack to pass into stub implementation */
    let mut args: *mut u8 = core::ptr::null_mut();
    /* size of stack */
    let mut stack_size: u16 = 0;
    /* number of parameters. optional for client to give it to us */
    let mut number_of_params: u32 = 0;
    /* cache of Oif_flags from v2 procedure header */
    let mut Oif_flags: INTERPRETER_OPT_FLAGS = core::mem::zeroed();
    /* cache of extension flags from NDR_PROC_HEADER_EXTS */
    let mut ext_flags: INTERPRETER_OPT_FLAGS2 = core::mem::zeroed();
    /* the type of pass we are currently doing */
    let mut phase: stubless_phase = STUBLESS_UNMARSHAL;
    /* header for procedure string */
    let mut pProcHeader: *const NDR_PROC_HEADER = core::ptr::null();
    let mut pOIFHeader: *const NDR_PROC_PARTIAL_OIF_HEADER = core::ptr::null();
    /* location to put retval into */
    let mut retval_ptr: *mut LONG_PTR = core::ptr::null_mut();
    /* correlation cache */
    let mut NdrCorrCache: [ULONG_PTR; 256] = [0; 256];
    let mut BindingHandleOffset: u16 = (-(1 as i32)) as u16;

    TRACE!(
        b"pThis %p, pChannel %p, pRpcMsg %p, pdwStubPhase %p\n\0".as_ptr() as *const i8,
        pThis,
        pChannel,
        pRpcMsg,
        pdwStubPhase
    );

    if !pThis.is_null() {
        pServerInfo = CStdStubBuffer_GetServerInfo(pThis);
    } else {
        pServerInfo = (*((*pRpcMsg).RpcInterfaceInformation as *mut RPC_SERVER_INTERFACE))
            .InterpreterInfo as *const MIDL_SERVER_INFO;
    }

    pStubDesc = (*pServerInfo).pStubDesc as *const MIDL_STUB_DESC;
    pFormat = (*pServerInfo).ProcString.offset(
        *(*pServerInfo).FmtStringOffset.offset((*pRpcMsg).ProcNum as isize) as isize,
    );
    pProcHeader = pFormat.offset(0 as isize) as *const NDR_PROC_HEADER;

    if ((*pProcHeader).Oi_flags as i32 & (Oi_OBJECT_PROC as i32)) != 0 {
        NdrStubInitialize(
            pRpcMsg,
            core::ptr::addr_of_mut!(stubMsg),
            pStubDesc as PMIDL_STUB_DESC,
            pChannel as *mut IRpcChannelBuffer,
        );
    } else {
        NdrServerInitializeNew(
            pRpcMsg,
            core::ptr::addr_of_mut!(stubMsg),
            pStubDesc as PMIDL_STUB_DESC,
        );
    }

    /* create the full pointer translation tables, if requested */
    if ((*pProcHeader).Oi_flags as i32 & (Oi_FULL_PTR_USED as i32)) != 0 {
        stubMsg.FullPtrXlatTables = NdrFullPointerXlatInit(
            0 as ULONG,
            XLAT_SERVER,
        ) as *mut _FULL_PTR_XLAT_TABLES;
    }

    if ((*pProcHeader).Oi_flags as i32 & (Oi_HAS_RPCFLAGS as i32)) != 0 {
        let header_rpc: *const NDR_PROC_HEADER_RPC = pFormat as *const NDR_PROC_HEADER_RPC;
        (*pRpcMsg).RpcFlags = (*header_rpc).rpc_flags as ULONG;
        stack_size = (*header_rpc).stack_size;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER_RPC>() as isize);
    } else {
        stack_size = (*pProcHeader).stack_size;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER>() as isize);
    }

    /* use alternate memory allocation routines */
    if ((*pProcHeader).Oi_flags as i32 & (Oi_RPCSS_ALLOC_USED as i32)) != 0 {
        FIXME!(b"Set RPCSS memory allocation routines\n\0".as_ptr() as *const i8);
    }

    args = calloc(1, (stack_size as size_t) as _) as *mut u8;
    stubMsg.StackTop = args; /* used by conformance of top-level objects */

    /* binding */
    match ((*pProcHeader).handle_type as i32) as u32 {
        0 => {
            match (*pFormat as i32) as u32 {
                FC_BIND_PRIMITIVE => {
                    /* explicit primitive */
                    BindingHandleOffset = (*(pFormat as *mut NDR_EHD_PRIMITIVE)).offset;
                    let pDesc: *const NDR_EHD_PRIMITIVE = pFormat as *const NDR_EHD_PRIMITIVE;
                    if (*pDesc).flag != 0 {
                        **(stubMsg.StackTop.offset((*pDesc).offset as isize)
                            as *mut *mut handle_t) = (*pRpcMsg).Handle;
                    } else {
                        *(stubMsg.StackTop.offset((*pDesc).offset as isize)
                            as *mut handle_t) = (*pRpcMsg).Handle;
                    }
                    pFormat = pFormat.offset(core::mem::size_of::<NDR_EHD_PRIMITIVE>() as isize);
                }
                FC_BIND_GENERIC => {
                    /* explicit generic */
                    BindingHandleOffset = (*(pFormat as *mut NDR_EHD_GENERIC)).offset;
                    pFormat = pFormat.offset(core::mem::size_of::<NDR_EHD_GENERIC>() as isize);
                }
                FC_BIND_CONTEXT => {
                    /* explicit context */
                    BindingHandleOffset = (*(pFormat as *mut NDR_EHD_CONTEXT)).offset;
                    pFormat = pFormat.offset(core::mem::size_of::<NDR_EHD_CONTEXT>() as isize);
                }
                _ => {
                    ERR!(
                        b"bad explicit binding handle type (0x%02x)\n\0".as_ptr() as *const i8,
                        (*pProcHeader).handle_type as i32
                    );
                    RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
                }
            }
        }
        FC_BIND_GENERIC | FC_BIND_PRIMITIVE | FC_CALLBACK_HANDLE | FC_AUTO_HANDLE => {
            /* implicit handle kinds: nothing to do */
        }
        _ => {
            ERR!(
                b"bad implicit binding handle type (0x%02x)\n\0".as_ptr() as *const i8,
                (*pProcHeader).handle_type as i32
            );
            RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
        }
    }

    /* add the implicit This pointer as the first arg to the function if we
     * are calling an object method */
    if !pThis.is_null() {
        *(args as *mut *mut core::ffi::c_void) =
            (*(pThis as *mut CStdStubBuffer)).pvServerObject as *mut core::ffi::c_void;
    }

    /* add the binding handle to the stack if we are using explicit binding handles */
    if BindingHandleOffset != (-(1 as i32)) as u16 {
        *(args.offset(BindingHandleOffset as isize) as *mut RPC_BINDING_HANDLE) = (*pRpcMsg).Handle;
    }

    if is_oicf_stubdesc(pStubDesc as PMIDL_STUB_DESC) != 0 {
        pOIFHeader = pFormat as *const NDR_PROC_PARTIAL_OIF_HEADER;
        Oif_flags = (*pOIFHeader).Oi2Flags;
        number_of_params = (*pOIFHeader).number_of_params as u32;

        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_PARTIAL_OIF_HEADER>() as isize);

        if Oif_flags.HasExtensions() != 0 {
            let extensions: *const NDR_PROC_HEADER_EXTS = pFormat as *const NDR_PROC_HEADER_EXTS;
            ext_flags = (*extensions).Flags2;
            pFormat = pFormat.offset((*extensions).Size as isize);
        }

        if Oif_flags.HasPipes() != 0 {
            FIXME!(b"pipes not supported yet\n\0".as_ptr() as *const i8);
            RpcRaiseException(RPC_X_WRONG_STUB_VERSION as RPC_STATUS); /* FIXME: remove when implemented */
        }
        if ext_flags.HasNewCorrDesc() != 0 {
            /* initialize extra correlation package */
            NdrCorrelationInitialize(
                core::ptr::addr_of_mut!(stubMsg),
                core::ptr::addr_of_mut!(NdrCorrCache) as *mut ULONG_PTR as *mut core::ffi::c_void,
                core::mem::size_of::<[ULONG_PTR; 256]>() as ULONG,
                0,
            );
            if ext_flags.Unused() as i32 & 0x2 != 0 {
                /* has range on conformance */
                stubMsg.CorrDespIncrement = 12 as u8;
            }
        }
    } else {
        pFormat = convert_old_args(
            core::ptr::addr_of_mut!(stubMsg),
            pFormat,
            stack_size as u32,
            ((*pProcHeader).Oi_flags as i32 & (Oi_OBJECT_PROC as i32)) as BOOL,
            /* reuse the correlation cache, it's not needed for v1 format */
            core::ptr::addr_of_mut!(NdrCorrCache) as *mut ULONG_PTR as *mut core::ffi::c_void,
            core::mem::size_of::<[ULONG_PTR; 256]>() as u32,
            core::ptr::addr_of_mut!(number_of_params),
        );
    }

    /* convert strings, floating point values and endianness into our
     * preferred format */
    if ((*pRpcMsg).DataRepresentation as u32 & 0x0000FFFF) != NDR_LOCAL_DATA_REPRESENTATION {
        NdrConvert(core::ptr::addr_of_mut!(stubMsg), pFormat);
    }

    while phase <= STUBLESS_FREE {
        TRACE!(
            b"phase = %d\n\0".as_ptr() as *const i8,
            phase as u32
        );
        match phase {
            STUBLESS_CALLSERVER => {
                /* call the server function */
                if !(*pServerInfo).ThunkTable.is_null()
                    && (*(*pServerInfo).ThunkTable.offset((*pRpcMsg).ProcNum as isize)).is_some()
                {
                    (*(*pServerInfo).ThunkTable.offset((*pRpcMsg).ProcNum as isize))
                        .unwrap_unchecked()(core::ptr::addr_of_mut!(stubMsg));
                } else {
                    let mut func: SERVER_ROUTINE = None;
                    let mut retval: LONG_PTR = 0;

                    if (*pProcHeader).Oi_flags as i32 & (Oi_OBJECT_PROC as i32) != 0 {
                        let vtbl: *mut SERVER_ROUTINE = *((*(pThis as *mut CStdStubBuffer))
                            .pvServerObject
                            as *mut *mut SERVER_ROUTINE);
                        func = *vtbl.offset((*pRpcMsg).ProcNum as isize);
                    } else {
                        func = *(*pServerInfo).DispatchTable.offset((*pRpcMsg).ProcNum as isize);
                    }

                    retval = call_server_func(func, args, stack_size as u32, pOIFHeader as *mut _);

                    if !retval_ptr.is_null() {
                        TRACE!(
                            b"stub implementation returned 0x%Ix\n\0".as_ptr() as *const i8,
                            retval
                        );
                        *retval_ptr = retval;
                    } else {
                        TRACE!(b"void stub implementation\n\0".as_ptr() as *const i8);
                    }
                }

                stubMsg.Buffer = core::ptr::null_mut();
                stubMsg.BufferLength = 0 as ULONG;
            }
            STUBLESS_GETBUFFER => {
                if (*pProcHeader).Oi_flags as i32 & (Oi_OBJECT_PROC as i32) != 0 {
                    NdrStubGetBuffer(
                        pThis as *mut IRpcStubBuffer,
                        pChannel as *mut IRpcChannelBuffer,
                        core::ptr::addr_of_mut!(stubMsg),
                    );
                } else {
                    let mut Status: RPC_STATUS = 0;

                    (*pRpcMsg).BufferLength = stubMsg.BufferLength as u32;
                    /* allocate buffer for [out] and [ret] params */
                    Status = I_RpcGetBuffer(pRpcMsg as *mut RPC_MESSAGE);
                    if Status != 0 {
                        RpcRaiseException(Status);
                    }
                    stubMsg.Buffer = (*pRpcMsg).Buffer as *mut u8;
                }
            }
            STUBLESS_UNMARSHAL
            | STUBLESS_INITOUT
            | STUBLESS_CALCSIZE
            | STUBLESS_MARSHAL
            | STUBLESS_MUSTFREE
            | STUBLESS_FREE => {
                retval_ptr = stub_do_args(
                    core::ptr::addr_of_mut!(stubMsg),
                    pFormat,
                    phase,
                    number_of_params as u16,
                );
            }
            _ => {
                ERR!(
                    b"shouldn't reach here. phase %d\n\0".as_ptr() as *const i8,
                    phase as u32
                );
            }
        }
        phase += 1;
    }

    (*pRpcMsg).BufferLength =
        stubMsg.Buffer.offset_from((*pRpcMsg).Buffer as *mut u8) as i32 as u32;

    if ext_flags.HasNewCorrDesc() != 0 {
        /* free extra correlation package */
        NdrCorrelationFree(core::ptr::addr_of_mut!(stubMsg));
    }

    if Oif_flags.HasPipes() != 0 {
        /* NdrPipesDone(...) */
    }

    /* free the full pointer translation tables */
    if (*pProcHeader).Oi_flags as i32 & (Oi_FULL_PTR_USED as i32) != 0 {
        NdrFullPointerXlatFree(stubMsg.FullPtrXlatTables);
    }

    /* free server function stack */
    free(args as *mut core::ffi::c_void);

    return S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn NdrServerCall2(pRpcMsg: PRPC_MESSAGE) {
    let mut dwPhase: DWORD = 0;
    NdrStubCall2(
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        pRpcMsg,
        core::ptr::addr_of_mut!(dwPhase),
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrStubCall(
    This: *mut IRpcStubBuffer,
    channel: *mut IRpcChannelBuffer,
    msg: PRPC_MESSAGE,
    phase: *mut DWORD,
) -> LONG {
    NdrStubCall2(This, channel, msg, phase)
}

#[no_mangle]
pub unsafe extern "system" fn NdrServerCall(msg: PRPC_MESSAGE) {
    let mut phase: DWORD = 0;
    NdrStubCall(
        core::ptr::null_mut(),
        core::ptr::null_mut(),
        msg,
        core::ptr::addr_of_mut!(phase),
    );
}

#[no_mangle]
pub unsafe extern "system" fn NdrServerCallAll(msg: PRPC_MESSAGE) {
    // FIXME("%p stub\n", msg);
}

unsafe extern "C" fn do_ndr_async_client_call(
    mut pStubDesc: *const MIDL_STUB_DESC,
    mut pFormat: PFORMAT_STRING,
    mut stack_top: *mut *mut ::core::ffi::c_void,
) {
    let mut pRpcMsg: PRPC_MESSAGE = ::core::ptr::null_mut();
    let mut pStubMsg: PMIDL_STUB_MESSAGE = ::core::ptr::null_mut();
    let mut pAsync: *mut RPC_ASYNC_STATE = ::core::ptr::null_mut();
    let mut async_call_data: *mut async_call_data = ::core::ptr::null_mut();
    let mut procedure_number: ::core::ffi::c_ushort = 0;
    let mut Oif_flags: INTERPRETER_OPT_FLAGS = core::mem::zeroed();
    let mut ext_flags: INTERPRETER_OPT_FLAGS2 = core::mem::zeroed();
    let mut pProcHeader: *const NDR_PROC_HEADER = pFormat.offset(0 as isize)
        as *const NDR_PROC_HEADER
        as *const NDR_PROC_HEADER;
    let mut status: RPC_STATUS = 0;

    if (*pStubDesc).Version > 0x60001 as ULONG {
        FIXME!("Incompatible stub description version: 0x%lx\n", (*pStubDesc).Version);
        RpcRaiseException((RPC_X_WRONG_STUB_VERSION) as RPC_STATUS);
    }

    async_call_data = I_RpcAllocate(
        (core::mem::size_of::<async_call_data>()
            + core::mem::size_of::<MIDL_STUB_MESSAGE>()
            + core::mem::size_of::<RPC_MESSAGE>()) as ::core::ffi::c_uint,
    ) as *mut async_call_data;
    if async_call_data.is_null() {
        RpcRaiseException((RPC_X_NO_MEMORY) as RPC_STATUS);
    }
    (*async_call_data).pProcHeader = pProcHeader;

    pStubMsg = async_call_data.offset(1 as isize) as PMIDL_STUB_MESSAGE;
    (*async_call_data).pStubMsg = pStubMsg as *mut MIDL_STUB_MESSAGE;
    pRpcMsg = pStubMsg.offset(1 as isize) as PRPC_MESSAGE;

    if ((*pProcHeader).Oi_flags as ::core::ffi::c_int & Oi_HAS_RPCFLAGS as ::core::ffi::c_int) != 0 {
        let header_rpc: *const NDR_PROC_HEADER_RPC = pFormat.offset(0 as isize)
            as *const NDR_PROC_HEADER_RPC
            as *const NDR_PROC_HEADER_RPC;
        (*async_call_data).stack_size = (*header_rpc).stack_size;
        procedure_number = (*header_rpc).proc_num;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER_RPC>() as isize);
    } else {
        (*async_call_data).stack_size = (*pProcHeader).stack_size;
        procedure_number = (*pProcHeader).proc_num;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER>() as isize);
    }
    TRACE!("stack size: 0x%x\n", (*async_call_data).stack_size as ::core::ffi::c_int);
    TRACE!("proc num: %d\n", procedure_number as ::core::ffi::c_int);

    if ((*pProcHeader).Oi_flags as ::core::ffi::c_int & Oi_FULL_PTR_USED as ::core::ffi::c_int) != 0 {
        (*pStubMsg).FullPtrXlatTables =
            NdrFullPointerXlatInit(0, XLAT_CLIENT) as *mut _FULL_PTR_XLAT_TABLES;
    }

    if ((*pProcHeader).Oi_flags as ::core::ffi::c_int & Oi_OBJECT_PROC as ::core::ffi::c_int) != 0 {
        ERR!("objects not supported\n");
        I_RpcFree(async_call_data as *mut ::core::ffi::c_void);
        RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
    }

    NdrClientInitializeNew(pRpcMsg, pStubMsg, pStubDesc as PMIDL_STUB_DESC, procedure_number as ::core::ffi::c_uint);

    TRACE!("Oi_flags = 0x%02x\n", (*pProcHeader).Oi_flags as ::core::ffi::c_int);
    TRACE!("MIDL stub version = 0x%lx\n", (*pStubDesc).MIDLVersion);

    /* needed for conformance of top-level objects */
    (*pStubMsg).StackTop = I_RpcAllocate((*async_call_data).stack_size as ::core::ffi::c_uint)
        as *mut ::core::ffi::c_uchar;
    memcpy(
        (*pStubMsg).StackTop as *mut ::core::ffi::c_void,
        stack_top as *const ::core::ffi::c_void,
        (*async_call_data).stack_size as usize,
    );

    pAsync = *((*pStubMsg).StackTop as *mut *mut RPC_ASYNC_STATE);
    (*pAsync).StubInfo = async_call_data as *mut ::core::ffi::c_void;
    (*async_call_data).pHandleFormat = pFormat;

    TRACE!(
        "pAsync %p, pAsync->StubInfo %p, NotificationType %d\n",
        pAsync,
        (*pAsync).StubInfo,
        (*pAsync).NotificationType as ::core::ffi::c_uint
    );

    pFormat = pFormat.offset(get_handle_desc_size(pProcHeader, pFormat) as isize);
    (*async_call_data).hBinding = client_get_handle(
        pStubMsg as *const MIDL_STUB_MESSAGE,
        pProcHeader,
        (*async_call_data).pHandleFormat,
    ) as RPC_BINDING_HANDLE;
    if (*async_call_data).hBinding.is_null() {
        return;
    }

    if is_oicf_stubdesc(pStubDesc as PMIDL_STUB_DESC) != 0 {
        let pOIFHeader: *const NDR_PROC_PARTIAL_OIF_HEADER =
            pFormat as *const NDR_PROC_PARTIAL_OIF_HEADER as *const NDR_PROC_PARTIAL_OIF_HEADER;

        Oif_flags = (*pOIFHeader).Oi2Flags;
        (*async_call_data).number_of_params = (*pOIFHeader).number_of_params as ::core::ffi::c_uint;

        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_PARTIAL_OIF_HEADER>() as isize);

        TRACE!("Oif_flags = %s\n", debugstr_INTERPRETER_OPT_FLAGS(Oif_flags));

        if Oif_flags.HasExtensions() != 0 {
            let pExtensions: *const NDR_PROC_HEADER_EXTS =
                pFormat as *const NDR_PROC_HEADER_EXTS as *const NDR_PROC_HEADER_EXTS;
            ext_flags = (*pExtensions).Flags2;
            pFormat = pFormat.offset((*pExtensions).Size as ::core::ffi::c_int as isize);
        }
    } else {
        pFormat = convert_old_args(
            pStubMsg,
            pFormat,
            (*async_call_data).stack_size as ::core::ffi::c_uint,
            ((*pProcHeader).Oi_flags as BOOL) & (Oi_OBJECT_PROC as BOOL),
            &raw mut (*async_call_data).NdrCorrCache as *mut ULONG_PTR as *mut ::core::ffi::c_void,
            core::mem::size_of::<[ULONG_PTR; 256]>() as ::core::ffi::c_uint,
            &raw mut (*async_call_data).number_of_params,
        );
    }

    (*async_call_data).pParamFormat = pFormat;

    (*pStubMsg).BufferLength = 0 as ULONG;

    /* store the RPC flags away */
    if ((*pProcHeader).Oi_flags as ::core::ffi::c_int & Oi_HAS_RPCFLAGS as ::core::ffi::c_int) != 0 {
        (*pRpcMsg).RpcFlags = (*(pProcHeader as *const NDR_PROC_HEADER_RPC as *const NDR_PROC_HEADER_RPC)).rpc_flags as ULONG;
    }

    /* use alternate memory allocation routines */
    if ((*pProcHeader).Oi_flags as ::core::ffi::c_int & Oi_RPCSS_ALLOC_USED as ::core::ffi::c_int) != 0 {
        NdrRpcSmSetClientToOsf(pStubMsg);
    }

    if Oif_flags.HasPipes() != 0 {
        FIXME!("pipes not supported yet\n");
        RpcRaiseException((RPC_X_WRONG_STUB_VERSION) as RPC_STATUS); /* FIXME: remove when implemented */
    }
    if ext_flags.HasNewCorrDesc() != 0 {
        /* initialize extra correlation package */
        NdrCorrelationInitialize(
            pStubMsg,
            &raw mut (*async_call_data).NdrCorrCache as *mut ULONG_PTR as *mut ::core::ffi::c_void,
            core::mem::size_of::<[ULONG_PTR; 256]>() as ULONG,
            0,
        );
        if (ext_flags.Unused() as ::core::ffi::c_int & 0x2 as ::core::ffi::c_int) != 0 {
            /* has range on conformance */
            (*pStubMsg).CorrDespIncrement = 12 as ::core::ffi::c_uchar;
        }
    }

    /* 1. CALCSIZE */
    TRACE!("CALCSIZE\n");
    client_do_args(
        pStubMsg,
        pFormat,
        STUBLESS_CALCSIZE,
        FALSE as BOOLEAN,
        (*async_call_data).number_of_params as ::core::ffi::c_ushort,
        ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
    );

    /* 2. GETBUFFER */
    TRACE!("GETBUFFER\n");
    if Oif_flags.HasPipes() != 0 {
        /* NdrGetPipeBuffer(...) */
        FIXME!("pipes not supported yet\n");
    } else if (*pProcHeader).handle_type as ::core::ffi::c_int == FC_AUTO_HANDLE as ::core::ffi::c_int {
        FIXME!("using auto handle - call NdrNsGetBuffer when it gets implemented\n");
    } else {
        NdrGetBuffer(pStubMsg, (*pStubMsg).BufferLength, (*async_call_data).hBinding);
    }
    (*pRpcMsg).RpcFlags |= RPC_BUFFER_ASYNC as ULONG;
    status = I_RpcAsyncSetHandle(pRpcMsg, pAsync as PRPC_ASYNC_STATE);
    if status != RPC_S_OK as RPC_STATUS {
        RpcRaiseException(status);
    }

    /* 3. MARSHAL */
    TRACE!("MARSHAL\n");
    client_do_args(
        pStubMsg,
        pFormat,
        STUBLESS_MARSHAL,
        FALSE as BOOLEAN,
        (*async_call_data).number_of_params as ::core::ffi::c_ushort,
        ::core::ptr::null_mut::<::core::ffi::c_uchar>(),
    );

    /* 4. SENDRECEIVE */
    TRACE!("SEND\n");
    (*pRpcMsg).RpcFlags |= RPC_BUFFER_ASYNC as ULONG;
    /* send the [in] params only */
    if Oif_flags.HasPipes() != 0 {
        /* NdrPipesSend(...) */
        FIXME!("pipes not supported yet\n");
    } else if (*pProcHeader).handle_type as ::core::ffi::c_int == FC_AUTO_HANDLE as ::core::ffi::c_int {
        FIXME!("using auto handle - call NdrNsSend when it gets implemented\n");
    } else {
        (*(*pStubMsg).RpcMsg).BufferLength = (*pStubMsg)
            .Buffer
            .offset_from((*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar)
            as ::core::ffi::c_int
            as ::core::ffi::c_uint;
        status = I_RpcSend((*pStubMsg).RpcMsg as *mut RPC_MESSAGE);
        if status != RPC_S_OK as RPC_STATUS {
            RpcRaiseException(status);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ndr_async_client_call(
    pStubDesc: PMIDL_STUB_DESC,
    pFormat: PFORMAT_STRING,
    stack_top: *mut *mut core::ffi::c_void,
) -> LONG_PTR {
    let mut ret: LONG_PTR = 0;
    let pProcHeader: *const NDR_PROC_HEADER = pFormat.offset(0 as isize)
        as *const NDR_PROC_HEADER
        as *const NDR_PROC_HEADER;

    if ((*pProcHeader).Oi_flags as i32) & (Oi_HAS_COMM_OR_FAULT as i32) != 0 {
        // __TRY { .. } __EXCEPT_ALL { ret = GetExceptionCode(); }. GetExceptionCode() is a
        // DWORD, so it zero-extends into the LONG_PTR on 64-bit, as here.
        if let Err(code) = client_call_caught(|| do_ndr_async_client_call(pStubDesc, pFormat, stack_top)) {
            FIXME!("exception %lx during ndr_async_client_call()\n", code);
            ret = code as u32 as LONG_PTR;
        }
    } else {
        do_ndr_async_client_call(pStubDesc, pFormat, stack_top);
    }

    TRACE!(
        "returning %Id\n",
        ret
    );

    return ret;
}
#[no_mangle]
pub unsafe extern "C" fn NdrpCompleteAsyncClientCall(pAsync: *mut RPC_ASYNC_STATE, Reply: *mut core::ffi::c_void) -> RPC_STATUS {
    /* pointer to start of stack where arguments start */
    let mut pStubMsg: PMIDL_STUB_MESSAGE = core::ptr::null_mut();
    let mut async_call_data: *mut async_call_data = core::ptr::null_mut();
    /* header for procedure string */
    let mut pProcHeader: *const NDR_PROC_HEADER = core::ptr::null();
    let mut status: RPC_STATUS = RPC_S_OK;

    if (*pAsync).StubInfo.is_null() {
        return (RPC_S_INVALID_ASYNC_HANDLE) as RPC_STATUS;
    }

    async_call_data = (*pAsync).StubInfo as *mut async_call_data;
    pStubMsg = (*async_call_data).pStubMsg as PMIDL_STUB_MESSAGE;
    pProcHeader = (*async_call_data).pProcHeader;

    /* 1. SENDRECEIVE */

    'cleanup: {
        (*(*pStubMsg).RpcMsg).RpcFlags |= RPC_BUFFER_ASYNC;
        /* receive the [out] params */
        if (*pProcHeader).handle_type as core::ffi::c_int == FC_AUTO_HANDLE as core::ffi::c_int {
            FIXME!("using auto handle - call NdrNsReceive when it gets implemented\n");
        } else {
            status = I_RpcReceive((*pStubMsg).RpcMsg as *mut RPC_MESSAGE);
            if status != RPC_S_OK {
                break 'cleanup;
            }
            (*pStubMsg).BufferLength = (*(*pStubMsg).RpcMsg).BufferLength as ULONG;
            (*pStubMsg).BufferStart = (*(*pStubMsg).RpcMsg).Buffer as *mut core::ffi::c_uchar;
            (*pStubMsg).BufferEnd = (*pStubMsg).BufferStart.offset((*pStubMsg).BufferLength as isize);
            (*pStubMsg).Buffer = (*pStubMsg).BufferStart;
        }

        /* 2. UNMARSHAL */
        client_do_args(
            pStubMsg,
            (*async_call_data).pParamFormat,
            STUBLESS_UNMARSHAL,
            (FALSE) as BOOLEAN,
            (*async_call_data).number_of_params as core::ffi::c_ushort,
            Reply as *mut core::ffi::c_uchar,
        );
    }

    /* cleanup: */
    if (*pStubMsg).fHasNewCorrDesc() != 0 {
        /* free extra correlation package */
        NdrCorrelationFree(pStubMsg);
    }

    /* free the full pointer translation tables */
    if ((*pProcHeader).Oi_flags as core::ffi::c_int & Oi_FULL_PTR_USED as core::ffi::c_int) != 0 {
        NdrFullPointerXlatFree((*pStubMsg).FullPtrXlatTables as PFULL_PTR_XLAT_TABLES);
    }

    /* free marshalling buffer */
    NdrFreeBuffer(pStubMsg);
    client_free_handle(
        pStubMsg,
        pProcHeader,
        (*async_call_data).pHandleFormat,
        (*async_call_data).hBinding as handle_t,
    );

    I_RpcFree((*pStubMsg).StackTop as *mut core::ffi::c_void);
    I_RpcFree(async_call_data as *mut core::ffi::c_void);

    return status;
}

#[no_mangle]
pub unsafe extern "system" fn NdrAsyncStubCall(
    pThis: *mut IRpcStubBuffer,
    pChannel: *mut IRpcChannelBuffer,
    pRpcMsg: PRPC_MESSAGE,
    pdwStubPhase: *mut DWORD,
) -> LONG {
    // FIXME("unimplemented, expect crash!\n");
    0
}

#[no_mangle]
pub unsafe extern "system" fn NdrAsyncServerCall(pRpcMsg: PRPC_MESSAGE) {
    let mut pServerInfo: *const MIDL_SERVER_INFO = core::ptr::null();
    let mut pStubDesc: *const MIDL_STUB_DESC = core::ptr::null();
    let mut pFormat: PFORMAT_STRING = core::ptr::null();
    let mut args: *mut u8 = core::ptr::null_mut();
    let mut pProcHeader: *const NDR_PROC_HEADER = core::ptr::null();
    let mut pOIFHeader: *const NDR_PROC_PARTIAL_OIF_HEADER = core::ptr::null();
    let mut async_call_data: *mut async_call_data = core::ptr::null_mut();
    let mut pAsync: PRPC_ASYNC_STATE = core::ptr::null_mut();
    let mut status: RPC_STATUS = 0;

    pServerInfo = (*((*pRpcMsg).RpcInterfaceInformation as *mut RPC_SERVER_INTERFACE)).InterpreterInfo
        as *const MIDL_SERVER_INFO;

    pStubDesc = (*pServerInfo).pStubDesc as *const MIDL_STUB_DESC;
    pFormat = (*pServerInfo).ProcString.offset(
        *(*pServerInfo).FmtStringOffset.offset((*pRpcMsg).ProcNum as isize) as isize,
    );
    pProcHeader = pFormat.offset(0 as isize) as *const NDR_PROC_HEADER;

    async_call_data = I_RpcAllocate(
        (core::mem::size_of::<async_call_data>() as u32)
            .wrapping_add(core::mem::size_of::<MIDL_STUB_MESSAGE>() as u32)
            .wrapping_add(core::mem::size_of::<RPC_MESSAGE>() as u32),
    ) as *mut async_call_data;
    if async_call_data.is_null() {
        RpcRaiseException(RPC_X_NO_MEMORY as RPC_STATUS);
    }
    (*async_call_data).pProcHeader = pProcHeader;

    (*async_call_data).pStubMsg =
        async_call_data.offset(1 as isize) as PMIDL_STUB_MESSAGE as *mut MIDL_STUB_MESSAGE;
    *((*async_call_data).pStubMsg.offset(1 as isize) as PRPC_MESSAGE) = *pRpcMsg;

    if ((*pProcHeader).Oi_flags as u32 & Oi_HAS_RPCFLAGS) != 0 {
        let mut header_rpc: *const NDR_PROC_HEADER_RPC =
            pFormat.offset(0 as isize) as *const NDR_PROC_HEADER_RPC;
        (*async_call_data).stack_size = (*header_rpc).stack_size;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER_RPC>() as isize);
    } else {
        (*async_call_data).stack_size = (*pProcHeader).stack_size;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER>() as isize);
    }

    /* binding */
    match ((*pProcHeader).handle_type as i32) as u32 {
        0 => {
            match (*pFormat as i32) as u32 {
                FC_BIND_PRIMITIVE => {
                    /* explicit primitive */
                    pFormat = pFormat.offset(core::mem::size_of::<NDR_EHD_PRIMITIVE>() as isize);
                }
                FC_BIND_GENERIC => {
                    /* explicit generic */
                    pFormat = pFormat.offset(core::mem::size_of::<NDR_EHD_GENERIC>() as isize);
                }
                FC_BIND_CONTEXT => {
                    /* explicit context */
                    pFormat = pFormat.offset(core::mem::size_of::<NDR_EHD_CONTEXT>() as isize);
                }
                _ => {
                    ERR!("bad explicit binding handle type (0x%02x)\n", (*pProcHeader).handle_type as i32);
                    RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
                }
            }
        }
        FC_BIND_GENERIC | FC_BIND_PRIMITIVE | FC_CALLBACK_HANDLE | FC_AUTO_HANDLE => {
            /* implicit generic / primitive / callback / auto handle */
        }
        _ => {
            ERR!("bad implicit binding handle type (0x%02x)\n", (*pProcHeader).handle_type as i32);
            RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
        }
    }

    if ((*pProcHeader).Oi_flags as u32 & Oi_OBJECT_PROC) != 0 {
        ERR!("objects not supported\n");
        I_RpcFree(async_call_data as *mut core::ffi::c_void);
        RpcRaiseException(RPC_X_BAD_STUB_DATA as RPC_STATUS);
    }

    NdrServerInitializeNew(
        pRpcMsg,
        (*async_call_data).pStubMsg as PMIDL_STUB_MESSAGE,
        pStubDesc as PMIDL_STUB_DESC,
    );

    /* create the full pointer translation tables, if requested */
    if ((*pProcHeader).Oi_flags as u32 & Oi_FULL_PTR_USED) != 0 {
        (*(*async_call_data).pStubMsg).FullPtrXlatTables = NdrFullPointerXlatInit(
            0 as ULONG,
            XLAT_SERVER,
        ) as *mut _FULL_PTR_XLAT_TABLES;
    }

    /* use alternate memory allocation routines */
    if ((*pProcHeader).Oi_flags as u32 & Oi_RPCSS_ALLOC_USED) != 0 {
        FIXME!("Set RPCSS memory allocation routines\n");
    }

    TRACE!("allocating memory for stack of size %x\n", (*async_call_data).stack_size as core::ffi::c_uint);
    args = calloc(
        (1 as usize) as _,
        ((*async_call_data).stack_size as usize) as _,
    ) as *mut u8;
    (*(*async_call_data).pStubMsg).StackTop = args;

    pAsync = I_RpcAllocate(core::mem::size_of::<_RPC_ASYNC_STATE>() as u32) as PRPC_ASYNC_STATE;
    if pAsync.is_null() {
        RpcRaiseException(RPC_X_NO_MEMORY as RPC_STATUS);
    }

    status = RpcAsyncInitializeHandle(pAsync, core::mem::size_of::<_RPC_ASYNC_STATE>() as u32);
    if status != RPC_S_OK as RPC_STATUS {
        RpcRaiseException(status);
    }

    (*pAsync).StubInfo = async_call_data as *mut core::ffi::c_void;

    /* add the implicit pAsync pointer as the first arg to the function */
    *(args as *mut *mut core::ffi::c_void) = pAsync as *mut core::ffi::c_void;

    if is_oicf_stubdesc(pStubDesc as PMIDL_STUB_DESC) != 0 {
        let mut ext_flags: INTERPRETER_OPT_FLAGS2 = core::mem::zeroed();

        pOIFHeader = pFormat as *const NDR_PROC_PARTIAL_OIF_HEADER;
        (*async_call_data).number_of_params = (*pOIFHeader).number_of_params as u32;

        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_PARTIAL_OIF_HEADER>() as isize);

        if (*pOIFHeader).Oi2Flags.HasExtensions() != 0 {
            let mut extensions: *const NDR_PROC_HEADER_EXTS = pFormat as *const NDR_PROC_HEADER_EXTS;
            ext_flags = (*extensions).Flags2;
            pFormat = pFormat.offset((*extensions).Size as isize);
        }

        if (*pOIFHeader).Oi2Flags.HasPipes() != 0 {
            FIXME!("pipes not supported yet\n");
            RpcRaiseException(RPC_X_WRONG_STUB_VERSION as RPC_STATUS);
        }
        if ext_flags.HasNewCorrDesc() != 0 {
            /* initialize extra correlation package */
            NdrCorrelationInitialize(
                (*async_call_data).pStubMsg as PMIDL_STUB_MESSAGE,
                &raw mut (*async_call_data).NdrCorrCache as *mut ULONG_PTR as *mut core::ffi::c_void,
                core::mem::size_of::<[ULONG_PTR; 256]>() as ULONG,
                0 as ULONG,
            );
            if (ext_flags.Unused() as u32 & 0x2) != 0 {
                /* has range on conformance */
                (*(*async_call_data).pStubMsg).CorrDespIncrement = 12 as u8;
            }
        }
    } else {
        pFormat = convert_old_args(
            (*async_call_data).pStubMsg as PMIDL_STUB_MESSAGE,
            pFormat,
            (*async_call_data).stack_size as u32,
            (*pProcHeader).Oi_flags as BOOL & (Oi_OBJECT_PROC as BOOL),
            /* reuse the correlation cache, it's not needed for v1 format */
            &raw mut (*async_call_data).NdrCorrCache as *mut ULONG_PTR as *mut core::ffi::c_void,
            core::mem::size_of::<[ULONG_PTR; 256]>() as u32,
            &raw mut (*async_call_data).number_of_params,
        );
    }

    /* convert strings, floating point values and endianness into our
     * preferred format */
    if ((*pRpcMsg).DataRepresentation as u32 & 0x0000FFFF) != NDR_LOCAL_DATA_REPRESENTATION {
        NdrConvert((*async_call_data).pStubMsg as PMIDL_STUB_MESSAGE, pFormat);
    }

    (*async_call_data).pHandleFormat = pFormat;

    /* 1. UNMARSHAL */
    TRACE!("UNMARSHAL\n");
    stub_do_args(
        (*async_call_data).pStubMsg,
        pFormat,
        STUBLESS_UNMARSHAL,
        (*async_call_data).number_of_params as u16,
    );

    /* 2. INITOUT */
    TRACE!("INITOUT\n");
    (*async_call_data).retval_ptr = stub_do_args(
        (*async_call_data).pStubMsg,
        pFormat,
        STUBLESS_INITOUT,
        (*async_call_data).number_of_params as u16,
    );

    /* 3. CALLSERVER */
    TRACE!("CALLSERVER\n");
    if !(*pServerInfo).ThunkTable.is_null()
        && (*(*pServerInfo).ThunkTable.offset((*pRpcMsg).ProcNum as isize)).is_some()
    {
        (*(*pServerInfo).ThunkTable.offset((*pRpcMsg).ProcNum as isize))
            .unwrap_unchecked()((*async_call_data).pStubMsg as PMIDL_STUB_MESSAGE);
    } else {
        call_server_func(
            *(*pServerInfo).DispatchTable.offset((*pRpcMsg).ProcNum as isize),
            args,
            (*async_call_data).stack_size as u32,
            pOIFHeader,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn NdrpCompleteAsyncServerCall(
    pAsync: *mut RPC_ASYNC_STATE,
    Reply: *mut ::core::ffi::c_void,
) -> RPC_STATUS {
    /* pointer to start of stack where arguments start */
    let mut pStubMsg: PMIDL_STUB_MESSAGE = ::core::ptr::null_mut::<_MIDL_STUB_MESSAGE>();
    let mut async_call_data: *mut async_call_data = ::core::ptr::null_mut::<async_call_data>();
    /* the type of pass we are currently doing */
    let mut phase: stubless_phase = STUBLESS_CALCSIZE;
    let mut status: RPC_STATUS = RPC_S_OK;

    if (*pAsync).StubInfo.is_null() {
        return (RPC_S_INVALID_ASYNC_HANDLE) as RPC_STATUS;
    }

    async_call_data = (*pAsync).StubInfo as *mut async_call_data;
    pStubMsg = (*async_call_data).pStubMsg as PMIDL_STUB_MESSAGE;

    if !(*async_call_data).retval_ptr.is_null() {
        TRACE!("stub implementation returned 0x%Ix\n");
        *(*async_call_data).retval_ptr = *(Reply as *mut LONG_PTR);
    } else {
        TRACE!("void stub implementation\n");
    }

    phase = STUBLESS_CALCSIZE;
    while phase as ::core::ffi::c_uint <= STUBLESS_FREE as ::core::ffi::c_uint {
        TRACE!("phase = %d\n", phase as ::core::ffi::c_uint);
        match phase as ::core::ffi::c_uint {
            STUBLESS_GETBUFFER => {
                if (*(*async_call_data).pProcHeader).Oi_flags as ::core::ffi::c_int
                    & (Oi_OBJECT_PROC as i32)
                    != 0
                {
                    ERR!("objects not supported\n");
                    free(((*(*async_call_data).pStubMsg).StackTop).cast());
                    I_RpcFree(async_call_data as *mut ::core::ffi::c_void);
                    I_RpcFree(pAsync as *mut ::core::ffi::c_void);
                    RpcRaiseException((RPC_X_BAD_STUB_DATA) as RPC_STATUS);
                } else {
                    (*(*pStubMsg).RpcMsg).BufferLength = (*pStubMsg).BufferLength;
                    /* allocate buffer for [out] and [ret] params */
                    status = I_RpcGetBuffer((*pStubMsg).RpcMsg as *mut RPC_MESSAGE);
                    if status != 0 {
                        RpcRaiseException(status);
                    }
                    (*pStubMsg).Buffer = (*(*pStubMsg).RpcMsg).Buffer as *mut ::core::ffi::c_uchar;
                }
            }
            STUBLESS_CALCSIZE
            | STUBLESS_MARSHAL
            | STUBLESS_MUSTFREE
            | STUBLESS_FREE => {
                stub_do_args(
                    pStubMsg as *mut MIDL_STUB_MESSAGE,
                    (*async_call_data).pHandleFormat,
                    phase,
                    (*async_call_data).number_of_params as ::core::ffi::c_ushort,
                );
            }
            _ => {
                ERR!("shouldn't reach here. phase %d\n", phase as ::core::ffi::c_uint);
            }
        }
        phase += 1;
    }

    /* free server function stack */
    free(((*(*async_call_data).pStubMsg).StackTop).cast());
    I_RpcFree(async_call_data as *mut ::core::ffi::c_void);
    I_RpcFree(pAsync as *mut ::core::ffi::c_void);

    return S_OK;
}
#[no_mangle]
pub unsafe extern "C" fn ndr64_client_call(
    info: *mut MIDL_STUBLESS_PROXY_INFO,
    proc: ULONG,
    retval: *mut c_void,
    stack_top: *mut *mut c_void,
) -> LONG_PTR {
    let mut i: ULONG_PTR;

    TRACE!(
        "info %p, proc %lu, retval %p, stack_top %p\n",
        info,
        proc,
        retval,
        stack_top
    );

    i = 0 as ULONG_PTR;
    while i < (*info).nCount {
        let syntax_info: *const MIDL_SYNTAX_INFO = (*info).pSyntaxInfo.add(i as usize);
        let id: *const RPC_SYNTAX_IDENTIFIER = &raw const (*syntax_info).TransferSyntax;

        TRACE!(
            "Found syntax %s, version %u.%u.\n",
            debugstr_guid(&raw const (*id).SyntaxGUID),
            (*id).SyntaxVersion.MajorVersion as c_int,
            (*id).SyntaxVersion.MinorVersion as c_int
        );

        if memcmp(
            id as *const c_void,
            &raw const ndr_syntax_id as *const c_void,
            core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as size_t,
        ) == 0
        {
            if !retval.is_null() {
                FIXME!("Complex return types are not supported.\n");
            }

            return NdrpClientCall2(
                (*info).pStubDesc,
                (*syntax_info)
                    .ProcString
                    .offset(*(*syntax_info).FmtStringOffset.add(proc as usize) as isize),
                stack_top,
                FALSE as BOOLEAN,
            );
        }
        i = i.wrapping_add(1);
    }

    FIXME!("NDR64 syntax is not supported.\n");
    return 0 as LONG_PTR;
}
#[no_mangle]
pub unsafe extern "C" fn ndr64_async_client_call(info: *mut MIDL_STUBLESS_PROXY_INFO, proc: ULONG, retval: *mut c_void, stack_top: *mut *mut c_void, fpu_stack: *mut *mut c_void) -> LONG_PTR {
    let mut i: ULONG_PTR = 0;

    while i < (*info).nCount {
        let syntax_info: *const MIDL_SYNTAX_INFO = (*info).pSyntaxInfo.offset(i as isize);
        let id: *const RPC_SYNTAX_IDENTIFIER = core::ptr::addr_of!((*syntax_info).TransferSyntax);

        if memcmp(id as *const c_void, core::ptr::addr_of!(ndr_syntax_id) as *const c_void, core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as size_t) == 0 {
            if !retval.is_null() {
                FIXME!("Complex return types are not supported.\n");
            }

            return ndr_async_client_call(
                (*info).pStubDesc,
                (*syntax_info).ProcString.offset(*(*syntax_info).FmtStringOffset.offset(proc as isize) as isize),
                stack_top,
            );
        }

        i = i.wrapping_add(1);
    }

    FIXME!("NDR64 syntax is not supported.\n");
    return 0;
}

// ---- hand-ported (the translation skipped these: they sit beside the asm entry thunks,
// now in thunks_asm.rs, and are compiled only for the arches whose thunks call them) ----

/// ndr_stubless.c `args_regs_to_stack` (aarch64; the C's arm32 arm is not a target here).
/// Rebuilds the x86-style argument array a stubless proxy's format string describes from
/// the register spill `call_stubless_func` made: `data[i]` names, per argument slot, a GP
/// register (0x80+n), an FP register (up to 0x93), a run copied from the caller's stack
/// (0x9d), or a stack slot relative to `pos` (>= 0xa0, signed).
#[cfg(target_arch = "aarch64")]
unsafe fn args_regs_to_stack(
    regs: *mut *mut c_void,
    fpu_regs: *mut *mut c_void,
    header: *const NDR_PROC_PARTIAL_OIF_HEADER,
) -> *mut *mut c_void {
    const NB_GPREGS: u32 = core::mem::size_of::<*mut c_void>() as u32; // 8 gpregs on arm64
    const EXT: u32 = core::mem::size_of::<NDR_PROC_HEADER_EXTS>() as u32;
    let ext = header.add(1) as *const NDR_PROC_HEADER_EXTS;
    let args = regs.add(NB_GPREGS as usize);

    let ext_size = (*ext).Size as u32;
    if ext_size < EXT + 3 {
        return core::ptr::null_mut();
    }
    let mut data = ext.add(1) as *const u8;
    let params = *data as u32 + ((*data.add(1) as u32) << 8);
    let stack = malloc((params as usize).wrapping_mul(core::mem::size_of::<*mut c_void>()) as _)
        as *mut *mut c_void;
    if stack.is_null() {
        return core::ptr::null_mut();
    }
    let size = core::cmp::min(ext_size - EXT - 3, *data.add(2) as u32);
    data = data.add(3);
    // C: for (i = pos = 0; i < size; i++, pos++) -- every `continue` still steps both.
    let (mut i, mut pos): (u32, u32) = (0, 0);
    while i < size {
        let d = *data.add(i as usize) as u32;
        if d < 0x80 {
        } else if d < 0x80 + NB_GPREGS {
            *stack.add(pos as usize) = *regs.add((d - 0x80) as usize);
        } else if d < 0x94 {
            *stack.add(pos as usize) = *fpu_regs.add((d - 0x80 - NB_GPREGS) as usize);
        } else if d == 0x9d {
            // repeat
            if i + 3 >= size {
                break;
            }
            let count = *data.add(i as usize + 2) as u32 + ((*data.add(i as usize + 3) as u32) << 8);
            let rel = *data.add(i as usize + 1) as i8 as i32;
            core::ptr::copy_nonoverlapping(
                args.add(pos.wrapping_add(rel as u32) as usize),
                stack.add(pos as usize),
                count as usize,
            );
            pos = pos.wrapping_add(count.wrapping_sub(1));
            i += 3;
        } else if d < 0xa0 {
        } else {
            *stack.add(pos as usize) = *args.add(pos.wrapping_add(d as u8 as i8 as i32 as u32) as usize);
        }
        i += 1;
        pos = pos.wrapping_add(1);
    }
    stack
}

/// ndr_stubless.c `ndr_stubless_client_call` (not i386): the worker behind every
/// `ObjectStublessClient<n>` entry. `args` is the spilled register/stack argument array
/// (args[0] is `This`), `fpu_regs` the spilled FP argument registers.
#[cfg(not(target_arch = "x86"))]
#[no_mangle]
pub unsafe extern "system" fn ndr_stubless_client_call(
    index: u32,
    args: *mut *mut c_void,
    fpu_regs: *mut *mut c_void,
) -> LONG_PTR {
    let this = *args as *const *const *const c_void;
    let vtbl = *this;
    let proxy_info = *vtbl.offset(-2) as *const MIDL_STUBLESS_PROXY_INFO;
    let format: PFORMAT_STRING = (*proxy_info)
        .ProcFormatString
        .add(*(*proxy_info).FormatStringOffset.add(index as usize) as usize);
    let proc_ = format as *const NDR_PROC_HEADER;
    let mut stack_top = args;

    if is_oicf_stubdesc((*proxy_info).pStubDesc) != 0 {
        let hdr_size = if (*proc_).Oi_flags as u32 & Oi_HAS_RPCFLAGS as u32 != 0 {
            core::mem::size_of::<NDR_PROC_HEADER_RPC>()
        } else {
            core::mem::size_of::<NDR_PROC_HEADER>()
        };
        let hdr = format.add(hdr_size) as *const NDR_PROC_PARTIAL_OIF_HEADER;
        if (*hdr).Oi2Flags.HasExtensions() != 0 {
            let ext = hdr.add(1) as *const NDR_PROC_HEADER_EXTS;
            if (*ext).Size as usize > core::mem::size_of::<NDR_PROC_HEADER_EXTS>() {
                #[cfg(target_arch = "x86_64")]
                {
                    let mut fpu_mask = core::ptr::read_unaligned(ext.add(1) as *const u16);
                    for i in 0..4usize {
                        if fpu_mask & 3 != 0 {
                            *args.add(i) = *fpu_regs.add(i);
                        }
                        fpu_mask >>= 2;
                    }
                }
                #[cfg(target_arch = "aarch64")]
                {
                    stack_top = args_regs_to_stack(args, fpu_regs, hdr);
                }
            }
        }
    }

    let ret = NdrpClientCall2((*proxy_info).pStubDesc, format, stack_top, TRUE as BOOLEAN);
    if stack_top != args {
        free(stack_top as *mut c_void);
    }
    ret
}
