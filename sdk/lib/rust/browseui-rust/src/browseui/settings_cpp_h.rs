use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_079544FA595D: [WCHAR; 42] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x004D, 0x0061, 0x0069, 0x006E, 0x0000];
pub static CPP_COM_WSTR_1EF2647CAD4D: [WCHAR; 16] = [0x0046, 0x0075, 0x006C, 0x006C, 0x0050, 0x0061, 0x0074, 0x0068, 0x0041, 0x0064, 0x0064, 0x0072, 0x0065, 0x0073, 0x0073, 0x0000];
pub static CPP_COM_WSTR_33C687909968: [WCHAR; 13] = [0x0053, 0x0068, 0x006F, 0x0077, 0x0047, 0x006F, 0x0042, 0x0075, 0x0074, 0x0074, 0x006F, 0x006E, 0x0000];
pub static CPP_COM_WSTR_5C7CC41E70E8: [WCHAR; 9] = [0x0046, 0x0075, 0x006C, 0x006C, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
pub static CPP_COM_WSTR_6D95DD9E5DCE: [WCHAR; 15] = [0x0053, 0x0074, 0x0061, 0x0074, 0x0075, 0x0073, 0x0042, 0x0061, 0x0072, 0x004F, 0x0074, 0x0068, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_86A9EBF75414: [WCHAR; 64] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0057, 0x0069, 0x006E, 0x0064, 0x006F, 0x0077, 0x0073, 0x005C, 0x0043, 0x0075, 0x0072, 0x0072, 0x0065, 0x006E, 0x0074, 0x0056, 0x0065, 0x0072, 0x0073, 0x0069, 0x006F, 0x006E, 0x005C, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0043, 0x0061, 0x0062, 0x0069, 0x006E, 0x0065, 0x0074, 0x0053, 0x0074, 0x0061, 0x0074, 0x0065, 0x0000];
pub static CPP_COM_WSTR_C7F53D6E0761: [WCHAR; 7] = [0x004C, 0x006F, 0x0063, 0x006B, 0x0065, 0x0064, 0x0000];
pub static CPP_COM_WSTR_F54062DBCD1F: [WCHAR; 45] = [0x0053, 0x006F, 0x0066, 0x0074, 0x0077, 0x0061, 0x0072, 0x0065, 0x005C, 0x004D, 0x0069, 0x0063, 0x0072, 0x006F, 0x0073, 0x006F, 0x0066, 0x0074, 0x005C, 0x0049, 0x006E, 0x0074, 0x0065, 0x0072, 0x006E, 0x0065, 0x0074, 0x0020, 0x0045, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x005C, 0x0054, 0x006F, 0x006F, 0x006C, 0x0062, 0x0061, 0x0072, 0x0000];

use core::ffi::c_void;




impl ShellSettings {
    pub unsafe fn Save(&mut self) {
        let this_: *mut Self = self;
        SHRegSetUSValueW(CPP_COM_WSTR_079544FA595D.as_ptr(), CPP_COM_WSTR_6D95DD9E5DCE.as_ptr(),
                         REG_DWORD, core::ptr::addr_of_mut!((*this_).fStatusBarVisible) as *mut _, (core::mem::size_of::<BOOL>()) as DWORD, SHREGSET_FORCE_HKCU);

        SHRegSetUSValueW(CPP_COM_WSTR_079544FA595D.as_ptr(), CPP_COM_WSTR_33C687909968.as_ptr(),
                         REG_DWORD, core::ptr::addr_of_mut!((*this_).fShowGoButton) as *mut _, (core::mem::size_of::<BOOL>()) as DWORD, SHREGSET_FORCE_HKCU);

        SHRegSetUSValueW(CPP_COM_WSTR_F54062DBCD1F.as_ptr(), CPP_COM_WSTR_C7F53D6E0761.as_ptr(),
                         REG_DWORD, core::ptr::addr_of_mut!((*this_).fLocked) as *mut _, (core::mem::size_of::<BOOL>()) as DWORD, SHREGSET_FORCE_HKCU);
    }
    pub unsafe fn Load(&mut self) {
        let this_: *mut Self = self;
        (*this_).fStatusBarVisible = SHRegGetBoolUSValueW(CPP_COM_WSTR_079544FA595D.as_ptr(),
                                                 CPP_COM_WSTR_6D95DD9E5DCE.as_ptr(), (FALSE) as BOOL, (TRUE) as BOOL);

        (*this_).fShowGoButton = CAddressBand::ShouldShowGoButton();

        (*this_).fLocked = SHRegGetBoolUSValueW(CPP_COM_WSTR_F54062DBCD1F.as_ptr(),
                                       CPP_COM_WSTR_C7F53D6E0761.as_ptr(), (FALSE) as BOOL, (TRUE) as BOOL);
    }
}

impl CabinetStateSettings {
    pub unsafe fn Load(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base0.cLength = (core::mem::size_of::<CABINETSTATE>()) as u16;
        ReadCabinetState(core::ptr::addr_of_mut!((*this_).__base0), ((*this_).__base0.cLength) as _);

        /* Overrides */
        (*this_).__base0.set_fFullPathTitle((SHRegGetBoolUSValueW(CPP_COM_WSTR_86A9EBF75414.as_ptr(),
                                              CPP_COM_WSTR_5C7CC41E70E8.as_ptr(), (FALSE) as BOOL, (FALSE) as BOOL)) as _);

        (*this_).fFullPathAddress = SHRegGetBoolUSValueW(CPP_COM_WSTR_86A9EBF75414.as_ptr(),
                                                CPP_COM_WSTR_1EF2647CAD4D.as_ptr(), (FALSE) as BOOL, (TRUE) as BOOL);
    }
}
