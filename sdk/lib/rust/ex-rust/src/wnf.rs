//! Windows Notification Facility: named states that one process publishes and others query or
//! subscribe to. Written from the observed behaviour of Windows 11 (ReactOS and Wine have none);
//! the statuses and rules below were measured there unless a comment says otherwise.
//!
//! * A name is a 64-bit value: version, lifetime, data scope and a sequence number, XORed with a
//!   constant. Its data has one instance per session, user or process, or one for the machine.
//! * Each publish raises the instance's change stamp. Deleting the data hides it, and the stamp
//!   goes on from where it was.
//! * A process has one subscription per name, however many subscribers ntdll has for it. Changes
//!   are coalesced: a slow process gets the newest data, not every publish.
//! * ntdll registers one event per process, and collects deliveries with
//!   NtGetCompleteWnfStateSubscription when it is signalled. On Windows, too, only ntdll can: the
//!   event is taken before a program starts. So details of those two calls that no program can
//!   see are ours.
//!
//! Permanent names (kept in the registry across boots) are refused with STATUS_NOT_SUPPORTED, and
//! the well-known names Windows ships do not exist here (STATUS_OBJECT_NAME_NOT_FOUND).
use core::mem::{size_of, zeroed};
use core::ptr::{addr_of_mut, null_mut, NonNull};
use ntkrnl_sys::base::*;
use ntkrnl_sys::constants::*;
use ntkrnl_sys::ddk::{
    ExAllocatePoolWithTag, ExFreePoolWithTag, KeSetEvent, ObReferenceObjectByHandle, SeAccessCheck,
    SeAssignSecurity, SeCaptureSecurityDescriptor, SeCaptureSubjectContext, SeDeassignSecurity,
    SeQueryInformationToken, SeReleaseSecurityDescriptor, SeReleaseSubjectContext,
    SeSinglePrivilegeCheck, _POOL_TYPE_PagedPool, GUID, HANDLE, KPROCESSOR_MODE, PKEVENT, PVOID,
    _GENERIC_MAPPING, _LUID, _SECURITY_SUBJECT_CONTEXT,
};
use ntkrnl_sys::ke::{
    KeAcquireGuardedMutex, KeInitializeGuardedMutex, KeReleaseGuardedMutex, KGUARDED_MUTEX,
};
use ntkrnl_sys::ob::ObDereferenceObject;
use ntkrnl_sys::probe::{
    probe_read_user, probe_user_buffer_write, safe_copy_from_user, safe_copy_to_user, write_user,
};
use ntkrnl_sys::{opaque_ptr, opaque_ptr_const};

extern "system" {
    fn KeGetPreviousMode() -> KPROCESSOR_MODE;
    fn MmGetSessionById(SessionId: ULONG) -> PVOID;
    fn MmQuitNextSession(SessionEntry: PVOID);
    fn PsGetCurrentProcessSessionId() -> ULONG;
    fn PsChargeProcessPagedPoolQuota(Process: PVOID, Amount: usize) -> NTSTATUS;
    fn PsReturnProcessPagedPoolQuota(Process: PVOID, Amount: usize);
}

const TAG_WNF: ULONG = u32::from_le_bytes(*b"Wnf ");
const NAME_KEY: u64 = 0x41C6_4E6D_A3BC_0074;
const MAX_DATA: usize = 4096;
/// Ours: how much paged pool the temporary names of one process may take. Windows 11 only
/// charges it to the process, and took 20000 names of 4096 bytes. We charge it too, but our
/// default quota has no limit, and the whole pool may be 32 MB.
const MAX_HELD: usize = 4 << 20;

const LIFE_PERMANENT: ULONG = 1;
const LIFE_TEMPORARY: ULONG = 3;
const SCOPE_SESSION: ULONG = 1;
const SCOPE_USER: ULONG = 2;
const SCOPE_PROCESS: ULONG = 3;
const SCOPE_MACHINE: ULONG = 4;

const WNF_SUBSCRIBE: ULONG = 1;
const WNF_PUBLISH: ULONG = 2;
const DELETE: ULONG = 0x1_0000;
static MAPPING: _GENERIC_MAPPING = _GENERIC_MAPPING {
    GenericRead: 0x12_0001,
    GenericWrite: 0x12_0002,
    GenericExecute: 0x1F_0000,
    GenericAll: 0x1F_0003,
};

const EVENT_DATA: ULONG = 1;
const EVENT_NAME_DELETED: ULONG = 0x10;

const STATUS_ALREADY_REGISTERED: NTSTATUS = 0xC000_0718u32 as NTSTATUS;

/// What ntdll gets for one delivery; the data follows at `offset`. One layout for 32 and 64-bit.
#[repr(C)]
#[derive(Clone, Copy)]
struct Delivery {
    id: u64,
    name: u64,
    stamp: u32,
    size: u32,
    mask: u32,
    type_id: GUID,
    offset: u32,
}
const HEADER: usize = size_of::<Delivery>();
const _: () = assert!(HEADER == 48);

// ---- pool-backed containers -----------------------------------------------------------------

struct Node<T> {
    next: Option<NonNull<Node<T>>>,
    value: T,
}

