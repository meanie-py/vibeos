// atl80.dll's own TU (dll/win32/atl80/atl80.c), built only with the `atl80` feature.
use crate::atl::atl::{AtlRegisterClassCategoriesHelper, AtlRegisterTypeLib};
use crate::prelude::*;
use core::ffi::c_void;

#[no_mangle]
pub unsafe extern "system" fn AtlComModuleRegisterServer(
    mod_: *mut _ATL_COM_MODULE,
    bRegTypeLib: BOOL,
    clsid: *const CLSID,
) -> HRESULT {
    TRACE!("(%p %x %s)\n", mod_, bRegTypeLib, debugstr_guid(clsid));
    let mut catmap: *const _ATL_CATMAP_ENTRY = core::ptr::null();
    let mut iter: *mut *mut _ATL_OBJMAP_ENTRY = core::ptr::null_mut();
    let mut hres: HRESULT;

    iter = (*mod_).m_ppAutoObjMapFirst;
    while iter < (*mod_).m_ppAutoObjMapLast {
        if !(*iter).is_null()
            && (clsid.is_null() || ((IsEqualCLSID!((**iter).pclsid, clsid)) != 0))
        {
            TRACE!("Registering clsid %s\n", debugstr_guid((**iter).pclsid));
            hres = ((**iter).pfnUpdateRegistry.unwrap_unchecked())((TRUE as i32));
            if hres < 0 {
                return hres;
            }

            catmap = ((**iter).pfnGetCategoryMap.unwrap_unchecked())()
                as *const _ATL_CATMAP_ENTRY;
            if !catmap.is_null() {
                hres = AtlRegisterClassCategoriesHelper((**iter).pclsid, catmap, (TRUE) as BOOL);
                if hres < 0 {
                    return hres;
                }
            }
        }
        iter = iter.add(1);
    }

    if bRegTypeLib != 0 {
        hres = AtlRegisterTypeLib((*mod_).m_hInstTypeLib, core::ptr::null_mut());
        if hres < 0 {
            return hres;
        }
    }

    return S_OK;
}
