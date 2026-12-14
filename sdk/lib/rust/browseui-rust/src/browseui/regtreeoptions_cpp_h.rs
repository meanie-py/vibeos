use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_19A1FA4A0D6E: [WCHAR; 8] = [0x0052, 0x0065, 0x0067, 0x0050, 0x0061, 0x0074, 0x0068, 0x0000];
pub static CPP_COM_WSTR_2A2940D7C097: [WCHAR; 7] = [0x004F, 0x0066, 0x0066, 0x0073, 0x0065, 0x0074, 0x0000];
pub static CPP_COM_WSTR_2EBFA56F72F4: [WCHAR; 15] = [0x0055, 0x006E, 0x0063, 0x0068, 0x0065, 0x0063, 0x006B, 0x0065, 0x0064, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x0000];
pub static CPP_COM_WSTR_3B8D9027D4AD: [WCHAR; 13] = [0x0043, 0x0068, 0x0065, 0x0063, 0x006B, 0x0065, 0x0064, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x0000];
pub static CPP_COM_WSTR_4076C065C891: [WCHAR; 13] = [0x0053, 0x0050, 0x0049, 0x0041, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0047, 0x0065, 0x0074, 0x0000];
pub static CPP_COM_WSTR_552CEDEDEFA1: [WCHAR; 13] = [0x0044, 0x0065, 0x0066, 0x0061, 0x0075, 0x006C, 0x0074, 0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x0000];
pub static CPP_COM_WSTR_5DB8A9E29A2D: [WCHAR; 7] = [0x0047, 0x0072, 0x0061, 0x0079, 0x0065, 0x0064, 0x0000];
pub static CPP_COM_WSTR_61F885AFBBFF: [WCHAR; 5] = [0x0054, 0x0065, 0x0078, 0x0074, 0x0000];
pub static CPP_COM_WSTR_79D80BF5EC31: [WCHAR; 10] = [0x0056, 0x0061, 0x006C, 0x0075, 0x0065, 0x004E, 0x0061, 0x006D, 0x0065, 0x0000];
pub static CPP_COM_WSTR_8213D6115CD1: [WCHAR; 7] = [0x0042, 0x0069, 0x0074, 0x006D, 0x0061, 0x0070, 0x0000];
pub static CPP_COM_WSTR_9014FCB7A64F: [WCHAR; 6] = [0x0072, 0x0061, 0x0064, 0x0069, 0x006F, 0x0000];
pub static CPP_COM_WSTR_AFF3436D7481: [WCHAR; 6] = [0x0043, 0x004C, 0x0053, 0x0049, 0x0044, 0x0000];
pub static CPP_COM_WSTR_B41F533BB0EF: [WCHAR; 9] = [0x0048, 0x004B, 0x0065, 0x0079, 0x0052, 0x006F, 0x006F, 0x0074, 0x0000];
pub static CPP_COM_WSTR_BAC3EB629FC6: [WCHAR; 9] = [0x0063, 0x0068, 0x0065, 0x0063, 0x006B, 0x0062, 0x006F, 0x0078, 0x0000];
pub static CPP_COM_WSTR_D47D43486FD2: [WCHAR; 5] = [0x0054, 0x0079, 0x0070, 0x0065, 0x0000];
pub static CPP_COM_WSTR_E355DD900A51: [WCHAR; 5] = [0x004D, 0x0061, 0x0073, 0x006B, 0x0000];
pub static CPP_COM_WSTR_E5C36202C692: [WCHAR; 13] = [0x0053, 0x0050, 0x0049, 0x0041, 0x0063, 0x0074, 0x0069, 0x006F, 0x006E, 0x0053, 0x0065, 0x0074, 0x0000];
pub static CPP_COM_WSTR_FC6CCB328C4F: [WCHAR; 6] = [0x0067, 0x0072, 0x006F, 0x0075, 0x0070, 0x0000];

use core::ffi::c_void;













unsafe extern "C" fn CreatDibBitmap(hDC: HDC, cx: UINT, cy: UINT, bpp: UINT) -> HBITMAP {
    let mut bi: BITMAPINFO = core::mem::zeroed();
    let mut pvBits: PVOID = core::ptr::null_mut();

    ZeroMemory!(core::ptr::addr_of_mut!(bi) as *mut core::ffi::c_void, core::mem::size_of::<BITMAPINFO>());
    bi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as DWORD;
    bi.bmiHeader.biWidth = cx as LONG;
    bi.bmiHeader.biHeight = cy as LONG;
    bi.bmiHeader.biPlanes = 1 as WORD;
    bi.bmiHeader.biBitCount = bpp as WORD;
    bi.bmiHeader.biCompression = BI_RGB as DWORD;
    return CreateDIBSection(hDC, core::ptr::addr_of_mut!(bi) as *const BITMAPINFO, DIB_RGB_COLORS as UINT, core::ptr::addr_of_mut!(pvBits) as *mut *mut core::ffi::c_void, core::ptr::null_mut(), 0 as DWORD);
}

