use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_075DE2B906DB: [WCHAR; 2] = [0x000A, 0x0000];
pub static CPP_COM_WSTR_11BF324B77A7: [WCHAR; 6] = [0x0025, 0x0073, 0x002E, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_E17C172CF886: [WCHAR; 9] = [
    0x0025, 0x0073, 0x002E, 0x0025, 0x0073, 0x002E, 0x0025, 0x0073, 0x0000,
];

const X86: [WCHAR; 4] = wide!("x86");
#[cfg(target_arch = "x86")]
const NATIVE: [WCHAR; 4] = X86;
#[cfg(target_arch = "x86_64")]
const NATIVE: [WCHAR; 6] = wide!("amd64");
#[cfg(target_arch = "aarch64")]
const NATIVE: [WCHAR; 6] = wide!("arm64");

fn url_download() -> CStringW {
    unsafe { CStringW::from_ptr(wide!("URLDownload").as_ptr()) }
}

#[no_mangle]
pub unsafe extern "C" fn ReadIniValue(File: LPCWSTR, Section: LPCWSTR, Name: LPCWSTR, Output: *mut CStringW) -> HRESULT {
    let mut len: DWORD = 256;
    loop {
        let ret: DWORD = GetPrivateProfileString(Section, Name, CPP_COM_WSTR_075DE2B906DB.as_ptr(), (*Output).GetBuffer(len as i32), len, File);
        if ret + 1 != len {
            (*Output).ReleaseBufferSetLength(ret as i32);
            return if ret != 0 && (*Output).GetAt((0) as i32) != 0x000Au16 { ret as HRESULT } else { HRESULT_FROM_WIN32!(ERROR_NOT_FOUND) };
        }
        len *= 2;
    }
}

impl CConfigParser {
    /// Reads the entry as the one for this system's own architecture. If that has no download, and the system runs x86
    /// programs too, the entry is read again as the one for x86.
    ///
    /// The C leaves such a program out on every other architecture than x86. Here it is offered, because most of the catalogue
    /// is for x86 only and runs under WoW64; the list marks it as a 32-bit program.
    pub unsafe fn CacheINI(&mut self) {
        self.read_as(cfg!(target_arch = "x86"));
        if !self.X86 && self.m_Keys.FindKey(&url_download()) < 0 && RunsX86Programs() {
            self.m_Keys.RemoveAll();
            self.read_as(true);
        }
    }

    unsafe fn read_as(&mut self, x86: bool) {
        self.X86 = x86;
        let mut locale = CStringW::new();
        const LOCALE_SIZE: i32 = 5;
        GetLocaleInfoW(
            GetUserDefaultLCID(),
            LOCALE_ILANGUAGE,
            locale.GetBuffer(LOCALE_SIZE),
            LOCALE_SIZE,
        );
        locale.ReleaseBuffer();

        // Use a shared buffer so that we don't have to re-allocate it every time
        let mut buffer = CStringW::new();
        for specific in [true, false] {
            // "Section.0c0a", "Section.0a" with just the neutral language, "Section"; each with the architecture first
            for part in [0, 2, 4] {
                let mut section = CStringW::from_ptr(wide!("Section").as_ptr());
                if part < locale.GetLength() {
                    section += wide!(".").as_ptr();
                    section += locale.Mid(part).GetString();
                }
                if specific {
                    section += wide!(".").as_ptr();
                    section += self.architecture();
                }
                self.ReadSection(&mut buffer, &section, specific as BOOL);
            }
        }
    }

    /// Whether the download is an x86 program on a 64-bit system.
    pub fn is_32bit_on_64bit(&self) -> bool {
        cfg!(target_pointer_width = "64") && self.X86
    }

    /// The name of the architecture that the entry is read for.
    fn architecture(&self) -> LPCWSTR {
        static NAMES: ([WCHAR; 4], [WCHAR; NATIVE.len()]) = (X86, NATIVE);
        if self.X86 {
            NAMES.0.as_ptr()
        } else {
            NAMES.1.as_ptr()
        }
    }
    pub unsafe fn ReadSection(&mut self, Buffer: &mut CStringW, Section: &CStringW, isArch: BOOL) {
        let this_: *mut Self = self;
        let mut len: DWORD = 512;
        let mut result: DWORD = 0;

        loop {
            len *= 2;

            result = GetPrivateProfileSectionW(Section.GetString(), Buffer.GetBuffer(len as i32), len, (*this_).szConfigPath.GetString());
            Buffer.ReleaseBufferSetLength(result as i32);
            if !(result == len - 2) {
                break;
            }
        }

        len = 0;
        while len < result {
            // Explicitly use the null terminator!
            let mut tmp: CStringW = CStringW::from_ptr(Buffer.GetBuffer(0).add(len as usize));
            if tmp.GetLength() > 0 {
                len += (tmp.GetLength() + 1) as DWORD;

                let idx: i32 = tmp.Find('=' as WCHAR, 0);
                if idx >= 0 {
                    let mut key: CStringW = tmp.Left(idx);

                    // A general download is for x86, as in the C.
                    if isArch == 0 && !(*this_).X86 && key.Compare(url_download().GetString()) == 0
                    {
                        continue;
                    }

                    // Is this key already present from a more specific translation?
                    if (*this_).m_Keys.FindKey(&key) >= 0 {
                        continue;
                    }

                    let mut value: CStringW = tmp.Mid(idx + 1);
                    (*this_).m_Keys.Add(key, value);
                } else {
                    DPRINT1!("ERROR: invalid key/value pair: '%S'\n", tmp.GetString());
                }
            } else {
                break;
            }
        }
    }
    pub unsafe fn __ctor_0(&mut self, FilePath: &CStringW) {
        let this_: *mut Self = self;
        (*this_).szConfigPath = CStringW::from_ptr(FilePath.GetString());
        {
            (*this_).CacheINI();
        }
    }
    pub unsafe fn GetString(&mut self, KeyName: &CStringW, ResultString: &mut CStringW) -> BOOL {
        let this_: *mut Self = self;
        let nIndex = (*this_).m_Keys.FindKey(KeyName);
        if nIndex >= 0 {
            *ResultString = (*this_).m_Keys.GetValueAt(nIndex);
            return (TRUE) as BOOL;
        }

        ResultString.Empty();
        return (FALSE) as BOOL;
    }
    pub unsafe fn GetInt(&mut self, KeyName: &CStringW, iResult: &mut INT) -> BOOL {
        let this_: *mut Self = self;
        let mut Buffer = CStringW::new();

        *iResult = 0;

        // grab the text version of our entry
        if (*this_).GetString(KeyName, &mut Buffer) == 0 {
            return (FALSE) as BOOL;
        }

        if Buffer.IsEmpty() {
            return (FALSE) as BOOL;
        }

        // convert it to an actual integer
        *iResult = StrToIntW(Buffer.GetString());

        // we only care about values > 0
        return (*iResult > 0) as BOOL;
    }
    pub unsafe fn GetSectionString(&mut self, Section: LPCWSTR, Name: LPCWSTR, Result: &mut CStringW) -> UINT {
        let this_: *mut Self = self;
        let mut hr: HRESULT; // Return value; length of ini string or 0 on failure.
        let mut SecBuf = CStringW::new();
        let mut FullLoc: [WCHAR; 5] = [0; 5];
        let mut NeutralLoc: *mut WCHAR = FullLoc.as_mut_ptr().add(2);
        GetLocaleInfoW(GetUserDefaultLCID(), LOCALE_ILANGUAGE, FullLoc.as_mut_ptr(), _countof!(FullLoc) as i32);

        atl_format!(
            SecBuf,
            CPP_COM_WSTR_E17C172CF886.as_ptr(),
            Section,
            FullLoc.as_ptr(),
            (*this_).architecture()
        );
        hr = ReadIniValue(
            (*this_).szConfigPath.GetString(),
            SecBuf.GetString(),
            Name,
            Result,
        );
        if hr > 0 {
            return hr as UINT;
        }

        if *NeutralLoc != 0 {
            atl_format!(
                SecBuf,
                CPP_COM_WSTR_E17C172CF886.as_ptr(),
                Section,
                NeutralLoc as *const WCHAR,
                (*this_).architecture()
            );
            hr = ReadIniValue(
                (*this_).szConfigPath.GetString(),
                SecBuf.GetString(),
                Name,
                Result,
            );
            if hr > 0 {
                return hr as UINT;
            }
        }

        atl_format!(
            SecBuf,
            CPP_COM_WSTR_11BF324B77A7.as_ptr(),
            Section,
            (*this_).architecture()
        );
        hr = ReadIniValue(
            (*this_).szConfigPath.GetString(),
            SecBuf.GetString(),
            Name,
            Result,
        );
        if hr > 0 {
            return hr as UINT;
        }

        atl_format!(SecBuf, CPP_COM_WSTR_11BF324B77A7.as_ptr(), Section, FullLoc.as_ptr());
        hr = ReadIniValue((*this_).szConfigPath.GetString(), SecBuf.GetString(), Name, Result);
        if hr > 0 {
            return hr as UINT;
        }

        if *NeutralLoc != 0 {
            atl_format!(SecBuf, CPP_COM_WSTR_11BF324B77A7.as_ptr(), Section, NeutralLoc as *const WCHAR);
            hr = ReadIniValue((*this_).szConfigPath.GetString(), SecBuf.GetString(), Name, Result);
            if hr > 0 {
                return hr as UINT;
            }
        }

        hr = ReadIniValue((*this_).szConfigPath.GetString(), Section, Name, Result);
        if hr > 0 {
            return hr as UINT;
        }
        return 0;
    }
}
