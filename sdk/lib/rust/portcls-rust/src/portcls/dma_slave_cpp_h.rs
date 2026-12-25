use crate::prelude::*;
use crate::portcls::pool_cpp_h::FreeItem;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{HRESULT, IID, IoAllocateMdl, IoFreeMdl, IoGetDeviceProperty, IoGetDmaAdapter, KeStallExecutionProcessor, MmBuildMdlForNonPagedPool, PADAPTER_OBJECT, PDEVICE_DESCRIPTION, PDEVICE_OBJECT, PDMA_ADAPTER, PHYSICAL_ADDRESS, PIRP, PPHYSICAL_ADDRESS};
use core::ffi::c_void;

























#[no_mangle]
pub unsafe extern "system" fn AdapterControl(
    DeviceObject: PDEVICE_OBJECT,
    Irp: PIRP,
    MapRegisterBase: PVOID,
    Context: PVOID,
) -> IO_ALLOCATION_ACTION {
    let mut Length: ULONG;
    let This: *mut CDmaChannelInit = Context as *mut CDmaChannelInit;

    Length = (*This).m_MapSize;
    (*This).m_MapRegisterBase = MapRegisterBase;

    (((*(*(*This).m_pAdapter).DmaOperations).MapTransfer).unwrap_unchecked())(
        (*This).m_pAdapter,
        (*This).m_Mdl,
        MapRegisterBase,
        (((*(*This).m_Mdl).StartVa as ULONG_PTR).wrapping_add((*(*This).m_Mdl).ByteOffset as ULONG_PTR)) as PVOID,
        core::ptr::addr_of_mut!(Length),
        (*This).m_WriteToDevice,
    );

    if Length == (*This).m_BufferSize {
        (*This).m_DmaStarted = (TRUE as i32);
    }

    return KeepObject;
}

#[no_mangle]
pub unsafe extern "system" fn PcNewDmaChannel(
    OutDmaChannel: *mut PDMACHANNEL,
    OuterUnknown: PUNKNOWN,
    PoolType: POOL_TYPE,
    DeviceDescription: PDEVICE_DESCRIPTION,
    DeviceObject: PDEVICE_OBJECT,
) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let mut This: *mut CDmaChannelInit;

    DPRINT!(
        "OutDmaChannel %p OuterUnknown %p PoolType %p DeviceDescription %p DeviceObject %p\n",
        OutDmaChannel, OuterUnknown, PoolType, DeviceDescription, DeviceObject
    );

    This = CDmaChannelInit__new_in_0(
        (cxx_operator_new(
            core::mem::size_of::<CDmaChannelInit>(),
            PoolType,
            TAG_PORTCLASS,
        )) as *mut CDmaChannelInit,
        OuterUnknown as *mut IUnknown,
    );
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*This).QueryInterface(&IID_IDmaChannel, OutDmaChannel as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        CDmaChannelInit__delete(This);
        return Status;
    }

    Status = (*This).Init(DeviceDescription, DeviceObject);

    if !NT_SUCCESS!(Status) {
        CDmaChannelInit__delete(This);
        return Status;
    }

    return Status;
}

