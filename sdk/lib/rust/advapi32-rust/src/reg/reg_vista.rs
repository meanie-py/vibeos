//! The part of reg.c that advapi32_vista.dll compiles too: the C builds reg.c twice, once
//! whole into advapi32 and once with `_ADVAPI32_VISTA_` into advapi32_vista, which keeps only
//! the predefined-key cache, RegCopyTreeW, RegDeleteTree{A,W}, RegSetKeyValueW and
//! RegLoadMUIString{A,W} (each DLL with its OWN cache state). Moved here verbatim from reg.rs
//! so both crates compile one source, as the C does: advapi32-rust as `crate::reg_vista`,
//! advapi32_vista-rust through `#[path]`. What it calls outside the slice (RegOpenKeyExW,
//! RegCloseKey, ...) comes through the prelude's `crate::externs`: advapi32's own Rust there,
//! advapi32.dll imports in advapi32_vista.
use crate::prelude::*;
use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub const MAX_DEFAULT_HANDLES: usize = 6;

pub const REG_MAX_NAME_SIZE: u32 = 256;

pub const REG_MAX_DATA_SIZE: u32 = 2048;

pub(crate) static mut HandleTableCS: RTL_CRITICAL_SECTION = unsafe { core::mem::zeroed() };
pub(crate) static mut DefaultHandleTable: [HANDLE; MAX_DEFAULT_HANDLES] = [core::ptr::null_mut(); MAX_DEFAULT_HANDLES];
pub(crate) static mut ProcessHeap: HANDLE = core::ptr::null_mut();
pub(crate) static mut DefaultHandlesDisabled: BOOLEAN = 0u8;
pub(crate) static mut DefaultHandleHKUDisabled: BOOLEAN = 0u8;
pub(crate) static mut DllInitialized: BOOLEAN = 0u8;