/// A list that owns its elements in paged pool.
struct List<T> {
    head: Option<NonNull<Node<T>>>,
}

impl<T> List<T> {
    const fn new() -> Self {
        List { head: None }
    }

    /// Append, so that iteration is oldest first.
    fn push(&mut self, value: T) -> Result<&mut T, NTSTATUS> {
        let mut link = &mut self.head;
        // SAFETY: every node was made below and is owned by this list alone.
        unsafe {
            while let Some(node) = link {
                link = &mut (*node.as_ptr()).next;
            }
            let node = NonNull::new(
                ExAllocatePoolWithTag(_POOL_TYPE_PagedPool, size_of::<Node<T>>() as _, TAG_WNF)
                    .cast::<Node<T>>(),
            )
            .ok_or(STATUS_INSUFFICIENT_RESOURCES)?;
            node.as_ptr().write(Node { next: None, value });
            *link = Some(node);
            Ok(&mut (*node.as_ptr()).value)
        }
    }

    fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        let mut next = self.head;
        core::iter::from_fn(move || {
            // SAFETY: as in `push`; each node is visited once, under the list's own borrow.
            let node = unsafe { &mut *next?.as_ptr() };
            next = node.next;
            Some(&mut node.value)
        })
    }

    fn find(&mut self, test: impl Fn(&T) -> bool) -> Option<&mut T> {
        self.iter_mut().find(|v| test(v))
    }

    fn retain(&mut self, mut keep: impl FnMut(&mut T) -> bool) {
        let mut link = &mut self.head;
        // SAFETY: as in `push`; a node is unlinked before it is dropped and freed.
        unsafe {
            while let Some(node) = *link {
                let node = node.as_ptr();
                if keep(&mut (*node).value) {
                    link = &mut (*node).next;
                } else {
                    *link = (*node).next;
                    core::ptr::drop_in_place(node);
                    ExFreePoolWithTag(node.cast(), TAG_WNF);
                }
            }
        }
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        self.retain(|_| false);
    }
}

/// Zeroed bytes in paged pool.
struct Buffer {
    data: NonNull<u8>,
    size: usize,
}

impl Buffer {
    fn new(size: usize) -> Result<Self, NTSTATUS> {
        // SAFETY: a fresh allocation of at least one byte, filled before use.
        unsafe {
            let data = NonNull::new(
                ExAllocatePoolWithTag(_POOL_TYPE_PagedPool, size.max(1) as _, TAG_WNF).cast::<u8>(),
            )
            .ok_or(STATUS_INSUFFICIENT_RESOURCES)?;
            data.as_ptr().write_bytes(0, size);
            Ok(Buffer { data, size })
        }
    }
    fn bytes(&mut self) -> &mut [u8] {
        // SAFETY: `size` initialized bytes, owned by this value.
        unsafe { core::slice::from_raw_parts_mut(self.data.as_ptr(), self.size) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // SAFETY: allocated in `new` with this tag, and freed only here.
        unsafe { ExFreePoolWithTag(self.data.as_ptr().cast(), TAG_WNF) }
    }
}

// ---- state ----------------------------------------------------------------------------------

/// Which instance of a name's data: a session id, a SID, a process, or nothing for the machine.
#[derive(Clone, Copy, PartialEq)]
struct Scope {
    len: usize,
    bytes: [u8; 68],
}

impl Scope {
    fn new(from: &[u8]) -> Self {
        let mut bytes = [0; 68];
        let len = from.len().min(bytes.len());
        bytes[..len].copy_from_slice(&from[..len]);
        Scope { len, bytes }
    }
}

/// Paged pool charged to the process that made a temporary name, returned on drop.
struct Charge {
    process: usize,
    bytes: usize,
}

impl Charge {
    /// `held` is what the process has already. Names that outlive their maker (0) are free.
    fn new(process: usize, held: usize, bytes: usize) -> Result<Self, NTSTATUS> {
        if process != 0 {
            if held + bytes > MAX_HELD {
                return Err(STATUS_QUOTA_EXCEEDED);
            }
            // SAFETY: a process with names has not gone through ExpWnfExitProcess, so it exists.
            let charged = unsafe { PsChargeProcessPagedPoolQuota(process as PVOID, bytes) };
            if charged < 0 {
                return Err(charged);
            }
        }
        Ok(Charge { process, bytes })
    }
}

impl Drop for Charge {
    fn drop(&mut self) {
        if self.process != 0 {
            // SAFETY: as in `new`; ExpWnfExitProcess drops the last of them.
            unsafe { PsReturnProcessPagedPoolQuota(self.process as PVOID, self.bytes) }
        }
    }
}

struct Instance {
    scope: Scope,
    charge: Charge,
    /// The last stamp given out, and whether its data is still there.
    stamp: u32,
    present: bool,
    len: usize,
    data: Buffer,
}

impl Instance {
    fn visible(&self) -> u32 {
        if self.present {
            self.stamp
        } else {
            0
        }
    }
}

struct Name {
    value: u64,
    type_id: Option<GUID>,
    max: usize,
    security: Security,
    /// The process whose exit ends a temporary name, 0 for others. Only ever compared.
    creator: usize,
    charge: Charge,
    instances: List<Instance>,
}

impl Name {
    /// `held` is what the name's creator has already.
    fn instance(&mut self, scope: &Scope, held: usize) -> Result<&mut Instance, NTSTATUS> {
        // Looked up twice: one lookup would hold its borrow over the insertion.
        if self.instances.find(|i| i.scope == *scope).is_none() {
            let charge = Charge::new(self.creator, held, size_of::<Node<Instance>>() + self.max)?;
            let data = Buffer::new(self.max)?;
            self.instances.push(Instance {
                scope: *scope,
                charge,
                stamp: 0,
                present: false,
                len: 0,
                data,
            })?;
        }
        self.instances
            .find(|i| i.scope == *scope)
            .ok_or(STATUS_INSUFFICIENT_RESOURCES)
    }
}

struct Subscription {
    process: usize,
    id: u64,
    name: u64,
    scope: Scope,
    type_id: GUID,
    mask: u32,
    /// Events to deliver, and those delivered but not yet answered.
    pending: u32,
    outstanding: u32,
}

/// The event ntdll waits on.
struct Listener {
    process: usize,
    event: PKEVENT,
}

impl Drop for Listener {
    fn drop(&mut self) {
        // SAFETY: the reference NtSetWnfProcessNotificationEvent took.
        unsafe { ObDereferenceObject(self.event.cast()) }
    }
}

struct State {
    names: List<Name>,
    subscriptions: List<Subscription>,
    listeners: List<Listener>,
    last_name: u64,
    last_id: u64,
}

impl State {
    fn name(&mut self, value: u64) -> Result<&mut Name, NTSTATUS> {
        self.names
            .find(|n| n.value == value)
            .ok_or(STATUS_OBJECT_NAME_NOT_FOUND)
    }

