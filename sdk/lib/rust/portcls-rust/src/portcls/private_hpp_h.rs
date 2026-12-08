use crate::prelude::*;
use core::ffi::c_void;















































































impl CUnknownImpl_IUnregisterPhysicalConnection {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            return Ref;
        }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IUnregisterPhysicalConnection__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IDmaChannelInit {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IDmaChannelInit__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IDrmPort2 {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;
        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IDrmPort2__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortFilterTopology {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref) as *mut LONG)) as ULONG;
        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let mut Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            if Ref == 0
            {
                CUnknownImpl_IPortFilterTopology__delete(this_);
                return 0;
            }
            return Ref;
        }
}

impl CUnknownImpl_IPortFilterDMus {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref))) as ULONG;
        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IPortFilterDMus__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortFilterWaveCyclic {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref))) as ULONG;
        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IPortFilterWaveCyclic__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortFilterWavePci {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref))) as ULONG;

            return Ref;
        }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            if Ref == 0
            {
                CUnknownImpl_IPortFilterWavePci__delete(this_);
                return 0;
            }
            return Ref;
        }
}

impl CUnknownImpl_IPortFilterWaveRT {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            return Ref;
        }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            if Ref == 0 {
                CUnknownImpl_IPortFilterWaveRT__delete(this_);
                return 0;
            }
            return Ref;
        }
}

impl CUnknownImpl_IInterruptSync {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref))) as ULONG;

            return Ref;
        }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = (InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref))) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IInterruptSync__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IIrpQueue {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            return Ref;
        }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref) as *mut LONG) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IIrpQueue__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref_: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref))) as ULONG;
        return Ref_;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IMiniportDMus_IMusicTechnology_IPowerNotify__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IMXF {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IMXF__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortPinDMus {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = (InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref))) as ULONG;

            if Ref == 0 {
                CUnknownImpl_IPortPinDMus__delete(this_);
                return 0;
            }
            return Ref;
        }
}

impl CUnknownImpl_IPortPinWaveCyclic_IServiceSink {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let mut Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            if Ref == 0
            {
                CUnknownImpl_IPortPinWaveCyclic_IServiceSink__delete(this_);
                return 0;
            }
            return Ref;
        }
}

impl CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            if Ref == 0
            {
                CUnknownImpl_IPortPinWavePci_IServiceSink_IPortWavePciStream__delete(this_);
                return 0;
            }
            return Ref;
        }
}

impl CUnknownImpl_IPortPinWaveRT {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            return Ref;
        }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IPortPinWaveRT__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortDMus_ISubdevice {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            return Ref;
        }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref) as *mut LONG) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IPortDMus_ISubdevice__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortTopology_ISubdevice_IPortEvents {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IPortTopology_ISubdevice_IPortEvents__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref))) as ULONG;
        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            if !(Ref != 0) {
                CUnknownImpl_IPortWaveCyclic_IPortEvents_ISubdevice__delete(this_);
                return 0;
            }
            return Ref;
        }
}

impl CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IPortWavePci_IPortEvents_ISubdevice_IServiceSink__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref) as *mut LONG) as ULONG;
        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IPortWaveRT_IPortEvents_ISubdevice__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortWaveRTStreamInit {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = (InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref))) as ULONG;
        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            if Ref == 0
            {
                CUnknownImpl_IPortWaveRTStreamInit__delete(this_);
                return 0;
            }
            return Ref;
        }
}

impl CUnknownImpl_IRegistryKey {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
            let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

            if Ref == 0 {
                CUnknownImpl_IRegistryKey__delete(this_);
                return 0;
            }
            return Ref;
        }
}

impl CUnknownImpl_IServiceGroup {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IServiceGroup__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IUnregisterSubdevice {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IUnregisterSubdevice__delete(this_);
            return 0;
        }
        return Ref;
    }
}

impl CUnknownImpl_IPortClsVersion {
    pub unsafe fn __ctor_0(&mut self) {
        let this_: *mut Self = self;
        (*this_).__init_vtables();
        (*this_).m_Ref = 0;
        {
        }
    }
    pub unsafe fn AddRef(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let Ref: ULONG = InterlockedIncrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;
        return Ref;
    }
    pub unsafe fn Release(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let mut Ref: ULONG = InterlockedDecrement(core::ptr::addr_of_mut!((*this_).m_Ref)) as ULONG;

        if Ref == 0 {
            CUnknownImpl_IPortClsVersion__delete(this_);
            return 0;
        }
        return Ref;
    }
}