pub(crate) unsafe fn is_string(r#type: DWORD) -> core::ffi::c_int {
    ((r#type == REG_SZ) || (r#type == REG_EXPAND_SZ) || (r#type == REG_MULTI_SZ)) as core::ffi::c_int
}
#[no_mangle]
pub unsafe extern "C" fn RegInitialize() -> BOOL {
    if DllInitialized == 0 {
        ProcessHeap = RtlGetProcessHeap();
        RtlZeroMemory(
            DefaultHandleTable.as_mut_ptr() as PVOID,
            MAX_DEFAULT_HANDLES as usize * core::mem::size_of::<HANDLE>(),
        );
        RtlInitializeCriticalSection(core::ptr::addr_of_mut!(HandleTableCS));

        DllInitialized = 1;
    }

    1
}
#[no_mangle]
pub unsafe extern "C" fn RegCleanup() -> BOOL {
    CloseDefaultKeys();
    RtlDeleteCriticalSection(core::ptr::addr_of_mut!(HandleTableCS));

    1
}

pub(crate) unsafe fn OpenPredefinedKey(Index: ULONG, Handle: HANDLE) -> NTSTATUS {
    let Status: NTSTATUS;

    match Index {
        0 => {
            Status = OpenClassesRootKey(Handle as PHANDLE);
        }
        1 => {
            Status = RtlOpenCurrentUser(MAXIMUM_ALLOWED as ACCESS_MASK, Handle as PHANDLE);
        }
        2 => {
            Status = OpenLocalMachineKey(Handle as PHANDLE);
        }
        3 => {
            Status = OpenUsersKey(Handle as PHANDLE);
        }
        5 => {
            Status = OpenCurrentConfigKey(Handle as PHANDLE);
        }
        6 => {
            Status = STATUS_NOT_IMPLEMENTED;
        }
        _ => {
            Status = STATUS_INVALID_PARAMETER;
        }
    }

    Status
}

pub(crate) unsafe fn MapDefaultKey(RealKey: PHANDLE, Key: HKEY) -> NTSTATUS {
    let Handle: PHANDLE;
    let Index: ULONG;
    let DoOpen: BOOLEAN;
    let DefDisabled: BOOLEAN;
    let mut Status: NTSTATUS = STATUS_SUCCESS;

    if IsPredefKey(Key) == 0 {
        *RealKey = ((Key as ULONG_PTR) & !0x1) as HANDLE;
        return STATUS_SUCCESS;
    }

    /* Handle special cases here */
    Index = GetPredefKeyIndex(Key) as DWORD;
    if Index >= MAX_DEFAULT_HANDLES as DWORD {
        return STATUS_INVALID_PARAMETER;
    }
    RegInitialize();
    RtlEnterCriticalSection(core::ptr::addr_of_mut!(HandleTableCS));

    if SamePredefKey(Key, HKEY_CURRENT_USER) {
        DefDisabled = DefaultHandleHKUDisabled;
    } else {
        DefDisabled = DefaultHandlesDisabled;
    }

    if DefDisabled == 0 {
        Handle = core::ptr::addr_of_mut!(DefaultHandleTable[Index as usize]);
        DoOpen = if *Handle == core::ptr::null_mut() { 1u8 } else { 0u8 };
    } else {
        Handle = RealKey;
        DoOpen = 1u8;
    }

    if DoOpen != 0 {
        /* create/open the default handle */
        Status = OpenPredefinedKey(Index, Handle as *mut HANDLE as HANDLE);
    }

    if NT_SUCCESS(Status) {
        if DefDisabled == 0 {
            *RealKey = *Handle;
        } else {
            *(Handle as PULONG_PTR) |= 0x1;
        }
    }

    RtlLeaveCriticalSection(core::ptr::addr_of_mut!(HandleTableCS));

    Status
}

pub(crate) unsafe fn CloseDefaultKeys() {
    let mut i: ULONG;
    RegInitialize();
    RtlEnterCriticalSection(core::ptr::addr_of_mut!(HandleTableCS));

    i = 0;
    while i < 6 {
        if DefaultHandleTable[i as usize] != core::ptr::null_mut() {
            NtClose(DefaultHandleTable[i as usize]);
            DefaultHandleTable[i as usize] = core::ptr::null_mut();
        }
        i += 1;
    }

    RtlLeaveCriticalSection(core::ptr::addr_of_mut!(HandleTableCS));
}

pub(crate) unsafe fn OpenClassesRootKey(KeyHandle: PHANDLE) -> NTSTATUS {
    let mut Attributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    let KeyNameBuffer: &[u16] = &[
        0x005C, 0x0052, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0072, 0x0079, 0x005C,
        0x004D, 0x0061, 0x0063, 0x0068, 0x0069, 0x006E, 0x0065, 0x005C, 0x0053, 0x006F,
        0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x0043, 0x004C, 0x0041,
        0x0053, 0x0053, 0x0045, 0x0053, 0x0000,
    ];
    let mut KeyName: _UNICODE_STRING = core::mem::zeroed();
    KeyName.Length = (34 * 2) as u16;
    KeyName.MaximumLength = (35 * 2) as u16;
    KeyName.Buffer = KeyNameBuffer.as_ptr() as *mut u16;

    let Status: NTSTATUS;

    Attributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as u32;
    Attributes.RootDirectory = core::ptr::null_mut();
    Attributes.ObjectName = core::ptr::addr_of_mut!(KeyName);
    Attributes.Attributes = OBJ_CASE_INSENSITIVE;
    Attributes.SecurityDescriptor = core::ptr::null_mut();
    Attributes.SecurityQualityOfService = core::ptr::null_mut();

    Status = NtOpenKey(KeyHandle, MAXIMUM_ALLOWED, core::ptr::addr_of_mut!(Attributes));

    if !NT_SUCCESS(Status) {
        return Status;
    }

    MakeHKCRKey(KeyHandle as *mut HKEY);

    Status
}

pub(crate) unsafe fn OpenLocalMachineKey(KeyHandle: PHANDLE) -> NTSTATUS {
    let mut Attributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    let name: [u16; 18] = [
        0x005C, 0x0052, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0072,
        0x0079, 0x005C, 0x004D, 0x0061, 0x0063, 0x0068, 0x0069, 0x006E,
        0x0065, 0x0000,
    ];
    let mut KeyName: _UNICODE_STRING = core::mem::zeroed();
    KeyName.Length = (17 * core::mem::size_of::<u16>()) as u16;
    KeyName.MaximumLength = (18 * core::mem::size_of::<u16>()) as u16;
    KeyName.Buffer = name.as_ptr() as *mut u16;

    let Status;

    Attributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as u32;
    Attributes.RootDirectory = core::ptr::null_mut();
    Attributes.ObjectName = core::ptr::addr_of_mut!(KeyName);
    Attributes.Attributes = OBJ_CASE_INSENSITIVE;
    Attributes.SecurityDescriptor = core::ptr::null_mut();
    Attributes.SecurityQualityOfService = core::ptr::null_mut();

    Status = NtOpenKey(KeyHandle,
                       MAXIMUM_ALLOWED,
                       core::ptr::addr_of_mut!(Attributes));

    Status
}

pub(crate) unsafe fn OpenUsersKey(KeyHandle: PHANDLE) -> NTSTATUS {
    let mut KeyName: _UNICODE_STRING = core::mem::zeroed();
    let key_name_buf: [u16; 15] = [
        0x5C, 0x52, 0x65, 0x67, 0x69, 0x73, 0x74, 0x72, 0x79, 0x5C, 0x55, 0x73, 0x65, 0x72, 0x00,
    ];
    KeyName.Buffer = key_name_buf.as_ptr() as *mut u16;
    KeyName.Length = (14 * core::mem::size_of::<u16>()) as u16;
    KeyName.MaximumLength = (15 * core::mem::size_of::<u16>()) as u16;

    let mut Attributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    Attributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as u32;
    Attributes.RootDirectory = core::ptr::null_mut();
    Attributes.ObjectName = core::ptr::addr_of_mut!(KeyName);
    Attributes.Attributes = OBJ_CASE_INSENSITIVE;
    Attributes.SecurityDescriptor = core::ptr::null_mut();
    Attributes.SecurityQualityOfService = core::ptr::null_mut();

    NtOpenKey(KeyHandle, MAXIMUM_ALLOWED, core::ptr::addr_of_mut!(Attributes))
}

pub(crate) unsafe fn OpenCurrentConfigKey(KeyHandle: PHANDLE) -> NTSTATUS {
    let KeyNameBuffer: &[u16] = &[
        0x005C, 0x0052, 0x0065, 0x0067, 0x0069, 0x0073, 0x0074, 0x0072, 0x0079, // \Registry
        0x005C, 0x004D, 0x0061, 0x0063, 0x0068, 0x0069, 0x006E, 0x0065,         // \Machine
        0x005C, 0x0053, 0x0079, 0x0073, 0x0074, 0x0065, 0x006D,                 // \System
        0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074,         // \Current
        0x0043, 0x006F, 0x006E, 0x0074, 0x0072, 0x006F, 0x006C,                 // Control
        0x0053, 0x0065, 0x0074,                                                 // Set
        0x005C, 0x0048, 0x0061, 0x0072, 0x0064, 0x0077, 0x0061, 0x0072, 0x0065, // \Hardware
        0x0020, 0x0050, 0x0072, 0x006F, 0x0066, 0x0069, 0x006C, 0x0065, 0x0073, //  Profiles
        0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074,         // \Current
        0x0000,
    ];

    let mut KeyName: _UNICODE_STRING = core::mem::zeroed();
    KeyName.Length = ((KeyNameBuffer.len() - 1) * core::mem::size_of::<u16>()) as u16;
    KeyName.MaximumLength = (KeyNameBuffer.len() * core::mem::size_of::<u16>()) as u16;
    KeyName.Buffer = KeyNameBuffer.as_ptr() as *mut u16;

    let mut Attributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
    Attributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as u32;
    Attributes.RootDirectory = core::ptr::null_mut();
    Attributes.ObjectName = core::ptr::addr_of_mut!(KeyName);
    Attributes.Attributes = OBJ_CASE_INSENSITIVE;
    Attributes.SecurityDescriptor = core::ptr::null_mut();
    Attributes.SecurityQualityOfService = core::ptr::null_mut();

    NtOpenKey(KeyHandle, MAXIMUM_ALLOWED, core::ptr::addr_of_mut!(Attributes))
}

pub(crate) unsafe fn RegpCopyTree(hKeySrc: HKEY, hKeyDest: HKEY) -> NTSTATUS {
    #[repr(C)]
    struct REGP_COPY_KEYS {
        ListEntry: LIST_ENTRY,
        hKeySrc: HANDLE,
        hKeyDest: HANDLE,
    }

    let mut copyQueueHead: LIST_ENTRY = core::mem::zeroed();
    let mut copyKeys: *mut REGP_COPY_KEYS;
    let mut newCopyKeys: *mut REGP_COPY_KEYS;

    let mut InfoBuffer: PVOID;
    let mut Index: ULONG;
    let mut BufferSizeRequired: ULONG = 0;
    let mut BufferSize: ULONG = 0x200;
    let mut Status: NTSTATUS = STATUS_SUCCESS;
    let mut Status2: NTSTATUS;

    InitializeListHead(&mut copyQueueHead);

    InfoBuffer = RtlAllocateHeap(ProcessHeap, 0, BufferSize as SIZE_T);
    if InfoBuffer.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    copyKeys = RtlAllocateHeap(ProcessHeap, 0, core::mem::size_of::<REGP_COPY_KEYS>() as SIZE_T) as *mut REGP_COPY_KEYS;
    if !copyKeys.is_null() {
        (*copyKeys).hKeySrc = hKeySrc as HANDLE;
        (*copyKeys).hKeyDest = hKeyDest as HANDLE;
        InsertHeadList(&mut copyQueueHead, core::ptr::addr_of_mut!((*copyKeys).ListEntry));

        loop {
            copyKeys = (copyQueueHead.Flink as *mut u8).offset(-(core::mem::offset_of!(REGP_COPY_KEYS, ListEntry) as isize)) as *mut REGP_COPY_KEYS;

            /* enumerate all values and copy them */
            Index = 0;
            loop {
                let KeyValue = InfoBuffer as *mut KEY_VALUE_FULL_INFORMATION;
                Status2 = NtEnumerateValueKey(
                    (*copyKeys).hKeySrc,
                    Index,
                    KeyValueFullInformation,
                    InfoBuffer,
                    BufferSize,
                    &mut BufferSizeRequired,
                );
                if NT_SUCCESS(Status2) {
                    let mut ValueName: _UNICODE_STRING = core::mem::zeroed();

                    ValueName.Length = (*KeyValue).NameLength as u16;
                    ValueName.MaximumLength = ValueName.Length;
                    ValueName.Buffer = core::ptr::addr_of_mut!((*KeyValue).Name) as PWSTR;

                    let Data = (KeyValue as usize + (*KeyValue).DataOffset as usize) as PVOID;

                    Status2 = NtSetValueKey(
                        (*copyKeys).hKeyDest,
                        &mut ValueName,
                        (*KeyValue).TitleIndex,
                        (*KeyValue).Type,
                        Data,
                        (*KeyValue).DataLength,
                    );

                    if !NT_SUCCESS(Status2) && NT_SUCCESS(Status) {
                        Status = Status2;
                    }

                    Index += 1;
                } else if Status2 == STATUS_BUFFER_OVERFLOW {
                    let Buffer = RtlReAllocateHeap(ProcessHeap, 0, InfoBuffer, BufferSizeRequired as SIZE_T);
                    if !Buffer.is_null() {
                        InfoBuffer = Buffer;
                        BufferSize = BufferSizeRequired;
                    } else {
                        Status2 = STATUS_INSUFFICIENT_RESOURCES;
                        Index += 1;
                        if NT_SUCCESS(Status) {
                            Status = Status2;
                        }
                    }
                } else {
                    if Status2 != STATUS_NO_MORE_ENTRIES && NT_SUCCESS(Status) {
                        Status = Status2;
                    }
                    break;
                }
            }

            /* enumerate all subkeys and open and enqueue them */
            Index = 0;
            loop {
                let KeyNode = InfoBuffer as *mut KEY_NODE_INFORMATION;
                Status2 = NtEnumerateKey(
                    (*copyKeys).hKeySrc,
                    Index,
                    KeyNodeInformation,
                    InfoBuffer,
                    BufferSize,
                    &mut BufferSizeRequired,
                );
                if NT_SUCCESS(Status2) {
                    let mut KeyHandle: HANDLE = core::ptr::null_mut();
                    let mut NewKeyHandle: HANDLE = core::ptr::null_mut();
                    let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
                    let mut SubKeyName: _UNICODE_STRING = core::mem::zeroed();
                    let mut ClassName: _UNICODE_STRING = core::mem::zeroed();

                    SubKeyName.Length = (*KeyNode).NameLength as u16;
                    SubKeyName.MaximumLength = SubKeyName.Length;
                    SubKeyName.Buffer = core::ptr::addr_of_mut!((*KeyNode).Name) as PWSTR;
                    ClassName.Length = (*KeyNode).ClassLength as u16;
                    ClassName.MaximumLength = ClassName.Length;
                    ClassName.Buffer = (KeyNode as usize + (*KeyNode).ClassOffset as usize) as PWSTR;

                    ObjectAttributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as u32;
                    ObjectAttributes.RootDirectory = (*copyKeys).hKeySrc;
                    ObjectAttributes.Attributes = OBJ_CASE_INSENSITIVE;
                    ObjectAttributes.ObjectName = &mut SubKeyName;
                    ObjectAttributes.SecurityDescriptor = core::ptr::null_mut();
                    ObjectAttributes.SecurityQualityOfService = core::ptr::null_mut();

                    Status2 = NtOpenKey(
                        &mut KeyHandle,
                        KEY_ENUMERATE_SUB_KEYS | KEY_QUERY_VALUE,
                        &mut ObjectAttributes,
                    );
                    if NT_SUCCESS(Status2) {
                        ObjectAttributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as u32;
                        ObjectAttributes.RootDirectory = (*copyKeys).hKeyDest;
                        ObjectAttributes.Attributes = OBJ_CASE_INSENSITIVE;
                        ObjectAttributes.ObjectName = &mut SubKeyName;
                        ObjectAttributes.SecurityDescriptor = core::ptr::null_mut();
                        ObjectAttributes.SecurityQualityOfService = core::ptr::null_mut();

                        Status2 = NtCreateKey(
                            &mut NewKeyHandle,
                            KEY_ALL_ACCESS,
                            &mut ObjectAttributes,
                            (*KeyNode).TitleIndex,
                            &mut ClassName,
                            0,
                            core::ptr::null_mut(),
                        );
                        if NT_SUCCESS(Status2) {
                            newCopyKeys = RtlAllocateHeap(ProcessHeap, 0, core::mem::size_of::<REGP_COPY_KEYS>() as SIZE_T) as *mut REGP_COPY_KEYS;
                            if !newCopyKeys.is_null() {
                                (*newCopyKeys).hKeySrc = KeyHandle;
                                (*newCopyKeys).hKeyDest = NewKeyHandle;
                                InsertTailList(&mut copyQueueHead, core::ptr::addr_of_mut!((*newCopyKeys).ListEntry));
                            } else {
                                NtClose(KeyHandle);
                                NtClose(NewKeyHandle);
                                Status2 = STATUS_INSUFFICIENT_RESOURCES;
                            }
                        } else {
                            NtClose(KeyHandle);
                        }
                    }

                    if !NT_SUCCESS(Status2) && NT_SUCCESS(Status) {
                        Status = Status2;
                    }

                    Index += 1;
                } else if Status2 == STATUS_BUFFER_OVERFLOW {
                    let Buffer = RtlReAllocateHeap(ProcessHeap, 0, InfoBuffer, BufferSizeRequired as SIZE_T);
                    if !Buffer.is_null() {
                        InfoBuffer = Buffer;
                        BufferSize = BufferSizeRequired;
                    } else {
                        Status2 = STATUS_INSUFFICIENT_RESOURCES;
                        Index += 1;
                        if NT_SUCCESS(Status) {
                            Status = Status2;
                        }
                    }
                } else {
                    if Status2 != STATUS_NO_MORE_ENTRIES && NT_SUCCESS(Status) {
                        Status = Status2;
                    }
                    break;
                }
            }

            if (*copyKeys).hKeySrc != hKeySrc as HANDLE {
                NtClose((*copyKeys).hKeySrc);
            }
            if (*copyKeys).hKeyDest != hKeyDest as HANDLE {
                NtClose((*copyKeys).hKeyDest);
            }

            RemoveEntryList(core::ptr::addr_of_mut!((*copyKeys).ListEntry));

            RtlFreeHeap(ProcessHeap, 0, copyKeys as PVOID);

            if IsListEmpty(&mut copyQueueHead)  {
                break;
            }
        }
    } else {
        Status = STATUS_INSUFFICIENT_RESOURCES;
    }

    RtlFreeHeap(ProcessHeap, 0, InfoBuffer);

    Status
}

#[no_mangle]
pub unsafe extern "system" fn RegCopyTreeW(
    hKeySrc: HKEY,
    lpSubKey: LPCWSTR,
    hKeyDest: HKEY,
) -> LONG {
    let mut DestKeyHandle: HANDLE = core::ptr::null_mut();
    let mut KeyHandle: HANDLE = core::ptr::null_mut();
    let CurKey: HANDLE;
    let mut SubKeyHandle: HANDLE = core::ptr::null_mut();
    let mut Status: NTSTATUS;

    Status = MapDefaultKey(&mut KeyHandle, hKeySrc);
    if !NT_SUCCESS(Status) {
        return RtlNtStatusToDosError(Status) as LONG;
    }

    'cleanup2: {
        Status = MapDefaultKey(&mut DestKeyHandle, hKeyDest);
        if !NT_SUCCESS(Status) {
            break 'cleanup2;
        }

        'cleanup: {
            if lpSubKey != core::ptr::null_mut() {
                let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
                let mut SubKeyName: _UNICODE_STRING = core::mem::zeroed();

                RtlInitUnicodeString(&mut SubKeyName, lpSubKey);

                ObjectAttributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as ULONG;
                ObjectAttributes.RootDirectory = KeyHandle;
                ObjectAttributes.Attributes = OBJ_CASE_INSENSITIVE;
                ObjectAttributes.ObjectName = &mut SubKeyName;
                ObjectAttributes.SecurityDescriptor = core::ptr::null_mut();
                ObjectAttributes.SecurityQualityOfService = core::ptr::null_mut();

                Status = NtOpenKey(
                    &mut SubKeyHandle,
                    KEY_ENUMERATE_SUB_KEYS | KEY_QUERY_VALUE,
                    &mut ObjectAttributes,
                );
                if !NT_SUCCESS(Status) {
                    break 'cleanup;
                }

                CurKey = SubKeyHandle;
            } else {
                CurKey = KeyHandle;
            }

            Status = RegpCopyTree(CurKey as HKEY, hKeyDest);

            if SubKeyHandle != core::ptr::null_mut() {
                NtClose(SubKeyHandle);
            }
        }

        if (DestKeyHandle as ULONG_PTR) & 0x1 != 0 {
            NtClose(DestKeyHandle);
        }
    }

    if (KeyHandle as ULONG_PTR) & 0x1 != 0 {
        NtClose(KeyHandle);
    }

    if !NT_SUCCESS(Status) {
        return RtlNtStatusToDosError(Status) as LONG;
    }

    ERROR_SUCCESS as LONG
}