    /// The pool charged for the temporary names of `creator`.
    fn held(&mut self, creator: usize) -> usize {
        self.names
            .iter_mut()
            .filter(|n| n.creator == creator)
            .map(|n| {
                n.charge.bytes
                    + n.instances
                        .iter_mut()
                        .map(|i| i.charge.bytes)
                        .sum::<usize>()
            })
            .sum()
    }

    /// Mark `event` for the name's subscribers that asked for it, in one scope or in all.
    fn notify(&mut self, name: u64, scope: Option<&Scope>, event: u32) {
        let listeners = &mut self.listeners;
        for s in self.subscriptions.iter_mut() {
            if s.name == name && scope.is_none_or(|k| s.scope == *k) && s.mask & event != 0 {
                s.pending |= event;
                signal(listeners, s.process);
            }
        }
    }

    fn delete_name(&mut self, name: u64) {
        self.notify(name, None, EVENT_NAME_DELETED);
        self.names.retain(|n| n.value != name);
    }
}

fn signal(listeners: &mut List<Listener>, process: usize) {
    if let Some(l) = listeners.find(|l| l.process == process) {
        // SAFETY: the listener holds a reference to its event; no wait follows.
        unsafe { KeSetEvent(l.event, 0, 0) };
    }
}

static mut LOCK: KGUARDED_MUTEX = unsafe { zeroed() };
static mut STATE: State = State {
    names: List::new(),
    subscriptions: List::new(),
    listeners: List::new(),
    last_name: 0,
    last_id: 0,
};

/// Run `f` on the state, under its lock. `f` must not touch user memory.
fn with_state<R>(f: impl FnOnce(&mut State) -> R) -> R {
    // SAFETY: STATE is used only here, and LOCK is not recursive.
    unsafe {
        KeAcquireGuardedMutex(addr_of_mut!(LOCK));
        let result = f(&mut *addr_of_mut!(STATE));
        KeReleaseGuardedMutex(addr_of_mut!(LOCK));
        result
    }
}

pub(crate) unsafe fn ExpInitializeWnf() {
    KeInitializeGuardedMutex(addr_of_mut!(LOCK));
}

/// The last thread of `Process` is exiting: its subscriptions and temporary names go.
#[no_mangle]
pub unsafe extern "system" fn ExpWnfExitProcess(Process: PVOID) {
    let process = Process as usize;
    with_state(|s| {
        s.subscriptions.retain(|x| x.process != process);
        s.listeners.retain(|x| x.process != process);
        while let Some(name) = s.names.find(|n| n.creator == process).map(|n| n.value) {
            s.delete_name(name);
        }
        let own = Scope::new(&process.to_ne_bytes());
        for n in s
            .names
            .iter_mut()
            .filter(|n| decode(n.value).is_ok_and(|(_, scope)| scope == SCOPE_PROCESS))
        {
            n.instances.retain(|i| i.scope != own);
        }
    });
}

// ---- names, security and scopes -------------------------------------------------------------

fn encode(life: ULONG, scope: ULONG, sequence: u64) -> u64 {
    (1 | u64::from(life) << 4 | u64::from(scope) << 6 | sequence << 11) ^ NAME_KEY
}

/// A name's lifetime and scope.
fn decode(name: u64) -> Result<(ULONG, ULONG), NTSTATUS> {
    let plain = name ^ NAME_KEY;
    let scope = (plain >> 6 & 15) as ULONG;
    if plain & 15 != 1 || scope > SCOPE_MACHINE {
        return Err(STATUS_INVALID_PARAMETER);
    }
    Ok(((plain >> 4 & 3) as ULONG, scope))
}

struct Subject(_SECURITY_SUBJECT_CONTEXT);

impl Subject {
    /// The calling thread's.
    fn current() -> Self {
        // SAFETY: an output structure, released once in `drop`.
        unsafe {
            let mut context = zeroed();
            SeCaptureSubjectContext(&mut context);
            Subject(context)
        }
    }

