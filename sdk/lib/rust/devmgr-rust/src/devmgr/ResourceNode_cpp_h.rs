use crate::prelude::*;
// Deterministic UTF-16 literals from the selected C++ helper closure.
pub static CPP_COM_WSTR_0D5EC37EB7EA: [WCHAR; 4] = [0x0050, 0x0043, 0x0049, 0x0000];
pub static CPP_COM_WSTR_433BE8EF9FBE: [WCHAR; 4] = [0x0049, 0x0053, 0x0041, 0x0000];
pub static CPP_COM_WSTR_68A03A4BD03F: [WCHAR; 19] = [0x005B, 0x0025, 0x0030, 0x0038, 0x006C, 0x0078, 0x0020, 0x002D, 0x0020, 0x0025, 0x0030, 0x0038, 0x006C, 0x0078, 0x005D, 0x0020, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_6A4D4135E498: [WCHAR; 9] = [0x0025, 0x0030, 0x0038, 0x006C, 0x0064, 0x0020, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_9A8160E3E972: [WCHAR; 23] = [0x005B, 0x0025, 0x0030, 0x0038, 0x0049, 0x0036, 0x0034, 0x0078, 0x0020, 0x002D, 0x0020, 0x0025, 0x0030, 0x0038, 0x0049, 0x0036, 0x0034, 0x0078, 0x005D, 0x0020, 0x0025, 0x0073, 0x0000];
pub static CPP_COM_WSTR_BCB974B772F2: [WCHAR; 20] = [0x0028, 0x0025, 0x0073, 0x0029, 0x0020, 0x0030, 0x0078, 0x0025, 0x0030, 0x0038, 0x0078, 0x0020, 0x0028, 0x0025, 0x0064, 0x0029, 0x0020, 0x0025, 0x0073, 0x0000];

use core::ffi::c_void;



impl CResourceNode {
    pub unsafe fn __ctor_0(&mut self, Node: *mut CDeviceNode, Descriptor: PCM_PARTIAL_RESOURCE_DESCRIPTOR, ImageListData: PSP_CLASSIMAGELIST_DATA) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0(ResourceNode, ImageListData);
        (*this_).__init_vtables();
        {
            let mut szDetail: [WCHAR; 200] = [0; 200];
            let mut szDescription: [WCHAR; 100] = [0; 100];
            let mut ulLength: ULONG;

            (*this_).__base0.m_DeviceId = (*Node).__base0.GetDeviceId();
            (*this_).__base0.m_ClassImage = (*Node).__base0.GetClassImage();

            ulLength = core::mem::size_of::<[WCHAR; 100]>() as ULONG;
            CM_Get_DevNode_Registry_PropertyW((*Node).GetDeviceInst(),
                                              CM_DRP_DEVICEDESC,
                                              core::ptr::null_mut(),
                                              (szDescription.as_mut_ptr()).cast(),
                                              core::ptr::addr_of_mut!(ulLength),
                                              0);

            if (*Descriptor).Type == (CmResourceTypeInterrupt as u8)
            {
                /* Level overlaps the message count of a raw MSI descriptor, and
                   message interrupts are latched but belong to PCI devices */
                wsprintf(szDetail.as_mut_ptr(), CPP_COM_WSTR_BCB974B772F2.as_ptr(),
                         ((((*Descriptor).Flags as ULONG & (CM_RESOURCE_INTERRUPT_LATCHED | CM_RESOURCE_INTERRUPT_MESSAGE) as ULONG) ==
                          (CM_RESOURCE_INTERRUPT_LATCHED as ULONG)) as bool)
                             .then(|| 0).map_or(CPP_COM_WSTR_0D5EC37EB7EA.as_ptr(), |_| CPP_COM_WSTR_433BE8EF9FBE.as_ptr()),
                         (*Descriptor).u.Interrupt.Vector, (*Descriptor).u.Interrupt.Vector,
                         szDescription.as_ptr());
                StringCchCopyW((*this_).__base0.m_DisplayName.as_mut_ptr(), (MAX_PATH) as _, szDetail.as_ptr());
            }
            else if (*Descriptor).Type == (CmResourceTypePort as u8)
            {
                wsprintf(szDetail.as_mut_ptr(), CPP_COM_WSTR_68A03A4BD03F.as_ptr(),
                         (*Descriptor).u.Port.Start.__bindgen_anon_1.LowPart, (*Descriptor).u.Port.Start.__bindgen_anon_1.LowPart + (*Descriptor).u.Port.Length - 1,
                         szDescription.as_ptr());
                StringCchCopyW((*this_).__base0.m_DisplayName.as_mut_ptr(), (MAX_PATH) as _, szDetail.as_ptr());
            }
            else if (*Descriptor).Type == (CmResourceTypeMemory as u8)
            {
                wsprintf(szDetail.as_mut_ptr(), CPP_COM_WSTR_9A8160E3E972.as_ptr(),
                         (*Descriptor).u.Memory.Start.QuadPart, (*Descriptor).u.Memory.Start.QuadPart + ((*Descriptor).u.Memory.Length) as i64 - 1,
                         szDescription.as_ptr());
                StringCchCopyW((*this_).__base0.m_DisplayName.as_mut_ptr(), (MAX_PATH) as _, szDetail.as_ptr());
            }
            else if (*Descriptor).Type == (CmResourceTypeDma as u8)
            {
                wsprintf(szDetail.as_mut_ptr(), CPP_COM_WSTR_6A4D4135E498.as_ptr(), (*Descriptor).u.Dma.Channel, szDescription.as_ptr());
                StringCchCopyW((*this_).__base0.m_DisplayName.as_mut_ptr(), (MAX_PATH) as _, szDetail.as_ptr());
            }
        }
    }
    pub unsafe fn SetupNode__body(&mut self) -> bool {
        let this_: *mut Self = self;
        let _ = this_;
        return true;
    }
}
