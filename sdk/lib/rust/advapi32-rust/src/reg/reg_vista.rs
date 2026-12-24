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

pub(crate) fn is_string(r#type: DWORD) -> core::ffi::c_int {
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

unsafe extern "system" {
    fn GetFileAttributesW(lpFileName: LPCWSTR) -> DWORD;
    fn GetFullPathNameW(lpFileName: LPCWSTR, nBufferLength: DWORD, lpBuffer: LPWSTR, lpFilePart: *mut LPWSTR) -> DWORD;
}
const INVALID_FILE_ATTRIBUTES: DWORD = 0xFFFF_FFFF;
const LOAD_LIBRARY_AS_IMAGE_RESOURCE: DWORD = 0x20;

/// Zeroed characters on the process heap.
struct WideBuffer(&'static mut [WCHAR]);

impl WideBuffer {
    fn new(length: usize) -> Option<Self> {
        let size = length.checked_mul(core::mem::size_of::<WCHAR>())?;
        unsafe {
            let buffer = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, size as SIZE_T) as *mut WCHAR;
            (!buffer.is_null()).then(|| Self(core::slice::from_raw_parts_mut(buffer, length)))
        }
    }
}

impl Drop for WideBuffer {
    fn drop(&mut self) {
        unsafe { HeapFree(GetProcessHeap(), 0, self.0.as_mut_ptr() as *mut c_void) };
    }
}

fn until_nul(s: &[WCHAR]) -> &[WCHAR] {
    &s[..s.iter().position(|&c| c == 0).unwrap_or(s.len())]
}

/// The characters of string `id`, not terminated: they point into the module's resources.
unsafe fn find_string<'a>(module: HMODULE, id: UINT) -> Result<&'a [WCHAR], LONG> {
    let resource = FindResourceW(module, MAKEINTRESOURCEW(LOWORD(id >> 4) + 1), RT_STRING as LPWSTR) as HRSRC;
    if resource.is_null() {
        return Err(GetLastError() as LONG);
    }
    let memory = LoadResource(module, resource as HANDLE);
    if memory.is_null() {
        return Err(GetLastError() as LONG);
    }
    // A block holds sixteen counted strings.
    let mut string = LockResource(memory) as *const WCHAR;
    for _ in 0..id & 0xf {
        string = string.add(*string as usize + 1);
    }
    match *string {
        0 => Err(ERROR_NOT_FOUND as LONG),
        length => Ok(core::slice::from_raw_parts(string.add(1), length as usize)),
    }
}

/// Loads the string a value of the form `@module,-id` names. Follows Wine's: the value must be such
/// a reference, the module must exist at its path, and the size needed comes back in `pcbData`.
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
    const WCHAR_SIZE: DWORD = core::mem::size_of::<WCHAR>() as DWORD;
    let truncate = Flags & REG_MUI_STRING_TRUNCATE != 0;
    if hKey.is_null()
        || (pszOutBuf.is_null() && cbOutBuf != 0)
        || cbOutBuf % WCHAR_SIZE != 0
        || (truncate && !pcbData.is_null())
        || Flags & !REG_MUI_STRING_TRUNCATE != 0
    {
        return ERROR_INVALID_PARAMETER as LONG;
    }

    let (mut kind, mut size): (DWORD, DWORD) = (0, 0);
    let mut result = RegQueryValueExW(hKey, pszValue, core::ptr::null_mut(), &mut kind, core::ptr::null_mut(), &mut size);
    if result != ERROR_SUCCESS as LONG {
        return result;
    }
    if !(kind == REG_SZ || kind == REG_EXPAND_SZ) || size == 0 {
        return ERROR_FILE_NOT_FOUND as LONG;
    }
    // One zeroed character more than the value: it need not be terminated.
    let Some(value) = WideBuffer::new((size / WCHAR_SIZE) as usize + 2) else {
        return ERROR_NOT_ENOUGH_MEMORY as LONG;
    };
    result = RegQueryValueExW(hKey, pszValue, core::ptr::null_mut(), &mut kind, value.0.as_mut_ptr() as LPBYTE, &mut size);
    if result != ERROR_SUCCESS as LONG {
        return result;
    }
    if value.0[0] != b'@' as WCHAR {
        return ERROR_INVALID_DATA as LONG;
    }

    // Environment variables are expanded whatever the type.
    let length = ExpandEnvironmentStringsW(value.0.as_ptr(), core::ptr::null_mut(), 0);
    if length == 0 {
        return GetLastError() as LONG;
    }
    let Some(expanded) = WideBuffer::new(length as usize + 1) else {
        return ERROR_NOT_ENOUGH_MEMORY as LONG;
    };
    ExpandEnvironmentStringsW(value.0.as_ptr(), expanded.0.as_mut_ptr(), length);
    let expanded = until_nul(expanded.0);

    let Some(comma) = expanded.iter().rposition(|&c| c == b',' as WCHAR) else {
        return ERROR_INVALID_DATA as LONG;
    };
    if expanded.get(comma + 1) != Some(&(b'-' as WCHAR)) {
        return ERROR_INVALID_DATA as LONG;
    }
    let id = expanded[comma + 2..]
        .iter()
        .map_while(|&c| char::from_u32(c as u32)?.to_digit(10))
        .fold(0 as UINT, |id, digit| id.wrapping_mul(10).wrapping_add(digit));

    let directory = if pszDirectory.is_null() {
        &[][..]
    } else {
        core::slice::from_raw_parts(pszDirectory, lstrlenW(pszDirectory) as usize)
    };
    let separator: &[WCHAR] = match directory.last() {
        Some(&c) if c != b'\\' as WCHAR => &[b'\\' as WCHAR],
        _ => &[],
    };
    let name = &expanded[1..comma];
    let Some(path) = WideBuffer::new(directory.len() + separator.len() + name.len() + 1) else {
        return ERROR_NOT_ENOUGH_MEMORY as LONG;
    };
    for (to, from) in path.0.iter_mut().zip(directory.iter().chain(separator).chain(name)) {
        *to = *from;
    }

    // The module is the file at this path; the loader's search path has no say.
    if GetFileAttributesW(path.0.as_ptr()) == INVALID_FILE_ATTRIBUTES {
        return ERROR_FILE_NOT_FOUND as LONG;
    }
    let length = GetFullPathNameW(path.0.as_ptr(), 0, core::ptr::null_mut(), core::ptr::null_mut());
    if length == 0 {
        return GetLastError() as LONG;
    }
    let Some(full) = WideBuffer::new(length as usize + 1) else {
        return ERROR_NOT_ENOUGH_MEMORY as LONG;
    };
    GetFullPathNameW(path.0.as_ptr(), length, full.0.as_mut_ptr(), core::ptr::null_mut());

    let module = LoadLibraryExW(full.0.as_ptr(), core::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE);
    if module.is_null() {
        return GetLastError() as LONG;
    }
    result = match find_string(module, id) {
        Err(error) => error,
        Ok(string) => {
            if !pcbData.is_null() {
                *pcbData = (string.len() as DWORD + 1) * WCHAR_SIZE;
            }
            let room = (cbOutBuf / WCHAR_SIZE) as usize;
            if room > string.len() || (truncate && room > 0) {
                let count = string.len().min(room - 1);
                core::ptr::copy_nonoverlapping(string.as_ptr(), pszOutBuf, count);
                *pszOutBuf.add(count) = 0;
                ERROR_SUCCESS as LONG
            } else {
                ERROR_MORE_DATA as LONG
            }
        }
    };
    FreeLibrary(module);
    result
}

/// Not implemented on Windows either.
// EMPTY-BY-DESIGN: as the line above says; the C does more than Windows here.
#[no_mangle]
pub extern "system" fn RegLoadMUIStringA(
    _hKey: HKEY,
    _pszValue: LPCSTR,
    _pszOutBuf: LPSTR,
    _cbOutBuf: DWORD,
    _pcbData: LPDWORD,
    _Flags: DWORD,
    _pszDirectory: LPCSTR,
) -> LONG {
    ERROR_CALL_NOT_IMPLEMENTED as LONG
}
