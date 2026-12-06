use crate::prelude::*;
use core::ffi::c_void;

unsafe extern "C" fn init_MIDL_ES_MESSAGE(pEsMsg: *mut MIDL_ES_MESSAGE) {
    memset(pEsMsg as *mut core::ffi::c_void, 0, core::mem::size_of::<MIDL_ES_MESSAGE>());
    /* even if we are unmarshalling, as we don't want pointers to be pointed
     * to buffer memory */
    (*pEsMsg).StubMsg.IsClient = (TRUE as u8);
    (*pEsMsg).set_MesVersion((1) as _);
}

#[no_mangle]
pub unsafe extern "system" fn MesEncodeIncrementalHandleCreate(
    UserState: *mut core::ffi::c_void,
    AllocFn: MIDL_ES_ALLOC,
    WriteFn: MIDL_ES_WRITE,
    pHandle: *mut handle_t,
) -> RPC_STATUS {
    let mut pEsMsg: *mut MIDL_ES_MESSAGE;

    pEsMsg = malloc(core::mem::size_of::<MIDL_ES_MESSAGE>() as size_t) as *mut MIDL_ES_MESSAGE;
    if pEsMsg.is_null() {
        return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
    }

    init_MIDL_ES_MESSAGE(pEsMsg);

    (*pEsMsg).Operation = MES_ENCODE;
    (*pEsMsg).UserState = UserState;
    (*pEsMsg).set_HandleStyle(MES_INCREMENTAL_HANDLE as ULONG);
    (*pEsMsg).Alloc = AllocFn;
    (*pEsMsg).Write = WriteFn;

    *pHandle = pEsMsg as handle_t;

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MesDecodeIncrementalHandleCreate(
    UserState: *mut ::core::ffi::c_void,
    ReadFn: MIDL_ES_READ,
    pHandle: *mut handle_t,
) -> RPC_STATUS {
    let mut pEsMsg: *mut MIDL_ES_MESSAGE = ::core::ptr::null_mut::<MIDL_ES_MESSAGE>();
    WINE_TRACE!("(%p, %p, %p)\n", UserState, ReadFn, pHandle);
    pEsMsg = malloc(core::mem::size_of::<MIDL_ES_MESSAGE>() as size_t)
        as *mut MIDL_ES_MESSAGE;
    if pEsMsg.is_null() {
        return RPC_S_OUT_OF_MEMORY as RPC_STATUS;
    }
    init_MIDL_ES_MESSAGE(pEsMsg);
    (*pEsMsg).Operation = MES_DECODE;
    (*pEsMsg).UserState = UserState;
    (*pEsMsg).set_HandleStyle((MES_INCREMENTAL_HANDLE as ULONG) as _);
    (*pEsMsg).Read = ReadFn;
    *pHandle = pEsMsg as handle_t;
    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn MesIncrementalHandleReset(
    Handle: handle_t,
    UserState: *mut core::ffi::c_void,
    AllocFn: MIDL_ES_ALLOC,
    WriteFn: MIDL_ES_WRITE,
    ReadFn: MIDL_ES_READ,
    Operation: MIDL_ES_CODE,
) -> RPC_STATUS {
    let pEsMsg: *mut MIDL_ES_MESSAGE = Handle as *mut MIDL_ES_MESSAGE;

    init_MIDL_ES_MESSAGE(pEsMsg);

    (*pEsMsg).Operation = Operation;
    (*pEsMsg).UserState = UserState;
    (*pEsMsg).set_HandleStyle((MES_INCREMENTAL_HANDLE) as _);
    (*pEsMsg).Alloc = AllocFn;
    (*pEsMsg).Write = WriteFn;
    (*pEsMsg).Read = ReadFn;

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MesBufferHandleReset(
    Handle: handle_t,
    HandleStyle: ULONG,
    Operation: MIDL_ES_CODE,
    Buffer: *mut *mut ::core::ffi::c_char,
    BufferSize: ULONG,
    EncodedSize: *mut ULONG,
) -> RPC_STATUS {
    let mut pEsMsg: *mut MIDL_ES_MESSAGE = Handle as *mut MIDL_ES_MESSAGE;

    // WINE_TRACE("(%p, %lu, %d, %p, %lu, %p)\n", ...) diagnostic omitted: no trace macro in this crate.

    if Handle.is_null() || Buffer.is_null() || EncodedSize.is_null() {
        return (RPC_S_INVALID_ARG) as RPC_STATUS;
    }

    if Operation as ::core::ffi::c_uint != MES_ENCODE
        && Operation as ::core::ffi::c_uint != MES_DECODE
        && Operation as ::core::ffi::c_uint != MES_ENCODE_NDR64
    {
        return (RPC_S_INVALID_ARG) as RPC_STATUS;
    }

    if HandleStyle != MES_FIXED_BUFFER_HANDLE && HandleStyle != MES_DYNAMIC_BUFFER_HANDLE {
        return (RPC_S_INVALID_ARG) as RPC_STATUS;
    }

    init_MIDL_ES_MESSAGE(pEsMsg);

    (*pEsMsg).Operation = Operation;
    (*pEsMsg).set_HandleStyle((HandleStyle) as _);
    if HandleStyle == MES_FIXED_BUFFER_HANDLE {
        (*pEsMsg).Buffer = *Buffer as *mut ::core::ffi::c_uchar;
    } else {
        (*pEsMsg).pDynBuffer = Buffer as *mut *mut ::core::ffi::c_uchar;
    }
    (*pEsMsg).BufferSize = BufferSize;
    (*pEsMsg).pEncodedSize = EncodedSize;

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MesHandleFree(Handle: handle_t) -> RPC_STATUS {
    free(Handle as *mut core::ffi::c_void);
    return RPC_S_OK;
}

unsafe extern "C" fn validate_mes_buffer_pointer(
    mut Buffer: *const ::core::ffi::c_char,
) -> RPC_STATUS {
    if Buffer.is_null() {
        return RPC_S_INVALID_ARG as RPC_STATUS;
    }
    if ((Buffer as ULONG_PTR) & (7 as ULONG_PTR)) != (0 as ULONG_PTR) {
        return RPC_X_INVALID_BUFFER as RPC_STATUS;
    }
    return RPC_S_OK as RPC_STATUS;
}

#[no_mangle]
pub unsafe extern "system" fn MesEncodeFixedBufferHandleCreate(
    Buffer: *mut ::core::ffi::c_char,
    BufferSize: ULONG,
    pEncodedSize: *mut ULONG,
    pHandle: *mut handle_t,
) -> RPC_STATUS {
    let mut pEsMsg: *mut MIDL_ES_MESSAGE;
    let mut status: RPC_STATUS;

    status = validate_mes_buffer_pointer(Buffer);
    if status != 0 {
        return status;
    }

    if pEncodedSize.is_null() {
        return (RPC_S_INVALID_ARG) as RPC_STATUS;
    }

    /* FIXME: check BufferSize too */

    pEsMsg = malloc(core::mem::size_of::<MIDL_ES_MESSAGE>() as size_t) as *mut MIDL_ES_MESSAGE;
    if pEsMsg.is_null() {
        return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
    }

    init_MIDL_ES_MESSAGE(pEsMsg);

    (*pEsMsg).Operation = MES_ENCODE;
    (*pEsMsg).set_HandleStyle((MES_FIXED_BUFFER_HANDLE) as _);
    (*pEsMsg).Buffer = Buffer as *mut ::core::ffi::c_uchar;
    (*pEsMsg).BufferSize = BufferSize;
    (*pEsMsg).pEncodedSize = pEncodedSize;

    *pHandle = pEsMsg as handle_t;

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MesEncodeDynBufferHandleCreate(
    Buffer: *mut *mut core::ffi::c_char,
    pEncodedSize: *mut ULONG,
    pHandle: *mut handle_t,
) -> RPC_STATUS {
    let mut pEsMsg: *mut MIDL_ES_MESSAGE = core::ptr::null_mut();

    TRACE!("(%p, %p, %p)\n", Buffer, pEncodedSize, pHandle);

    if pEncodedSize.is_null() {
        return (RPC_S_INVALID_ARG) as RPC_STATUS;
    }

    pEsMsg = malloc(core::mem::size_of::<MIDL_ES_MESSAGE>() as size_t) as *mut MIDL_ES_MESSAGE;
    if pEsMsg.is_null() {
        return (RPC_S_OUT_OF_MEMORY) as RPC_STATUS;
    }

    init_MIDL_ES_MESSAGE(pEsMsg);

    (*pEsMsg).Operation = MES_ENCODE;
    (*pEsMsg).set_HandleStyle(MES_DYNAMIC_BUFFER_HANDLE as ULONG);
    (*pEsMsg).pDynBuffer = Buffer as *mut *mut core::ffi::c_uchar;
    (*pEsMsg).pEncodedSize = pEncodedSize;

    *pHandle = pEsMsg as handle_t;

    return RPC_S_OK;
}

#[no_mangle]
pub unsafe extern "system" fn MesDecodeBufferHandleCreate(
    Buffer: *mut ::core::ffi::c_char,
    BufferSize: ULONG,
    pHandle: *mut handle_t,
) -> RPC_STATUS {
    let mut pEsMsg: *mut MIDL_ES_MESSAGE = ::core::ptr::null_mut::<MIDL_ES_MESSAGE>();
    let mut status: RPC_STATUS = 0;
    WINE_TRACE!("(%p, %ld, %p)\n", Buffer, BufferSize, pHandle);
    status = validate_mes_buffer_pointer(Buffer);
    if status != 0 {
        return status;
    }
    pEsMsg = malloc(::core::mem::size_of::<MIDL_ES_MESSAGE>() as size_t)
        as *mut MIDL_ES_MESSAGE;
    if pEsMsg.is_null() {
        return RPC_S_OUT_OF_MEMORY as RPC_STATUS;
    }
    init_MIDL_ES_MESSAGE(pEsMsg);
    (*pEsMsg).Operation = MES_DECODE;
    (*pEsMsg).set_HandleStyle(MES_FIXED_BUFFER_HANDLE as ::core::ffi::c_int as ULONG as ULONG);
    (*pEsMsg).Buffer = Buffer as *mut ::core::ffi::c_uchar;
    (*pEsMsg).BufferSize = BufferSize;
    *pHandle = pEsMsg as handle_t;
    return RPC_S_OK as RPC_STATUS;
}

unsafe extern "C" fn es_data_alloc(pEsMsg: *mut MIDL_ES_MESSAGE, size: ULONG) {
    if (*pEsMsg).HandleStyle() as ::core::ffi::c_int == MES_INCREMENTAL_HANDLE as ::core::ffi::c_int
    {
        let mut tmpsize: ::core::ffi::c_uint = size as ::core::ffi::c_uint;
        (*pEsMsg).Alloc.unwrap_unchecked()(
            (*pEsMsg).UserState,
            &raw mut (*pEsMsg).StubMsg.Buffer as *mut *mut ::core::ffi::c_char,
            &raw mut tmpsize,
        );
        if (tmpsize as ULONG) < size {
            ERR!("not enough bytes allocated - requested %ld, got %d\n", size, tmpsize);
            RpcRaiseException((RPC_S_OUT_OF_MEMORY) as RPC_STATUS);
        }
    } else if (*pEsMsg).HandleStyle() as ::core::ffi::c_int
        == MES_FIXED_BUFFER_HANDLE as ::core::ffi::c_int
    {
        (*pEsMsg).StubMsg.Buffer = (*pEsMsg).Buffer;
    }
    (*pEsMsg).StubMsg.BufferStart = (*pEsMsg).StubMsg.Buffer;
    (*(*pEsMsg).StubMsg.RpcMsg).Buffer = (*pEsMsg).StubMsg.BufferStart as *mut ::core::ffi::c_void;
}

unsafe extern "C" fn es_data_read(pEsMsg: *mut MIDL_ES_MESSAGE, size: ULONG) {
    if (*pEsMsg).HandleStyle() == MES_INCREMENTAL_HANDLE {
        let mut tmpsize: ::core::ffi::c_uint = size as ::core::ffi::c_uint;

        (*pEsMsg).Read.unwrap_unchecked()(
            (*pEsMsg).UserState,
            core::ptr::addr_of_mut!((*pEsMsg).StubMsg.Buffer) as *mut *mut ::core::ffi::c_char,
            core::ptr::addr_of_mut!(tmpsize),
        );
        if (tmpsize as ULONG) < size {
            ERR!("not enough bytes read - requested %ld, got %d\n", size, tmpsize);
            RpcRaiseException((RPC_S_OUT_OF_MEMORY) as RPC_STATUS);
        }
    } else {
        /* FIXME: validate BufferSize? */
        (*pEsMsg).StubMsg.Buffer = (*pEsMsg).Buffer;
        (*pEsMsg).Buffer = (*pEsMsg).Buffer.offset(size as isize);
        (*pEsMsg).BufferSize = (*pEsMsg).BufferSize.wrapping_sub(size);
    }
    (*pEsMsg).StubMsg.BufferLength = size;
    (*pEsMsg).StubMsg.BufferStart = (*pEsMsg).StubMsg.Buffer;
    (*(*pEsMsg).StubMsg.RpcMsg).Buffer = (*pEsMsg).StubMsg.BufferStart as *mut ::core::ffi::c_void;
    (*pEsMsg).StubMsg.BufferEnd = (*pEsMsg).StubMsg.Buffer.offset(size as isize);
}

unsafe extern "C" fn es_data_write(mut pEsMsg: *mut MIDL_ES_MESSAGE, mut size: ULONG) {
    if (*pEsMsg).HandleStyle() as ::core::ffi::c_int == MES_INCREMENTAL_HANDLE as ::core::ffi::c_int
    {
        WINE_TRACE!("%ld to incremental handle\n", size);
        (*pEsMsg).Write.unwrap_unchecked()(
            (*pEsMsg).UserState,
            (*pEsMsg).StubMsg.BufferStart as *mut ::core::ffi::c_char,
            size as ::core::ffi::c_uint,
        );
    } else {
        WINE_TRACE!("%ld to dynamic or fixed buffer handle\n", size);
        *(*pEsMsg).pEncodedSize = (*(*pEsMsg).pEncodedSize).wrapping_add(size);
    };
}

unsafe extern "C" fn mes_proc_header_buffer_size() -> ULONG {
    return 4 + 2 * (core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as ULONG) + 12;
}

unsafe extern "C" fn mes_proc_header_marshal(pEsMsg: *mut MIDL_ES_MESSAGE) {
    let client_interface: *const RPC_CLIENT_INTERFACE =
        (*(*pEsMsg).StubMsg.StubDesc).RpcInterfaceInformation as *const RPC_CLIENT_INTERFACE;
    *((*pEsMsg).StubMsg.Buffer as *mut WORD) = 0x0101 as WORD;
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(2 as isize);
    *((*pEsMsg).StubMsg.Buffer as *mut WORD) = 0xcccc as WORD;
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(2 as isize);
    memcpy(
        (*pEsMsg).StubMsg.Buffer as *mut core::ffi::c_void,
        core::ptr::addr_of!((*client_interface).TransferSyntax) as *const core::ffi::c_void,
        core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as usize,
    );
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as isize);
    memcpy(
        (*pEsMsg).StubMsg.Buffer as *mut core::ffi::c_void,
        core::ptr::addr_of!((*pEsMsg).InterfaceId) as *const core::ffi::c_void,
        core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as usize,
    );
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as isize);
    *((*pEsMsg).StubMsg.Buffer as *mut DWORD) = (*pEsMsg).ProcNumber as DWORD;
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(4 as isize);
    *((*pEsMsg).StubMsg.Buffer as *mut DWORD) = 0x00000001 as DWORD;
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(4 as isize);
    *((*pEsMsg).StubMsg.Buffer as *mut DWORD) = (*pEsMsg).ByteCount as DWORD;
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(4 as isize);
}

unsafe extern "C" fn mes_proc_header_unmarshal(pEsMsg: *mut MIDL_ES_MESSAGE) {
    let client_interface: *const RPC_CLIENT_INTERFACE =
        (*(*pEsMsg).StubMsg.StubDesc).RpcInterfaceInformation as *const RPC_CLIENT_INTERFACE;

    es_data_read(pEsMsg, mes_proc_header_buffer_size());

    if *((*pEsMsg).StubMsg.Buffer as *mut WORD) != 0x0101 {
        RpcRaiseException((RPC_X_WRONG_ES_VERSION) as RPC_STATUS);
    }
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(2 as isize);
    if *((*pEsMsg).StubMsg.Buffer as *mut WORD) != 0xcccc {
        FIXME!(
            "unknown value at Buffer[2] 0x%04x\n",
            *((*pEsMsg).StubMsg.Buffer as *mut WORD) as core::ffi::c_int
        );
    }
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(2 as isize);
    if memcmp(
        (*pEsMsg).StubMsg.Buffer as *const core::ffi::c_void,
        core::ptr::addr_of!((*client_interface).TransferSyntax) as *const core::ffi::c_void,
        core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as usize,
    ) != 0
    {
        let AlienTransferSyntax: *const RPC_SYNTAX_IDENTIFIER =
            (*pEsMsg).StubMsg.Buffer as *const RPC_SYNTAX_IDENTIFIER;
        ERR!(
            "bad transfer syntax %s {%d.%d}\n",
            debugstr_guid(core::ptr::addr_of!((*AlienTransferSyntax).SyntaxGUID)),
            (*AlienTransferSyntax).SyntaxVersion.MajorVersion as core::ffi::c_uint,
            (*AlienTransferSyntax).SyntaxVersion.MinorVersion as core::ffi::c_uint
        );
        RpcRaiseException((RPC_S_UNSUPPORTED_TRANS_SYN) as RPC_STATUS);
    }
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as usize as isize);
    memcpy(
        core::ptr::addr_of_mut!((*pEsMsg).InterfaceId) as *mut core::ffi::c_void,
        (*pEsMsg).StubMsg.Buffer as *const core::ffi::c_void,
        core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as usize,
    );
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(core::mem::size_of::<RPC_SYNTAX_IDENTIFIER>() as usize as isize);
    (*pEsMsg).ProcNumber = *((*pEsMsg).StubMsg.Buffer as *mut DWORD) as ULONG;
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(4 as isize);
    if *((*pEsMsg).StubMsg.Buffer as *mut DWORD) != 0x00000001 {
        FIXME!(
            "unknown value 0x%08lx, expected 0x00000001\n",
            *((*pEsMsg).StubMsg.Buffer as *mut DWORD)
        );
    }
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(4 as isize);
    (*pEsMsg).ByteCount = *((*pEsMsg).StubMsg.Buffer as *mut DWORD) as ULONG;
    (*pEsMsg).StubMsg.Buffer = (*pEsMsg)
        .StubMsg
        .Buffer
        .offset(4 as isize);
    if (*pEsMsg)
        .ByteCount
        .wrapping_add(mes_proc_header_buffer_size())
        < (*pEsMsg).ByteCount
    {
        RpcRaiseException((RPC_S_INVALID_BOUND) as RPC_STATUS);
    }
}

#[no_mangle]
pub unsafe extern "C" fn NdrMesProcEncodeDecode_v(
    Handle: handle_t,
    pStubDesc: *const MIDL_STUB_DESC,
    mut pFormat: PFORMAT_STRING,
    ap_list: *mut ::core::ffi::c_void,
) {
    /* pointer to start of stack where arguments start */
    let mut rpcMsg: RPC_MESSAGE = core::mem::zeroed();
    let pEsMsg: *mut MIDL_ES_MESSAGE = Handle as *mut MIDL_ES_MESSAGE;
    /* size of stack */
    let mut stack_size: u16;
    /* header for procedure string */
    let pProcHeader: *const NDR_PROC_HEADER =
        pFormat.offset(0 as isize) as *const NDR_PROC_HEADER;
    let client_interface: *const RPC_CLIENT_INTERFACE;
    let mut number_of_params: u32 = 0; // out-param of convert_old_args
    let mut arg_buffer: [ULONG_PTR; 256] = [0; 256];

    /* Later NDR language versions probably won't be backwards compatible */
    if (*pStubDesc).Version > 0x50002 {
        RpcRaiseException((RPC_X_WRONG_STUB_VERSION) as RPC_STATUS);
    }

    client_interface = (*pStubDesc).RpcInterfaceInformation as *const RPC_CLIENT_INTERFACE;
    (*pEsMsg).InterfaceId = (*client_interface).InterfaceId;

    if (*pProcHeader).Oi_flags as i32 & (Oi_HAS_RPCFLAGS as i32) != 0 {
        let header_rpc: *const NDR_PROC_HEADER_RPC =
            pFormat.offset(0 as isize) as *const NDR_PROC_HEADER_RPC;
        stack_size = (*header_rpc).stack_size;
        (*pEsMsg).ProcNumber = (*header_rpc).proc_num as ULONG;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER_RPC>() as isize);
    } else {
        stack_size = (*pProcHeader).stack_size;
        (*pEsMsg).ProcNumber = (*pProcHeader).proc_num as ULONG;
        pFormat = pFormat.offset(core::mem::size_of::<NDR_PROC_HEADER>() as isize);
    }

    if (*pProcHeader).handle_type == 0 {
        match (*pFormat) as u32 {
            v if (v) as u32 == FC_BIND_PRIMITIVE => {
                /* explicit primitive */
                pFormat = pFormat.offset(core::mem::size_of::<NDR_EHD_PRIMITIVE>() as isize);
            }
            v if (v) as u32 == FC_BIND_GENERIC => {
                /* explicit generic */
                pFormat = pFormat.offset(core::mem::size_of::<NDR_EHD_GENERIC>() as isize);
            }
            v if (v) as u32 == FC_BIND_CONTEXT => {
                /* explicit context */
                pFormat = pFormat.offset(core::mem::size_of::<NDR_EHD_CONTEXT>() as isize);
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

    memset(
        (core::ptr::addr_of_mut!(rpcMsg)).cast(),
        0,
        core::mem::size_of::<RPC_MESSAGE>(),
    );
    (*pEsMsg).StubMsg.RpcMsg = core::ptr::addr_of_mut!(rpcMsg);
    (*pEsMsg).StubMsg.StubDesc = pStubDesc;
    (*pEsMsg).StubMsg.pfnAllocate = (*pStubDesc).pfnAllocate;
    (*pEsMsg).StubMsg.pfnFree = (*pStubDesc).pfnFree;

    /* create the full pointer translation tables, if requested */
    if (*pProcHeader).Oi_flags as i32 & (Oi_FULL_PTR_USED as i32) != 0 {
        (*pEsMsg).StubMsg.FullPtrXlatTables =
            NdrFullPointerXlatInit(0, XLAT_CLIENT);
    }

    /* needed for conformance of top-level objects */
    // va_start(args, pFormat); StackTop = va_arg(args, unsigned char *): the shim hands us &ap.
    (*pEsMsg).StubMsg.StackTop = varargs_rust::VaArgs::from_ptr(ap_list).arg::<*mut u8>();

    pFormat = convert_old_args(
        core::ptr::addr_of_mut!((*pEsMsg).StubMsg),
        pFormat,
        stack_size as u32,
        (FALSE) as BOOL,
        core::ptr::addr_of_mut!(arg_buffer) as *mut core::ffi::c_void,
        core::mem::size_of::<[ULONG_PTR; 256]>() as u32,
        core::ptr::addr_of_mut!(number_of_params),
    );

    match (*pEsMsg).Operation {
        op if op == MES_ENCODE => {
            (*pEsMsg).StubMsg.BufferLength = mes_proc_header_buffer_size();

            client_do_args(
                core::ptr::addr_of_mut!((*pEsMsg).StubMsg),
                pFormat,
                STUBLESS_CALCSIZE,
                (FALSE) as BOOLEAN,
                number_of_params as u16,
                core::ptr::null_mut(),
            );

            (*pEsMsg).ByteCount = (*pEsMsg)
                .StubMsg
                .BufferLength
                .wrapping_sub(mes_proc_header_buffer_size());
            es_data_alloc(pEsMsg, (*pEsMsg).StubMsg.BufferLength);

            mes_proc_header_marshal(pEsMsg);

            client_do_args(
                core::ptr::addr_of_mut!((*pEsMsg).StubMsg),
                pFormat,
                STUBLESS_MARSHAL,
                (FALSE) as BOOLEAN,
                number_of_params as u16,
                core::ptr::null_mut(),
            );

            es_data_write(pEsMsg, (*pEsMsg).ByteCount);
        }
        op if op == MES_DECODE => {
            mes_proc_header_unmarshal(pEsMsg);

            es_data_read(pEsMsg, (*pEsMsg).ByteCount);

            client_do_args(
                core::ptr::addr_of_mut!((*pEsMsg).StubMsg),
                pFormat,
                STUBLESS_UNMARSHAL,
                (FALSE) as BOOLEAN,
                number_of_params as u16,
                core::ptr::null_mut(),
            );
        }
        _ => {
            RpcRaiseException((RPC_S_INTERNAL_ERROR) as RPC_STATUS);
            return;
        }
    }
    /* free the full pointer translation tables */
    if (*pProcHeader).Oi_flags as i32 & (Oi_FULL_PTR_USED as i32) != 0 {
        NdrFullPointerXlatFree((*pEsMsg).StubMsg.FullPtrXlatTables);
    }
}



#[no_mangle]
pub unsafe extern "system" fn NdrMesTypeDecode2(
    Handle: handle_t,
    pPicklingInfo: *const MIDL_TYPE_PICKLING_INFO,
    pStubDesc: *const MIDL_STUB_DESC,
    pFormatString: PFORMAT_STRING,
    pObject: *mut core::ffi::c_void,
) {
    // FIXME("(%p, %p, %p, %p, %p)\n", Handle, pPicklingInfo, pStubDesc, pFormatString, pObject);
}

#[no_mangle]
pub unsafe extern "system" fn NdrMesTypeEncode2(
    Handle: handle_t,
    pPicklingInfo: *const MIDL_TYPE_PICKLING_INFO,
    pStubDesc: *const MIDL_STUB_DESC,
    pFormatString: PFORMAT_STRING,
    pObject: *const core::ffi::c_void,
) {
    // FIXME("(%p, %p, %p, %p, %p)\n", Handle, pPicklingInfo, pStubDesc, pFormatString, pObject);
}

#[no_mangle]
pub unsafe extern "system" fn NdrMesTypeFree2(
    Handle: handle_t,
    pPicklingInfo: *const MIDL_TYPE_PICKLING_INFO,
    pStubDesc: *const MIDL_STUB_DESC,
    pFormatString: PFORMAT_STRING,
    pObject: *mut core::ffi::c_void,
) {
    // FIXME("(%p, %p, %p, %p, %p)\n", Handle, pPicklingInfo, pStubDesc, pFormatString, pObject);
}
