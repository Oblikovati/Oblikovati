// SPDX-License-Identifier: GPL-2.0-only
//! Serialize desktop head unit tests that touch Dear ImGui's process-global context.
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard};

static HEAD_CONTEXT_LOCK: Mutex<()> = Mutex::new(());
thread_local! {
    static HEAD_LEASE_DEPTH: Cell<usize> = const { Cell::new(0) };
    static HEAD_LEASE_GUARD: RefCell<Option<MutexGuard<'static, ()>>> = const { RefCell::new(None) };
}

/// Thread-bound guard serializing unit tests that instantiate `GuiFrameEngine`.
pub(crate) struct HeadContextLease {
    _thread_bound: PhantomData<Rc<()>>,
}

/// Acquire the process-wide head test context lease, allowing nested re-entry on one thread.
pub(crate) fn acquire() -> HeadContextLease {
    HEAD_LEASE_DEPTH.with(|depth| {
        if depth.get() == 0 {
            let guard = HEAD_CONTEXT_LOCK
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            HEAD_LEASE_GUARD.with(|slot| *slot.borrow_mut() = Some(guard));
        }
        depth.set(depth.get() + 1);
    });
    HeadContextLease {
        _thread_bound: PhantomData,
    }
}

impl Drop for HeadContextLease {
    fn drop(&mut self) {
        HEAD_LEASE_DEPTH.with(|depth| {
            let next = depth.get() - 1;
            depth.set(next);
            if next == 0 {
                HEAD_LEASE_GUARD.with(|slot| drop(slot.borrow_mut().take()));
            }
        });
    }
}
