//! Another GUI thread can destroy a window while USER is released.
//! Model the lock and handle table, using the shipping transition itself.
#[allow(dead_code)]
#[path = "../../win32k-rust/src/scoped.rs"]
mod scoped;

use core::{cell::RefCell, ptr::NonNull};
use loom::sync::{Arc, Mutex};
use loom::thread;

struct Table {
    installed: bool,
    refs: usize,
}
type Object<'a> = RefCell<Option<loom::sync::MutexGuard<'a, Table>>>;

unsafe fn push(p: *mut Object<'_>, _: *mut ()) {
    // SAFETY: the frame holds USER on entry.
    unsafe { (*p).borrow_mut().as_mut().unwrap().refs += 1 };
}
unsafe fn pop(p: *mut Object<'_>) {
    // SAFETY: USER must be reacquired before returning.
    unsafe { (*p).borrow_mut().as_mut().unwrap().refs -= 1 };
}
unsafe fn resolve<'a>(p: *mut Object<'a>) -> *mut Object<'a> {
    // SAFETY: the test keeps the handle slot alive through dispatch.
    if unsafe { (*p).borrow().as_ref().unwrap().installed } {
        p
    } else {
        core::ptr::null_mut()
    }
}

#[test]
fn destroy_during_callout() {
    loom::model(|| {
        let table = Arc::new(Mutex::new(Table {
            installed: true,
            refs: 1,
        }));
        let mut current = RefCell::new(Some(table.lock().unwrap()));
        let handle = &raw mut current;
        let other = table.clone();
        let destroy = thread::spawn(move || {
            let mut lock = other.lock().unwrap();
            lock.installed = false;
            lock.refs -= 1;
        });
        // SAFETY: only the dispatching thread can access this local
        // guard slot. The competing owner accesses the table under USER.
        unsafe {
            scoped::with_window(
                handle,
                NonNull::new_unchecked(handle),
                (),
                push,
                pop,
                |ticket| {
                    scoped::outside_user(
                        || drop(current.take()),
                        || {
                            current.replace(Some(table.lock().unwrap()));
                        },
                        thread::yield_now,
                    );
                    let live = ticket.revalidate(resolve).is_some();
                    let lock = current.borrow();
                    let state = lock.as_ref().unwrap();
                    assert_eq!(live, state.installed);
                    assert_eq!(state.refs, 1 + usize::from(live));
                },
            );
        }
        drop(current);
        destroy.join().unwrap();
        assert_eq!(table.lock().unwrap().refs, 0);
    });
}