impl CDmaChannelInit {
    pub unsafe fn op_to_new(&mut self, Size: size_t, PoolType: POOL_TYPE, Tag: ULONG) -> PVOID {
        let this_: *mut Self = self;
        return ExAllocatePoolWithTag(PoolType, (Size) as SIZE_T, Tag);
    }
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        if IsEqualGUIDAligned(refiid as *const IID, &IID_IUnknown as *const IID) != false ||
            IsEqualGUIDAligned(refiid as *const IID, &IID_IDmaChannel as *const IID) != false
            //IsEqualGUIDAligned(refiid, IID_IDmaChannelSlave)) // HACK
        {
            *Output = core::ptr::addr_of_mut!((*this_).__base0.__base0) as PUNKNOWN as PVOID;
            (*(*Output as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        DPRINT!("No interface!!!\n");
        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn AllocateBuffer(&mut self, BufferSize: ULONG, PhysicalAddressConstraint: PPHYSICAL_ADDRESS) -> NTSTATUS {
        let this_: *mut Self = self;
        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        // Did the caller already allocate a buffer ?*/
        if !(*this_).m_Buffer.is_null() {
            DPRINT!("CDmaChannelInit_AllocateBuffer free common buffer first \n");
            return STATUS_UNSUCCESSFUL;
        }

        (*this_).m_Buffer = (((*(*(*this_).m_pAdapter).DmaOperations).AllocateCommonBuffer).unwrap_unchecked())((*this_).m_pAdapter, BufferSize, core::ptr::addr_of_mut!((*this_).m_Address), FALSE);
        if (*this_).m_Buffer.is_null() {
            DPRINT!("CDmaChannelInit_AllocateBuffer fAllocateCommonBuffer failed \n");
            return STATUS_UNSUCCESSFUL;
        }

        (*this_).m_BufferSize = BufferSize;
        (*this_).m_AllocatedBufferSize = BufferSize;
        DPRINT!("CDmaChannelInit::AllocateBuffer Success Buffer %p BufferSize %u Address %x\n", (*this_).m_Buffer, BufferSize, (*this_).m_Address);

        return STATUS_SUCCESS;
    }
    pub unsafe fn FreeBuffer(&mut self) {
        let this_: *mut Self = self;
        DPRINT!("CDmaChannelInit_FreeBuffer: this %p\n", this_);

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_Buffer.is_null() {
            DPRINT!("CDmaChannelInit_FreeBuffer allocate common buffer first \n");
            return;
        }

        (((*(*(*this_).m_pAdapter).DmaOperations).FreeCommonBuffer).unwrap_unchecked())(
            (*this_).m_pAdapter,
            (*this_).m_AllocatedBufferSize,
            (*this_).m_Address,
            (*this_).m_Buffer,
            FALSE,
        );
        (*this_).m_Buffer = core::ptr::null_mut();
        (*this_).m_AllocatedBufferSize = 0;
        (*this_).m_Address.QuadPart = 0;

        if !(*this_).m_Mdl.is_null() {
            IoFreeMdl((*this_).m_Mdl);
            (*this_).m_Mdl = core::ptr::null_mut();
        }
    }
    pub unsafe fn TransferCount(&mut self) -> ULONG {
        let this_: *mut Self = self;
        // DPRINT("CDmaChannelInit_TransferCount: this %p\n", this_);
        (*this_).m_LastTransferCount
    }
    pub unsafe fn MaximumBufferSize(&mut self) -> ULONG {
        let this_: *mut Self = self;
        // DPRINT("CDmaChannelInit_MaximumBufferSize: this %p\n", this_);
        (*this_).m_MaximumBufferSize
    }
    pub unsafe fn AllocatedBufferSize(&mut self) -> ULONG {
        let this_: *mut Self = self;
        // DPRINT("CDmaChannelInit_AllocatedBufferSize: this %p BufferSize %u\n", this_, this_->m_BufferSize);
        (*this_).m_AllocatedBufferSize
    }
    pub unsafe fn BufferSize(&mut self) -> ULONG {
        let this_: *mut Self = self;
        DPRINT!("BufferSize %u\n", (*this_).m_BufferSize);
        PC_ASSERT!((*this_).m_BufferSize);
        return (*this_).m_BufferSize;
    }
    pub unsafe fn SetBufferSize(&mut self, BufferSize: ULONG,
    ) {
        let this_: *mut Self = self;
        // DPRINT("CDmaChannelInit_SetBufferSize: this %p\n", this_);
        (*this_).m_BufferSize = BufferSize;
    }
    pub unsafe fn SystemAddress(&mut self) -> PVOID {
        let this_: *mut Self = self;
        // DPRINT("CDmaChannelInit_SystemAddress: this %p\n", this_);
        (*this_).m_Buffer
    }
    pub unsafe fn PhysicalAddress(&mut self, Address: PPHYSICAL_ADDRESS) -> PHYSICAL_ADDRESS {
        let this_: *mut Self = self;
        DPRINT!("CDmaChannelInit_PhysicalAddress: this %p Virtual %p Physical High %x Low %x%\n", this_, (*this_).m_Buffer, (*this_).m_Address.__bindgen_anon_1.HighPart, (*this_).m_Address.__bindgen_anon_1.LowPart);

        let mut Result: PHYSICAL_ADDRESS = core::mem::zeroed();

        (*Address).QuadPart = (*this_).m_Address.QuadPart;
        Result.QuadPart = (Address as usize) as i64;
        return Result;
    }
    pub unsafe fn GetAdapterObject(&mut self) -> PADAPTER_OBJECT {
        let this_: *mut Self = self;
        DPRINT!("CDmaChannelInit_GetAdapterObject: this %p\n", this_);
        return (*this_).m_pAdapter as PADAPTER_OBJECT;
    }
    pub unsafe fn CopyTo(&mut self, Destination: PVOID, Source: PVOID, ByteCount: ULONG) {
        let this_: *mut Self = self;
        DPRINT!("CDmaChannelInit_CopyTo: this %p Destination %p Source %p ByteCount %u\n", this_, Destination, Source, ByteCount);
        RtlCopyMemory!(Destination, Source, ByteCount);
    }
    pub unsafe fn CopyFrom(&mut self, Destination: PVOID, Source: PVOID, ByteCount: ULONG) {
        let this_: *mut Self = self;
        DPRINT!("CDmaChannelInit_CopyFrom: this %p Destination %p Source %p ByteCount %u\n", this_, Destination, Source, ByteCount);

        (*this_).CopyTo(Destination, Source, ByteCount);
    }
    pub unsafe fn Start(&mut self, MapSize: ULONG, WriteToDevice: BOOLEAN) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut Status: NTSTATUS;
        let mut MapRegisters: ULONG;
        let mut OldIrql: KIRQL = core::mem::zeroed();

        DPRINT!("CDmaChannelInit_Start: this %p\n", this_);

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        if (*this_).m_DmaStarted != 0 {
            return STATUS_UNSUCCESSFUL;
        }

        if (*this_).m_Mdl.is_null() {
            (*this_).m_Mdl = IoAllocateMdl((*this_).m_Buffer, (*this_).m_MaximumBufferSize, FALSE, FALSE, core::ptr::null_mut());
            if (*this_).m_Mdl.is_null() {
                return STATUS_INSUFFICIENT_RESOURCES;
            }
            MmBuildMdlForNonPagedPool((*this_).m_Mdl);
        }

        (*this_).m_MapSize = MapSize;
        (*this_).m_WriteToDevice = WriteToDevice;
        (*this_).m_LastTransferCount = MapSize;

        //FIXME
        // synchronize access
        //
        KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(OldIrql));

        MapRegisters = (ADDRESS_AND_SIZE_TO_SPAN_PAGES((*this_).m_Buffer, (MapSize) as _)) as ULONG;
        Status = (((*(*(*this_).m_pAdapter).DmaOperations).AllocateAdapterChannel).unwrap_unchecked())((*this_).m_pAdapter, (*this_).m_pDeviceObject, MapRegisters, Some(AdapterControl), this_ as PVOID);
        KeLowerIrql(OldIrql);

        if !NT_SUCCESS!(Status) {
            (*this_).m_LastTransferCount = 0;
        }

        return Status;
    }
    pub unsafe fn Stop(&mut self) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut OldIrql: KIRQL = 0;

        DPRINT!("CDmaChannelInit::Stop: this %p\n", this_);
        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

        if (*this_).m_DmaStarted == 0 {
            return STATUS_SUCCESS;
        }

        (((*(*(*this_).m_pAdapter).DmaOperations).FlushAdapterBuffers).unwrap_unchecked())(
            (*this_).m_pAdapter,
            (*this_).m_Mdl,
            (*this_).m_MapRegisterBase,
            (((*(*this_).m_Mdl).StartVa as usize) + ((*(*this_).m_Mdl).ByteOffset as usize)) as PVOID,
            (*this_).m_MapSize,
            (*this_).m_WriteToDevice,
        );

        KeRaiseIrql((DISPATCH_LEVEL) as KIRQL, core::ptr::addr_of_mut!(OldIrql));

        (((*(*(*this_).m_pAdapter).DmaOperations).FreeAdapterChannel).unwrap_unchecked())((*this_).m_pAdapter);

        KeLowerIrql(OldIrql);

        (*this_).m_DmaStarted = (FALSE as i32);

        IoFreeMdl((*this_).m_Mdl);
        (*this_).m_Mdl = core::ptr::null_mut();

        return STATUS_SUCCESS;
    }
    pub unsafe fn ReadCounter(&mut self) -> ULONG {
        let this_: *mut Self = self;
        let mut Counter: ULONG;

        PC_ASSERT_IRQL!((DISPATCH_LEVEL as u8));

        Counter = (((*(*(*this_).m_pAdapter).DmaOperations).ReadDmaCounter).unwrap_unchecked())((*this_).m_pAdapter);

        if (*this_).m_DmaStarted == 0 || Counter >= (*this_).m_LastTransferCount {
            Counter = 0;
        }

        DPRINT!("ReadCounter %u\n", Counter);

        return Counter;
    }
    pub unsafe fn WaitForTC(&mut self, Timeout: ULONG) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut RetryCount: ULONG;
        let mut BytesRemaining: ULONG;
        let mut PrevBytesRemaining: ULONG;