unsafe extern "C" fn CreateStateImages(ImageSize: UINT) -> HIMAGELIST {
    let bpp: INT = 32 as INT;
    let mut Failed: UINT = FALSE as UINT;
    let mut State: UINT;
    let mut hIL: HIMAGELIST = ImageList_Create((ImageSize) as i32, (ImageSize) as i32, (ILC_MASK as UINT) | (bpp as UINT), (8 as UINT) as i32, (0 as UINT) as i32);
    if hIL.is_null() {
        return hIL;
    }

    let BorderSize: INT = max!(1 as INT, min!((ImageSize / (16 as UINT)) as INT, 4 as INT));
    let mut Rect: RECT = core::mem::zeroed();
    let hDC: HDC = CreateCompatibleDC(core::ptr::null_mut());

    let hbmMask: HBITMAP = CreateBitmap((ImageSize) as INT, (ImageSize) as INT, 1 as UINT, 1 as UINT, core::ptr::null_mut());
    Failed |= hbmMask.is_null() as UINT;

    let hbmData: HBITMAP = CreatDibBitmap(hDC, ImageSize, ImageSize, bpp as UINT);
    Failed |= hbmData.is_null() as UINT;

    let hbmOld: HGDIOBJ = SelectObject((hDC as HGDIOBJ).cast(), hbmMask as HGDIOBJ);
    Failed |= hbmOld.is_null() as UINT;

    // Create the check images
    SetRect(core::ptr::addr_of_mut!(Rect), 0 as INT, 0 as INT, ImageSize as INT, ImageSize as INT);
    FillRect(hDC, core::ptr::addr_of_mut!(Rect), (GetStockObject(WHITE_BRUSH as _) as HBRUSH));
    InflateRect(core::ptr::addr_of_mut!(Rect), -BorderSize, -BorderSize);
    FillRect(hDC, core::ptr::addr_of_mut!(Rect), (GetStockObject(BLACK_BRUSH as _) as HBRUSH));

    SelectObject(hDC, hbmData as HGDIOBJ);
    State = (DFCS_BUTTONCHECK as UINT) | (DFCS_FLAT as UINT) | (DFCS_MONO as UINT);
    DrawFrameControl(hDC, core::ptr::addr_of_mut!(Rect), DFC_BUTTON as UINT, State);
    Failed |= (ImageList_Add(hIL, hbmData, hbmMask) < 0 as INT) as UINT;
    DrawFrameControl(hDC, core::ptr::addr_of_mut!(Rect), DFC_BUTTON as UINT, State | (DFCS_CHECKED as UINT));
    Failed |= (ImageList_Add(hIL, hbmData, hbmMask) < 0 as INT) as UINT;
    DrawFrameControl(hDC, core::ptr::addr_of_mut!(Rect), DFC_BUTTON as UINT, State | (DFCS_INACTIVE as UINT));
    Failed |= (ImageList_Add(hIL, hbmData, hbmMask) < 0 as INT) as UINT;
    DrawFrameControl(hDC, core::ptr::addr_of_mut!(Rect), DFC_BUTTON as UINT, State | (DFCS_CHECKED as UINT) | (DFCS_INACTIVE as UINT));
    Failed |= (ImageList_Add(hIL, hbmData, hbmMask) < 0 as INT) as UINT;

    // Create the radio images
    SelectObject(hDC, hbmMask as HGDIOBJ);
    SetRect(core::ptr::addr_of_mut!(Rect), 0 as INT, 0 as INT, ImageSize as INT, ImageSize as INT);
    FillRect(hDC, core::ptr::addr_of_mut!(Rect), (GetStockObject(WHITE_BRUSH as _) as HBRUSH));
    InflateRect(core::ptr::addr_of_mut!(Rect), -BorderSize, -BorderSize);
    DrawFrameControl(hDC, core::ptr::addr_of_mut!(Rect), DFC_BUTTON as UINT, (DFCS_BUTTONRADIOMASK as UINT) | (DFCS_FLAT as UINT) | (DFCS_MONO as UINT));

    SelectObject(hDC, hbmData as HGDIOBJ);
    State = (DFCS_BUTTONRADIOIMAGE as UINT) | (DFCS_FLAT as UINT) | (DFCS_MONO as UINT);
    DrawFrameControl(hDC, core::ptr::addr_of_mut!(Rect), DFC_BUTTON as UINT, State);
    Failed |= (ImageList_Add(hIL, hbmData, hbmMask) < 0 as INT) as UINT;
    DrawFrameControl(hDC, core::ptr::addr_of_mut!(Rect), DFC_BUTTON as UINT, State | (DFCS_CHECKED as UINT));
    Failed |= (ImageList_Add(hIL, hbmData, hbmMask) < 0 as INT) as UINT;
    DrawFrameControl(hDC, core::ptr::addr_of_mut!(Rect), DFC_BUTTON as UINT, State | (DFCS_INACTIVE as UINT));
    Failed |= (ImageList_Add(hIL, hbmData, hbmMask) < 0 as INT) as UINT;
    DrawFrameControl(hDC, core::ptr::addr_of_mut!(Rect), DFC_BUTTON as UINT, State | (DFCS_CHECKED as UINT) | (DFCS_INACTIVE as UINT));
    Failed |= (ImageList_Add(hIL, hbmData, hbmMask) < 0 as INT) as UINT;

    SelectObject(hDC, hbmOld);
    DeleteObject(hbmMask as HGDIOBJ);
    DeleteObject(hbmData as HGDIOBJ);
    DeleteDC(hDC);
    if Failed != 0 {
        ImageList_Destroy(hIL);
        hIL = core::ptr::null_mut();
    }
    return hIL;
}

