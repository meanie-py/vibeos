//! Exercise the production address scope. Assume native mutual exclusion
//! and normal return on the acquiring thread.
#[path = "../../ntoskrnl-rust/src/ARM3/vad_access.rs"]
mod vad_access;

use loom::sync::{Arc, Mutex, MutexGuard};
use loom::thread;
use std::cell::RefCell;

struct Tree {
    deleted: bool,
    generation: usize,
}

struct Process {
    address: Mutex<Tree>,
    published: Mutex<bool>,
}

struct Insert<'a> {
    process: &'a Process,
    hold: RefCell<Option<MutexGuard<'a, Tree>>>,
}

// SAFETY: this backend represents one pending insertion. Keep the address
// mutex from the deletion check through commit, nesting the working set
// mutex for publication in the same order as teardown.
unsafe impl vad_access::Backend for Insert<'_> {
    type Cursor = usize;
    type Error = ();
    type Output = ();

    unsafe fn enter_and_check(&self) -> bool {
        let guard = self.process.address.lock().unwrap();
        let live = !guard.deleted;
        assert!(self.hold.replace(Some(guard)).is_none());
        live
    }

    unsafe fn leave(&self) {
        drop(self.hold.take().unwrap());
    }

    unsafe fn search(&self) -> Result<usize, ()> {
        let hold = self.hold.borrow();
        let tree = hold.as_ref().unwrap();
        assert!(!tree.deleted);
        Ok(tree.generation)
    }

    unsafe fn publish(&self, cursor: usize) {
        let mut hold = self.hold.borrow_mut();
        let tree = hold.as_mut().unwrap();
        let mut published = self.process.published.lock().unwrap();
        assert!(!tree.deleted && !*published);
        assert_eq!(cursor, tree.generation);
        tree.generation += 1;
        *published = true;
    }
}

#[test]
fn deletion_observes_every_successful_insertion() {
    loom::model(|| {
        let process = Arc::new(Process {
            address: Mutex::new(Tree {
                deleted: false,
                generation: 0,
            }),
            published: Mutex::new(false),
        });
        let other = process.clone();
        let teardown = thread::spawn(move || {
            let mut tree = other.address.lock().unwrap();
            tree.deleted = true;
            let mut published = other.published.lock().unwrap();
            tree.generation += 1;
            std::mem::take(&mut *published)
        });

        let insert = Insert {
            process: &process,
            hold: RefCell::new(None),
        };
        // SAFETY: process outlives both threads and the body accesses
        // the tree only through this address scope.
        let result = unsafe {
            vad_access::with_live(insert, |space| {
                let position = space.search().unwrap();
                thread::yield_now();
                space.insert(position)
            })
        };
        assert_eq!(result.is_some(), teardown.join().unwrap());
        assert!(process.address.lock().unwrap().deleted);
        assert!(!*process.published.lock().unwrap());
    });
}
