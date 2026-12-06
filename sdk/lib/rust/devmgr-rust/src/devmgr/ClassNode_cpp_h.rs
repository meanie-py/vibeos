use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_F5612CDBA813: [WCHAR; 10] = [0x0043, 0x006C, 0x0061, 0x0073, 0x0073, 0x0044, 0x0065, 0x0073, 0x0063, 0x0000];

use core::ffi::c_void;

impl CClassNode {
    pub unsafe fn __ctor_0(&mut self, ClassGuid: LPGUID, ImageListData: PSP_CLASSIMAGELIST_DATA) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(ClassNode, ImageListData);
        (*this_).__init_vtables();
        {
            CopyMemory!(
                core::ptr::addr_of_mut!((*this_).__base0.m_ClassGuid) as *mut core::ffi::c_void,
                ClassGuid as *const core::ffi::c_void,
                core::mem::size_of::<GUID>(),
            );
        }
    }
    pub unsafe fn SetupNode__body(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut RequiredSize: DWORD = 0;
        let mut Type: DWORD = 0;
        let mut Size: DWORD = 0;
        let mut Success: DWORD = 0;
        let mut hKey: HKEY = core::ptr::null_mut();

        // Open the registry key for this class
        hKey = SetupDiOpenClassRegKeyExW(addr_of_mut!((*this_).__base0.m_ClassGuid),
                                         MAXIMUM_ALLOWED,
                                         DIOCR_INSTALLER,
                                         core::ptr::null_mut(),
                                         core::ptr::null_mut());
        if hKey != (INVALID_HANDLE_VALUE).cast()
        {
            // Lookup the class description (win7+)
            Size = core::mem::size_of_val(&(*this_).__base0.m_DisplayName) as DWORD;
            Success = (RegQueryValueExW(hKey,
                                       CPP_COM_WSTR_F5612CDBA813.as_ptr(),
                                       core::ptr::null_mut(),
                                       addr_of_mut!(Type),
                                       addr_of_mut!((*this_).__base0.m_DisplayName) as LPBYTE,
                                       addr_of_mut!(Size))) as DWORD;
            if Success == ERROR_SUCCESS
            {
                if Type != REG_SZ
                {
                    Success = ERROR_INVALID_DATA;
                }
                // Check if the string starts with an @
                else if (*this_).__base0.m_DisplayName[0 as usize] == 0x0040u16
                {
                    // The description is located in a module resource
                    Success = (*this_).ConvertResourceDescriptorToString(addr_of_mut!((*this_).__base0.m_DisplayName) as LPWSTR,
                        core::mem::size_of_val(&(*this_).__base0.m_DisplayName) as DWORD);
                }
            }
            else if Success == ERROR_FILE_NOT_FOUND
            {
                // WinXP stores the description in the default value
                Size = core::mem::size_of_val(&(*this_).__base0.m_DisplayName) as DWORD;
                Success = (RegQueryValueExW(hKey,
                                           core::ptr::null(),
                                           core::ptr::null_mut(),
                                           addr_of_mut!(Type),
                                           addr_of_mut!((*this_).__base0.m_DisplayName) as LPBYTE,
                                           addr_of_mut!(Size))) as DWORD;
                if Success == ERROR_SUCCESS && Type != REG_SZ
                {
                    Success = ERROR_INVALID_DATA;
                }
            }

            // Close the registry key
            RegCloseKey(hKey);
        }
        else
        {
            Success = GetLastError();
        }

        // Check if we failed to get the class description
        if Success != ERROR_SUCCESS
        {
            // Use the class name as the description
            RequiredSize = _countof!((*this_).__base0.m_DisplayName) as DWORD;
            let _ = SetupDiClassNameFromGuidW(addr_of_mut!((*this_).__base0.m_ClassGuid),
                                            addr_of_mut!((*this_).__base0.m_DisplayName) as LPWSTR,
                                            RequiredSize,
                                            addr_of_mut!(RequiredSize));
        }

        // Get the image index for this class
        let _ = SetupDiGetClassImageIndex((*this_).__base0.m_ImageListData,
                                        addr_of_mut!((*this_).__base0.m_ClassGuid),
                                        addr_of_mut!((*this_).__base0.m_ClassImage));

        return true;
    }
    pub unsafe fn ConvertResourceDescriptorToString(&mut self, ResourceDescriptor: LPWSTR, ResourceDescriptorSize: u32) -> u32 {
        let this_: *mut Self = self;
        let mut ModulePath: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
        let mut ResString: [u16; 256] = [0u16; 256];
        let mut ResourceId: i32 = 0;
        let mut hModule: HMODULE = core::ptr::null_mut();
        let mut ptr: LPWSTR = core::ptr::null_mut();
        let mut Size: u32 = 0;
        let mut dwError: u32 = 0;

        // First check for a semi colon */
        ptr = wcschr(ResourceDescriptor, 0x003B_u16);
        if !ptr.is_null() {
            // This must be an inf based descriptor, the desc is after the semi colon
            ptr = ptr.add(1);
            StringCbCopyW(ResourceDescriptor, (ResourceDescriptorSize) as _, ptr);
            dwError = ERROR_SUCCESS;
        } else {
            // This must be a dll resource based descriptor. Find the comma
            ptr = wcschr(ResourceDescriptor, 0x002C_u16);
            if ptr.is_null() {
                return ERROR_INVALID_DATA;
            }

            // Terminate the string where the comma was
            *ptr = UNICODE_NULL;

            // Expand any environment strings
            Size = ExpandEnvironmentStringsW(
                ResourceDescriptor.add(1),
                ModulePath.as_mut_ptr(),
                MAX_PATH,
            );
            if Size > MAX_PATH {
                return ERROR_BUFFER_OVERFLOW;
            }
            if Size == 0 {
                return GetLastError();
            }

            // Put the comma back and move past it
            *ptr = 0x002C_u16;
            ptr = ptr.add(1);

            // Load the dll
            hModule = LoadLibraryExW(
                ModulePath.as_mut_ptr(),
                core::ptr::null_mut(),
                LOAD_LIBRARY_AS_DATAFILE,
            );
            if hModule.is_null() {
                return GetLastError();
            }

            // Convert the resource id to a number
            ResourceId = _wtoi(ptr);

            // If the number is negative, make it positive
            if ResourceId < 0 {
                ResourceId = -ResourceId;
            }

            // Load the string from the dll
            if LoadStringW(
                hModule,
                ResourceId as u32,
                ResString.as_mut_ptr(),
                256,
            ) != 0
            {
                StringCbCopyW(ResourceDescriptor, (ResourceDescriptorSize) as _, ResString.as_mut_ptr());
                dwError = ERROR_SUCCESS;
            } else {
                dwError = GetLastError();
            }

            // Free the library
            FreeLibrary(hModule);
        }

        return dwError;
    }
}