unsafe extern "C" fn NormalizeRegType(Type: DWORD) -> DWORD {
    if Type == REG_EXPAND_SZ {
        return REG_SZ;
    } else if Type == REG_DWORD {
        return REG_BINARY;
    } else {
        return Type;
    }
}

unsafe extern "C" fn GetRegDWORD__0(hKey: HKEY, Name: LPCWSTR, Data: PDWORD) -> DWORD {
    let mut Size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    return (SHRegGetValueW(hKey, core::ptr::null(), Name, (SRRF_RT_DWORD) as SRRF, core::ptr::null_mut(), Data as *mut _, core::ptr::addr_of_mut!(Size))) as DWORD;
}

unsafe extern "C" fn GetRegDWORD__1(hKey: HKEY, Name: LPCWSTR, Default: DWORD) -> DWORD {
    let mut Data: DWORD = Default;
    let mut Size: DWORD = core::mem::size_of::<DWORD>() as DWORD;
    let Err_: DWORD = SHRegGetValueW(hKey, core::ptr::null_mut(), Name, (SRRF_RT_DWORD) as SRRF, core::ptr::null_mut(), core::ptr::addr_of_mut!(Data) as LPVOID, core::ptr::addr_of_mut!(Size)) as DWORD;
    return if Err_ != 0 { Default } else { Data };
}

unsafe extern "C" fn GetRegString(hKey: HKEY, Name: LPCWSTR, Buffer: LPWSTR, cchBuffer: DWORD) -> HRESULT {
    let mut Size: DWORD = cchBuffer * core::mem::size_of::<u16>() as DWORD;
    let Err_: DWORD = (SHRegGetValueW(hKey, core::ptr::null(), Name, (SRRF_RT_REG_SZ) as SRRF, core::ptr::null_mut(), Buffer as LPVOID, core::ptr::addr_of_mut!(Size))) as DWORD;
    if Err_ != 0 {
        HRESULT_FROM_WIN32!(Err_)
    } else {
        (Size / core::mem::size_of::<u16>() as DWORD) as HRESULT
    }
}

unsafe extern "C" fn AddIconFromRegistry(hIL: HIMAGELIST, hKey: HKEY, Name: LPCWSTR) -> i32 {
    let mut Path: [WCHAR; (MAX_PATH + 42) as _] = [0u16; (MAX_PATH + 42) as _];
    if GetRegString(hKey, Name, Path.as_mut_ptr(), _countof!(Path)) > 0 {
        // Will %expand% for us
        let mut idx: i32 = PathParseIconLocationW(Path.as_mut_ptr());
        let mut hIcon: HICON = core::ptr::null_mut();
        if ExtractIconExW(Path.as_mut_ptr(), idx * -1, core::ptr::null_mut(), core::ptr::addr_of_mut!(hIcon), 1) != 0 {
            // Note: Index/Id is opposite of DefaultIcon style
            idx = ImageList_AddIcon!(hIL, hIcon);
            DestroyIcon(hIcon);
            if idx != -1 {
                return idx;
            }
        }
    }
    I_IMAGENONE
}

unsafe extern "C" fn GetDefaultValue(hKey: HKEY, Type: &mut DWORD, Data: LPVOID, Size: &mut DWORD) -> HRESULT {
    let Err_: DWORD = (SHRegGetValueW(hKey, core::ptr::null_mut(), CPP_COM_WSTR_552CEDEDEFA1.as_ptr(), (SRRF_RT_ANY) as SRRF, Type as *mut DWORD, Data, Size as *mut DWORD)) as DWORD;
    return HRESULT_FROM_WIN32!(Err_);
}