    fn check(
        &mut self,
        security: &Security,
        access: ULONG,
        mode: KPROCESSOR_MODE,
    ) -> Result<(), NTSTATUS> {
        let mut granted = 0;
        let mut status = STATUS_ACCESS_DENIED;
        // SAFETY: a descriptor SeAssignSecurity made, and this thread's captured context.
        let ok = unsafe {
            SeAccessCheck(
                security.0,
                &mut self.0,
                0,
                access,
                0,
                null_mut(),
                (&raw const MAPPING).cast_mut(),
                mode,
                &mut granted,
                &mut status,
            )
        };
        if ok != 0 {
            Ok(())
        } else {
            Err(status)
        }
    }

    /// The SID of the user this thread acts as.
    fn user(&self) -> Result<Scope, NTSTATUS> {
        let token = if self.0.ClientToken.is_null() {
            self.0.PrimaryToken
        } else {
            self.0.ClientToken
        };
        let mut user: PVOID = null_mut();
        // SAFETY: on success `user` is a pool TOKEN_USER, whose first field points to the SID.
        unsafe {
            let status = SeQueryInformationToken(token, 1, &mut user);
            if status < 0 {
                return Err(status);
            }
            let sid = *user.cast::<*const u8>();
            let scope = Scope::new(core::slice::from_raw_parts(
                sid,
                8 + 4 * usize::from(*sid.add(1)),
            ));
            ExFreePoolWithTag(user, 0);
            Ok(scope)
        }
    }
}

impl Drop for Subject {
    fn drop(&mut self) {
        // SAFETY: captured in `current`.
        unsafe { SeReleaseSubjectContext(&mut self.0) }
    }
}

/// A name's own security descriptor, with an owner and a group even if the caller gave none.
struct Security(PVOID);

impl Security {
    unsafe fn capture(from: PVOID, mode: KPROCESSOR_MODE) -> Result<Self, NTSTATUS> {
        if from.is_null() {
            return Err(STATUS_ACCESS_VIOLATION);
        }
        let mut captured = null_mut();
        let status =
            SeCaptureSecurityDescriptor(from, mode, _POOL_TYPE_PagedPool, 1, &mut captured);
        if status < 0 {
            return Err(status);
        }
        let mut subject = Subject::current();
        let mut assigned = null_mut();
        let status = SeAssignSecurity(
            null_mut(),
            captured,
            &mut assigned,
            0,
            &mut subject.0,
            (&raw const MAPPING).cast_mut(),
            _POOL_TYPE_PagedPool,
        );
        SeReleaseSecurityDescriptor(captured, mode, 1);
        if status < 0 {
            Err(status)
        } else {
            Ok(Security(assigned))
        }
    }

