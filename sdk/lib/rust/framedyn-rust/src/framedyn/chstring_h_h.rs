use crate::prelude::*;
use core::ffi::c_void;















#[no_mangle]
pub unsafe extern "C" fn cxx_op_eq__0(s1: &CHString, s2: CHSTRING_LPCWSTR) -> i32 {
    return ((*(s1 as *const CHString as *mut CHString)).Compare__0(s2) == 0) as i32;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_eq__1(s1: &CHString, s2: &CHString) -> BOOL {
    return ((*(s1 as *const CHString as *mut CHString)).Compare__0((*(s2 as *const CHString as *mut CHString)).op_to_const_unsigned_short()) == 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_ne__0(s1: &CHString, s2: CHSTRING_LPCWSTR) -> BOOL {
    ((*(s1 as *const CHString as *mut CHString)).Compare__0(s2) != 0) as BOOL
}

#[no_mangle]
pub unsafe extern "C" fn cxx_op_ne__1(s1: &CHString, s2: &CHString) -> BOOL {
    return ((*(s1 as *const CHString as *mut CHString)).Compare__0((*(s2 as *const CHString as *mut CHString)).op_to_const_unsigned_short()) != 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_lt__0(s1: &CHString, s2: CHSTRING_LPCWSTR) -> BOOL {
    let s1m: *mut CHString = s1 as *const CHString as *mut CHString;
    return ((*s1m).Compare__0(s2) < 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_lt__1(s1: &CHString, s2: &CHString) -> BOOL {
    ((*(s1 as *const CHString as *mut CHString)).Compare__0(
        (*(s2 as *const CHString as *mut CHString)).op_to_const_unsigned_short(),
    ) < 0) as BOOL
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_gt__0(s1: &CHString, s2: CHSTRING_LPCWSTR) -> BOOL {
    return ((*(s1 as *const CHString as *mut CHString)).Compare__0(s2) > 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_gt__1(s1: &CHString, s2: &CHString) -> BOOL {
    return ((*(s1 as *const CHString as *mut CHString)).Compare__0((*(s2 as *const CHString as *mut CHString)).op_to_const_unsigned_short()) > 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_le__0(s1: &CHString, s2: CHSTRING_LPCWSTR) -> BOOL {
    return ((*(s1 as *const CHString as *mut CHString)).Compare__0(s2) <= 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_le__1(s1: &mut CHString, s2: &mut CHString) -> BOOL {
    return ((*s1).Compare__0((*s2).op_to_const_unsigned_short()) <= 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_ge__0(s1: &CHString, s2: CHSTRING_LPCWSTR) -> BOOL {
    let cmp = (*(s1 as *const CHString as *mut CHString)).Compare__0(s2);
    return (cmp >= 0) as BOOL;
}
#[no_mangle]
pub unsafe extern "C" fn cxx_op_ge__1(s1: &CHString, s2: &CHString) -> BOOL {
    let s1p: *mut CHString = s1 as *const CHString as *mut CHString;
    let s2p: *mut CHString = s2 as *const CHString as *mut CHString;
    return ((*s1p).Compare__0((*s2p).op_to_const_unsigned_short()) >= 0) as BOOL;
}

impl CHStringData {
    pub unsafe fn data(&mut self) -> *mut CHSTRING_WCHAR {
        let this_: *mut Self = self;
        return this_.add(1) as *mut CHSTRING_WCHAR;
    }
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}

impl CHString {
    pub unsafe fn Collate__1(&mut self, lpsz: *const wchar_t) -> i32 {
        let this_: *mut Self = self;
        return (*this_).Collate__0(lpsz as CHSTRING_LPCWSTR);
    }
    pub unsafe fn Compare__1(&mut self, lpsz: *const wchar_t) -> i32 {
        let this_: *mut Self = self;
        return (*this_).Compare__0(lpsz as CHSTRING_LPCWSTR);
    }
    pub unsafe fn CompareNoCase__1(&mut self, lpsz: *const wchar_t) -> i32 {
        let this_: *mut Self = self;
        return (*this_).CompareNoCase__0(lpsz as CHSTRING_LPCWSTR);
    }
    pub unsafe fn Find__2(&mut self, lpszSub: *const wchar_t) -> i32 {
        let this_: *mut Self = self;
        return (*this_).FindOneOf__0(lpszSub as CHSTRING_LPCWSTR);
    }
    pub unsafe fn FindOneOf__1(&mut self, lpszCharSet: *const wchar_t) -> i32 {
        let this_: *mut Self = self;
        return (*this_).FindOneOf__0(lpszCharSet as CHSTRING_LPCWSTR);
    }
    pub unsafe fn FormatV__1(&mut self, lpszFormat: *const wchar_t, argList: va_list) {
        let this_: *mut Self = self;
        return (*this_).FormatV__0(lpszFormat as CHSTRING_LPCWSTR, argList);
    }
    pub unsafe fn SpanExcluding__1(&mut self, lpszCharSet: *const wchar_t) -> CHString {
        let this_: *mut Self = self;
        return (*this_).SpanExcluding__0(lpszCharSet as CHSTRING_LPCWSTR);
    }
    pub unsafe fn SpanIncluding__1(&mut self, lpszCharSet: *const wchar_t) -> CHString {
        let this_: *mut Self = self;
        return (*this_).SpanIncluding__0(lpszCharSet as CHSTRING_LPCWSTR);
    }
    pub unsafe fn AssignCopy__1(&mut self, nSrcLen: i32, lpszSrcData: *const wchar_t) {
        let this_: *mut Self = self;
            (*this_).AssignCopy__0(nSrcLen, lpszSrcData as CHSTRING_LPCWSTR);
        }
    pub unsafe fn ConcatCopy__1(&mut self, nSrc1Len: i32, lpszSrc1Data: *const wchar_t, nSrc2Len: i32, lpszSrc2Data: *const wchar_t) {
        let this_: *mut Self = self;
        (*this_).ConcatCopy__0(nSrc1Len, lpszSrc1Data as CHSTRING_LPCWSTR, nSrc2Len, lpszSrc2Data as CHSTRING_LPCWSTR);
    }
    pub unsafe fn ConcatInPlace__1(&mut self, nSrcLen: i32, lpszSrcData: *const wchar_t) {
        let this_: *mut Self = self;
        (*this_).ConcatInPlace__0(nSrcLen, lpszSrcData as CHSTRING_LPCWSTR);
    }
    pub unsafe extern "system" fn SafeStrlen__1(lpsz: *const wchar_t) -> i32 {
        return CHString::SafeStrlen__0(lpsz as CHSTRING_LPCWSTR);
    }
}