#[no_mangle]
pub unsafe extern "system" fn RegDeleteTreeW(hKey: HKEY, lpszSubKey: LPCWSTR) -> LSTATUS {
    let mut ret: LONG;
    let mut dwMaxSubkeyLen: DWORD = 0;
    let mut dwMaxValueLen: DWORD = 0;
    let mut dwMaxLen: DWORD;
    let mut dwSize: DWORD;
    let Status: NTSTATUS;
    let mut KeyHandle: HANDLE = core::ptr::null_mut();
    let mut hSubKey: HKEY;
    let mut szNameBuf: [u16; MAX_PATH as usize] = [0; MAX_PATH as usize];
    let mut lpszName: *mut u16 = szNameBuf.as_mut_ptr();

    Status = MapDefaultKey(&mut KeyHandle, hKey);
    if !NT_SUCCESS(Status) {
        return RtlNtStatusToDosError(Status) as LSTATUS;
    }

    hSubKey = KeyHandle as HKEY;

    if !lpszSubKey.is_null() {
        ret = RegOpenKeyExW(KeyHandle as HKEY, lpszSubKey, 0, KEY_READ, &mut hSubKey);
        if ret != 0 {
            if (KeyHandle as usize) & 0x1 != 0 {
                NtClose(KeyHandle);
            }
            return ret as LSTATUS;
        }
    }

    ret = 'cleanup: {
        ret = RegQueryInfoKeyW(
            hSubKey,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &mut dwMaxSubkeyLen,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            &mut dwMaxValueLen,
            core::ptr::null_mut(),
            core::ptr::null_mut(),
            core::ptr::null_mut(),
        );
        if ret != 0 {
            break 'cleanup ret;
        }

        dwMaxSubkeyLen += 1;
        dwMaxValueLen += 1;
        dwMaxLen = if dwMaxSubkeyLen > dwMaxValueLen { dwMaxSubkeyLen } else { dwMaxValueLen };
        if dwMaxLen as usize > core::mem::size_of::<[u16; MAX_PATH as usize]>() / core::mem::size_of::<u16>() {
            lpszName = RtlAllocateHeap(RtlGetProcessHeap(), 0, ((dwMaxLen as usize) * core::mem::size_of::<u16>()) as SIZE_T) as *mut u16;
            if lpszName.is_null() {
                ret = ERROR_NOT_ENOUGH_MEMORY as LONG;
                break 'cleanup ret;
            }
        }

        loop {
            dwSize = dwMaxLen;
            if RegEnumKeyExW(
                hSubKey,
                0,
                lpszName,
                &mut dwSize,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            ) != 0 {
                break;
            }

            ret = RegDeleteTreeW(hSubKey, lpszName);
            if ret != 0 {
                break 'cleanup ret;
            }
        }

        if !lpszSubKey.is_null() {
            ret = RegDeleteKeyW(KeyHandle as HKEY, lpszSubKey);
        } else {
            loop {
                dwSize = dwMaxLen;
                if RegEnumValueW(
                    KeyHandle as HKEY,
                    0,
                    lpszName,
                    &mut dwSize,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                ) != 0 {
                    break;
                }

                ret = RegDeleteValueW(KeyHandle as HKEY, lpszName);
                if ret != 0 {
                    break 'cleanup ret;
                }
            }
        }

        ret
    };

    if lpszName != szNameBuf.as_mut_ptr() {
        RtlFreeHeap(RtlGetProcessHeap(), 0, lpszName as PVOID);
    }
    if !lpszSubKey.is_null() {
        RegCloseKey(hSubKey);
    }

    if (KeyHandle as usize) & 0x1 != 0 {
        NtClose(KeyHandle);
    }

    ret as LSTATUS
}