    fn size(&self) -> usize {
        // SAFETY: made by SeAssignSecurity, and never changed.
        unsafe { ntkrnl_sys::ddk::RtlLengthSecurityDescriptor(self.0) as usize }
    }
}

impl Drop for Security {
    fn drop(&mut self) {
        // SAFETY: made by SeAssignSecurity.
        unsafe {
            SeDeassignSecurity(&mut self.0);
        }
    }
}

fn privileged(luid: ULONG, mode: KPROCESSOR_MODE) -> Result<(), NTSTATUS> {
    // SAFETY: no pointers.
    let held = unsafe {
        SeSinglePrivilegeCheck(
            _LUID {
                LowPart: luid,
                HighPart: 0,
            },
            mode,
        )
    };
    if held != 0 {
        Ok(())
    } else {
        Err(STATUS_PRIVILEGE_NOT_HELD)
    }
}

/// The caller's own instance of a name with this data scope.
fn own_scope(scope: ULONG, subject: &Subject) -> Result<Scope, NTSTATUS> {
    Ok(match scope {
        // SAFETY: no arguments.
        SCOPE_SESSION => Scope::new(&unsafe { PsGetCurrentProcessSessionId() }.to_ne_bytes()),
        SCOPE_USER => subject.user()?,
        SCOPE_PROCESS => Scope::new(&current_process().to_ne_bytes()),
        _ => Scope::new(&[]),
    })
}

/// The instance a caller names itself. That takes a privilege, even for its own; the machine and
/// system scopes have nothing to name.
unsafe fn explicit_scope(
    scope: ULONG,
    from: *const u8,
    subject: &Subject,
    mode: KPROCESSOR_MODE,
) -> Result<Scope, NTSTATUS> {
    const TCB: ULONG = 7;
    if from.is_null() {
        return own_scope(scope, subject);
    }
    let named = match scope {
        SCOPE_SESSION => {
            let id = u32::from_ne_bytes(probe_read_user(from.cast(), mode)?);
            let session = MmGetSessionById(id);
            // Session 0 always exists, and has no session space to find until something makes one.
            if session.is_null() && id != 0 && id != PsGetCurrentProcessSessionId() {
                return Err(STATUS_INVALID_PARAMETER);
            }
            if !session.is_null() {
                MmQuitNextSession(session);
            }
            Scope::new(&id.to_ne_bytes())
        }
        SCOPE_USER => {
            let head: [u8; 8] = probe_read_user(from.cast(), mode)?;
            if head[0] != 1 || head[1] > 15 {
                return Err(STATUS_INVALID_SID);
            }
            // The rest only: the caller may change the count after it was checked.
            let mut sid = [0u8; 68];
            let (start, rest) = sid.split_at_mut(head.len());
            start.copy_from_slice(&head);
            let size = 4 * usize::from(head[1]);
            let more = from.cast::<[u8; 8]>().wrapping_add(1);
            safe_copy_from_user(rest.as_mut_ptr().cast(), more.cast(), size, 1, mode)?;
            Scope::new(&sid[..head.len() + size])
        }
        SCOPE_PROCESS => return Err(STATUS_NOT_SUPPORTED),
        _ => return Err(STATUS_INVALID_PARAMETER),
    };
    privileged(TCB, mode)?;
    Ok(named)
}

fn current_process() -> usize {
    // SAFETY: no arguments; the result is only compared.
    unsafe { ntkrnl_sys::ps::PsGetCurrentProcess() as usize }
}

/// A GUID the caller may leave out.
unsafe fn read_type(from: *const GUID, mode: KPROCESSOR_MODE) -> Result<Option<GUID>, NTSTATUS> {
    if from.is_null() {
        return Ok(None);
    }
    let bytes: [u8; size_of::<GUID>()] = probe_read_user(from.cast(), mode)?;
    Ok(Some(guid(&bytes)))
}

fn guid(b: &[u8; 16]) -> GUID {
    let mut Data4 = [0; 8];
    Data4.copy_from_slice(&b[8..]);
    GUID {
        Data1: u32::from_ne_bytes([b[0], b[1], b[2], b[3]]) as _,
        Data2: u16::from_ne_bytes([b[4], b[5]]),
        Data3: u16::from_ne_bytes([b[6], b[7]]),
        Data4,
    }
}

fn same_type(a: &GUID, b: &GUID) -> bool {
    (a.Data1, a.Data2, a.Data3, a.Data4) == (b.Data1, b.Data2, b.Data3, b.Data4)
}

/// A typed name takes only its own type; an untyped one takes any.
fn check_type(name: &Name, given: Option<&GUID>) -> Result<(), NTSTATUS> {
    match (&name.type_id, given) {
        (Some(want), Some(got)) if same_type(want, got) => Ok(()),
        (Some(_), _) => Err(STATUS_INVALID_PARAMETER),
        (None, _) => Ok(()),
    }
}

unsafe fn read_name(from: *const u64, mode: KPROCESSOR_MODE) -> Result<u64, NTSTATUS> {
    let from: *const [u8; 8] = opaque_ptr_const(from).cast();
    Ok(u64::from_ne_bytes(probe_read_user(from, mode)?))
}

fn status(result: Result<(), NTSTATUS>) -> NTSTATUS {
    result.err().unwrap_or(STATUS_SUCCESS)
}

// ---- system calls ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "system" fn NtCreateWnfStateName(
    StateName: *mut u64,
    NameLifetime: ULONG,
    DataScope: ULONG,
    PersistData: BOOLEAN,
    TypeId: *const GUID,
    MaximumStateSize: ULONG,
    SecurityDescriptor: PVOID,
) -> NTSTATUS {
    const CREATE_PERMANENT: ULONG = 16;
    let mode = KeGetPreviousMode();
    status((|| {
        let temporary = NameLifetime == LIFE_TEMPORARY;
        if !(LIFE_PERMANENT..=LIFE_TEMPORARY).contains(&NameLifetime)
            || DataScope > SCOPE_MACHINE
            || MaximumStateSize as usize > MAX_DATA
            || temporary && (DataScope == SCOPE_PROCESS || PersistData != 0)
        {
            return Err(STATUS_INVALID_PARAMETER);
        }
        probe_user_buffer_write(StateName.cast(), size_of::<u64>(), 1, mode)?;
        let type_id = read_type(opaque_ptr_const(TypeId), mode)?;
        if !temporary {
            privileged(CREATE_PERMANENT, mode)?;
            if NameLifetime == LIFE_PERMANENT || PersistData != 0 {
                return Err(STATUS_NOT_SUPPORTED);
            }
        }
        let security = Security::capture(SecurityDescriptor, mode)?;
        let creator = if temporary { current_process() } else { 0 };
        let value = with_state(|s| -> Result<u64, NTSTATUS> {
            let held = if temporary { s.held(creator) } else { 0 };
            let charge = Charge::new(creator, held, size_of::<Node<Name>>() + security.size())?;
            s.last_name += 1;
            let value = encode(NameLifetime, DataScope, s.last_name);
            let max = MaximumStateSize as usize;
            s.names.push(Name {
                value,
                type_id,
                max,
                security,
                creator,
                charge,
                instances: List::new(),
            })?;
            Ok(value)
        })?;
        write_user(StateName.cast(), value.to_ne_bytes(), mode)
            .inspect_err(|_| with_state(|s| s.delete_name(value)))
    })())
}

