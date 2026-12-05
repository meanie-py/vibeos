use crate::prelude::*;
use crate::devmgr::MainWindow_cpp_h::g_hThisInstance;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_1EDCE7FBFAA4: [WCHAR; 9] = [0x0065, 0x0078, 0x0070, 0x006C, 0x006F, 0x0072, 0x0065, 0x0072, 0x0000];
pub static CPP_COM_WSTR_958EA4B12526: [WCHAR; 10] = [0x0052, 0x0065, 0x0062, 0x006F, 0x006F, 0x0074, 0x0069, 0x006E, 0x0067, 0x0000];
pub static CPP_COM_WSTR_B48D702D18F0: [WCHAR; 11] = [0x0068, 0x0064, 0x0077, 0x0077, 0x0069, 0x007A, 0x002E, 0x0063, 0x0070, 0x006C, 0x0000];
pub static CPP_COM_WSTR_D0065156FE9C: [WCHAR; 7] = [0x0045, 0x006E, 0x0061, 0x0062, 0x006C, 0x0065, 0x0000];

use core::ffi::c_void;

// ---- file-scope preamble (translated) ----
pub type PADDHARDWAREWIZARD = Option<unsafe extern "system" fn(hwnd: HWND, lpName: LPWSTR)>;








































impl CDeviceView {
    pub unsafe fn __ctor_0(&mut self, hMainWnd: HWND) {
        let this_: *mut Self = self;
        (*this_).m_hMainWnd = hMainWnd;
        (*this_).m_hTreeView = core::ptr::null_mut();
        (*this_).m_hPropertyDialog = core::ptr::null_mut();
        (*this_).m_hMenu = core::ptr::null_mut();
        (*this_).m_ViewType = DevicesByType;
        (*this_).m_ShowHidden = false;
        (*this_).m_RootNode = core::ptr::null_mut();
        (*this_).m_hRefreshThread = core::ptr::null_mut();
        (*this_).m_RefreshDirty = false;
        (*this_).m_DirtyScanForChanges = false;
        {
            ZeroMemory!(
                core::ptr::addr_of_mut!((*this_).m_ImageListData) as *mut core::ffi::c_void,
                core::mem::size_of::<SP_CLASSIMAGELIST_DATA>() as usize,
            );
        }
    }
    pub unsafe fn Initialize(&mut self) -> bool {
        let this_: *mut Self = self;
        // Get the device image list
        (*this_).m_ImageListData.cbSize = core::mem::size_of::<SP_CLASSIMAGELIST_DATA>() as u32;
        let bSuccess: BOOL = SetupDiGetClassImageList(&mut (*this_).m_ImageListData);
        if bSuccess == (FALSE as BOOL) {
            return false;
        }

        // Create the main treeview
        (*this_).m_hTreeView = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            WC_TREEVIEW,
            core::ptr::null_mut(),
            WS_CHILD | WS_VISIBLE | WS_BORDER | TVS_HASLINES |
            TVS_HASBUTTONS | TVS_SHOWSELALWAYS | TVS_LINESATROOT,
            0,
            0,
            0,
            0,
            (*this_).m_hMainWnd,
            (IDC_TREEVIEW as HMENU),
            g_hThisInstance,
            core::ptr::null_mut(),
        );
        if !(*this_).m_hTreeView.is_null() {
            // Set the image list against the treeview
            let _ = TreeView_SetImageList!(
                (*this_).m_hTreeView,
                (*this_).m_ImageListData.ImageList,
                TVSIL_NORMAL,
            );

            // Give the treeview arrows instead of +/- boxes (on Win7)
            SetWindowTheme((*this_).m_hTreeView, CPP_COM_WSTR_1EDCE7FBFAA4.as_ptr(), core::ptr::null_mut());

            // Create the root node
            (*this_).m_RootNode = CRootNode__new_0(&mut (*this_).m_ImageListData);
            (*(*this_).m_RootNode).SetupNode();
        }