#[no_mangle]
pub unsafe extern "system" fn RegDeleteTreeA(hKey: HKEY, lpSubKey: LPCSTR) -> LONG {
    let mut SubKeyName: _UNICODE_STRING = _UNICODE_STRING {
        Length: 0,
        MaximumLength: 0,
        Buffer: core::ptr::null_mut(),
    };
    let Ret: LONG;

    if !lpSubKey.is_null()
        && RtlCreateUnicodeStringFromAsciiz(&mut SubKeyName, lpSubKey) == 0
    {
        return ERROR_NOT_ENOUGH_MEMORY as LONG;
    }

    Ret = RegDeleteTreeW(hKey, SubKeyName.Buffer);

    RtlFreeUnicodeString(&mut SubKeyName);

    Ret
}

#[no_mangle]
pub unsafe extern "system" fn RegSetKeyValueW(
    hKey: HKEY,
    lpSubKey: LPCWSTR,
    lpValueName: LPCWSTR,
    dwType: DWORD,
    lpData: LPCVOID,
    cbData: DWORD,
) -> LONG {
    let mut KeyHandle: HANDLE = core::ptr::null_mut();
    let mut CurKey: HANDLE;
    let mut SubKeyHandle: HANDLE = core::ptr::null_mut();
    let mut Status: NTSTATUS;
    let mut Ret: LONG;

    Status = MapDefaultKey(&mut KeyHandle, hKey);
    if !NT_SUCCESS(Status) {
        return RtlNtStatusToDosError(Status) as LONG;
    }

    'cleanup: {
        if !lpSubKey.is_null() {
            let mut ObjectAttributes: _OBJECT_ATTRIBUTES = core::mem::zeroed();
            let mut SubKeyName: _UNICODE_STRING = core::mem::zeroed();

            RtlInitUnicodeString(&mut SubKeyName, lpSubKey);

            ObjectAttributes.Length = core::mem::size_of::<_OBJECT_ATTRIBUTES>() as ULONG;
            ObjectAttributes.RootDirectory = KeyHandle;
            ObjectAttributes.ObjectName = &mut SubKeyName;
            ObjectAttributes.Attributes = OBJ_CASE_INSENSITIVE;
            ObjectAttributes.SecurityDescriptor = core::ptr::null_mut();
            ObjectAttributes.SecurityQualityOfService = core::ptr::null_mut();

            Status = NtOpenKey(&mut SubKeyHandle, KEY_SET_VALUE, &mut ObjectAttributes);
            if !NT_SUCCESS(Status) {
                Ret = RtlNtStatusToDosError(Status) as LONG;
                break 'cleanup;
            }

            CurKey = SubKeyHandle;
        } else {
            CurKey = KeyHandle;
        }

        Ret = RegSetValueExW(
            CurKey as HKEY,
            lpValueName,
            0,
            dwType,
            lpData as *const BYTE,
            cbData,
        );

        if !SubKeyHandle.is_null() {
            NtClose(SubKeyHandle);
        }
    }

    if (KeyHandle as ULONG_PTR) & 0x1 != 0 {
        NtClose(KeyHandle);
    }

    Ret
}