#[no_mangle]
pub unsafe extern "system" fn NtDeleteWnfStateName(StateName: *const u64) -> NTSTATUS {
    let mode = KeGetPreviousMode();
    status((|| {
        let name = read_name(StateName, mode)?;
        if decode(name)?.0 == 0 {
            return Err(STATUS_INVALID_PARAMETER);
        }
        let mut subject = Subject::current();
        with_state(|s| {
            let n = s.name(name)?;
            if n.creator != 0 && n.creator != current_process() {
                return Err(STATUS_ACCESS_DENIED);
            }
            subject.check(&n.security, DELETE, mode)?;
            s.delete_name(name);
            Ok(())
        })
    })())
}

#[no_mangle]
pub unsafe extern "system" fn NtUpdateWnfStateData(
    StateName: *const u64,
    Buffer: PVOID,
    Length: ULONG,
    TypeId: *const GUID,
    ExplicitScope: PVOID,
    MatchingChangeStamp: ULONG,
    CheckStamp: ULONG,
) -> NTSTATUS {
    let mode = KeGetPreviousMode();
    status((|| {
        let name = read_name(StateName, mode)?;
        let (_, scope) = decode(name)?;
        let len = Length as usize;
        if len > MAX_DATA {
            return Err(STATUS_INVALID_PARAMETER);
        }
        let mut data = self::Buffer::new(len)?;
        safe_copy_from_user(data.bytes().as_mut_ptr().cast(), Buffer, len, 1, mode)?;
        let type_id = read_type(opaque_ptr_const(TypeId), mode)?;
        let mut subject = Subject::current();
        let scope = explicit_scope(scope, ExplicitScope as *const u8, &subject, mode)?;
        with_state(|s| {
            let creator = s.name(name)?.creator;
            let held = if creator != 0 { s.held(creator) } else { 0 };
            let n = s.name(name)?;
            subject.check(&n.security, WNF_PUBLISH, mode)?;
            check_type(n, type_id.as_ref())?;
            if len > n.max {
                return Err(STATUS_INVALID_PARAMETER);
            }
            let i = n.instance(&scope, held)?;
            if CheckStamp != 0 && MatchingChangeStamp != i.visible() {
                return Err(STATUS_UNSUCCESSFUL);
            }
            i.data.bytes()[..len].copy_from_slice(data.bytes());
            i.len = len;
            i.present = true;
            // 0 means "never published".
            i.stamp = i.stamp.checked_add(1).unwrap_or(1);
            s.notify(name, Some(&scope), EVENT_DATA);
            Ok(())
        })
    })())
}

#[no_mangle]
pub unsafe extern "system" fn NtDeleteWnfStateData(
    StateName: *const u64,
    ExplicitScope: PVOID,
) -> NTSTATUS {
    let mode = KeGetPreviousMode();
    status((|| {
        let name = read_name(StateName, mode)?;
        let mut subject = Subject::current();
        let scope = explicit_scope(decode(name)?.1, ExplicitScope as *const u8, &subject, mode)?;
        with_state(|s| {
            let n = s.name(name)?;
            subject.check(&n.security, WNF_PUBLISH, mode)?;
            if let Some(i) = n.instances.find(|i| i.scope == scope) {
                i.present = false;
                i.len = 0;
            }
            Ok(())
        })
    })())
}

#[no_mangle]
pub unsafe extern "system" fn NtQueryWnfStateData(
    StateName: *const u64,
    TypeId: *const GUID,
    ExplicitScope: PVOID,
    ChangeStamp: *mut ULONG,
    Buffer: PVOID,
    BufferSize: *mut ULONG,
) -> NTSTATUS {
    let mode = KeGetPreviousMode();
    status((|| {
        let ChangeStamp: *mut [u8; 4] = opaque_ptr(ChangeStamp).cast();
        let BufferSize: *mut [u8; 4] = opaque_ptr(BufferSize).cast();
        let name = read_name(StateName, mode)?;
        let (_, scope) = decode(name)?;
        let type_id = read_type(opaque_ptr_const(TypeId), mode)?;
        let room = u32::from_ne_bytes(probe_read_user(BufferSize, mode)?) as usize;
        probe_user_buffer_write(BufferSize.cast(), 4, 1, mode)?;
        probe_user_buffer_write(ChangeStamp.cast(), 4, 1, mode)?;
        // At most MAX_DATA bytes are ever written.
        probe_user_buffer_write(Buffer, room.min(MAX_DATA), 1, mode)?;
        let named = !ExplicitScope.is_null();
        let mut subject = Subject::current();
        let scope = explicit_scope(scope, ExplicitScope as *const u8, &subject, mode)?;
        let mut copy = self::Buffer::new(MAX_DATA)?;
        let (stamp, len) = with_state::<Result<_, NTSTATUS>>(|s| {
            let n = s.name(name)?;
            subject.check(&n.security, WNF_SUBSCRIBE, mode)?;
            check_type(n, type_id.as_ref())?;
            Ok(match n.instances.find(|i| i.scope == scope) {
                Some(i) => {
                    copy.bytes()[..i.len].copy_from_slice(&i.data.bytes()[..i.len]);
                    (i.visible(), i.len)
                }
                // Nobody published there. That is an error only for a caller who named the place.
                None if named => return Err(STATUS_OBJECT_NAME_NOT_FOUND),
                None => (0, 0),
            })
        })?;
        write_user(ChangeStamp, stamp.to_ne_bytes(), mode)?;
        write_user(BufferSize, (len as u32).to_ne_bytes(), mode)?;
        if len > room {
            return Err(STATUS_BUFFER_TOO_SMALL);
        }
        safe_copy_to_user(Buffer, copy.bytes().as_ptr().cast(), len, 1, mode)
    })())
}

