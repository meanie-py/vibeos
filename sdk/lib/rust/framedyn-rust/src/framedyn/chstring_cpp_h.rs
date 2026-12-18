use crate::prelude::*;
use core::ffi::c_void;














































































#[no_mangle]
pub unsafe extern "C" fn mbstowcsz(lpDest: LPWSTR, lpSrc: LPCSTR, nLen: i32) -> i32 {
    let mut Conv: i32;

    // If we have nothing to convert or if output doesn't exist, return
    if nLen == 0 || lpDest.is_null() {
        return 0;
    }

    // Then, simply convert
    Conv = MultiByteToWideChar(CP_ACP, 0, lpSrc, -1, lpDest, nLen);
    // In case of conversion success, null terminate the string
    if Conv != 0 {
        *lpDest.offset(nLen as isize) = 0;
    }

    return Conv;
}
#[no_mangle]
pub unsafe extern "system" fn cxx_op_add__0(ch: CHSTRING_WCHAR, string: &CHString) -> CHString {
    let mut NewString: CHString = CHString__make_0();

    // Basically concat in a new string
    let sp: *mut CHString = string as *const CHString as *mut CHString;
    NewString.ConcatCopy__0(
        1,
        core::ptr::addr_of!(ch),
        (*(*sp).GetData()).nDataLength,
        (*sp).m_pchData,
    );

    return NewString;
}
#[no_mangle]
pub unsafe extern "system" fn cxx_op_add__1(string: &CHString, ch: CHSTRING_WCHAR) -> CHString {
    let mut NewString: CHString = CHString__make_0();

    // Basically concat in a new string
    let s: *mut CHString = string as *const CHString as *mut CHString;
    (*s).GetData();
    NewString.ConcatCopy__0(
        (*(*s).GetData()).nDataLength,
        (*s).m_pchData,
        1 as i32,
        core::ptr::addr_of!(ch) as CHSTRING_LPCWSTR,
    );

    return NewString;
}
#[no_mangle]
pub unsafe extern "system" fn cxx_op_add__2(string: &CHString, lpsz: CHSTRING_LPCWSTR) -> CHString {
    let mut Len: i32;
    let mut NewString: CHString = CHString__make_0();

    // Get string length
    Len = CHString::SafeStrlen__0(lpsz);
    // And concat in new string
    NewString.ConcatCopy__0((*(*(string as *const CHString as *mut CHString)).GetData()).nDataLength, string.m_pchData, Len, lpsz);

    return NewString;
}
#[no_mangle]
pub unsafe extern "system" fn cxx_op_add__3(lpsz: CHSTRING_LPCWSTR, string: &CHString) -> CHString {
    let mut Len: i32;
    let mut NewString: CHString = CHString__make_0();

    // Get string length
    Len = CHString::SafeStrlen__0(lpsz);
    // And concat in new string
    NewString.ConcatCopy__0(
        Len,
        lpsz,
        (*(string as *const CHString as *mut CHString)).GetData().as_ref().unwrap_unchecked().nDataLength,
        string.m_pchData,
    );

    return NewString;
}

#[no_mangle]
pub unsafe extern "system" fn cxx_op_add__4(string1: &CHString, string2: &CHString) -> CHString {
    let mut NewString = CHString__make_0();

    // Basically concat in a new string
    NewString.ConcatCopy__0((*(*(string1 as *const CHString as *mut CHString)).GetData()).nDataLength, string1.m_pchData,
                         (*(*(string2 as *const CHString as *mut CHString)).GetData()).nDataLength, string2.m_pchData);

    return NewString;
}