pub(crate) unsafe fn load_string(hModule: HINSTANCE, mut resId: UINT, pwszBuffer: LPWSTR, mut cMaxChars: INT) -> i32 {
    let hMemory: HGLOBAL;
    let hResource: HRSRC;
    let mut pString: *mut WCHAR;
    let mut idxString: i32;

    if HIWORD(resId) == 0xffff {
        resId = (-((resId as INT))) as UINT;
    }

    hResource = FindResourceW(hModule, MAKEINTRESOURCEW(LOWORD(resId >> 4) + 1), RT_STRING as LPWSTR) as HRSRC;
    if hResource.is_null() {
        return 0;
    }
    hMemory = LoadResource(hModule, hResource as HANDLE);
    if hMemory.is_null() {
        return 0;
    }
    pString = LockResource(hMemory) as *mut WCHAR;

    idxString = (resId & 0xf) as i32;
    while {
        let old = idxString;
        idxString -= 1;
        old != 0
    } {
        pString = pString.add((*pString as usize) + 1);
    }

    if pwszBuffer.is_null() {
        return *pString as i32;
    }

    cMaxChars = if (*pString as INT) < cMaxChars {
        *pString as INT
    } else {
        cMaxChars - 1
    };
    if cMaxChars >= 0 {
        memcpy(
            pwszBuffer as *mut core::ffi::c_void,
            pString.add(1) as *const core::ffi::c_void,
            (cMaxChars as usize) * core::mem::size_of::<WCHAR>(),
        );
        *pwszBuffer.add(cMaxChars as usize) = 0;
    }

    cMaxChars
}

