//! Exercise the shipping session chain with private, heap-backed records.
//! Only fields the chain uses are modeled. No mutex or kernel ABI is simulated.
extern crate std;
use self::std::boxed::Box;
use core::ptr::null_mut;

type PLUID = *mut LUID;
type LUID = u64;
type NTSTATUS = i32;
type PDEVICE_MAP = *mut u8;
type PSEP_LOGON_SESSION_REFERENCES = *mut Session;
type PSEP_LOGON_SESSION_TERMINATED_NOTIFICATION = *mut ();
const STATUS_BAD_LOGON_SESSION_STATE: NTSTATUS = 0xC0000104_u32 as i32;
const STATUS_NO_SUCH_LOGON_SESSION: NTSTATUS = 0xC000005F_u32 as i32;
struct Session {
    Next: *mut Session,
    LogonId: LUID,
    ReferenceCount: u32,
    pDeviceMap: PDEVICE_MAP,
}

unsafe fn RtlEqualLuid(a: *const LUID, b: *const LUID) -> u8 {
    // SAFETY: the model supplies live IDs and exclusive records.
    unsafe { u8::from(*a == *b) }
}

/// The kernel prints here; these tests check only the chain.
macro_rules! DPRINT1 {
    ($fmt:expr $(, $arg:expr)* $(,)?) => {{ $(let _ = $arg;)* }};
}

#[path = "../../../se-rust/src/srm/logons.rs"]
mod logons;

fn lifecycle(target: usize) {
    let mut db = logons::LogonDb::new();
    let mut ids = [1, 2, 3];
    let mut map = 0;
    let map = &raw mut map;
    let mut records = [null_mut(); 3];
    // SAFETY: the whole chain is private. We free records only after
    // successful removal, then look up every ID after every free.
    unsafe {
        for i in 0..3 {
            let record = Box::into_raw(Box::new(Session {
                Next: null_mut(),
                LogonId: ids[i],
                ReferenceCount: if i == target { 2 } else { 0 },
                pDeviceMap: if i == target { map } else { null_mut() },
            }));
            assert!(db.insert(record));
            records[i] = record;
        }
        let id = &raw mut ids[target];
        assert!(db.remove(id, |_| panic!("busy")).err() == Some(STATUS_BAD_LOGON_SESSION_STATE));
        assert!(db.release(id).unwrap().is_none());
        assert!((*records[target]).pDeviceMap == map);
        let cleanup = db.release(id).unwrap().unwrap();
        assert!((*records[target]).pDeviceMap.is_null());
        assert!(db.release(id).err() == Some(STATUS_BAD_LOGON_SESSION_STATE));
        assert!(db.remove(id, |_| Err(-3)).err() == Some(-3));
        assert!(db.find(id) == records[target]);

        for step in 0..3 {
            let i = (target + step) % 3;
            let removed = db
                .remove(&raw mut ids[i], |m| {
                    assert!(m.is_null());
                    Ok(())
                })
                .unwrap();
            assert!(removed == records[i]);
            drop(Box::from_raw(removed));
            records[i] = null_mut();
            for j in 0..3 {
                assert!(db.find(&raw mut ids[j]) == records[j]);
            }
        }
        assert!(db.remove(id, |_| panic!("absent")).err() == Some(STATUS_NO_SUCH_LOGON_SESSION));
        assert!(cleanup.0 == *id && cleanup.1 == map);
    }
}

#[test]
fn release_before_deletion() {
    for i in 0..3 {
        lifecycle(i);
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(5)]
fn session_membership() {
    lifecycle(usize::from(kani::any::<u8>() % 3));
}
