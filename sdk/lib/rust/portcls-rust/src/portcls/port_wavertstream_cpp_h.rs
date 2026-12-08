use crate::prelude::*;
use crate::portcls::miniport_cpp_h::cxx_operator_new;
use ntkrnl_sys::ddk::{ExFreePool, HRESULT, IID, MmAllocateContiguousMemorySpecifyCache, MmAllocatePagesForMdl, MmFreeContiguousMemorySpecifyCache, MmFreePagesFromMdl, MmGetPhysicalAddress, MmMapLockedPagesSpecifyCache, MmUnmapLockedPages, PHYSICAL_ADDRESS, PMDL, PPHYSICAL_ADDRESS};
use core::ffi::c_void;









#[no_mangle]
pub unsafe extern "C" fn NewPortWaveRTStream(OutStream: *mut PPORTWAVERTSTREAM) -> NTSTATUS {
    let mut Status: NTSTATUS;
    let This: *mut CPortWaveRTStreamInit = CPortWaveRTStreamInit__new_in_0(cxx_operator_new(core::mem::size_of::<CPortWaveRTStreamInit>(), NonPagedPool, TAG_PORTCLASS) as *mut CPortWaveRTStreamInit, core::ptr::null_mut());
    if This.is_null() {
        return STATUS_INSUFFICIENT_RESOURCES;
    }

    Status = (*This).QueryInterface(&IID_IPortWaveRTStream, OutStream as *mut PVOID);

    if !NT_SUCCESS!(Status) {
        CPortWaveRTStreamInit__delete(This);
        return Status;
    }

    *OutStream = This as PPORTWAVERTSTREAM;
    return Status;
}

impl CPortWaveRTStreamInit {
    pub unsafe fn QueryInterface(&mut self, refiid: &IID, Output: *mut PVOID) -> HRESULT {
        let this_: *mut Self = self;
        DPRINT!("IPortWaveRTStream_fnQueryInterface entered\n");

        if IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IPortWaveRTStream)) != false ||
            IsEqualGUIDAligned(refiid as *const IID, core::ptr::addr_of!(IID_IUnknown)) != false
        {
            *Output = ((this_ as PPORTWAVERTSTREAM) as PVOID);
            (*((*Output) as PUNKNOWN)).AddRef();
            return STATUS_SUCCESS;
        }
        return STATUS_UNSUCCESSFUL;
    }
    pub unsafe fn AllocatePagesForMdl(&mut self, HighAddress: PHYSICAL_ADDRESS, TotalBytes: SIZE_T) -> PMDL {
        let this_: *mut Self = self;
        return MmAllocatePagesForMdl(PHYSICAL_ADDRESS { QuadPart: 0 }, HighAddress, PHYSICAL_ADDRESS { QuadPart: 0 }, TotalBytes);
    }
    pub unsafe fn AllocateContiguousPagesForMdl(&mut self, LowAddress: PHYSICAL_ADDRESS, HighAddress: PHYSICAL_ADDRESS, TotalBytes: SIZE_T) -> PMDL {
        let this_: *mut Self = self;
        let mut Mdl: PMDL;
        let mut Buffer: PVOID;
        let mut Address: PHYSICAL_ADDRESS;

        Buffer = MmAllocateContiguousMemorySpecifyCache(TotalBytes, LowAddress, HighAddress, { let mut z: PHYSICAL_ADDRESS = core::mem::zeroed(); z.QuadPart = 0 as i64; z }, MmNonCached);
        if Buffer.is_null() {
            DPRINT!("MmAllocateContiguousMemorySpecifyCache failed\n");
            return core::ptr::null_mut();
        }

        Address = MmGetPhysicalAddress(Buffer);

        MmFreeContiguousMemorySpecifyCache(Buffer, TotalBytes, MmNonCached);

        Mdl = MmAllocatePagesForMdl(Address, HighAddress, { let mut z: PHYSICAL_ADDRESS = core::mem::zeroed(); z.QuadPart = 0 as i64; z }, TotalBytes);
        if Mdl.is_null() {
            DPRINT!("MmAllocatePagesForMdl failed\n");
            return core::ptr::null_mut();
        }

        if (MmGetMdlByteCount(Mdl) as SIZE_T) < TotalBytes {
            DPRINT!("ByteCount %u Required %u\n", MmGetMdlByteCount(Mdl), TotalBytes);
            MmFreePagesFromMdl(Mdl);
            ExFreePool(Mdl as PVOID);
            return core::ptr::null_mut();
        }

        DPRINT!("Result %p\n", Mdl);
        return Mdl;
    }
    pub unsafe fn MapAllocatedPages(&mut self, MemoryDescriptorList: PMDL, CacheType: MEMORY_CACHING_TYPE) -> PVOID {
        let this_: *mut Self = self;
        return MmMapLockedPagesSpecifyCache(MemoryDescriptorList, (0i32) as KPROCESSOR_MODE, CacheType, core::ptr::null_mut(), 0, NormalPagePriority);
    }
    pub unsafe fn UnmapAllocatedPages(&mut self, BaseAddress: PVOID, MemoryDescriptorList: PMDL) {
        let this_: *mut Self = self;
        MmUnmapLockedPages(BaseAddress, MemoryDescriptorList);
    }
    pub unsafe fn FreePagesFromMdl(&mut self, MemoryDescriptorList: PMDL) {
        let this_: *mut Self = self;
        MmFreePagesFromMdl(MemoryDescriptorList);
        ExFreePool((MemoryDescriptorList).cast());
    }
    pub unsafe fn GetPhysicalPagesCount(&mut self, MemoryDescriptorList: PMDL) -> ULONG {
        let this_: *mut Self = self;
        return (ADDRESS_AND_SIZE_TO_SPAN_PAGES(core::ptr::null_mut(), (MmGetMdlByteCount(MemoryDescriptorList)) as _)) as ULONG;
    }
    pub unsafe fn GetPhysicalPageAddress(&mut self, Address: PPHYSICAL_ADDRESS, MemoryDescriptorList: PMDL, Index: ULONG) -> PHYSICAL_ADDRESS {
        let this_: *mut Self = self;
        let mut Buffer: PVOID;
        let mut Pages: ULONG;
        let mut Result: PHYSICAL_ADDRESS = core::mem::zeroed();
        let mut Addr: PHYSICAL_ADDRESS = core::mem::zeroed();

        Pages = (ADDRESS_AND_SIZE_TO_SPAN_PAGES(core::ptr::null_mut(), (MmGetMdlByteCount(MemoryDescriptorList)) as _)) as ULONG;
        if Pages <= Index {
            DPRINT!("OutOfBounds: Pages %u Index %u\n", Pages, Index);
            return PHYSICAL_ADDRESS { QuadPart: 0 };
        }

        Buffer = ((MmGetSystemAddressForMdlSafe!(MemoryDescriptorList, LowPagePriority) as PUCHAR)
            .add((Index as usize).wrapping_mul(PAGE_SIZE as usize))) as PVOID;

        Addr = MmGetPhysicalAddress(Buffer);
        (*Address).QuadPart = Addr.QuadPart;
        Result.QuadPart = (Address as ULONG_PTR) as _;

        return Result;
    }
    pub unsafe fn __ctor_0(&mut self, OuterUnknown: *mut IUnknown) {
        let this_: *mut Self = self;
        (*this_).__base0.__ctor_0();
        (*this_).__init_vtables();
        {}
    }
}