#[no_mangle]
pub unsafe extern "system" fn RegLoadMUIStringW(
    hKey: HKEY,
    pszValue: LPCWSTR,
    pszOutBuf: LPWSTR,
    cbOutBuf: DWORD,
    pcbData: LPDWORD,
    Flags: DWORD,
    pszDirectory: LPCWSTR,
) -> LONG {
    let mut dwValueType: DWORD = 0;
    let mut cbData: DWORD = 0;
    let mut pwszTempBuffer: LPWSTR = core::ptr::null_mut();
    let mut pwszExpandedBuffer: LPWSTR = core::ptr::null_mut();
    let mut pwszFullPath: LPWSTR = core::ptr::null_mut();
    let mut result: LONG;

    'cleanup: loop {
        /* Parameter sanity checks. */
        if hKey.is_null() || pszOutBuf.is_null() {
            return ERROR_INVALID_PARAMETER as LONG;
        }

        /* Check for value existence and correctness of it's type, allocate a buffer and load it. */
        result = RegQueryValueExW(
            hKey,
            pszValue,
            core::ptr::null_mut(),
            &mut dwValueType,
            core::ptr::null_mut(),
            &mut cbData,
        );
        if result != ERROR_SUCCESS as LONG {
            break 'cleanup;
        }
        if !(dwValueType == REG_SZ || dwValueType == REG_EXPAND_SZ) || cbData == 0 {
            result = ERROR_FILE_NOT_FOUND as LONG;
            break 'cleanup;
        }
        pwszTempBuffer = HeapAlloc(GetProcessHeap(), 0, cbData as SIZE_T) as LPWSTR;
        if pwszTempBuffer.is_null() {
            result = ERROR_NOT_ENOUGH_MEMORY as LONG;
            break 'cleanup;
        }
        result = RegQueryValueExW(
            hKey,
            pszValue,
            core::ptr::null_mut(),
            &mut dwValueType,
            pwszTempBuffer as LPBYTE,
            &mut cbData,
        );
        if result != ERROR_SUCCESS as LONG {
            break 'cleanup;
        }

        /* Expand environment variables, if appropriate, or copy the original string over. */
        if dwValueType == REG_EXPAND_SZ {
            let cchExpanded = ExpandEnvironmentStringsW(pwszTempBuffer, core::ptr::null_mut(), 0);
            if cchExpanded == 0 {
                result = GetLastError() as LONG; /* the C reports success with no string */
                break 'cleanup;
            }
            cbData = cchExpanded * core::mem::size_of::<u16>() as DWORD;
            pwszExpandedBuffer = HeapAlloc(GetProcessHeap(), 0, cbData as SIZE_T) as LPWSTR;
            if pwszExpandedBuffer.is_null() {
                result = ERROR_NOT_ENOUGH_MEMORY as LONG;
                break 'cleanup;
            }
            ExpandEnvironmentStringsW(pwszTempBuffer, pwszExpandedBuffer, cchExpanded);
        } else {
            pwszExpandedBuffer = HeapAlloc(GetProcessHeap(), 0, cbData as SIZE_T) as LPWSTR;
            if pwszExpandedBuffer.is_null() {
                result = ERROR_NOT_ENOUGH_MEMORY as LONG;
                break 'cleanup;
            }
            memcpy(
                pwszExpandedBuffer as *mut core::ffi::c_void,
                pwszTempBuffer as *const core::ffi::c_void,
                cbData as usize,
            );
        }

        /* If the value references a resource based string, parse the value and load the string.
         * Else just copy over the original value. */
        result = ERROR_SUCCESS as LONG;
        if *pwszExpandedBuffer != b'@' as u16 {
            lstrcpynW(
                pszOutBuf,
                pwszExpandedBuffer,
                (cbOutBuf / core::mem::size_of::<u16>() as DWORD) as INT,
            );
        } else {
            let pComma: *mut u16 = wcsrchr(pwszExpandedBuffer, b',' as u16);
            let uiStringId: UINT;
            let hModule: HMODULE;

            /* Format of the expanded value is 'path_to_dll,-resId' */
            if pComma.is_null() || *pComma.add(1) != b'-' as u16 {
                result = ERROR_BADKEY as LONG;
                break 'cleanup;
            }

            uiStringId = _wtoi(pComma.add(2)) as UINT;
            *pComma = 0;

            /* A relative DLL path is relative to pszDirectory. Upstream ignores the directory. */
            let mut pwszModule: LPWSTR = pwszExpandedBuffer.add(1);
            let absolute = *pwszModule == b'\\' as u16
                || (*pwszModule != 0 && *pwszModule.add(1) == b':' as u16);
            if !pszDirectory.is_null() && *pszDirectory != 0 && !absolute {
                let cchDirectory = lstrlenW(pszDirectory) as usize;
                let cchModule = lstrlenW(pwszModule) as usize;
                /* directory, separator, module, terminator */
                pwszFullPath = HeapAlloc(
                    GetProcessHeap(),
                    0,
                    ((cchDirectory + cchModule + 2) * core::mem::size_of::<WCHAR>()) as SIZE_T,
                ) as LPWSTR;
                if pwszFullPath.is_null() {
                    result = ERROR_NOT_ENOUGH_MEMORY as LONG;
                    break 'cleanup;
                }
                core::ptr::copy_nonoverlapping(pszDirectory, pwszFullPath, cchDirectory);
                *pwszFullPath.add(cchDirectory) = b'\\' as u16;
                core::ptr::copy_nonoverlapping(
                    pwszModule,
                    pwszFullPath.add(cchDirectory + 1),
                    cchModule + 1,
                );
                pwszModule = pwszFullPath;
            }

            hModule = LoadLibraryExW(
                pwszModule,
                core::ptr::null_mut(),
                LOAD_LIBRARY_AS_DATAFILE,
            );
            if hModule.is_null()
                || load_string(
                    hModule as HINSTANCE,
                    uiStringId,
                    pszOutBuf,
                    (cbOutBuf / core::mem::size_of::<u16>() as DWORD) as INT,
                ) == 0
            {
                result = ERROR_BADKEY as LONG;
            }
            FreeLibrary(hModule);
        }

        break 'cleanup;
    }

    HeapFree(GetProcessHeap(), 0, pwszTempBuffer as *mut core::ffi::c_void);
    HeapFree(GetProcessHeap(), 0, pwszExpandedBuffer as *mut core::ffi::c_void);
    HeapFree(GetProcessHeap(), 0, pwszFullPath as *mut core::ffi::c_void);
    result
}