#[no_mangle]
pub unsafe extern "system" fn NtQueryWnfStateNameInformation(
    StateName: *const u64,
    NameInfoClass: ULONG,
    ExplicitScope: PVOID,
    InfoBuffer: PVOID,
    InfoBufferSize: ULONG,
) -> NTSTATUS {
    const NAME_EXISTS: ULONG = 0;
    const SUBSCRIBERS_PRESENT: ULONG = 1;
    const IS_QUIESCENT: ULONG = 2;
    let mode = KeGetPreviousMode();
    status((|| {
        let name = read_name(StateName, mode)?;
        let (_, scope) = decode(name)?;
        if NameInfoClass > IS_QUIESCENT {
            return Err(STATUS_INVALID_INFO_CLASS);
        }
        if InfoBufferSize < 4 {
            return Err(STATUS_INVALID_PARAMETER);
        }
        let mut subject = Subject::current();
        let scope = explicit_scope(scope, ExplicitScope as *const u8, &subject, mode)?;
        let answer = with_state::<Result<_, NTSTATUS>>(|s| {
            let found = s.name(name);
            // Whether a name exists is no secret, and the one question a missing name answers.
            if NameInfoClass == NAME_EXISTS {
                return Ok(found.is_ok());
            }
            subject.check(&found?.security, WNF_PUBLISH, mode)?;
            let mut subscribers = s
                .subscriptions
                .iter_mut()
                .filter(|x| x.name == name && x.scope == scope);
            Ok(match NameInfoClass {
                SUBSCRIBERS_PRESENT => subscribers.next().is_some(),
                // Windows said 1 in every state I could make, including right after a publish to
                // a slow subscriber; by its name, nothing is left to deliver.
                _ => subscribers.all(|x| x.pending & EVENT_DATA == 0),
            })
        })?;
        write_user(InfoBuffer.cast(), u32::from(answer).to_ne_bytes(), mode)
    })())
}

#[no_mangle]
pub unsafe extern "system" fn NtSubscribeWnfStateChange(
    StateName: *const u64,
    ChangeStamp: ULONG,
    EventMask: ULONG,
    SubscriptionId: *mut u64,
) -> NTSTATUS {
    let mode = KeGetPreviousMode();
    status((|| {
        let name = read_name(StateName, mode)?;
        let (_, scope) = decode(name)?;
        if EventMask & !0x1F != 0 {
            return Err(STATUS_INVALID_PARAMETER);
        }
        // Notice of other subscribers and publishers coming and going.
        if EventMask & !(EVENT_DATA | EVENT_NAME_DELETED) != 0 {
            return Err(STATUS_NOT_SUPPORTED);
        }
        let SubscriptionId: *mut [u8; 8] = opaque_ptr(SubscriptionId).cast();
        if !SubscriptionId.is_null() {
            probe_user_buffer_write(SubscriptionId.cast(), 8, 1, mode)?;
        }
        let mut subject = Subject::current();
        let scope = own_scope(scope, &subject)?;
        let process = current_process();
        let id = with_state::<Result<_, NTSTATUS>>(|s| {
            let n = s.name(name)?;
            subject.check(&n.security, WNF_SUBSCRIBE, mode)?;
            let type_id = n.type_id.unwrap_or(guid(&[0; 16]));
            let newer = n
                .instances
                .find(|i| i.scope == scope)
                .is_some_and(|i| i.visible() > ChangeStamp);
            let pending = if newer { EVENT_DATA & EventMask } else { 0 };
            let id = match s
                .subscriptions
                .find(|x| x.process == process && x.name == name)
            {
                Some(x) => {
                    x.mask = EventMask;
                    x.pending |= pending;
                    x.id
                }
                None => {
                    s.last_id += 1;
                    let id = s.last_id;
                    s.subscriptions.push(Subscription {
                        process,
                        id,
                        name,
                        scope,
                        type_id,
                        mask: EventMask,
                        pending,
                        outstanding: 0,
                    })?;
                    id
                }
            };
            if pending != 0 {
                signal(&mut s.listeners, process);
            }
            Ok(id)
        })?;
        if SubscriptionId.is_null() {
            return Ok(());
        }
        write_user(SubscriptionId, id.to_ne_bytes(), mode)
    })())
}