impl CHString {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        {
            // Set to empty string
            (*this_).m_pchData = (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR);
        }
    }
    pub unsafe fn __ctor_1(&mut self, ch: CHSTRING_WCHAR, nRepeat: i32) {
        let this_: *mut Self = self;

        {
        // Allow null initialize, in case something goes wrong
        (*this_).m_pchData = core::ptr::null_mut(); // (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR)

        // If we have a char to insert
        if nRepeat >= 1
        {
            // Allocate a buffer big enough
            (*this_).AllocBuffer(nRepeat);
            // And if possible, repeat char
            if !(*this_).m_pchData.is_null()
            {
                let mut i: i32 = 0;
                while i < nRepeat
                {
                    *(*this_).m_pchData.offset(i as isize) = ch;
                    i += 1;
                }
            }
        }
    }
    }
    pub unsafe fn __ctor_2(&mut self, lpsz: CHSTRING_LPCWSTR) {
        let this_: *mut Self = self;
        {
            // Allow null initialize, in case something goes wrong
            (*this_).m_pchData = (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR);

            // If we have an input string
            if !lpsz.is_null() {
                // Get its length
                let Len: i32 = CHString::SafeStrlen__0(lpsz);
                // Then, allocate a big enough buffer and copy string
                // Note that here, we don't null terminate the string...
                if Len != 0 {
                    (*this_).AllocBuffer(Len);
                    wcsncpy(
                        (*this_).m_pchData as LPWSTR,
                        lpsz as LPCWSTR,
                        Len as usize,
                    );
                }
            }
        }
    }
    pub unsafe fn __ctor_3(&mut self, lpch: CHSTRING_LPCWSTR, nLength: i32) {
        let this_: *mut Self = self;
        {
            // Allow null initialize, in case something goes wrong
            (*this_).m_pchData = (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR);

            // In case we have a string with a len
            if !lpch.is_null() && nLength != 0 {
                // Just copy the string
                (*this_).AllocBuffer(nLength);
                wcsncpy(
                    (*this_).m_pchData as LPWSTR,
                    lpch as LPCWSTR,
                    nLength as usize,
                );
            }
        }
    }
    pub unsafe fn __ctor_4(&mut self, lpsz: LPCSTR) {
        let this_: *mut Self = self;
        {
            // Allow null initialize, in case something goes wrong
            (*this_).m_pchData = (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR);

            // If we have input string
            if lpsz != (0 as LPCSTR) {
                // Get its length
                let Len: i32 = strlen(lpsz) as i32;
                if Len != 0 {
                    // Allocate and convert the string
                    (*this_).AllocBuffer(Len);
                    mbstowcsz(
                        (*this_).m_pchData as LPWSTR,
                        lpsz,
                        Len + 1,
                    );
                    // Releasing buffer here is to allow to
                    // update the buffer size. We notify we're
                    // done with changing the string: recompute its
                    // length, please
                    (*this_).ReleaseBuffer(-1);
                }
            }
        }
    }
    pub unsafe fn __ctor_5(&mut self, stringSrc: &CHString) {
        let this_: *mut Self = self;
        {
            // If we have currently no referenced string
            if (*(*(stringSrc as *const CHString as *mut CHString)).GetData()).nRefs < 0 {
                // Ensure we have the null string
                (*this_).m_pchData = (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR);
                // And then call, the copy operator with input string
                (*this_).op_assign__4(stringSrc.m_pchData);
            } else {
                // Otherwise, just copy the input string
                (*this_).m_pchData = stringSrc.m_pchData;
                // And increment the number of references
                InterlockedIncrement(core::ptr::addr_of_mut!((*(*this_).GetData()).nRefs));
                // The whole point here is: Am I forget to release the old
                // data?! MS doesn't release it, but I guess we should...
            }
        }
    }
    pub unsafe fn __ctor_6(&mut self, lpsz: *const u8) {
        let this_: *mut Self = self;
        {
            // Null init
            (*this_).Init();
            // And call operator= with const char*, easier
            (*this_).op_assign__3(lpsz as LPCSTR);
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        // If we have a string
        if (*this_).GetData() != core::ptr::addr_of_mut!(afxNullData) as *mut CHStringData {
            // Check whether it's still in use after we release it
            if InterlockedDecrement(core::ptr::addr_of_mut!((*(*this_).GetData()).nRefs)) == 0 {
                // If so, delete it
                CHStringData__delete((*this_).GetData());
            }
        }
    }
    pub unsafe fn AllocSysString(&mut self) -> CHSTRING_LPWSTR {
        let this_: *mut Self = self;
        let mut SysString: BSTR;

        // Just allocate the string
        SysString = SysAllocStringLen((*this_).m_pchData as LPWSTR, (*(*this_).GetData()).nDataLength as u32);
        if SysString.is_null() {
            // DIVERGENCE (no C++ exceptions in Rust): the C++ throws `HeapException` (a
            // CHeap_Exception) here. Our crates are panic=abort, so no C++ exception can
            // unwind through a Rust frame to a caller's catch. Raise the SEH exception the C
            // already uses for its other failure (STATUS_INTEGER_OVERFLOW above). Nothing in the
            // tree catches CHeap_Exception.
            RaiseException(STATUS_NO_MEMORY as DWORD, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        return SysString as CHSTRING_LPWSTR;
    }
    pub unsafe fn Collate__0(&mut self, lpsz: CHSTRING_LPCWSTR) -> i32 {
        let this_: *mut Self = self;
        // Just call the deprecated function here - no matter we are null terminated
        // Did you read my statement about how safe is this implementation?
        return wcscoll((*this_).m_pchData as LPCWSTR, lpsz as LPCWSTR);
    }
    pub unsafe fn Compare__0(&mut self, lpsz: CHSTRING_LPCWSTR) -> i32 {
        let this_: *mut Self = self;
        // Just call the deprecated function here - no matter we are null terminated
        // Did you read my statement about how safe is this implementation?
        return wcscmp((*this_).m_pchData as LPCWSTR, lpsz as LPCWSTR);
    }
    pub unsafe fn CompareNoCase__0(&mut self, lpsz: CHSTRING_LPCWSTR) -> i32 {
        let this_: *mut Self = self;
        // Just call the deprecated function here - no matter we are null terminated
        // Did you read my statement about how safe is this implementation?
        return _wcsicmp((*this_).m_pchData as LPCWSTR, lpsz as LPCWSTR);
    }
    pub unsafe fn Empty(&mut self) {
        let this_: *mut Self = self;
        // Already empty
        if (*(*this_).GetData()).nDataLength == 0 {
            return;
        }

        // Empty it easily given it's reference count
        if (*(*this_).GetData()).nRefs < 0 {
            (*this_).op_assign__4((core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR));
        } else {
            // Otherwise, just release it
            // It will set back this instance to (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR)
            // while decreasing reference count
            (*this_).Release__0();
        }
    }
    pub unsafe fn Find__0(&mut self, ch: CHSTRING_WCHAR) -> i32 {
        let this_: *mut Self = self;
        let Found: CHSTRING_LPCWSTR;

        // Let's use appropriate helper
        Found = wcschr((*this_).m_pchData as LPCWSTR, ch) as CHSTRING_LPCWSTR;
        // We have to return a position, so compute it
        if !Found.is_null() {
            return Found.offset_from((*this_).m_pchData as CHSTRING_LPCWSTR) as i32;
        }

        // Otherwise, return no position
        return -1;
    }
    pub unsafe fn Find__1(&mut self, lpszSub: CHSTRING_LPCWSTR) -> i32 {
        let this_: *mut Self = self;
        let Found: CHSTRING_LPCWSTR;

        // Let's use appropriate helper
        Found = wcsstr((*this_).m_pchData as LPCWSTR, lpszSub as LPCWSTR) as CHSTRING_LPCWSTR;
        // We have to return a position, so compute it
        if !Found.is_null() {
            return Found.offset_from((*this_).m_pchData as CHSTRING_LPCWSTR) as i32;
        }

        // Otherwise, return no position
        return -1;
    }
    pub unsafe fn FindOneOf__0(&mut self, lpszCharSet: CHSTRING_LPCWSTR) -> i32 {
        let this_: *mut Self = self;
        let Found: CHSTRING_LPCWSTR;

        // Let's use appropriate helper
        Found = wcspbrk((*this_).m_pchData as LPCWSTR, lpszCharSet as LPCWSTR) as CHSTRING_LPCWSTR;
        // We have to return a position, so compute it
        if !Found.is_null() {
            return Found.offset_from((*this_).m_pchData as CHSTRING_LPCWSTR) as i32;
        }

        // Otherwise, return no position
        return -1;
    }
    pub unsafe fn Format__0(&mut self, nFormatID: UINT) {
        let this_: *mut Self = self;}
    pub unsafe fn Format__1(&mut self, lpszFormat: CHSTRING_LPCWSTR) {
        let this_: *mut Self = self;
        // Forward to FormatV
        // DIVERGENCE (stable Rust cannot define a C-variadic fn, so there is no va_start):
        // the export shim takes the fixed arguments only and the caller pops the tail.
        // FormatV is UNIMPLEMENTED in the C as well, so it never reads the list either.
        let ArgsList: va_list = core::mem::zeroed();
        (*this_).FormatV__0(lpszFormat, ArgsList);
    }
    pub unsafe fn FormatMessageW__0(&mut self, nFormatID: UINT) {
        let this_: *mut Self = self;}
    pub unsafe fn FormatMessageW__1(&mut self, lpszFormat: CHSTRING_LPCWSTR,
    ) {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
    }
    pub unsafe fn FormatV__0(&mut self, lpszFormat: CHSTRING_LPCWSTR,
        argList: va_list,
    ) {
        let this_: *mut Self = self;
        // UNIMPLEMENTED;
    }
    pub unsafe fn FreeExtra(&mut self) {
        let this_: *mut Self = self;
        let OldData: *mut CHStringData;

        // No extra? Do nothing
        if (*(*this_).GetData()).nDataLength == (*(*this_).GetData()).nAllocLength {
            return;
        }

        // Get old buffer
        OldData = (*this_).GetData();
        // Allocate a new one, at the right size (with no place for \0 :-))
        (*this_).AllocBuffer((*(*this_).GetData()).nDataLength);
        // Copy old and release it
        wcsncpy((*this_).m_pchData as LPWSTR, (*OldData).data() as LPCWSTR, (*OldData).nDataLength as usize);
        CHString::Release__1(OldData);
    }
    pub unsafe fn GetAllocLength(&mut self) -> i32 {
        let this_: *mut Self = self;
        return (*(*this_).GetData()).nAllocLength;
    }
    pub unsafe fn GetAt(&mut self, nIndex: i32) -> CHSTRING_WCHAR {
        let this_: *mut Self = self;
        return *(*this_).m_pchData.offset(nIndex as isize);
    }
    pub unsafe fn GetBuffer(&mut self, mut nMinBufLength: i32) -> CHSTRING_LPWSTR {
        let this_: *mut Self = self;
        let OldBuffer: CHSTRING_LPWSTR = (*this_).m_pchData;

        // We'll have to allocate a new buffer if it's not big enough
        // or if it's shared by several strings
        if (*(*this_).GetData()).nRefs > 1 || (*(*this_).GetData()).nAllocLength < nMinBufLength
        {
            let OldData: *mut CHStringData = (*this_).GetData();
            let mut OldLen: i32 = (*(*this_).GetData()).nDataLength;

            // Ensure we can hold enough
            if OldLen > nMinBufLength
            {
                nMinBufLength = OldLen;
            }

            // Allocate new buffer
            (*this_).AllocBuffer(nMinBufLength);
            // Copy contents
            wcsncpy((*this_).m_pchData as LPWSTR, OldBuffer as LPCWSTR, OldLen as usize);
            (*(*this_).GetData()).nDataLength = OldLen;

            // Release old
            CHString::Release__1(OldData);
        }

        // Weirdly, here Windows always returns the old buffer
        // Which basically exposes a wrong buffer
        return OldBuffer;
    }
    pub unsafe fn GetBufferSetLength(&mut self, nNewLength: i32) -> CHSTRING_LPWSTR {
        let this_: *mut Self = self;
        // Get a buffer big enough
        // We don't care about the return, it will be set in the string
        let _ = (*this_).GetBuffer(nNewLength);
        // Set length, null-terminate and return
        (*(*this_).GetData()).nDataLength = nNewLength;
        *(*this_).m_pchData.add(nNewLength as usize) = 0;
        return (*this_).m_pchData;
    }
    pub unsafe fn GetLength(&mut self) -> i32 {
        let this_: *mut Self = self;
        return (*(*this_).GetData()).nDataLength;
    }
    pub unsafe fn IsEmpty(&mut self) -> BOOL {
        let this_: *mut Self = self;
        return ((*(*this_).GetData()).nDataLength == 0) as BOOL;
    }
    pub unsafe fn Left(&mut self, mut nCount: i32) -> CHString {
        let this_: *mut Self = self;
        let mut NewString: CHString = CHString__make_0();

        // Validate input (we can't get more than what we have ;-))
        if nCount != 0 {
            if nCount > (*(*this_).GetData()).nDataLength {
                nCount = (*(*this_).GetData()).nDataLength;
            }
        }

        (*this_).AllocCopy(&mut NewString, nCount, 0, 0);

        return NewString;
    }
    pub unsafe fn LoadStringW__0(&mut self, nID: UINT) -> i32 {
        let this_: *mut Self = self;
        0
    }
    pub unsafe fn LockBuffer(&mut self) -> CHSTRING_LPWSTR {
        let this_: *mut Self = self;
        let LockedBuffer: CHSTRING_LPWSTR;

        // The purpose here is basically to set the nRefs to max int
        LockedBuffer = (*this_).GetBuffer(0);
        (*(*this_).GetData()).nRefs = (INT_MAX as i32);

        return LockedBuffer;
    }
    pub unsafe fn MakeLower(&mut self) {
        let this_: *mut Self = self;
        // We'll modify string, duplicate it first if needed
        (*this_).CopyBeforeWrite();

        // Let's use appropriate helper
        _wcslwr((*this_).m_pchData as LPWSTR);
    }
    pub unsafe fn MakeReverse(&mut self) {
        let this_: *mut Self = self;
        // We'll modify string, duplicate it first if needed
        (*this_).CopyBeforeWrite();

        // Let's use appropriate helper
        _wcsrev((*this_).m_pchData as LPWSTR);
    }
    pub unsafe fn MakeUpper(&mut self) {
        let this_: *mut Self = self;
        // We'll modify string, duplicate it first if needed
        (*this_).CopyBeforeWrite();

        // Let's use appropriate helper
        _wcsupr((*this_).m_pchData as LPWSTR);
    }
    pub unsafe fn Mid__0(&mut self, nFirst: i32) -> CHString {
        let this_: *mut Self = self;
        // Take string from nFirst up to the end
        return (*this_).Mid__1(nFirst, (*(*this_).GetData()).nDataLength - nFirst);
    }
    pub unsafe fn Mid__1(&mut self, mut nFirst: i32, mut nCount: i32) -> CHString {
        let this_: *mut Self = self;
        let mut NewString: CHString = CHString__make_0();

        // Validate sizes first
        if nFirst < 0 {
            nFirst = 0;
        }

        if nCount < 0 {
            nCount = 0;
        }

        // Ensure we don't go beyond the string
        if nFirst + nCount > (*(*this_).GetData()).nDataLength {
            nCount = (*(*this_).GetData()).nDataLength - nFirst;
        }

        // Also ensure we don't read beyond
        // Yes, this should have been done before previous check
        // MS does it that way
        if nFirst > (*(*this_).GetData()).nDataLength {
            nCount = 0;
        }

        (*this_).AllocCopy(&mut NewString, nCount, nFirst, 0);

        return NewString;
    }
    pub unsafe fn ReleaseBuffer(&mut self, mut nNewLength: i32) {
        let this_: *mut Self = self;
        let mut Data: *mut CHStringData;

        // We'll modify buffer, so duplicate
        (*this_).CopyBeforeWrite();

        // If no len provided, get one
        if nNewLength == -1 {
            nNewLength = wcslen((*this_).m_pchData as LPCWSTR) as i32;
        }

        // Set appropriate size and null-terminate
        Data = (*this_).GetData();
        (*Data).nDataLength = nNewLength;
        *(*Data).data().offset(nNewLength as isize) = 0;
    }
    pub unsafe fn ReverseFind(&mut self, ch: CHSTRING_WCHAR) -> i32 {
        let this_: *mut Self = self;
        let mut Last: CHSTRING_LPCWSTR;

        // Let's use appropriate helper
        Last = wcsrchr((*this_).m_pchData as LPCWSTR, ch) as CHSTRING_LPCWSTR;
        // We have to return a position, so compute it
        if !Last.is_null() {
            return Last.offset_from((*this_).m_pchData as CHSTRING_LPCWSTR) as i32;
        }

        // Otherwise, return no position
        return -1;
    }
    pub unsafe fn Right(&mut self, mut nCount: i32) -> CHString {
        let this_: *mut Self = self;
        let mut NewString: CHString = CHString__make_0();

        // Validate input (we can't get more than what we have ;-))
        if nCount >= 0 {
            if nCount > (*(*this_).GetData()).nDataLength {
                nCount = (*(*this_).GetData()).nDataLength;
            }
        }

        (*this_).AllocCopy(&mut NewString, nCount, (*(*this_).GetData()).nDataLength - nCount, 0);

        return NewString;
    }
    pub unsafe fn SetAt(&mut self, nIndex: i32, ch: CHSTRING_WCHAR) {
        let this_: *mut Self = self;
        (*this_).CopyBeforeWrite();

        *(*this_).m_pchData.offset(nIndex as isize) = ch;
    }
    pub unsafe fn SpanExcluding__0(&mut self, lpszCharSet: CHSTRING_LPCWSTR) -> CHString {
        let this_: *mut Self = self;
        let mut Count: i32;

        // Get position and then, extract
        Count = wcscspn((*this_).m_pchData as LPCWSTR, lpszCharSet as LPCWSTR) as i32;
        return (*this_).Left(Count);
    }
    pub unsafe fn SpanIncluding__0(&mut self, lpszCharSet: CHSTRING_LPCWSTR) -> CHString {
        let this_: *mut Self = self;
        let mut Count: i32;

        // Get position and then, extract
        Count = wcsspn((*this_).m_pchData as LPCWSTR, lpszCharSet as LPCWSTR) as i32;
        return (*this_).Left(Count);
    }
    pub unsafe fn TrimLeft(&mut self) {
        let this_: *mut Self = self;
        let NewBegin: i32;
        let NewLength: i32;
        let mut CurrentChar: *mut CHSTRING_WCHAR;

        // We'll modify, so copy first
        (*this_).CopyBeforeWrite();

        // Start at the begin of the string
        CurrentChar = (*this_).m_pchData;
        while *CurrentChar != 0 {
            // Browse string till we find something which is not a space
            if iswspace(*CurrentChar) == 0 {
                break;
            }

            CurrentChar = CurrentChar.add(1);
        }

        // Then, calculate new begin (easy) and new length
        // And move memory
        NewBegin = CurrentChar.offset_from((*this_).m_pchData) as i32;
        NewLength = (*(*this_).GetData()).nDataLength - NewBegin;
        memmove(
            (*this_).m_pchData as *mut core::ffi::c_void,
            CurrentChar as *const core::ffi::c_void,
            (NewLength as usize) * (core::mem::size_of::<CHSTRING_WCHAR>() as usize),
        );
        (*(*this_).GetData()).nDataLength = NewLength;
    }
    pub unsafe fn TrimRight(&mut self) {
        let this_: *mut Self = self;
        let mut CurrentChar: *mut CHSTRING_WCHAR;
        let mut CanBeEaten: *mut CHSTRING_WCHAR;

        // We'll modify, so copy first
        (*this_).CopyBeforeWrite();

        // Start at the begin of the string -- WHAT?!
        // Yes, this algorithm is the same that MS is
        // using for its TrimRight.
        // It is highly unefficient. It would have been
        // easier to start at nDataLength and to get back to
        // the begin. Note that it would have been safer as
        // well, in case the caller is using non-null-terminated
        // strings. But, well...
        CurrentChar = (*this_).m_pchData;
        CanBeEaten = core::ptr::null_mut();
        while *CurrentChar != 0 {
            // If not a space, reset what we can trim
            if iswspace(*CurrentChar) == 0 {
                CanBeEaten = core::ptr::null_mut();
            }
            // If it is one, and the first of the spaces serie
            // Keep its position
            else if CanBeEaten.is_null() {
                CanBeEaten = CurrentChar;
            }

            CurrentChar = CurrentChar.add(1);
        }

        // If nothing to trim, quit
        if CanBeEaten.is_null() {
            return;
        }

        // Otherwise, shorten the string
        (*(*this_).GetData()).nDataLength = CanBeEaten.offset_from((*this_).m_pchData) as i32;
    }
    pub unsafe fn UnlockBuffer(&mut self) {
        let this_: *mut Self = self;
        // Unlock means just put ref back to 1
        // It was previously set to MAX_INT
        if (*this_).GetData() != core::ptr::addr_of_mut!(afxNullData) {
            (*(*this_).GetData()).nRefs = 1;
        }
    }
    pub unsafe fn op_assign__0(&mut self, ch: i8) -> &CHString {
        let this_: *mut Self = self;
        (*this_).op_assign__1(ch as CHSTRING_WCHAR);
        &*this_
    }
    pub unsafe fn op_assign__1(&mut self, ch: CHSTRING_WCHAR) -> &'static CHString {
        let this_: *mut Self = self;
        (*this_).AssignCopy__0(1, core::ptr::addr_of!(ch));
        return &*this_;
    }
    pub unsafe fn op_assign__2(&mut self, p: *mut CHString) -> &'static CHString {
        let this_: *mut Self = self;
        *this_ = core::ptr::read(p);
        &*this_
    }
    pub unsafe fn op_assign__3(&mut self, lpsz: LPCSTR) -> &'static CHString {
        let this_: *mut Self = self;
        let Len: i32;

        // If we have string, get its len
        if !lpsz.is_null() {
            Len = strlen(lpsz) as i32;
        } else {
            Len = 0;
        }

        // Do this call, even with null len, just to get empty string
        (*this_).AllocBeforeWrite(Len);
        if Len == 0 {
            (*this_).Release__0();
            return &*this_;
        }

        // Convert and copy
        mbstowcsz((*this_).m_pchData as LPWSTR, lpsz, Len + 1);
        // Get new size and so on
        (*this_).ReleaseBuffer(-1);

        &*this_
    }
    pub unsafe fn op_assign__4(&mut self, lpsz: CHSTRING_LPCWSTR) -> &'static CHString {
        let this_: *mut Self = self;
        let mut Len: i32;

        Len = CHString::SafeStrlen__0(lpsz) as i32;
        (*this_).AssignCopy__0(Len, lpsz);

        return &*this_;
    }
    pub unsafe fn op_assign__5(&mut self, stringSrc: &CHString) -> &'static mut CHString {
        let this_: *mut Self = self;
        // Don't copy string on itself
        if (stringSrc as *const CHString) == (this_ as *const CHString) {
            return &mut *this_;
        }

        let src: *mut CHString = stringSrc as *const CHString as *mut CHString;

        // In case we don't have a referenced string here,
        // or if the other is not referenced, just copy here
        if ((*(*this_).GetData()).nRefs < 0 && (*this_).GetData() != core::ptr::addr_of_mut!(afxNullData)) ||
             (*(*src).GetData()).nRefs < 0
        {
            (*this_).AssignCopy__0((*(*src).GetData()).nDataLength, (*src).m_pchData);
            return &mut *this_;
        }

        // Otherwise, release current buffer
        (*this_).Release__0();
        // And set buffer as stringSrc buffer
        // And increase its reference count
        (*this_).m_pchData = (*src).m_pchData;
        InterlockedIncrement(core::ptr::addr_of_mut!((*(*this_).GetData()).nRefs));

        &mut *this_
    }
    pub unsafe fn op_assign__6(&mut self, lpsz: *const u8) -> *const CHString {
        let this_: *mut Self = self;
        (*this_).op_assign__3(lpsz as LPCSTR);
        return this_ as *const CHString;
    }
    pub unsafe fn op_add_assign__0(&mut self, ch: i8) -> &'static CHString {
        let this_: *mut Self = self;
        (*this_).op_add_assign__1(ch as CHSTRING_WCHAR);
        &*this_
    }
    pub unsafe fn op_add_assign__1(&mut self, ch: CHSTRING_WCHAR) -> &'static CHString {
        let this_: *mut Self = self;
        (*this_).ConcatInPlace__0(1, core::ptr::addr_of!(ch) as CHSTRING_LPCWSTR);
        &*this_
    }
    pub unsafe fn op_add_assign__2(&mut self, lpsz: CHSTRING_LPCWSTR) -> &'static CHString {
        let this_: *mut Self = self;
        let mut Len: i32;

        Len = CHString::SafeStrlen__0(lpsz) as i32;
        (*this_).ConcatInPlace__0(Len, lpsz);

        return &*this_;
    }
    pub unsafe fn op_add_assign__3(&mut self, string: &CHString) -> &CHString {
        let this_: *mut Self = self;
        (*this_).ConcatInPlace__0((*(*(string as *const CHString as *mut CHString)).GetData()).nDataLength, string.m_pchData);

        return &mut *this_;
    }
    pub unsafe fn op_index(&mut self, nIndex: i32) -> CHSTRING_WCHAR {
        let this_: *mut Self = self;
        return *(*this_).m_pchData.offset(nIndex as isize);
    }
    pub unsafe fn op_to_const_unsigned_short(&mut self) -> CHSTRING_LPWSTR {
        let this_: *mut Self = self;
        return (*this_).m_pchData;
    }
    pub unsafe fn AllocBeforeWrite(&mut self, nLen: i32) {
        let this_: *mut Self = self;
        // In case we have several strings pointing to our memory zone
        // Or we need bigger buffer than actual
        if (*(*this_).GetData()).nRefs > 1 || nLen > (*(*this_).GetData()).nAllocLength {
            // Just drop current
            // And allocate a new one which is big enough
            (*this_).Release__0();
            (*this_).AllocBuffer(nLen);
        }
    }
    pub unsafe fn AllocBuffer(&mut self, nSize: i32) {
        let this_: *mut Self = self;
        // Here we have to allocate a buffer for the string
        // It actually consists in: CHStringData structure
        // with a buffer big enough at its end to store the
        // string.
        let mut Data: *mut CHStringData = core::ptr::null_mut();

        // Null size is easy allocation
        if nSize == 0 {
            (*this_).m_pchData = (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR);
            return;
        }

        // We cannot allow negative sizes
        if nSize < 0 {
            RaiseException(ERROR_INVALID_PARAMETER, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        // Nor too big
        if nSize > ((INT_MAX as i32) - core::mem::size_of::<CHStringData>() as i32) / core::mem::size_of::<CHSTRING_WCHAR>() as i32 {
            RaiseException(STATUS_INTEGER_OVERFLOW, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        // Just allocate big enough buffer, using our own operator new
        // `operator new(n)`: libc++'s, i.e. malloc -- the allocator cpp_free (`delete`) pairs with.
        Data = malloc(
            (nSize as usize) * core::mem::size_of::<CHSTRING_WCHAR>() + core::mem::size_of::<CHStringData>(),
        ) as *mut CHStringData;
        // In case Data is null, throw an exception
        // Yes, this is stupid! Our operator new is already supposed to through an exception...
        // Thanks MS
        if Data.is_null() {
            // DIVERGENCE (no C++ exceptions in Rust): the C++ throws `HeapException` (a
        // CHeap_Exception) here. Our crates are panic=abort, so no C++ exception can
        // unwind through a Rust frame to a caller's catch. Raise the SEH exception the C
        // already uses for its other failure (STATUS_INTEGER_OVERFLOW above). Nothing in the
        // tree catches CHeap_Exception.
        RaiseException(STATUS_NO_MEMORY as DWORD, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        (*Data).nRefs = 1;
        (*Data).nDataLength = nSize;
        (*Data).nAllocLength = nSize;
        *(*Data).data().add(0 as usize) = 0;

        // We only return the string
        // We can find back data with some mathematics
        (*this_).m_pchData = (*Data).data();
    }
    pub unsafe fn AllocCopy(&mut self, dest: &mut CHString, nCopyLen: i32, nCopyIndex: i32, nExtraLen: i32) {
        let this_: *mut Self = self;
        // Once again, we cannot deal with negative lens
        if nCopyLen < 0 {
            RaiseException(ERROR_INVALID_PARAMETER, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        if nCopyIndex < 0 {
            RaiseException(ERROR_INVALID_PARAMETER, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        if nExtraLen < 0 {
            RaiseException(ERROR_INVALID_PARAMETER, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        // In case what we have to copy is null-sized, just set empty string
        if nCopyLen + nExtraLen == 0 {
            dest.m_pchData = (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR);
            return;
        }

        // Otherwise, allocate a buffer in new string which is big enough
        // You can note that we absolutely don't check about any existing
        // (referenced) buffer in dest. Actually, dest is to be EMPTY string.
        // The whole point of this function is to initialize a virgin string by
        // copying data from another. This is needed by Left/Mid/Right
        dest.AllocBuffer(nCopyLen + nExtraLen);
        // And copy our stuff in
        wcsncpy(dest.m_pchData as LPWSTR,
                (*this_).m_pchData.offset(nCopyIndex as isize) as LPWSTR,
                nCopyLen as usize);
    }
    pub unsafe fn AssignCopy__0(&mut self, nSrcLen: i32, lpszSrcData: CHSTRING_LPCWSTR) {
        let this_: *mut Self = self;
        // Don't allow negative len
        if nSrcLen < 0 {
            RaiseException(ERROR_INVALID_PARAMETER, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        // We will have to modify a string that might be shared, so duplicate it
        // Ensuring it's big enough to contain our new stuff
        (*this_).AllocBeforeWrite(nSrcLen);
        if nSrcLen == 0 {
            (*this_).Release__0();
            return;
        }

        // Just copy, write down new size, and ensure it's null terminated
        wcsncpy((*this_).m_pchData as LPWSTR,
                lpszSrcData as LPCWSTR, nSrcLen as usize);
        (*(*this_).GetData()).nDataLength = nSrcLen;
        *(*this_).m_pchData.offset(nSrcLen as isize) = 0;
    }
    pub unsafe fn ConcatCopy__0(&mut self, nSrc1Len: i32, lpszSrc1Data: CHSTRING_LPCWSTR, nSrc2Len: i32, lpszSrc2Data: CHSTRING_LPCWSTR) {
        let this_: *mut Self = self;
        let TotalLen: i32;

        if nSrc1Len < 0 || nSrc2Len < 0 {
            RaiseException(ERROR_INVALID_PARAMETER, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        // If both len are null, do nothing
        TotalLen = nSrc1Len + nSrc2Len;
        if TotalLen == 0 {
            return;
        }

        // Otherwise, allocate a new buffer to hold everything (caller will release previous buffer)
        (*this_).AllocBuffer(TotalLen);
        // And concat stuff
        wcsncpy((*this_).m_pchData as LPWSTR,
                lpszSrc1Data as LPCWSTR,
                nSrc1Len as usize);
        wcsncpy((*this_).m_pchData.offset(nSrc1Len as isize) as LPWSTR,
                lpszSrc2Data as LPCWSTR,
                nSrc2Len as usize);
    }
    pub unsafe fn ConcatInPlace__0(&mut self, nSrcLen: i32, lpszSrcData: CHSTRING_LPCWSTR) {
        let this_: *mut Self = self;
        // With null length, there's not that much to concat...
        if nSrcLen == 0 {
            return;
        }

        // Still no negative length
        if nSrcLen < 0 {
            RaiseException(ERROR_INVALID_PARAMETER, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        // Ensure we wouldn't overflow with the concat
        if (*(*this_).GetData()).nDataLength > (INT_MAX as i32) - nSrcLen {
            RaiseException(STATUS_INTEGER_OVERFLOW, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
        }

        // In case we have to modify a shared string OR if it can't fit into current buffer...
        if (*(*this_).GetData()).nRefs > 1
            || (*(*this_).GetData()).nDataLength + nSrcLen > (*(*this_).GetData()).nAllocLength
        {
            // Allocate a new buffer! (without forgetting to release old one)
            let OldData: *mut CHStringData = (*this_).GetData();

            // You remember about "InPlace" in the function's name?
            // The cake is a lie
            let nDataLength_tmp: i32 = (*(*this_).GetData()).nDataLength;
            (*this_).ConcatCopy__0(nDataLength_tmp, (*this_).m_pchData, nSrcLen, lpszSrcData);
            CHString::Release__1(OldData);
        } else {
            // Ensure we don't overflow
            if nSrcLen > (INT_MAX as i32) - (*(*this_).GetData()).nDataLength {
                RaiseException(STATUS_INTEGER_OVERFLOW, EXCEPTION_NONCONTINUABLE, 0, core::ptr::null());
            }

            // Then, just copy and null terminate
            wcsncpy(
                (*this_).m_pchData.offset((*(*this_).GetData()).nDataLength as isize) as LPWSTR,
                lpszSrcData as LPCWSTR,
                nSrcLen as usize,
            );
            (*(*this_).GetData()).nDataLength += nSrcLen;
            *(*this_).m_pchData.offset((*(*this_).GetData()).nDataLength as isize) = 0;
        }
    }
    pub unsafe fn CopyBeforeWrite(&mut self) {
        let this_: *mut Self = self;
        let mut Data: *mut CHStringData;

        // First, we need to get reference count
        // And we also need to save Data for later copy
        Data = (*this_).GetData();

        if (*Data).nRefs <= 1 {
            // If its not used, don't waste time to realloc, it will do the job
            return;
        }

        // Release current data - we are sure it won't be freed upon that point
        // Thanks to the reference count check previously done
        (*this_).Release__0();
        // Alloc new buffer and copy old data in it
        (*this_).AllocBuffer((*Data).nDataLength);
        wcsncpy(
            (*this_).m_pchData as *mut u16,
            (*Data).data() as *const u16,
            (*Data).nDataLength as usize,
        );
    }
    pub unsafe fn GetData(&mut self) -> *mut CHStringData {
        let this_: *mut Self = self;
        // In case of empty string, return empty data
        if (*this_).m_pchData == (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR) {
            return core::ptr::addr_of_mut!(afxNullData);
        }

        // Otherwise, do maths
        ((*this_).m_pchData as usize).wrapping_sub(core::mem::size_of::<CHStringData>()) as *mut CHStringData
    }
    pub unsafe fn Init(&mut self) {
        let this_: *mut Self = self;
        (*this_).m_pchData = (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR);
    }
    pub unsafe fn LoadStringW__1(&mut self, nID: UINT,
        lpszBuf: CHSTRING_LPWSTR,
        nMaxBuf: UINT,
    ) -> i32 {
        let this_: *mut Self = self;
        0
    }
    pub unsafe fn Release__0(&mut self) {
        let this_: *mut Self = self;
        // If null string, nothing to do
        if (*this_).GetData() == core::ptr::addr_of_mut!(afxNullData) as *mut CHStringData {
            return;
        }

        // Otherwise, decrement ref count and release if required
        if InterlockedDecrement(core::ptr::addr_of_mut!((*(*this_).GetData()).nRefs)) == 0 {
            CHStringData__delete((*this_).GetData());
        }

        // In all cases, caller doesn't want string anymore
        // So, switch back to empty string
        (*this_).m_pchData = (core::ptr::addr_of_mut!(afxPchNil) as *mut CHSTRING_WCHAR);
    }
    pub unsafe extern "system" fn Release__1(pData: *mut CHStringData) {
        // If empty string, ignore
        if pData == core::ptr::addr_of_mut!(afxNullData) as *mut CHStringData {
            return;
        }

        // Otherwise, simply and free if needed
        if InterlockedDecrement(core::ptr::addr_of_mut!((*pData).nRefs)) == 0 {
            CHStringData__delete(pData);
        }
    }
    pub unsafe extern "system" fn SafeStrlen__0(lpsz: LPCWSTR) -> i32 {
        // Check we have a string and then get its length
        if lpsz.is_null() {
            return 0;
        }

        // Of course, it's not safe at all in case string is not null-terminated.
        // Things that may happen given strings are not to be null-terminated
        // in this class...
        return wcslen(lpsz as LPCWSTR) as i32;
    }
}