#[no_mangle]
pub unsafe extern "system" fn RegLoadMUIStringA(
    hKey: HKEY,
    pszValue: LPCSTR,
    pszOutBuf: LPSTR,
    cbOutBuf: DWORD,
    pcbData: LPDWORD,
    Flags: DWORD,
    pszDirectory: LPCSTR,
) -> LONG {
    let mut valueW: _UNICODE_STRING = core::mem::zeroed();
    let mut baseDirW: _UNICODE_STRING = core::mem::zeroed();
    let mut pwszBuffer: *mut WCHAR;
    let mut cbData: DWORD = cbOutBuf * core::mem::size_of::<WCHAR>() as DWORD;
    let result: LONG;

    valueW.Buffer = core::ptr::null_mut();
    baseDirW.Buffer = core::ptr::null_mut();
    pwszBuffer = core::ptr::null_mut();

    'cleanup: {
        if RtlCreateUnicodeStringFromAsciiz(&mut valueW, pszValue) == 0
            || RtlCreateUnicodeStringFromAsciiz(&mut baseDirW, pszDirectory) == 0
            || {
                pwszBuffer = HeapAlloc(GetProcessHeap(), 0, cbData as SIZE_T) as *mut WCHAR;
                pwszBuffer.is_null()
            }
        {
            result = ERROR_NOT_ENOUGH_MEMORY as LONG;
            break 'cleanup;
        }

        result = RegLoadMUIStringW(
            hKey,
            valueW.Buffer,
            pwszBuffer,
            cbData,
            core::ptr::null_mut(),
            Flags,
            baseDirW.Buffer,
        );

        if result == ERROR_SUCCESS as LONG {
            cbData = WideCharToMultiByte(
                CP_ACP,
                0,
                pwszBuffer,
                -1,
                pszOutBuf,
                cbOutBuf as i32,
                core::ptr::null_mut(),
                core::ptr::null_mut(),
            ) as DWORD;
            if !pcbData.is_null() {
                *pcbData = cbData;
            }
        }
    }

    HeapFree(GetProcessHeap(), 0, pwszBuffer as *mut core::ffi::c_void);
    RtlFreeUnicodeString(&mut baseDirW);
    RtlFreeUnicodeString(&mut valueW);

    result
}
