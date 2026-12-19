use crate::prelude::*;
use core::ffi::c_void;












impl CACLMulti {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        {
            (*this_).fObjectCount = 0;
            (*this_).fCurrentObject = 0;
            (*this_).fObjects = core::ptr::null_mut();
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        let mut i: INT;

        i = 0;
        while i < (*this_).fObjectCount {
            (*this_).release_obj((*this_).fObjects.offset(i as isize));
            i += 1;
        }
        CoTaskMemFree((*this_).fObjects as *mut core::ffi::c_void);
    }
    pub unsafe fn Next(&mut self, celt: ULONG, rgelt: *mut LPOLESTR, pceltFetched: *mut ULONG) -> HRESULT {
        let this_: *mut Self = self;
        while (*this_).fCurrentObject < (*this_).fObjectCount {
            if !((*(*this_).fObjects.offset((*this_).fCurrentObject as isize)).pEnum).is_null() {
                /* native browseui 6.0 also returns only one element */
                let ret: HRESULT = ((*(*this_).fObjects.offset((*this_).fCurrentObject as isize)).pEnum).as_mut().unwrap_unchecked().Next(1, rgelt, pceltFetched);
                if ret != S_FALSE {
                    return ret;
                }
            }
            (*this_).fCurrentObject += 1;
        }

        if !pceltFetched.is_null() {
            *pceltFetched = 0;
        }
        *rgelt = core::ptr::null_mut();
        return S_FALSE;
    }
    pub unsafe fn Skip(&mut self, celt: ULONG) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
    pub unsafe fn Reset(&mut self) -> HRESULT {
        let this_: *mut Self = self;
        let mut i: INT;

        (*this_).fCurrentObject = 0;
        i = 0;
        while i < (*this_).fObjectCount {
            if !(*(*this_).fObjects.add(i as usize)).pEnum.is_null() {
                (*(*(*this_).fObjects.add(i as usize)).pEnum).Reset();
            }
            i += 1;
        }
        return S_OK;
    }
    pub unsafe fn Clone(&mut self, ppOut: *mut *mut IEnumString) -> HRESULT {
        let this_: *mut Self = self;
        *ppOut = core::ptr::null_mut();
        /* native browseui 6.0 returns this: */
        return E_OUTOFMEMORY;
    }
    pub unsafe fn Expand(&mut self, wstr: LPCOLESTR) -> HRESULT {
        let this_: *mut Self = self;
        let mut res: HRESULT = S_OK;
        let mut i: INT;

        i = 0;
        'outer: while i < (*this_).fObjectCount {
            'body: {
                if (*(*this_).fObjects.offset(i as isize)).pACL.is_null() {
                    break 'body;
                }
                res = (*(*(*this_).fObjects.offset(i as isize)).pACL).Expand(wstr);
                if res == S_OK {
                    break 'outer;
                }
            }
            i += 1;
        }
        return res;
    }
    pub unsafe fn Append(&mut self, punk: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        if punk.is_null() {
            return E_FAIL;
        }

        let _ = 0;
        (*this_).fObjects = CoTaskMemRealloc(
            (*this_).fObjects as *mut core::ffi::c_void,
            (core::mem::size_of::<ACLMultiSublist>() * (((*this_).fObjectCount + 1) as usize)) as SIZE_T,
        ) as *mut ACLMultiSublist;
        (*(*this_).fObjects.add((*this_).fObjectCount as usize)).punk = punk;
        (*punk).AddRef();
        if FAILED_UNEXPECTEDLY!((*punk).QueryInterface(
            &IID_IEnumString,
            core::ptr::addr_of_mut!((*(*this_).fObjects.add((*this_).fObjectCount as usize)).pEnum)
                as *mut *mut core::ffi::c_void,
        )) {
            (*(*this_).fObjects.add((*this_).fObjectCount as usize)).pEnum = core::ptr::null_mut();
        }
        if FAILED_UNEXPECTEDLY!((*punk).QueryInterface(
            &IID_IACList,
            core::ptr::addr_of_mut!((*(*this_).fObjects.add((*this_).fObjectCount as usize)).pACL)
                as *mut *mut core::ffi::c_void,
        )) {
            (*(*this_).fObjects.add((*this_).fObjectCount as usize)).pACL = core::ptr::null_mut();
        }
        (*this_).fObjectCount += 1;
        return S_OK;
    }
    pub unsafe fn Remove(&mut self, punk: *mut IUnknown) -> HRESULT {
        let this_: *mut Self = self;
        let mut i: INT = 0;

        while i < (*this_).fObjectCount {
            if (*(*this_).fObjects.offset(i as isize)).punk == punk {
                (*this_).release_obj((*this_).fObjects.offset(i as isize));
                MoveMemory!(
                    (*this_).fObjects.offset(i as isize) as *mut core::ffi::c_void,
                    (*this_).fObjects.offset((i + 1) as isize) as *const core::ffi::c_void,
                    (((*this_).fObjectCount - i - 1) as usize)
                        * core::mem::size_of::<ACLMultiSublist>(),
                );
                (*this_).fObjectCount -= 1;
                (*this_).fObjects = CoTaskMemRealloc(
                    (*this_).fObjects as *mut core::ffi::c_void,
                    (core::mem::size_of_val(&*(*this_).fObjects.offset(0 as isize))
                        * ((*this_).fObjectCount as usize)) as SIZE_T,
                ) as *mut ACLMultiSublist;
                return S_OK;
            }
            i += 1;
        }

        return E_FAIL;
    }
    pub unsafe fn release_obj(&mut self, obj: *mut ACLMultiSublist) {
        let this_: *mut Self = self;
        (*(*obj).punk).Release();
        if !(*obj).pEnum.is_null() {
            (*(*obj).pEnum).Release();
        }
        if !(*obj).pACL.is_null() {
            (*(*obj).pACL).Release();
        }
    }
}
