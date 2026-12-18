//! Native IRP model. Only the accessed fields are represented. Use real
//! embedded links and a contiguous stack so address arithmetic is exercised.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code
)]
use core::ffi::c_void;
pub type PVOID = *mut c_void;
pub type KSPIN_LOCK = usize;
pub type PDRIVER_CANCEL = Option<fn()>;
pub type PIRP = *mut _IRP;
pub type PLIST_ENTRY = *mut LIST_ENTRY;
pub type PIO_STACK_LOCATION = *mut _IO_STACK_LOCATION;
pub type PFILE_OBJECT = *mut File;
pub type FILE_INFORMATION_CLASS = u32;
pub const _FILE_INFORMATION_CLASS_FileStandardInformation: u32 = 5;
#[repr(C)]
pub struct FILE_STANDARD_INFORMATION {
    sizes: [u64; 2],
    pub NumberOfLinks: u32,
    flags: [u8; 2],
}
#[repr(C)]
pub struct LIST_ENTRY {
    pub Flink: PLIST_ENTRY,
    pub Blink: PLIST_ENTRY,
}
pub struct File {
    pub Flags: u32,
    pub PrivateCacheMap: PVOID,
}
pub struct Data {
    pub SystemBuffer: PVOID,
}
pub struct Status {
    pub Status: i32,
}
pub struct ResultBlock {
    pub __bindgen_anon_1: Status,
    pub Information: usize,
}
pub struct Tail {
    pub Overlay: OverlayFields,
}
pub struct OverlayFields {
    pub __bindgen_anon_1: Anonymous,
    pub __bindgen_anon_2: Links,
}
pub struct Links {
    pub ListEntry: LIST_ENTRY,
}
pub struct Anonymous {
    pub __bindgen_anon_1: Slots,
}
pub struct Slots {
    pub DriverContext: [PVOID; 4],
}
#[repr(C)]
pub struct _IRP {
    pub Size: u16,
    pub CurrentLocation: i8,
    pub StackCount: i8,
    pub Cancel: u8,
    pub PendingReturned: u8,
    pub CancelIrql: u8,
    pub CancelRoutine: PDRIVER_CANCEL,
    pub Tail: Tail,
    pub AssociatedIrp: Data,
    pub IoStatus: ResultBlock,
    pub stack: PIO_STACK_LOCATION,
    pub completed: bool,
}
pub struct WriteArgs {
    pub Length: u32,
}
pub struct QueryArgs {
    pub Length: u32,
    pub FileInformationClass: u32,
}
pub struct Parameters {
    pub Others: Others,
    pub Write: WriteArgs,
    pub QueryFile: QueryArgs,
}
#[repr(C)]
pub struct _IO_STACK_LOCATION {
    pub MajorFunction: u8,
    pub Flags: u8,
    pub MinorFunction: u8,
    pub DeviceObject: PDEVICE_OBJECT,
    pub Control: u8,
    pub FileObject: PFILE_OBJECT,
    pub Parameters: Parameters,
    pub CompletionRoutine: Option<unsafe extern "system" fn(PDEVICE_OBJECT, PIRP, PVOID) -> i32>,
    pub Context: PVOID,
}
#[repr(C)]
pub struct Packet {
    pub header: _IRP,
    pub frames: [_IO_STACK_LOCATION; 2],
}

impl Packet {
    pub fn zeroed() -> Self {
        // SAFETY: the model uses only integers, raw pointers, bool and
        // nullable function pointers. No self pointers until initialize.
        unsafe { core::mem::zeroed() }
    }
    pub unsafe fn initialize(p: *mut Self) -> PIRP {
        // SAFETY: final exclusive location of a zeroed model packet.
        unsafe {
            let irp = &raw mut (*p).header;
            (*irp).Size = core::mem::size_of::<Self>() as u16;
            (*irp).StackCount = 2;
            (*irp).CurrentLocation = 2;
            (*irp).stack = &raw mut (*p).frames[1];
            irp
        }
    }
}

pub mod constants {
    pub const STATUS_PENDING: i32 = 0x103;
    pub const STATUS_INVALID_PARAMETER: i32 = 0xc000000du32 as i32;
    pub const STATUS_INFO_LENGTH_MISMATCH: i32 = 0xc0000004u32 as i32;
    pub const STATUS_INVALID_INFO_CLASS: i32 = 0xc0000003u32 as i32;
    pub const STATUS_INVALID_DEVICE_REQUEST: i32 = 0xc0000010u32 as i32;
    pub const STATUS_END_OF_FILE: i32 = 0xc0000011u32 as i32;
    pub const STATUS_CANCELLED: i32 = 0xc0000120u32 as i32;
}
pub unsafe fn IoGetCurrentIrpStackLocation(irp: PIRP) -> PIO_STACK_LOCATION {
    // SAFETY: all model calls supply live packet storage.
    unsafe { (*irp).stack }
}
pub unsafe fn IoMarkIrpPending(irp: PIRP) {
    // SAFETY: a validated current stack slot.
    unsafe { (*(*irp).stack).Control |= 1 }
}
pub unsafe fn KeInitializeSpinLock(lock: *mut usize) {
    // SAFETY: the model reserved the lock word.
    unsafe { lock.write(0) }
}

// Fields accessed by the shipping I/O timer queue. The real device
// and callback layouts are exercised in the IoTimer guest test.
pub type PDEVICE_OBJECT = *mut Device;
pub type PIO_TIMER = *mut _IO_TIMER;
pub struct Device {
    pub Timer: PIO_TIMER,
}
#[repr(C)]
pub struct _IO_TIMER {
    pub Type: u16,
    pub TimerEnabled: u16,
    pub IoTimerList: LIST_ENTRY,
    pub TimerRoutine: Option<unsafe extern "system" fn(PDEVICE_OBJECT, PVOID)>,
    pub Context: PVOID,
    pub DeviceObject: PDEVICE_OBJECT,
}

pub struct Others {
    pub Argument1: PVOID,
    pub Argument2: PVOID,
    pub Argument3: PVOID,
    pub Argument4: PVOID,
}
pub unsafe fn irp_current_stack_location_slot(p: PIRP) -> *mut PIO_STACK_LOCATION {
    // SAFETY: test supplies a live header.
    unsafe { &raw mut (*p).stack }
}
pub unsafe fn IoSkipCurrentIrpStackLocation(p: PIRP) {
    // SAFETY: the driver consumes a current frame before calling down.
    unsafe {
        (*p).CurrentLocation += 1;
        (*p).stack = (*p).stack.add(1);
    }
}
pub struct Lower(pub unsafe fn(PIRP) -> i32);
pub unsafe fn IoCallDriver(device: PDEVICE_OBJECT, p: PIRP) -> i32 {
    // SAFETY: mock devices point at a Lower, with one available frame.
    // Like IofCallDriver, do not inspect p after invoking dispatch.
    unsafe {
        assert!((*p).CurrentLocation > 1);
        (*p).CurrentLocation -= 1;
        (*p).stack = (*p).stack.sub(1);
        (*(*p).stack).DeviceObject = device;
        ((*device.cast::<Lower>()).0)(p)
    }
}