impl CRegTreeOptions {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__base3.__ctor_0();
        (*this_).__init_vtables();
        {
            (*this_).m_hTree = core::ptr::null_mut();
            (*this_).m_hIL = core::ptr::null_mut();
        }
    }
    pub unsafe fn __dtor__body(&mut self) {
        let this_: *mut Self = self;
        if !(*this_).m_hIL.is_null() && !(*this_).m_hTree.is_null() {
            ImageList_Destroy(TreeView_SetImageList!((*this_).m_hTree, core::ptr::null_mut::<core::ffi::c_void>(), TVSIL_NORMAL));
        }
    }
    pub unsafe fn AddItemsFromRegistry(&mut self, hKey: HKEY, hParent: HTREEITEM, hInsertAfter: HTREEITEM) {
        let this_: *mut Self = self;
        let mut Index: DWORD = 0;
        let mut cchName: DWORD;
        loop {
            let mut Name: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            let mut Temp: [u16; (MAX_PATH) as _] = [0; (MAX_PATH) as _];
            cchName = _countof!(Name) as DWORD;
            if RegEnumKeyExW(hKey, { let t = Index; Index = Index.wrapping_add(1); t }, Name.as_mut_ptr(), core::ptr::addr_of_mut!(cchName), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::null_mut()) != (ERROR_SUCCESS as i32) {
                break;
            }

            let mut hItemKey: HKEY = core::ptr::null_mut();
            let mut hCloseKey: HKEY = core::ptr::null_mut();
            if RegOpenKeyExW(hKey, Name.as_ptr(), 0, KEY_READ, (core::ptr::addr_of_mut!(hItemKey)).cast()) != (ERROR_SUCCESS as i32) {
                continue;
            }

            let mut tvis: TVINSERTSTRUCT = core::mem::zeroed();
            let tvi: *mut TVITEM = core::ptr::addr_of_mut!(tvis.__bindgen_anon_1.item);
            (*tvi).mask = TVIF_PARAM | TVIF_TEXT | TVIF_IMAGE | TVIF_SELECTEDIMAGE;
            (*tvi).lParam = hItemKey as LPARAM;
            let mut Type: UINT = (TYPE_INVALID) as UINT;
            if GetRegString(hItemKey, CPP_COM_WSTR_D47D43486FD2.as_ptr(), Temp.as_mut_ptr(), _countof!(Temp) as DWORD) > 0 {
                if lstrcmpi(Temp.as_ptr(), CPP_COM_WSTR_BAC3EB629FC6.as_ptr()) == 0 {
                    Type = (TYPE_CHECK) as UINT;
                }
                if lstrcmpi(Temp.as_ptr(), CPP_COM_WSTR_9014FCB7A64F.as_ptr()) == 0 {
                    Type = (TYPE_RADIO) as UINT;
                }
                if lstrcmpi(Temp.as_ptr(), CPP_COM_WSTR_FC6CCB328C4F.as_ptr()) == 0 {
                    Type = (TYPE_GROUP) as UINT;
                }
            }
            let mut Valid: BOOL = (Type != (TYPE_INVALID as UINT)) as BOOL;

            if Type == (TYPE_GROUP as UINT) {
                (*tvi).lParam = 0;
                hCloseKey = hItemKey;
                (*tvi).iImage = AddIconFromRegistry((*this_).m_hIL, hItemKey, CPP_COM_WSTR_8213D6115CD1.as_ptr());
            } else if Valid != 0 {
                let hr: HRESULT = (*this_).GetCheckState(hItemKey, (FALSE as i32));
                Valid = ((hr) >= 0) as BOOL;
                (*tvi).iImage = ((Type * (STATEIMAGESPERTYPE as UINT)) as i32) | ((hr == S_OK) as i32);
            }

            if Valid != 0 {
                if SHLoadRegUIStringW(hItemKey, CPP_COM_WSTR_61F885AFBBFF.as_ptr(), Temp.as_mut_ptr(), _countof!(Temp) as DWORD) >= 0 {
                    (*tvi).pszText = Temp.as_mut_ptr();
                } else {
                    (*tvi).pszText = Name.as_mut_ptr();
                }
                let grayed: DWORD = GetRegDWORD__1(hItemKey, CPP_COM_WSTR_5DB8A9E29A2D.as_ptr(), (FALSE) as DWORD);
                if grayed != 0 {
                    (*tvi).lParam = (HKEY_GRAYED) as LPARAM;
                    hCloseKey = hItemKey;
                    (*tvi).iImage += 2; // Use disabled state image
                    if (grayed & 4) != 0 {
                        (*tvi).iImage = ((*tvi).iImage & !1) | (((grayed & 2) != 0) as i32); // Force a specific state
                    }
                }
                (*tvi).iSelectedImage = (*tvi).iImage;
                tvis.hParent = hParent;
                tvis.hInsertAfter = hInsertAfter;
                (*tvi).hItem = TreeView_InsertItem!((*this_).m_hTree, core::ptr::addr_of_mut!(tvis));
                Valid = ((*tvi).hItem != core::ptr::null_mut()) as BOOL;
            }

            if Valid != 0 && Type == (TYPE_GROUP as UINT) {
                (*this_).AddItemsFromRegistry(hItemKey, (*tvi).hItem, TVI_FIRST);
                TreeView_Expand!((*this_).m_hTree, (*tvi).hItem, TVE_EXPAND);
            }
            if Valid == 0 {
                RegCloseKey(hItemKey);
            }
            if !hCloseKey.is_null() && hItemKey != hCloseKey {
                RegCloseKey(hCloseKey);
            }
        }
        SendMessage((*this_).m_hTree, TVM_SORTCHILDREN, 0, hParent as LPARAM);
    }
    pub unsafe fn GetSetState(&mut self, hKey: HKEY, Type: &mut DWORD, Data: LPBYTE, Size: &mut DWORD, Set: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut hr: HRESULT = 0;
        let SysParam: UINT = GetRegDWORD__1(hKey, if Set != 0 { CPP_COM_WSTR_E5C36202C692.as_ptr() } else { CPP_COM_WSTR_4076C065C891.as_ptr() }, ((0) as DWORD));
        if SysParam != 0 {
            *Size = core::mem::size_of::<BOOL>() as DWORD;
            *Type = REG_DWORD;
            SHBoolSystemParametersInfo(SysParam, (Data).cast());
            return S_OK;
        }

        // learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-iregtreeitem
        let mut szTemp: [u16; 42] = [0u16; 42];
        let mut clsid: CLSID = core::mem::zeroed();
        if ((GetRegString(hKey, CPP_COM_WSTR_AFF3436D7481.as_ptr(), szTemp.as_mut_ptr(), _countof!(szTemp))) >= 0) &&
            ((CLSIDFromString(szTemp.as_ptr(), core::ptr::addr_of_mut!(clsid))) >= 0)
        {
            let mut pRTI: *mut IRegTreeItem = core::ptr::null_mut();
            let mut ok: bool = {
                hr = IUnknown_QueryService((*this_).__base3.m_pUnkSite, core::ptr::addr_of_mut!(clsid), core::ptr::addr_of!(IID_IRegTreeItem), core::ptr::addr_of_mut!(pRTI) as *mut *mut core::ffi::c_void);
                ((hr) >= 0)
            };
            if !ok {
                hr = SHCoCreateInstance(core::ptr::null_mut(), core::ptr::addr_of_mut!(clsid), core::ptr::null_mut(), core::ptr::addr_of!(IID_IRegTreeItem), core::ptr::addr_of_mut!(pRTI) as *mut *mut core::ffi::c_void);
                ok = ((hr) >= 0);
            }
            if ok {
                let boolptr: *mut BOOL = Data as *mut BOOL;
                *Size = core::mem::size_of::<BOOL>() as DWORD;
                *Type = (REG_GET_DIRECT) as u32;
                hr = if Set != 0 { (*pRTI).SetCheckState(*boolptr) } else { (*pRTI).GetCheckState(boolptr) };
                (*pRTI).Release();
            }
            return hr;
        }

        let mut Mask: DWORD = !((0) as DWORD);
        let mut Offset: DWORD = 0;
        let HasMask: BOOL = ((GetRegDWORD__0(hKey, CPP_COM_WSTR_E355DD900A51.as_ptr(), core::ptr::addr_of_mut!(Mask))) == ERROR_SUCCESS) as BOOL;
        let HasOffset: BOOL = ((GetRegDWORD__0(hKey, CPP_COM_WSTR_2A2940D7C097.as_ptr(), core::ptr::addr_of_mut!(Offset))) == ERROR_SUCCESS) as BOOL;

        let mut hValueKey: HKEY = LongToHandle!(GetRegDWORD__1(hKey, CPP_COM_WSTR_B41F533BB0EF.as_ptr(), HandleToLong!(HKEY_CURRENT_USER) as DWORD)) as HKEY;
        let mut SubKey: [u16; (MAX_PATH) as _] = [0u16; (MAX_PATH) as _];
        let mut Name: [u16; 100] = [0u16; 100];
        hr = GetRegString(hKey, CPP_COM_WSTR_19A1FA4A0D6E.as_ptr(), SubKey.as_mut_ptr(), _countof!(SubKey));
        if hr < 0 {
            return hr;
        }
        hr = GetRegString(hKey, CPP_COM_WSTR_79D80BF5EC31.as_ptr(), Name.as_mut_ptr(), _countof!(Name));
        if hr < 0 {
            return hr;
        }
        let mut Err_: DWORD = 0;
        let mut cb: DWORD = 0;
        if Set != 0 {
            Err_ = (RegCreateKeyExW(hValueKey, SubKey.as_ptr(), 0, core::ptr::null_mut(), 0, KEY_READ | KEY_SET_VALUE, core::ptr::null_mut(), (core::ptr::addr_of_mut!(hValueKey)).cast(), core::ptr::null_mut())) as DWORD;
        } else {
            Err_ = (RegOpenKeyExW(hValueKey, SubKey.as_ptr(), 0, KEY_READ, (core::ptr::addr_of_mut!(hValueKey)).cast())) as DWORD;
        }
        if Err_ != 0 {
            return HRESULT_FROM_WIN32!(Err_);
        }

        if Set != 0 && (HasMask != 0 || HasOffset != 0) {
            Err_ = (SHRegGetValueW(hValueKey, core::ptr::null_mut(), Name.as_ptr(), (SRRF_RT_ANY) as SRRF, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(cb))) as DWORD;
            hr = HRESULT_FROM_WIN32!(Err_);
            if Err_ == ERROR_FILE_NOT_FOUND {
                let mut DefaultData: DWORD = 0;
                cb = core::mem::size_of::<DWORD>() as DWORD;
                hr = GetDefaultValue(hKey, &mut *Type, core::ptr::addr_of_mut!(DefaultData) as LPVOID, &mut cb);
                if hr >= 0 {
                    Err_ = SHSetValueW(hValueKey, core::ptr::null_mut(), Name.as_ptr(), *Type, core::ptr::addr_of_mut!(DefaultData) as *const core::ffi::c_void, cb);
                    hr = HRESULT_FROM_WIN32!(Err_);
                }
            }

            if hr >= 0 {
                Err_ = ERROR_OUTOFMEMORY;
                cb = max!(cb, (Offset + 1) * (core::mem::size_of::<DWORD>() as DWORD));
                let pBigData: PDWORD = LocalAlloc(LPTR, (cb) as SIZE_T) as PDWORD; // LPTR to zero extended data
                if !pBigData.is_null() {
                    Err_ = (SHRegGetValueW(hValueKey, core::ptr::null_mut(), Name.as_ptr(), (SRRF_RT_ANY) as SRRF, &mut *Type as *mut DWORD, (pBigData).cast(), core::ptr::addr_of_mut!(cb))) as DWORD;
                    *Size = cb;
                    if Err_ == ERROR_SUCCESS {
                        *pBigData.add(Offset as usize) &= !Mask;
                        *pBigData.add(Offset as usize) |= *(Data as PDWORD);
                        Err_ = SHSetValueW(hValueKey, core::ptr::null_mut(), Name.as_ptr(), *Type, (pBigData).cast_const().cast(), cb);
                    }
                    LocalFree((pBigData).cast());
                }
                hr = HRESULT_FROM_WIN32!(Err_);
            }
        } else if Set != 0 {
            Err_ = SHSetValueW(hValueKey, core::ptr::null_mut(), Name.as_ptr(), *Type, (Data).cast_const().cast(), *Size);
            hr = HRESULT_FROM_WIN32!(Err_);
        } else {
            if Offset != 0 && HasOffset != 0 {
                *Size = core::mem::size_of::<DWORD>() as DWORD;
                Err_ = (SHRegGetValueW(hValueKey, core::ptr::null_mut(), Name.as_ptr(), (SRRF_RT_ANY) as SRRF, core::ptr::null_mut(), core::ptr::null_mut(), core::ptr::addr_of_mut!(cb))) as DWORD;
                if Err_ == ERROR_SUCCESS {
                    Err_ = ERROR_OUTOFMEMORY;
                    let pBigData: PDWORD = LocalAlloc(LPTR, (cb) as SIZE_T) as PDWORD;
                    if !pBigData.is_null() {
                        Err_ = (SHRegGetValueW(hValueKey, core::ptr::null_mut(), Name.as_ptr(), (SRRF_RT_ANY) as SRRF, &mut *Type as *mut DWORD, (pBigData).cast(), core::ptr::addr_of_mut!(cb))) as DWORD;
                        if Offset < cb / (core::mem::size_of::<DWORD>() as DWORD) && Err_ == ERROR_SUCCESS {
                            *(Data as PDWORD) = *pBigData.add(Offset as usize);
                        } else {
                            *(Data as PDWORD) = 0; // Value not present or offset too large
                        }
                        LocalFree((pBigData).cast());
                    }
                }
            } else {
                Err_ = (SHRegGetValueW(hValueKey, core::ptr::null_mut(), Name.as_ptr(), (SRRF_RT_ANY) as SRRF, &mut *Type as *mut DWORD, (Data).cast(), &mut *Size as *mut DWORD)) as DWORD;
            }

            hr = HRESULT_FROM_WIN32!(Err_);
            if HasMask != 0 && hr >= 0 {
                *(Data as PDWORD) &= Mask;
            }
        }
        RegCloseKey(hValueKey);
        return hr;
    }
    pub unsafe fn GetCheckState(&mut self, hKey: HKEY, UseDefault: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut CurrData: [u8; (MAXVALUEDATA as _)] = [0u8; (MAXVALUEDATA as _)];
        let mut CheckData: [u8; (MAXVALUEDATA as _)] = [0u8; (MAXVALUEDATA as _)];
        let mut CurrType: DWORD = 0;
        let mut CheckType: DWORD = 0;
        let mut CurrSize: DWORD = 0;
        let mut CheckSize: DWORD = 0;
        let mut Err_: DWORD = 0;
        let mut Checked: DWORD = 0;

        if hKey == HKEY_GRAYED {
            return HRESULT_FROM_WIN32!(ERROR_ACCESS_DENIED);
        }

        CheckSize = core::mem::size_of_val(&CheckData) as DWORD;
        Err_ = (SHRegGetValueW(
            hKey,
            core::ptr::null_mut(),
            CPP_COM_WSTR_3B8D9027D4AD.as_ptr(),
            (SRRF_RT_ANY) as SRRF,
            core::ptr::addr_of_mut!(CheckType),
            (CheckData.as_mut_ptr()).cast(),
            core::ptr::addr_of_mut!(CheckSize),
        )) as DWORD;
        if Err_ != 0 {
            return HRESULT_FROM_WIN32!(Err_);
        }

        let mut hr: HRESULT = E_FAIL;
        if UseDefault == 0 {
            CurrSize = core::mem::size_of_val(&CurrData) as DWORD;
            hr = (*this_).GetSetState(hKey, &mut CurrType, CurrData.as_mut_ptr(), &mut CurrSize, (FALSE) as BOOL);
        }
        if hr < 0 {
            CurrSize = core::mem::size_of_val(&CurrData) as DWORD;
            hr = GetDefaultValue(hKey, &mut CurrType, (CurrData.as_mut_ptr()).cast(), &mut CurrSize);
        }
        if hr < 0 {
            return hr;
        }

        CurrType = NormalizeRegType(CurrType);
        CheckType = NormalizeRegType(CheckType);
        if CurrType == (REG_GET_DIRECT) as UINT {
            // A BYTE buffer holds no alignment promise: C's `*(BOOL*)` / `*(LPWSTR)` stores are x86
            // habits; in Rust a misaligned deref is UB (and a debug-build panic).
            Checked = core::ptr::read_unaligned(CurrData.as_ptr() as *const BOOL) as DWORD;
        } else if CurrType != CheckType {
            return HRESULT_FROM_WIN32!(ERROR_BAD_FORMAT);
        } else if CheckType == REG_SZ {
            core::ptr::write_unaligned(CheckData.as_mut_ptr().add(core::mem::size_of_val(&CheckData) - core::mem::size_of::<WCHAR>()) as LPWSTR, UNICODE_NULL);
            if (CheckSize as usize) <= core::mem::size_of_val(&CheckData) - core::mem::size_of::<WCHAR>() {
                core::ptr::write_unaligned(CheckData.as_mut_ptr().add(CheckSize as usize) as LPWSTR, UNICODE_NULL);
            }
            Checked = (lstrcmpiW(CheckData.as_mut_ptr() as LPWSTR, CurrData.as_mut_ptr() as LPWSTR) == 0) as DWORD;
        } else if CheckType == REG_BINARY {
            Checked = ((CheckSize == CurrSize)
                && (memcmp(
                    CheckData.as_ptr() as *const core::ffi::c_void,
                    CurrData.as_ptr() as *const core::ffi::c_void,
                    CurrSize as usize,
                ) == 0)) as DWORD;
        } else {
            return HRESULT_FROM_WIN32!(ERROR_BAD_FORMAT);
        }
        if Checked != 0 {
            S_OK
        } else {
            S_FALSE
        }
    }
    pub unsafe fn SaveCheckState(&mut self, hKey: HKEY, Checked: BOOL) -> HRESULT {
        let this_: *mut Self = self;
        let mut Data = [0u8; (MAXVALUEDATA as _)];
        let mut Type: DWORD = REG_DWORD;
        let mut Size: DWORD = core::mem::size_of::<[u8; (MAXVALUEDATA as _)]>() as DWORD;
        *(Data.as_mut_ptr() as PDWORD) = Checked as DWORD;
        let Name: LPCWSTR = if Checked != 0 { CPP_COM_WSTR_3B8D9027D4AD.as_ptr() } else { CPP_COM_WSTR_2EBFA56F72F4.as_ptr() };
        let mut Err_: DWORD = (SHRegGetValueW(hKey, core::ptr::null_mut(), Name, (SRRF_RT_ANY) as SRRF, core::ptr::addr_of_mut!(Type), (Data.as_mut_ptr()).cast(), core::ptr::addr_of_mut!(Size))) as DWORD;
        if Err_ == ERROR_FILE_NOT_FOUND {
            Err_ = ERROR_SUCCESS;
        }
        return if Err_ != 0 { HRESULT_FROM_WIN32!(Err_) } else { (*this_).GetSetState(hKey, &mut Type, Data.as_mut_ptr(), &mut Size, (TRUE) as BOOL) };
    }
    pub unsafe fn WalkTree__0(&mut self, Command: WALK_TREE_CMD, hTree: HWND, hTI: HTREEITEM) {
        let this_: *mut Self = self;
        let mut hChildTI: HTREEITEM = TreeView_GetChild!(hTree, hTI);
        while !hChildTI.is_null() {
            (*this_).WalkTree__0(Command, hTree, hChildTI);
            hChildTI = TreeView_GetNextSibling!(hTree, hChildTI);
        }

        let mut tvi: TVITEM = core::mem::zeroed();
        tvi.mask = TVIF_PARAM | TVIF_IMAGE | TVIF_SELECTEDIMAGE;
        tvi.hItem = hTI;
        if TreeView_GetItem!(hTree, core::ptr::addr_of_mut!(tvi)) == 0 {
            return;
        }

        let mut hKey: HKEY = tvi.lParam as usize as HKEY;
        let mut State: UINT = tvi.iImage as UINT;
        match Command {
            WALK_TREE_SAVE => {
                if State == (STATE_CHECKON as UINT) || State == (STATE_RADIOON as UINT) {
                    (*this_).SaveCheckState(hKey, (TRUE) as BOOL);
                } else if State == (STATE_CHECKOFF as UINT) {
                    (*this_).SaveCheckState(hKey, (FALSE) as BOOL);
                }
            }

            WALK_TREE_DESTROY => {
                if hKey != core::ptr::null_mut() && hKey != HKEY_GRAYED {
                    RegCloseKey(hKey);
                    tvi.lParam = 0;
                    tvi.mask = TVIF_PARAM;
                    TreeView_SetItem!(hTree, core::ptr::addr_of_mut!(tvi));
                }
            }

            WALK_TREE_DEFAULT | WALK_TREE_REFRESH => {
                if State < (STATE_GROUP as UINT) {
                    let hr: HRESULT = (*this_).GetCheckState(hKey, (Command == WALK_TREE_DEFAULT) as BOOL);
                    if ((hr) >= 0) != false {
                        tvi.iImage = (tvi.iImage & !1) | ((hr == S_OK) as i32);
                        tvi.iSelectedImage = tvi.iImage;
                        TreeView_SetItem!(hTree, core::ptr::addr_of_mut!(tvi));
                    }
                }
            }

            _ => {}
        }
    }
    pub unsafe fn InitTree(&mut self, hTV: HWND, mut hKey: HKEY, SubKey: LPCSTR, pUnknown: *const i8) -> HRESULT {
        let this_: *mut Self = self;
        UNREFERENCED_PARAMETER!(pUnknown);
        (*this_).m_hTree = hTV;

        (*this_).m_hIL = CreateStateImages((GetSystemMetrics((SM_CXSMICON as i32))) as UINT);
        let hIL = TreeView_SetImageList!(hTV, (*this_).m_hIL, TVSIL_NORMAL);
        if !hIL.is_null() {
            ImageList_Destroy(hIL);
        }

        let mut Path = [0u16; (MAX_PATH) as _];
        SHAnsiToUnicode(SubKey, Path.as_mut_ptr(), (_countof!(Path)) as INT);
        if RegOpenKeyExW(hKey, Path.as_ptr(), 0, KEY_ENUMERATE_SUB_KEYS, (core::ptr::addr_of_mut!(hKey)).cast()) == (ERROR_SUCCESS as i32) {
            (*this_).AddItemsFromRegistry(hKey, TVI_ROOT, TVI_ROOT);
            RegCloseKey(hKey);
        }

        TreeView_EnsureVisible!(hTV, TreeView_GetRoot!(hTV));
        return E_NOTIMPL;
    }
    pub unsafe fn WalkTree__1(&mut self, Command: WALK_TREE_CMD) -> HRESULT {
        let this_: *mut Self = self;
        let mut hTI: HTREEITEM = TreeView_GetRoot!((*this_).m_hTree);
        while !hTI.is_null() {
            (*this_).WalkTree__0(Command, (*this_).m_hTree, hTI);
            hTI = TreeView_GetNextSibling!((*this_).m_hTree, hTI);
        }
        return S_OK;
    }
    pub unsafe fn ToggleItem(&mut self, hTI: HTREEITEM) -> HRESULT {
        let this_: *mut Self = self;
        let mut tvi: TVITEM = core::mem::zeroed();
        tvi.mask = TVIF_PARAM | TVIF_IMAGE | TVIF_SELECTEDIMAGE;
        tvi.hItem = hTI;
        if tvi.hItem.is_null() || TreeView_GetItem!((*this_).m_hTree, core::ptr::addr_of_mut!(tvi)) == 0 {
            return E_INVALIDARG;
        }

        if tvi.iImage >= STATE_GROUP || (tvi.lParam as HKEY) == HKEY_GRAYED {
            return S_FALSE;
        }

        if tvi.iImage <= max!(STATE_CHECKOFF, STATE_CHECKON) {
            tvi.iImage ^= 1;
        } else {
            let mut hRadio: HTREEITEM = TreeView_GetChild!((*this_).m_hTree, TreeView_GetParent!((*this_).m_hTree, hTI));
            while !hRadio.is_null() {
                // Turn off everyone in this group
                tvi.hItem = hRadio;
                tvi.mask = TVIF_IMAGE | TVIF_SELECTEDIMAGE;
                if TreeView_GetItem!((*this_).m_hTree, core::ptr::addr_of_mut!(tvi)) != 0 && tvi.iImage == STATE_RADIOON && hRadio != hTI {
                    tvi.iImage ^= 1;
                    tvi.iSelectedImage = tvi.iImage;
                    TreeView_SetItem!((*this_).m_hTree, core::ptr::addr_of_mut!(tvi));
                }
                hRadio = TreeView_GetNextSibling!((*this_).m_hTree, hRadio);
            }
            tvi.iImage = STATE_RADIOON;
        }

        tvi.mask = TVIF_IMAGE | TVIF_SELECTEDIMAGE;
        tvi.hItem = hTI;
        tvi.iSelectedImage = tvi.iImage;
        TreeView_SetItem!((*this_).m_hTree, core::ptr::addr_of_mut!(tvi));
        return S_OK;
    }
    pub unsafe fn ShowHelp(&mut self, hTI: HTREEITEM,
        _Unknown: u32,
    ) -> HRESULT {
        let this_: *mut Self = self;
        E_NOTIMPL
    }
}