#[no_mangle]
pub unsafe extern "system" fn NtUnsubscribeWnfStateChange(StateName: *const u64) -> NTSTATUS {
    let mode = KeGetPreviousMode();
    status((|| {
        let name = read_name(StateName, mode)?;
        decode(name)?;
        let process = current_process();
        with_state(|s| {
            let mut found = false;
            s.subscriptions.retain(|x| {
                let this = x.process == process && x.name == name;
                found |= this;
                !this
            });
            if found {
                Ok(())
            } else {
                Err(STATUS_OBJECT_NAME_NOT_FOUND)
            }
        })
    })())
}

#[no_mangle]
pub unsafe extern "system" fn NtSetWnfProcessNotificationEvent(
    NotificationEvent: HANDLE,
) -> NTSTATUS {
    const EVENT_MODIFY_STATE: ULONG = 2;
    let mut event: PVOID = null_mut();
    let found = ObReferenceObjectByHandle(
        opaque_ptr(NotificationEvent),
        EVENT_MODIFY_STATE,
        crate::event::ExEventObjectType,
        KeGetPreviousMode(),
        &mut event,
        null_mut(),
    );
    if found < 0 {
        return found;
    }
    let process = current_process();
    // From here the reference is the listener's, which gives it back when it is dropped. That is
    // after the lock is released if it is refused, so that a last reference is not dropped under it.
    let mut listener = Some(Listener {
        process,
        event: event.cast(),
    });
    status(with_state(|s| {
        if s.listeners.find(|l| l.process == process).is_some() {
            return Err(STATUS_ALREADY_REGISTERED);
        }
        if let Some(listener) = listener.take() {
            s.listeners.push(listener)?;
        }
        if s.subscriptions
            .find(|x| x.process == process && x.pending != 0)
            .is_some()
        {
            signal(&mut s.listeners, process);
        }
        Ok(())
    }))
}

/// Answer the last delivery, if one is given, and take the next. STATUS_NO_MORE_ENTRIES when
/// there is none. The status a subscriber returned is not used.
#[no_mangle]
pub unsafe extern "system" fn NtGetCompleteWnfStateSubscription(
    OldStateName: *const u64,
    OldSubscriptionId: *const u64,
    OldEventMask: ULONG,
    _OldStatus: ULONG,
    Descriptor: PVOID,
    DescriptorSize: ULONG,
) -> NTSTATUS {
    let mode = KeGetPreviousMode();
    status((|| {
        let answered = if OldStateName.is_null() || OldSubscriptionId.is_null() {
            None
        } else {
            Some((
                read_name(OldStateName, mode)?,
                read_name(OldSubscriptionId, mode)?,
            ))
        };
        let room = (DescriptorSize as usize).min(HEADER + MAX_DATA);
        probe_user_buffer_write(Descriptor, room, 1, mode)?;
        let mut copy = self::Buffer::new(MAX_DATA)?;
        let process = current_process();
        let next = with_state(|s| {
            if let Some((name, id)) = answered {
                let known = s
                    .subscriptions
                    .find(|x| x.process == process && x.name == name && x.id == id);
                match known {
                    Some(x) if x.outstanding & OldEventMask != 0 => x.outstanding &= !OldEventMask,
                    // Unsubscribed while its callback ran.
                    None => {}
                    Some(_) => return Err(STATUS_INVALID_PARAMETER),
                }
            }
            let names = &mut s.names;
            for x in s
                .subscriptions
                .iter_mut()
                .filter(|x| x.process == process && x.pending != 0)
            {
                if room < HEADER {
                    return Err(STATUS_BUFFER_TOO_SMALL);
                }
                let mut d = Delivery {
                    id: x.id,
                    name: x.name,
                    stamp: 0,
                    size: 0,
                    mask: EVENT_DATA,
                    type_id: x.type_id,
                    offset: HEADER as u32,
                };
                if x.pending & EVENT_NAME_DELETED != 0 {
                    // Whatever else was pending went with the name.
                    d.mask = EVENT_NAME_DELETED;
                    x.pending = 0;
                } else {
                    let current = names
                        .find(|n| n.value == x.name)
                        .and_then(|n| n.instances.find(|i| i.scope == x.scope));
                    let Some(i) = current.filter(|i| i.present) else {
                        x.pending = 0; // Deleted before it was collected.
                        continue;
                    };
                    if HEADER + i.len > room {
                        return Err(STATUS_BUFFER_TOO_SMALL);
                    }
                    copy.bytes()[..i.len].copy_from_slice(&i.data.bytes()[..i.len]);
                    (d.stamp, d.size) = (i.stamp, i.len as u32);
                    x.pending &= !EVENT_DATA;
                }
                x.outstanding |= d.mask;
                return Ok(d);
            }
            Err(STATUS_NO_MORE_ENTRIES)
        })?;
        // `Delivery` has no padding: 8+8+4+4+4+16+4.
        safe_copy_to_user(Descriptor, (&raw const next).cast(), HEADER, 1, mode)?;
        safe_copy_to_user(
            Descriptor.cast::<Delivery>().wrapping_add(1).cast(),
            copy.bytes().as_ptr().cast(),
            next.size as usize,
            1,
            mode,
        )
    })())
}