        !(*this_).m_hTreeView.is_null()
    }
    pub unsafe fn Uninitialize(&mut self) -> bool {
        let this_: *mut Self = self;
        (*this_).EmptyDeviceView();

        if (*this_).m_ImageListData.ImageList != core::ptr::null_mut() {
            SetupDiDestroyClassImageList(core::ptr::addr_of_mut!((*this_).m_ImageListData));
            ZeroMemory!(core::ptr::addr_of_mut!((*this_).m_ImageListData) as *mut core::ffi::c_void, core::mem::size_of::<SP_CLASSIMAGELIST_DATA>());
        }

        return 1 != 0;
    }
    pub unsafe fn OnSize(&mut self, x: i32, y: i32, cx: i32, cy: i32) -> LRESULT {
        let this_: *mut Self = self;
        // Resize the treeview
        SetWindowPos((*this_).m_hTreeView,
                     core::ptr::null_mut(),
                     x,
                     y,
                     cx,
                     cy,
                     SWP_NOZORDER);

        return 0;
    }
    pub unsafe fn OnDoubleClick(&mut self, NmHdr: LPNMHDR) -> LRESULT {
        let this_: *mut Self = self;
        let mut hitInfo: TVHITTESTINFO = core::mem::zeroed();
        let mut hItem: HTREEITEM;

        GetCursorPos(core::ptr::addr_of_mut!(hitInfo.pt));
        ScreenToClient((*this_).m_hTreeView, core::ptr::addr_of_mut!(hitInfo.pt));

        // Check if we are trying to double-click an item
        hItem = TreeView_HitTest!((*this_).m_hTreeView, core::ptr::addr_of_mut!(hitInfo));
        if (hItem as usize) != 0 && (hitInfo.flags & (TVHT_ONITEM as UINT | TVHT_ONITEMICON as UINT)) != 0
        {
            (*this_).DisplayPropertySheet();
        }

        return 0;
    }
    pub unsafe fn OnRightClick(&mut self, NmHdr: LPNMHDR) -> LRESULT {
        let this_: *mut Self = self;
        let mut hitInfo: TVHITTESTINFO = core::mem::zeroed();
        let mut hItem: HTREEITEM;

        GetCursorPos(core::ptr::addr_of_mut!(hitInfo.pt));
        ScreenToClient((*this_).m_hTreeView, core::ptr::addr_of_mut!(hitInfo.pt));

        hItem = TreeView_HitTest!((*this_).m_hTreeView, core::ptr::addr_of_mut!(hitInfo));
        if hItem != core::ptr::null_mut() && (hitInfo.flags & (TVHT_ONITEM as UINT | TVHT_ONITEMICON as UINT)) != 0
        {
            TreeView_SelectItem!((*this_).m_hTreeView, hItem);
        }

        return 0;
    }
    pub unsafe fn OnContextMenu(&mut self, lParam: LPARAM) -> LRESULT {
        let this_: *mut Self = self;
        let hSelected: HTREEITEM = TreeView_GetSelection!((*this_).m_hTreeView);

        let mut rc: RECT = core::mem::zeroed();
        if TreeView_GetItemRect!(
            (*this_).m_hTreeView,
            hSelected,
            core::ptr::addr_of_mut!(rc),
            TRUE,
        ) != 0
        {
            let mut pt: POINT = core::mem::zeroed();
            if GetCursorPos(core::ptr::addr_of_mut!(pt)) != 0
                && ScreenToClient((*this_).m_hTreeView, core::ptr::addr_of_mut!(pt)) != 0
                && PtInRect(core::ptr::addr_of!(rc), pt) != 0
            {
                let Node: *mut CNode = (*this_).GetSelectedNode();
                if !Node.is_null() {
                    // Create the context menu
                    let hContextMenu: HMENU = CreatePopupMenu();

                    // Add the actions for this node
                    (*this_).BuildActionMenuForNode(hContextMenu, Node, false);

                    let xPos: INT = GET_X_LPARAM!(lParam);
                    let yPos: INT = GET_Y_LPARAM!(lParam);

                    // Display the menu
                    TrackPopupMenuEx(
                        hContextMenu,
                        TPM_RIGHTBUTTON,
                        xPos,
                        yPos,
                        (*this_).m_hMainWnd,
                        core::ptr::null_mut(),
                    );

                    DestroyMenu(hContextMenu);
                }
            }
        }

        return 0;
    }
    pub unsafe fn OnAction(&mut self, Action: UINT) -> LRESULT {
        let this_: *mut Self = self;
        match Action {
            IDM_PROPERTIES => {
                (*this_).DisplayPropertySheet();
            }

            IDM_SCAN_HARDWARE => {
                let CurrentView = (*this_).GetCurrentView();
                (*this_).Refresh(CurrentView, true, true);
            }

            IDM_ENABLE_DRV => {
                let mut NeedsReboot: bool = false;
                if (*this_).EnableSelectedDevice(true, &mut NeedsReboot) && NeedsReboot {
                    MessageBox((*this_).m_hMainWnd, CPP_COM_WSTR_958EA4B12526.as_ptr(), CPP_COM_WSTR_D0065156FE9C.as_ptr(), MB_OK);
                }
            }

            IDM_DISABLE_DRV => {
                let mut NeedsReboot: bool = false;
                (*this_).EnableSelectedDevice(false, &mut NeedsReboot);
            }

            IDM_UPDATE_DRV => {
                let mut NeedsReboot: bool = false;
                (*this_).UpdateSelectedDevice(&mut NeedsReboot);
            }

            IDM_UNINSTALL_DRV => {
                (*this_).UninstallSelectedDevice();
            }

            IDM_ADD_HARDWARE => {
                (*this_).RunAddHardwareWizard();
            }

            _ => {}
        }

        return 0;
    }
    pub unsafe fn Refresh(&mut self, Type: ViewType, ScanForChanges: bool, UpdateView: bool) {
        let this_: *mut Self = self;
        // Enum devices on a separate thread to keep the gui responsive

        (*this_).m_ViewType = Type;

        // Overlapping refreshes free each other's nodes, so let the running one pick this up when it completes
        if !(*this_).m_hRefreshThread.is_null() {
            (*this_).m_RefreshDirty = true;
            (*this_).m_DirtyScanForChanges |= ScanForChanges;
            return;
        }

        let mut ThreadData: *mut RefreshThreadData;
        ThreadData = RefreshThreadData__new_0();
        (*ThreadData).This = this_;
        (*ThreadData).ScanForChanges = ScanForChanges as BOOL;
        (*ThreadData).UpdateView = UpdateView as BOOL;

        (*this_).m_hRefreshThread = _beginthreadex(core::ptr::null_mut(),
                                                  0,
                                                  Some(CDeviceView::RefreshThread),
                                                  ThreadData as *mut core::ffi::c_void,
                                                  0,
                                                  core::ptr::null_mut()) as HANDLE;
        if (*this_).m_hRefreshThread == core::ptr::null_mut() {
            RefreshThreadData__delete(ThreadData);
        }
    }
    pub unsafe fn OnRefreshComplete(&mut self) {
        let this_: *mut Self = self;
        let mut ScanForChanges: bool;

        if (*this_).m_hRefreshThread == core::ptr::null_mut() {
            return;
        }

        CloseHandle((*this_).m_hRefreshThread);
        (*this_).m_hRefreshThread = core::ptr::null_mut();

        // Pick up any changes that came in while the last refresh was running
        if (*this_).m_RefreshDirty {
            ScanForChanges = (*this_).m_DirtyScanForChanges;
            (*this_).m_RefreshDirty = false;
            (*this_).m_DirtyScanForChanges = false;
            (*this_).Refresh((*this_).m_ViewType, ScanForChanges, true);
        }
    }
    pub unsafe fn DisplayPropertySheet(&mut self) {
        let this_: *mut Self = self;
        let Node: *mut CNode = (*this_).GetSelectedNode();
        if !Node.is_null() && (*Node).HasProperties() {
            DevicePropertiesExW(
                (*this_).m_hTreeView,
                core::ptr::null_mut(),
                (*Node).GetDeviceId(),
                1, //DPF_EXTENDED,
                (FALSE) as BOOL
            );
        }
    }
    pub unsafe fn SetFocus(&mut self) {
        let this_: *mut Self = self;
        SetFocus((*this_).m_hTreeView);
    }
    pub unsafe fn CreateActionMenu(&mut self, OwnerMenu: HMENU, MainMenu: bool) -> bool {
        let this_: *mut Self = self;
        let Node: *mut CNode = (*this_).GetSelectedNode();
        if !Node.is_null() {
            (*this_).BuildActionMenuForNode(OwnerMenu, Node, MainMenu);
            return true;
        }

        return false;
    }
    pub unsafe fn GetSelectedNode(&mut self) -> *mut CNode {
        let this_: *mut Self = self;
        let mut TvItem: TV_ITEM = core::mem::zeroed();
        TvItem.hItem = TreeView_GetSelection!((*this_).m_hTreeView);
        return (*this_).GetNode(&mut TvItem as *mut TV_ITEM as LPTVITEMW);
    }
    pub unsafe fn AddRootDevice(&mut self) -> bool {
        let this_: *mut Self = self;
        (*this_).m_hTreeRoot = (*this_).InsertIntoTreeView(core::ptr::null_mut(), (&mut (*(*this_).m_RootNode).__base0) as *mut CNode);
        return ((*this_).m_hTreeRoot != core::ptr::null_mut());
    }
    pub unsafe fn RefreshDeviceList(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut ClassGuid: GUID = core::mem::zeroed();
        let mut ClassNode_local: *mut CClassNode = core::ptr::null_mut();
        let mut DeviceNode_local: *mut CDeviceNode = core::ptr::null_mut();
        let mut hDevInfo: HDEVINFO = core::mem::zeroed();
        let mut DeviceInfoData: SP_DEVINFO_DATA = core::mem::zeroed();
        let mut i: DWORD;
        let mut Success: BOOL;

        let mut ClassIndex: ULONG = 0;

        (*this_).EmptyLists();

        if !(*this_).m_RootNode.is_null() {
            CRootNode__delete((*this_).m_RootNode);
        }
        (*this_).m_RootNode = CRootNode__new_0(core::ptr::addr_of_mut!((*this_).m_ImageListData));
        (*(*this_).m_RootNode).SetupNode();

        // Loop through all the classes
        loop {
            Success = (*this_).GetNextClass(
                ClassIndex,
                core::ptr::addr_of_mut!(ClassGuid),
                core::ptr::addr_of_mut!(hDevInfo),
            ) as BOOL;
            if Success != 0 {
                // Create a new class node and add it to the list
                ClassNode_local = CClassNode__new_0(
                    core::ptr::addr_of_mut!(ClassGuid),
                    core::ptr::addr_of_mut!((*this_).m_ImageListData),
                );
                if (*ClassNode_local).SetupNode() {
                    (*this_).m_ClassNodeList.AddTail(ClassNode_local);
                }

                SetupDiDestroyDeviceInfoList(hDevInfo);
            }
            ClassIndex = ClassIndex.wrapping_add(1);
            if !(Success != 0) {
                break;
            }
        }

        // Get all the devices on the local machine
        hDevInfo = SetupDiGetClassDevsW(
            core::ptr::null_mut(),
            core::ptr::null(),
            core::ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_ALLCLASSES,
        );
        if hDevInfo == INVALID_HANDLE_VALUE {
            return false;
        }

        // loop though all the devices
        DeviceInfoData.cbSize = (core::mem::size_of::<SP_DEVINFO_DATA>()) as _;
        i = 0;
        loop {
            // Get the devinst for this device
            Success = SetupDiEnumDeviceInfo(hDevInfo, i, core::ptr::addr_of_mut!(DeviceInfoData));
            if Success == (FALSE as BOOL) {
                break;
            }

            // create a new device node and add it to the list
            DeviceNode_local = CDeviceNode__new_0(
                DeviceInfoData.DevInst,
                core::ptr::addr_of_mut!((*this_).m_ImageListData),
            );
            if (*DeviceNode_local).SetupNode() {
                (*this_).m_DeviceNodeList.AddTail(DeviceNode_local);
            } else {
                ATLASSERT!(FALSE);
            }
            i = i.wrapping_add(1);
        }

        SetupDiDestroyDeviceInfoList(hDevInfo);

        return ((TRUE) != 0);
    }
    pub unsafe fn ListDevicesByConnection(&mut self) -> bool {
        let this_: *mut Self = self;
        // Walk the device tree and add all the devices
        let _ = (*this_).RecurseChildDevices((*(*this_).m_RootNode).GetDeviceInst(), (*this_).m_hTreeRoot);

        // Expand the root item
        let _ = TreeView_Expand!(
            (*this_).m_hTreeView,
            (*this_).m_hTreeRoot,
            TVE_EXPAND,
        );

        return true;
    }
    pub unsafe fn ListDevicesByType(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut ClassNode_local: *mut CClassNode = core::ptr::null_mut();
        let mut DeviceNode_local: *mut CDeviceNode = core::ptr::null_mut();
        let mut hDevInfo: HDEVINFO = core::mem::zeroed();
        let mut hTreeItem: HTREEITEM = core::ptr::null_mut();
        let mut ClassGuid: GUID = core::mem::zeroed();
        let mut ClassIndex: INT = 0;
        let mut bClassSuccess: bool = false;
        let mut bSuccess: BOOL = 0;

        loop {
            'classbody: {
                // Loop through all the device classes
                bClassSuccess = (*this_).GetNextClass(
                    ClassIndex as ULONG,
                    core::ptr::addr_of_mut!(ClassGuid),
                    core::ptr::addr_of_mut!(hDevInfo),
                );
                if bClassSuccess {
                    let mut AddedParent: bool = false;
                    let mut DeviceIndex: INT = 0;
                    let mut MoreItems: bool = false;

                    // Get the cached class node
                    ClassNode_local = (*this_).GetClassNode(core::ptr::addr_of_mut!(ClassGuid));
                    if ClassNode_local.is_null() {
                        ClassIndex += 1;
                        break 'classbody;
                    }

                    // Check if this is a hidden class
                    if IsEqualGUID!(&ClassGuid, &GUID_DEVCLASS_LEGACYDRIVER) != false
                        || IsEqualGUID!(&ClassGuid, &GUID_DEVCLASS_VOLUME) != false
                    {
                        // Ignore this device if we aren't displaying hidden devices
                        if (*this_).m_ShowHidden == ((FALSE) != 0) {
                            ClassIndex += 1;
                            break 'classbody;
                        }
                    }

                    loop {
                        'devbody: {
                            // Get a handle to all the devices in this class
                            let mut DeviceInfoData: SP_DEVINFO_DATA = core::mem::zeroed();
                            ZeroMemory!(
                                core::ptr::addr_of_mut!(DeviceInfoData) as *mut core::ffi::c_void,
                                core::mem::size_of::<SP_DEVINFO_DATA>(),
                            );
                            DeviceInfoData.cbSize =
                                core::mem::size_of::<SP_DEVINFO_DATA>() as DWORD;
                            bSuccess = SetupDiEnumDeviceInfo(
                                hDevInfo,
                                DeviceIndex as DWORD,
                                core::ptr::addr_of_mut!(DeviceInfoData),
                            );
                            if bSuccess == (FALSE as BOOL)
                                && GetLastError() == ERROR_NO_MORE_ITEMS
                            {
                                MoreItems = false;
                            }

                            if bSuccess != 0 {
                                MoreItems = true;

                                // Get the cached device node
                                DeviceNode_local = (*this_).GetDeviceNode(DeviceInfoData.DevInst);
                                if DeviceNode_local.is_null() {
                                    DeviceIndex += 1;
                                    break 'devbody;
                                }

                                // Check if this is a hidden device
                                if (*DeviceNode_local).IsHidden() {
                                    // Ignore this device if we aren't displaying hidden devices
                                    if (*this_).m_ShowHidden == ((FALSE) != 0) {
                                        DeviceIndex += 1;
                                        break 'devbody;
                                    }
                                }

                                // We have a device, we need to add the parent if it hasn't yet been added
                                if AddedParent == false {
                                    // Insert the new class under the root item
                                    hTreeItem = (*this_).InsertIntoTreeView(
                                        (*this_).m_hTreeRoot,
                                        core::ptr::addr_of_mut!((*ClassNode_local).__base0),
                                    );
                                    AddedParent = true;
                                }

                                // Add the device under the class item node
                                let _ = (*this_).InsertIntoTreeView(
                                    hTreeItem,
                                    core::ptr::addr_of_mut!((*DeviceNode_local).__base0),
                                );

                                // Expand the class if it has a problem device
                                if (*DeviceNode_local).HasProblem() {
                                    let _ = TreeView_Expand!(
                                        (*this_).m_hTreeView,
                                        hTreeItem,
                                        TVE_EXPAND,
                                    );
                                }
                            }

                            DeviceIndex += 1;
                        }
                        if !MoreItems {
                            break;
                        }
                    }

                    // If this class has devices, sort them alphabetically
                    if AddedParent == true {
                        let _ = TreeView_SortChildren!(
                            (*this_).m_hTreeView,
                            hTreeItem,
                            0,
                        );
                    }
                }

                ClassIndex += 1;
            }
            if !bClassSuccess {
                break;
            }
        }

        // Sort the classes alphabetically
        let _ = TreeView_SortChildren!(
            (*this_).m_hTreeView,
            (*this_).m_hTreeRoot,
            0,
        );

        // Expand the root item
        let _ = TreeView_Expand!(
            (*this_).m_hTreeView,
            (*this_).m_hTreeRoot,
            TVE_EXPAND,
        );

        // Pre-select the root item
        let _ = TreeView_SelectItem!((*this_).m_hTreeView, (*this_).m_hTreeRoot);

        return false;
    }
    pub unsafe fn ListResourcesByType(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut hMemoryTreeItem: HTREEITEM = core::ptr::null_mut();
        let mut hPortTreeItem: HTREEITEM = core::ptr::null_mut();
        let mut hDmaTreeItem: HTREEITEM = core::ptr::null_mut();
        let mut hIrqTreeItem: HTREEITEM = core::ptr::null_mut();

        let MemoryNode: *mut CResourceTypeNode = CResourceTypeNode__new_0(IDS_TYPE_MEMORY, &mut (*this_).m_ImageListData);
        hMemoryTreeItem = (*this_).InsertIntoTreeView((*this_).m_hTreeRoot,
                                             core::ptr::addr_of_mut!((*MemoryNode).__base0));

        let PortNode: *mut CResourceTypeNode = CResourceTypeNode__new_0(IDS_TYPE_PORT, &mut (*this_).m_ImageListData);
        hPortTreeItem = (*this_).InsertIntoTreeView((*this_).m_hTreeRoot,
                                           core::ptr::addr_of_mut!((*PortNode).__base0));

        let DmaNode: *mut CResourceTypeNode = CResourceTypeNode__new_0(IDS_TYPE_DMA, &mut (*this_).m_ImageListData);
        hDmaTreeItem = (*this_).InsertIntoTreeView((*this_).m_hTreeRoot,
                                          core::ptr::addr_of_mut!((*DmaNode).__base0));

        let IrqNode: *mut CResourceTypeNode = CResourceTypeNode__new_0(IDS_TYPE_IRQ, &mut (*this_).m_ImageListData);
        hIrqTreeItem = (*this_).InsertIntoTreeView((*this_).m_hTreeRoot,
                                          core::ptr::addr_of_mut!((*IrqNode).__base0));

        // Walk the device tree and add all the resources
        let _ = (*this_).RecurseResources((*(*this_).m_RootNode).GetDeviceInst(),
                               hMemoryTreeItem,
                               hPortTreeItem,
                               hDmaTreeItem,
                               hIrqTreeItem);

        // Sort the resource types alphabetically
        let _ = TreeView_SortChildren!((*this_).m_hTreeView,
                                    (*this_).m_hTreeRoot,
                                    0);

        // Expand the root item
        let _ = TreeView_Expand!((*this_).m_hTreeView,
                              (*this_).m_hTreeRoot,
                              TVE_EXPAND);

        return true;
    }
    pub unsafe fn RecurseResources(&mut self, ParentDevice: DEVINST, hMemoryTreeItem: HTREEITEM, hPortTreeItem: HTREEITEM, hDmaTreeItem: HTREEITEM, hIrqTreeItem: HTREEITEM) -> bool {
        let this_: *mut Self = self;
        let mut Device: DEVINST = 0;
        let mut bSuccess: bool;
        let mut Index: ULONG;

        // Check if the parent has any child devices
        if (*this_).GetChildDevice(ParentDevice, core::ptr::addr_of_mut!(Device)) == ((FALSE) != 0) {
            return true;
        }

        // Get the cached device node
        let mut DeviceNode_local: *mut CDeviceNode;
        DeviceNode_local = (*this_).GetDeviceNode(Device);
        if DeviceNode_local.is_null() {
            return false;
        }

        let pResourceList: PCM_RESOURCE_LIST = GetResourceList((*DeviceNode_local).__base0.GetDeviceId()) as PCM_RESOURCE_LIST;
        if !pResourceList.is_null() {

            Index = 0;
            while Index < (*pResourceList).List[0 as usize].PartialResourceList.Count {
                let Descriptor: PCM_PARTIAL_RESOURCE_DESCRIPTOR = core::ptr::addr_of_mut!((*pResourceList).List[0 as usize].PartialResourceList.PartialDescriptors)
                    .cast::<CM_PARTIAL_RESOURCE_DESCRIPTOR>()
                    .add(Index as usize);

                if ((*Descriptor).Type) as u32 == (CmResourceTypeInterrupt as ViewType) {
                    let resNode: *mut CResourceNode = CResourceNode__new_0(DeviceNode_local, Descriptor, core::ptr::addr_of_mut!((*this_).m_ImageListData));
                    (*this_).InsertIntoTreeView(hIrqTreeItem, core::ptr::addr_of_mut!((*resNode).__base0));
                }
                else if ((*Descriptor).Type) as u32 == (CmResourceTypePort as ViewType) {
                    let resNode: *mut CResourceNode = CResourceNode__new_0(DeviceNode_local, Descriptor, core::ptr::addr_of_mut!((*this_).m_ImageListData));
                    (*this_).InsertIntoTreeView(hPortTreeItem, core::ptr::addr_of_mut!((*resNode).__base0));
                }
                else if ((*Descriptor).Type) as u32 == (CmResourceTypeMemory as ViewType) {
                    let resNode: *mut CResourceNode = CResourceNode__new_0(DeviceNode_local, Descriptor, core::ptr::addr_of_mut!((*this_).m_ImageListData));
                    (*this_).InsertIntoTreeView(hMemoryTreeItem, core::ptr::addr_of_mut!((*resNode).__base0));
                }
                else if ((*Descriptor).Type) as u32 == (CmResourceTypeDma as ViewType) {
                    let resNode: *mut CResourceNode = CResourceNode__new_0(DeviceNode_local, Descriptor, core::ptr::addr_of_mut!((*this_).m_ImageListData));
                    (*this_).InsertIntoTreeView(hDmaTreeItem, core::ptr::addr_of_mut!((*resNode).__base0));
                }
                Index += 1;
            }

            HeapFree(GetProcessHeap(), 0, pResourceList.cast());
        }

        (*this_).RecurseResources(Device, hMemoryTreeItem, hPortTreeItem, hDmaTreeItem, hIrqTreeItem);

        // Check for siblings
        loop {
            // Check if the parent device has anything at the same level
            bSuccess = (*this_).GetSiblingDevice(Device, core::ptr::addr_of_mut!(Device));
            if bSuccess == ((FALSE) != 0) {
                break;
            }

            DeviceNode_local = (*this_).GetDeviceNode(Device);
            if DeviceNode_local.is_null() {
                continue;
            }

            let pResourceList: PCM_RESOURCE_LIST = GetResourceList((*DeviceNode_local).__base0.GetDeviceId()) as PCM_RESOURCE_LIST;
            if !pResourceList.is_null() {
                Index = 0;
                while Index < (*pResourceList).List[0 as usize].PartialResourceList.Count {
                    let Descriptor: PCM_PARTIAL_RESOURCE_DESCRIPTOR = core::ptr::addr_of_mut!((*pResourceList).List[0 as usize].PartialResourceList.PartialDescriptors)
                        .cast::<CM_PARTIAL_RESOURCE_DESCRIPTOR>()
                        .add(Index as usize);

                    if ((*Descriptor).Type) as u32 == (CmResourceTypeInterrupt as ViewType) {
                        let resNode: *mut CResourceNode = CResourceNode__new_0(DeviceNode_local, Descriptor, core::ptr::addr_of_mut!((*this_).m_ImageListData));
                        (*this_).InsertIntoTreeView(hIrqTreeItem, core::ptr::addr_of_mut!((*resNode).__base0));
                    }
                    else if ((*Descriptor).Type) as u32 == (CmResourceTypePort as ViewType) {
                        let resNode: *mut CResourceNode = CResourceNode__new_0(DeviceNode_local, Descriptor, core::ptr::addr_of_mut!((*this_).m_ImageListData));
                        (*this_).InsertIntoTreeView(hPortTreeItem, core::ptr::addr_of_mut!((*resNode).__base0));
                    }
                    else if ((*Descriptor).Type) as u32 == (CmResourceTypeMemory as ViewType) {
                        let resNode: *mut CResourceNode = CResourceNode__new_0(DeviceNode_local, Descriptor, core::ptr::addr_of_mut!((*this_).m_ImageListData));
                        (*this_).InsertIntoTreeView(hMemoryTreeItem, core::ptr::addr_of_mut!((*resNode).__base0));
                    }
                    else if ((*Descriptor).Type) as u32 == (CmResourceTypeDma as ViewType) {
                        let resNode: *mut CResourceNode = CResourceNode__new_0(DeviceNode_local, Descriptor, core::ptr::addr_of_mut!((*this_).m_ImageListData));
                        (*this_).InsertIntoTreeView(hDmaTreeItem, core::ptr::addr_of_mut!((*resNode).__base0));
                    }
                    Index += 1;
                }

                HeapFree(GetProcessHeap(), 0, pResourceList.cast());
            }

            (*this_).RecurseResources(Device, hMemoryTreeItem, hPortTreeItem, hDmaTreeItem, hIrqTreeItem);
        }

        let _ = TreeView_SortChildren!((*this_).m_hTreeView,
                                    hMemoryTreeItem,
                                    0);

        let _ = TreeView_SortChildren!((*this_).m_hTreeView,
                                    hPortTreeItem,
                                    0);

        let _ = TreeView_SortChildren!((*this_).m_hTreeView,
                                    hIrqTreeItem,
                                    0);

        let _ = TreeView_SortChildren!((*this_).m_hTreeView,
                                    hDmaTreeItem,
                                    0);

        return true;
    }
    pub unsafe fn GetNextClass(&mut self, ClassIndex: ULONG, ClassGuid: LPGUID, hDevInfo: *mut HDEVINFO) -> bool {
        let this_: *mut Self = self;
        let mut cr: CONFIGRET;

        // Get the next class in the list
        cr = CM_Enumerate_Classes(ClassIndex,
                                  ClassGuid,
                                  0);
        if cr != CR_SUCCESS {
            return false;
        }

        // We only want the devices for this class
        *hDevInfo = SetupDiGetClassDevsW(ClassGuid,
                                         core::ptr::null_mut(),
                                         core::ptr::null_mut(),
                                         DIGCF_PRESENT);

        return hDevInfo != (INVALID_HANDLE_VALUE).cast();
    }
    pub unsafe fn RecurseChildDevices(&mut self, ParentDevice: DEVINST, hParentTreeItem: HTREEITEM) -> bool {
        let this_: *mut Self = self;
        let mut hDevItem: HTREEITEM = core::ptr::null_mut();
        let mut Device: DEVINST = core::mem::zeroed();
        let mut HasProblem: bool = false;
        let mut bSuccess: bool;

        // Check if the parent has any child devices
        if (*this_).GetChildDevice(ParentDevice, core::ptr::addr_of_mut!(Device)) as i32 == (FALSE as i32) {
            return true;
        }

        // Get the cached device node
        let mut DeviceNode_local: *mut CDeviceNode;
        DeviceNode_local = (*this_).GetDeviceNode(Device);
        if DeviceNode_local.is_null() {
            return false;
        }

        // Don't show hidden devices if not requested
        if ((*this_).m_ShowHidden as i32 == (TRUE as i32)) || (!((*DeviceNode_local).IsHidden())) {
            // Add this device to the tree under its parent
            hDevItem = (*this_).InsertIntoTreeView(
                hParentTreeItem,
                core::ptr::addr_of_mut!((*DeviceNode_local).__base0),
            );
            if !hDevItem.is_null() {
                // Check if this child has any children itself
                if !(*this_).RecurseChildDevices(Device, hDevItem) {
                    HasProblem = true;
                }
            }

            if (*DeviceNode_local).HasProblem() {
                HasProblem = true;
            }
        }

        // Check for siblings
        loop {
            // Check if the parent device has anything at the same level
            bSuccess = (*this_).GetSiblingDevice(Device, core::ptr::addr_of_mut!(Device));
            if bSuccess as i32 == (FALSE as i32) {
                break;
            }

            DeviceNode_local = (*this_).GetDeviceNode(Device);
            if DeviceNode_local.is_null() {
                continue;
            }

            // Don't show hidden devices if not requested
            if ((*this_).m_ShowHidden as i32 == (TRUE as i32)) || (!((*DeviceNode_local).IsHidden())) {
                if (*DeviceNode_local).HasProblem() {
                    HasProblem = true;
                }

                // Add this device to the tree under its parent
                hDevItem = (*this_).InsertIntoTreeView(
                    hParentTreeItem,
                    core::ptr::addr_of_mut!((*DeviceNode_local).__base0),
                );
                if !hDevItem.is_null() {
                    // Check if this child has any children itself
                    if !(*this_).RecurseChildDevices(Device, hDevItem) {
                        HasProblem = true;
                    }
                }
            }
        }

        let _ = TreeView_SortChildren!(
            (*this_).m_hTreeView,
            hParentTreeItem,
            0,
        );

        // Expand the class if it has a problem device
        if HasProblem == true {
            let _ = TreeView_Expand!(
                (*this_).m_hTreeView,
                hParentTreeItem,
                TVE_EXPAND,
            );
        }

        // If there was a problem, expand the ancestors
        if HasProblem {
            return false;
        }

        return true;
    }
    pub unsafe fn EnableSelectedDevice(&mut self, Enable: bool, NeedsReboot: &mut bool) -> bool {
        let this_: *mut Self = self;
        // dynamic_cast: null unless the selection IS a device (a class or root row is not).
        let Node: *mut CDeviceNode = CDeviceNode__dynamic_cast((*this_).GetSelectedNode());
        if Node.is_null() {
            return false;
        }

        if Enable == false {
            let mut str = CStringW::new();
            if str.LoadStringFrom((g_hThisInstance).cast(), IDS_CONFIRM_DISABLE) != 0 {
                if MessageBoxW(
                    (*this_).m_hMainWnd,
                    str.GetString(),
                    (*Node).__base0.GetDisplayName(),
                    MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
                ) != (IDYES as i32)
                {
                    return false;
                }
            }
        }

        return (*Node).EnableDevice(Enable, NeedsReboot);
    }
    pub unsafe fn UpdateSelectedDevice(&mut self, NeedsReboot: &mut bool) -> bool {
        let this_: *mut Self = self;
        // dynamic_cast: null unless the selection IS a device (a class or root row is not).
        let Node: *mut CDeviceNode = CDeviceNode__dynamic_cast((*this_).GetSelectedNode());
        if Node.is_null() {
            return false;
        }

        let mut dwReboot: DWORD = 0;
        if InstallDevInst((*this_).m_hMainWnd, (*Node).__base0.GetDeviceId(), (TRUE) as BOOL, core::ptr::addr_of_mut!(dwReboot)) != 0 {
            *NeedsReboot = false;
            return true;
        }

        return false;
    }
    pub unsafe fn UninstallSelectedDevice(&mut self) -> bool {
        let this_: *mut Self = self;
        // dynamic_cast: null unless the selection IS a device (a class or root row is not).
        let Node: *mut CDeviceNode = CDeviceNode__dynamic_cast((*this_).GetSelectedNode());
        if Node.is_null() {
            return false;
        }

        let mut str = CStringW::new();
        if str.LoadStringFrom((g_hThisInstance).cast(), IDS_CONFIRM_UNINSTALL) != 0 {
            if MessageBoxW(
                (*this_).m_hMainWnd,
                str.GetString(),
                (*Node).__base0.GetDisplayName(),
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            ) != (IDYES as i32)
            {
                return false;
            }
        }

        (*Node).UninstallDevice()
    }
    pub unsafe fn RunAddHardwareWizard(&mut self) -> bool {
        let this_: *mut Self = self;
        let mut pAddHardwareWizard: PADDHARDWAREWIZARD;
        let mut hModule: HMODULE;

        hModule = LoadLibraryW(CPP_COM_WSTR_B48D702D18F0.as_ptr());
        if hModule.is_null() {
            return false;
        }

        pAddHardwareWizard = core::mem::transmute::<_, PADDHARDWAREWIZARD>(
            GetProcAddress(hModule, b"AddHardwareWizard\0".as_ptr() as *const i8),
        );
        if (pAddHardwareWizard).map_or(0, |f| f as usize) as usize == 0 {
            FreeLibrary(hModule);
            return false;
        }

        (pAddHardwareWizard.unwrap_unchecked())((*this_).m_hMainWnd, core::ptr::null_mut());

        FreeLibrary(hModule);
        return true;
    }
    pub unsafe fn GetChildDevice(&mut self, ParentDevInst: DEVINST, DevInst: PDEVINST) -> bool {
        let this_: *mut Self = self;
        let mut cr: CONFIGRET;
        cr = CM_Get_Child(DevInst, ParentDevInst, 0);
        return cr == CR_SUCCESS;
    }
    pub unsafe fn GetSiblingDevice(&mut self, PrevDevice: DEVINST, DevInst: PDEVINST) -> bool {
        let this_: *mut Self = self;
        let mut cr: CONFIGRET;
        cr = CM_Get_Sibling(DevInst, PrevDevice, 0);
        return cr == CR_SUCCESS;
    }
    pub unsafe fn InsertIntoTreeView(&mut self, hParent: HTREEITEM, Node: *mut CNode) -> HTREEITEM {
        let this_: *mut Self = self;
        let mut lpLabel: LPWSTR;
        lpLabel = (*Node).GetDisplayName();

        let mut tvi: TV_ITEMW = core::mem::zeroed();
        let mut tvins: TV_INSERTSTRUCT = core::mem::zeroed();
        ZeroMemory!(core::ptr::addr_of_mut!(tvi) as *mut core::ffi::c_void, core::mem::size_of::<TV_ITEMW>());
        ZeroMemory!(core::ptr::addr_of_mut!(tvins) as *mut core::ffi::c_void, core::mem::size_of::<TV_INSERTSTRUCT>());

        tvi.mask = TVIF_TEXT | TVIF_PARAM | TVIF_IMAGE | TVIF_SELECTEDIMAGE;
        tvi.pszText = lpLabel;
        tvi.cchTextMax = wcslen(lpLabel) as i32;
        tvi.lParam = Node as LPARAM;
        tvi.iImage = (*Node).GetClassImage();
        tvi.iSelectedImage = (*Node).GetClassImage();

        // try to cast it to a device node. This will only succeed if it's the correct type
        // (`DeviceNode_local`: a local named `DeviceNode` would be the NodeType constant.)
        let DeviceNode_local: *mut CDeviceNode = CDeviceNode__dynamic_cast(Node);
        if !DeviceNode_local.is_null() && (*DeviceNode_local).GetOverlayImage() != 0 {
            tvi.mask |= TVIF_STATE;
            tvi.stateMask = TVIS_OVERLAYMASK;
            tvi.state = INDEXTOOVERLAYMASK!((*DeviceNode_local).GetOverlayImage()) as UINT;
        }

        tvins.__bindgen_anon_1.item = tvi;
        tvins.hParent = hParent;

        TreeView_InsertItem!((*this_).m_hTreeView, core::ptr::addr_of_mut!(tvins))
    }
    pub unsafe fn BuildActionMenuForNode(&mut self, OwnerMenu: HMENU, Node: *mut CNode, MainMenu: bool) {
        let this_: *mut Self = self;
        // Create a separator structure
        let mut MenuSeparator: MENUITEMINFOW = core::mem::zeroed();
        MenuSeparator.cbSize = core::mem::size_of::<MENUITEMINFOW>() as UINT;
        MenuSeparator.fType = MFT_SEPARATOR;

        // Setup the
        let mut MenuItemInfo: MENUITEMINFOW = core::mem::zeroed();
        MenuItemInfo.cbSize = core::mem::size_of::<MENUITEMINFOW>() as UINT;
        MenuItemInfo.fMask = MIIM_ID | MIIM_STRING | MIIM_DATA | MIIM_SUBMENU;
        MenuItemInfo.fType = MFT_STRING;

        let mut String = CStringW::new();
        let mut i: i32 = 0;

        // Device nodes have extra data
        if (*Node).GetNodeType() == DeviceNode
        {
            let pDeviceNode: *mut CDeviceNode = CDeviceNode__dynamic_cast(Node);

            if (*pDeviceNode).CanUpdate()
            {
                String.LoadStringFrom((g_hThisInstance).cast(), IDS_MENU_UPDATE);
                MenuItemInfo.wID = IDM_UPDATE_DRV;
                MenuItemInfo.dwTypeData = String.GetBuffer(0);
                InsertMenuItemW(OwnerMenu, i as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(MenuItemInfo));
                i += 1;
            }

            if (*pDeviceNode).IsDisabled()
            {
                String.LoadStringFrom((g_hThisInstance).cast(), IDS_MENU_ENABLE);
                MenuItemInfo.wID = IDM_ENABLE_DRV;
                MenuItemInfo.dwTypeData = String.GetBuffer(0);
                InsertMenuItemW(OwnerMenu, i as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(MenuItemInfo));
                i += 1;
            }

            if (*pDeviceNode).CanDisable() && !(*pDeviceNode).IsDisabled()
            {
                String.LoadStringFrom((g_hThisInstance).cast(), IDS_MENU_DISABLE);
                MenuItemInfo.wID = IDM_DISABLE_DRV;
                MenuItemInfo.dwTypeData = String.GetBuffer(0);
                InsertMenuItemW(OwnerMenu, i as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(MenuItemInfo));
                i += 1;
            }

            if (*pDeviceNode).CanUninstall()
            {
                String.LoadStringFrom((g_hThisInstance).cast(), IDS_MENU_UNINSTALL);
                MenuItemInfo.wID = IDM_UNINSTALL_DRV;
                MenuItemInfo.dwTypeData = String.GetBuffer(0);
                InsertMenuItemW(OwnerMenu, i as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(MenuItemInfo));
                i += 1;
            }

            InsertMenuItemW(OwnerMenu, i as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(MenuSeparator));
            i += 1;
        }

        // All nodes have the scan option
        String.LoadStringFrom((g_hThisInstance).cast(), IDS_MENU_SCAN);
        MenuItemInfo.wID = IDM_SCAN_HARDWARE;
        MenuItemInfo.dwTypeData = String.GetBuffer(0);
        InsertMenuItemW(OwnerMenu, i as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(MenuItemInfo));
        i += 1;

        if ((*Node).GetNodeType() == RootNode) || (MainMenu == true)
        {
            String.LoadStringFrom((g_hThisInstance).cast(), IDS_MENU_ADD);
            MenuItemInfo.wID = IDM_ADD_HARDWARE;
            MenuItemInfo.dwTypeData = String.GetBuffer(0);
            InsertMenuItemW(OwnerMenu, i as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(MenuItemInfo));
            i += 1;
        }

        if (*Node).HasProperties()
        {
            InsertMenuItemW(OwnerMenu, i as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(MenuSeparator));
            i += 1;

            String.LoadStringFrom((g_hThisInstance).cast(), IDS_MENU_PROPERTIES);
            MenuItemInfo.wID = IDM_PROPERTIES;
            MenuItemInfo.dwTypeData = String.GetBuffer(0);
            InsertMenuItemW(OwnerMenu, i as UINT, (TRUE) as BOOL, core::ptr::addr_of_mut!(MenuItemInfo));
            i += 1;

            SetMenuDefaultItem(OwnerMenu, IDC_PROPERTIES, FALSE);
        }
    }
    pub unsafe fn RecurseFindDevice(&mut self, hParentItem: HTREEITEM, Node: *mut CNode) -> HTREEITEM {
        let this_: *mut Self = self;
        let mut FoundItem: HTREEITEM;
        let mut hItem: HTREEITEM;
        let mut tvItem: TVITEMW = core::mem::zeroed();
        let mut FoundNode: *mut CNode;

        // Check if this node has any children
        hItem = TreeView_GetChild!((*this_).m_hTreeView, hParentItem);
        if hItem.is_null() {
            return core::ptr::null_mut();
        }

        // The lParam contains the node pointer data
        tvItem.hItem = hItem;
        tvItem.mask = TVIF_PARAM;
        if TreeView_GetItem!((*this_).m_hTreeView, core::ptr::addr_of_mut!(tvItem)) != 0
            && tvItem.lParam != 0
        {
            // check for a matching node
            FoundNode = tvItem.lParam as *mut CNode;
            if ((*FoundNode).GetNodeType() == (*Node).GetNodeType())
                && (IsEqualGUID!(&*(*FoundNode).GetClassGuid(), &*(*Node).GetClassGuid()) != false)
            {
                // check if this is a class node, or a device with matching ID's
                if ((*FoundNode).GetNodeType() == ClassNode)
                    || (wcscmp((*FoundNode).GetDeviceId(), (*Node).GetDeviceId()) == 0)
                {
                    return hItem;
                }
            }
        }

        // This node may have its own children
        FoundItem = (*this_).RecurseFindDevice(hItem, Node);
        if !FoundItem.is_null() {
            return FoundItem;
        }

        // Loop all the siblings
        loop {
            // Get the next item at this level
            hItem = TreeView_GetNextSibling!((*this_).m_hTreeView, hItem);
            if hItem.is_null() {
                break;
            }

            // The lParam contains the node pointer data
            tvItem.hItem = hItem;
            tvItem.mask = TVIF_PARAM;
            if TreeView_GetItem!((*this_).m_hTreeView, core::ptr::addr_of_mut!(tvItem)) != 0 {
                // check for a matching class
                FoundNode = tvItem.lParam as *mut CNode;
                if ((*FoundNode).GetNodeType() == (*Node).GetNodeType())
                    && (IsEqualGUID!(&*(*FoundNode).GetClassGuid(), &*(*Node).GetClassGuid()) != false)
                {
                    // check if this is a class node, or a device with matching ID's
                    if ((*FoundNode).GetNodeType() == ClassNode)
                        || (wcscmp((*FoundNode).GetDeviceId(), (*Node).GetDeviceId()) == 0)
                    {
                        return hItem;
                    }
                }
            }

            // This node may have its own children
            FoundItem = (*this_).RecurseFindDevice(hItem, Node);
            if !FoundItem.is_null() {
                return FoundItem;
            }
        }

        return hItem;
    }
    pub unsafe fn SelectNode(&mut self, Node: *mut CNode) {
        let this_: *mut Self = self;
        let mut hRoot: HTREEITEM;
        let mut hItem: HTREEITEM;

        // Check if there are any items in the tree
        hRoot = TreeView_GetRoot!((*this_).m_hTreeView);
        if hRoot.is_null() {
            return;
        }

        // If we don't want to set select a node, just select root
        if Node.is_null() || (*Node).GetNodeType() == RootNode {
            TreeView_SelectItem!((*this_).m_hTreeView, hRoot);
            return;
        }

        // Scan the tree looking for the node we want
        hItem = (*this_).RecurseFindDevice(hRoot, Node);
        if !hItem.is_null() {
            TreeView_SelectItem!((*this_).m_hTreeView, hItem);
        } else {
            TreeView_SelectItem!((*this_).m_hTreeView, hRoot);
        }
    }
    pub unsafe fn EmptyDeviceView(&mut self) {
        let this_: *mut Self = self;
        let _ = TreeView_DeleteAllItems!((*this_).m_hTreeView);
    }
    pub unsafe fn GetNode(&mut self, TvItem: LPTVITEMW) -> *mut CNode {
        let this_: *mut Self = self;
        (*TvItem).mask = TVIF_PARAM;
        if TreeView_GetItem!((*this_).m_hTreeView, TvItem) != 0 {
            return (*TvItem).lParam as *mut CNode;
        }
        return core::ptr::null_mut();
    }
    pub unsafe fn GetClassNode(&mut self, ClassGuid: LPGUID) -> *mut CClassNode {
        let this_: *mut Self = self;
        let mut Pos_local: POSITION;
        let mut Node: *mut CClassNode = core::ptr::null_mut();

        Pos_local = (*this_).m_ClassNodeList.GetHeadPosition();
        if Pos_local == core::ptr::null_mut() {
            return core::ptr::null_mut();
        }

        loop {
            Node = *(*this_).m_ClassNodeList.GetNext(&mut Pos_local);
            if IsEqualGUID!(&*(*Node).__base0.GetClassGuid(), &*ClassGuid) != false {
                ATLASSERT!((*Node).GetNodeType() == ClassNode);
                break;
            }

            Node = core::ptr::null_mut();

            if !(Pos_local != core::ptr::null_mut()) {
                break;
            }
        }

        Node
    }
    pub unsafe fn GetDeviceNode(&mut self, Device: DEVINST) -> *mut CDeviceNode {
        let this_: *mut Self = self;
        let mut Pos_local: POSITION;
        let mut Node: *mut CDeviceNode = core::ptr::null_mut();

        Pos_local = (*this_).m_DeviceNodeList.GetHeadPosition();
        if Pos_local.is_null() {
            return core::ptr::null_mut();
        }

        loop {
            Node = *(*this_).m_DeviceNodeList.GetNext(&mut Pos_local);
            if (*Node).GetDeviceInst() == Device {
                ATLASSERT!((*Node).__base0.GetNodeType() == DeviceNode);
                break;
            }

            Node = core::ptr::null_mut();

            if Pos_local.is_null() {
                break;
            }
        }

        return Node;
    }
    pub unsafe fn EmptyLists(&mut self) {
        let this_: *mut Self = self;
        let mut Node: *mut CNode;

        while !(*this_).m_ClassNodeList.IsEmpty() {
            // The list was just seen non-empty: ATL's RemoveTail asserts, this cannot be None.
            Node = match (*this_).m_ClassNodeList.RemoveTail() { Some(n) => core::ptr::addr_of_mut!((*n).__base0), None => break };
            CNode__delete(Node);
        }

        while !(*this_).m_DeviceNodeList.IsEmpty() {
            // The list was just seen non-empty: ATL's RemoveTail asserts, this cannot be None.
            Node = match (*this_).m_DeviceNodeList.RemoveTail() { Some(n) => core::ptr::addr_of_mut!((*n).__base0), None => break };
            CNode__delete(Node);
        }
    }
    pub unsafe extern "system" fn RefreshThread(Param: *mut core::ffi::c_void) -> u32 {
        let ThreadData: *mut RefreshThreadData = Param as *mut RefreshThreadData;
        let This: *mut CDeviceView = (*ThreadData).This;

        // Get a copy of the currently selected node
        let mut LastSelectedNode: *mut CNode = (*This).GetSelectedNode();
        if LastSelectedNode.is_null() || ((*LastSelectedNode).GetNodeType() == RootNode) {
            // C++'s implicit copy constructors (cppapp renders them as `__new_copy`).
            LastSelectedNode = core::ptr::addr_of_mut!((*CRootNode__new_copy(&*(*This).m_RootNode)).__base0) as *mut CNode;
        } else if (*LastSelectedNode).GetNodeType() == ClassNode {
            LastSelectedNode = core::ptr::addr_of_mut!((*CClassNode__new_copy(&*CClassNode__dynamic_cast(LastSelectedNode))).__base0) as *mut CNode;
        } else if (*LastSelectedNode).GetNodeType() == DeviceNode {
            LastSelectedNode = core::ptr::addr_of_mut!((*CDeviceNode__new_1(&*CDeviceNode__dynamic_cast(LastSelectedNode))).__base0) as *mut CNode;
        }

        // Empty the treeview
        (*This).EmptyDeviceView();

        // Refresh the devices only if requested
        if (*ThreadData).ScanForChanges != 0 {
            (*This).RefreshDeviceList();
        }

        // Re-add the root node to the tree
        if (*This).AddRootDevice() == false {
            PostMessageW((*This).m_hMainWnd, WM_REFRESH_COMPLETE, 0, 0);
            RefreshThreadData__delete(ThreadData);
            return 0;
        }

        // display the type of view the user wants
        match (*This).m_ViewType {
            ViewType_DevicesByType => {
                let _ = (*This).ListDevicesByType();
            }
            ViewType_DevicesByConnection => {
                let _ = (*This).ListDevicesByConnection();
            }
            ViewType_ResourcesByType => {
                let _ = (*This).ListResourcesByType();
            }
            ViewType_ResourcesByConnection => {}
            _ => {} // the C switch has no default
        }

        (*This).SelectNode(LastSelectedNode);

        PostMessageW((*This).m_hMainWnd, WM_REFRESH_COMPLETE, 0, 0);
        RefreshThreadData__delete(ThreadData);

        0
    }
}

impl RefreshThreadData {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;}
}