        PC_ASSERT_IRQL_EQUAL!(PASSIVE_LEVEL);

        BytesRemaining = (((*(*(*this_).m_pAdapter).DmaOperations).ReadDmaCounter).unwrap_unchecked())((*this_).m_pAdapter);
        if BytesRemaining == 0 {
            return STATUS_SUCCESS;
        }

        RetryCount = Timeout / 10;
        PrevBytesRemaining = 0xFFFFFFFF;
        loop {
            BytesRemaining = (((*(*(*this_).m_pAdapter).DmaOperations).ReadDmaCounter).unwrap_unchecked())((*this_).m_pAdapter);

            if BytesRemaining == 0 {
                break;
            }

            if PrevBytesRemaining == BytesRemaining {
                break;
            }

            KeStallExecutionProcessor(10);
            PrevBytesRemaining = BytesRemaining;

            let _RetryCount_old = RetryCount;
            RetryCount = _RetryCount_old.wrapping_sub(1);
            if !(_RetryCount_old >= 1) {
                break;
            }
        }

        if BytesRemaining != 0 {
            return STATUS_UNSUCCESSFUL;
        }

        return STATUS_SUCCESS;
    }
    pub unsafe fn Init(&mut self, DeviceDescription: PDEVICE_DESCRIPTION, DeviceObject: PDEVICE_OBJECT) -> NTSTATUS {
        let this_: *mut Self = self;
        let mut BusType: INTERFACE_TYPE = core::mem::zeroed();
        let mut Status: NTSTATUS = core::mem::zeroed();
        let mut Adapter: PDMA_ADAPTER = core::ptr::null_mut();
        let mut DeviceExt: PPCLASS_DEVICE_EXTENSION = core::ptr::null_mut();
        let mut MapRegisters: ULONG = core::mem::zeroed();
        let mut ResultLength: ULONG = core::mem::zeroed();

        // Get bus type
        Status = IoGetDeviceProperty((DeviceObject), DevicePropertyLegacyBusType, core::mem::size_of::<INTERFACE_TYPE>() as ULONG, core::ptr::addr_of_mut!(BusType) as PVOID, core::ptr::addr_of_mut!(ResultLength));
        if NT_SUCCESS!(Status)
        {
            (*DeviceDescription).InterfaceType = BusType;
        }
        // Fetch device extension
        DeviceExt = (*DeviceObject).DeviceExtension as PPCLASS_DEVICE_EXTENSION;
        // Acquire dma adapter
        Adapter = IoGetDmaAdapter((*DeviceExt).PhysicalDeviceObject, DeviceDescription, core::ptr::addr_of_mut!(MapRegisters));
        if Adapter.is_null()
        {
            FreeItem((this_).cast(), TAG_PORTCLASS);
            return STATUS_DEVICE_CONFIGURATION_ERROR;
        }

        // initialize object
        (*this_).m_pAdapter = Adapter;
        (*this_).m_pDeviceObject = DeviceObject;
        (*this_).m_MaximumBufferSize = (*DeviceDescription).MaximumLength;
        (*this_).m_MaxMapRegisters = MapRegisters;

        return STATUS_SUCCESS;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        (*this_).m_pDeviceObject = core::ptr::null_mut();
        (*this_).m_pAdapter = core::ptr::null_mut();
        (*this_).m_DmaStarted = (FALSE as i32);
        (*this_).m_MapSize = 0;
        (*this_).m_MapRegisterBase = core::ptr::null_mut();
        (*this_).m_LastTransferCount = 0;
        (*this_).m_MaximumBufferSize = 0;
        (*this_).m_MaxMapRegisters = 0;
        (*this_).m_AllocatedBufferSize = 0;
        (*this_).m_BufferSize = 0;
        core::ptr::write_bytes(core::ptr::addr_of_mut!((*this_).m_Address), 0, 1);
        (*this_).m_Buffer = core::ptr::null_mut();
        (*this_).m_Mdl = core::ptr::null_mut();
        (*this_).m_WriteToDevice = FALSE;
        {
        }
    }
}
