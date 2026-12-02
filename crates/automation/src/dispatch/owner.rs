// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use std::panic::{AssertUnwindSafe, catch_unwind};
impl<W: DispatchWakeup> OwnerDispatch<W> {
    /// Run at most the frame budget; zero drains the current admission snapshot, not future arrivals.
    /// Example: `owner.drain(32, &host)?;` keeps the borrowed model on its own thread.
    pub fn drain<C: Caller>(&mut self, limit: usize, caller: &C) -> Result<usize, Error> {
        self.drain_ready(limit, caller, |_, _| true)
    }
    /// Run at most the frame budget, deferring requests for which `ready` returns `false` (#4083).
    pub fn drain_ready<C: Caller, F>(
        &mut self,
        limit: usize,
        caller: &C,
        mut ready: F,
    ) -> Result<usize, Error>
    where
        F: FnMut(&str, &[u8]) -> bool,
    {
        let pending = self.pending()?;
        let budget = drain_budget(limit, pending);
        let mut ran = 0;
        for _ in 0..budget {
            let Some(request) = self.take_ready_request(&mut ready)? else {
                break;
            };
            let _guard = ActiveRequestGuard {
                shared: &self.shared,
            };
            let healthy = execute_request(caller, request);
            drop(_guard);
            ran += 1;
            if !healthy {
                self.close();
                break;
            }
        }
        Ok(ran)
    }
    /// Inspect queued requests without capturing model state; example: `owner.pending()?`.
    pub fn pending(&self) -> Result<usize, Error> {
        Ok(self.shared.lock("pending count")?.requests.len())
    }
    /// Report the currently executing owner request and its elapsed time, if any (#4217).
    pub fn in_progress(&self) -> Result<Option<(String, Duration)>, Error> {
        self.shared.in_progress_snapshot("in-progress query")
    }
    fn take_ready_request(
        &self,
        ready: &mut impl FnMut(&str, &[u8]) -> bool,
    ) -> Result<Option<QueuedRequest>, Error> {
        let mut status = self.shared.lock("owner drain")?;
        let mut index = 0;
        while index < status.requests.len() {
            if status.requests[index].state.load(Ordering::Acquire) != STATE_QUEUED {
                status.requests.remove(index);
                self.shared.capacity_available.notify_one();
                continue;
            }
            if !ready(
                &status.requests[index].method,
                &status.requests[index].arguments,
            ) {
                index += 1;
                continue;
            }
            let Some(request) = status.requests.remove(index) else {
                break;
            };
            self.shared.capacity_available.notify_one();
            if request
                .state
                .compare_exchange(
                    STATE_QUEUED,
                    STATE_RUNNING,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                )
                .is_ok()
            {
                status.active = Some(ActiveRequest {
                    method: request.method.clone(),
                    started: Instant::now(),
                });
                return Ok(Some(request));
            }
        }
        Ok(None)
    }
    /// Stop admission and release all undrained waiters; repeated close is harmless.
    /// Example: `owner.close()` after the add-in deactivation phase.
    pub fn close(&mut self) {
        self.shared.close();
    }
}
impl<W: DispatchWakeup> Drop for OwnerDispatch<W> {
    fn drop(&mut self) {
        self.shared.close();
    }
}
fn execute_request<C: Caller>(caller: &C, request: QueuedRequest) -> bool {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        caller.call(&request.method, &request.arguments)
    }));
    let (reply, healthy) = match outcome {
        Ok(reply) => (reply, true),
        Err(_) => (
            Err(Error(format!(
                "dispatch method {:?} panicked: expected a normal host result; admission stopped",
                request.method
            ))),
            false,
        ),
    };
    // An abandoned waiter cannot block the owner or revoke an already accepted request.
    let _ = request.reply.send(reply);
    healthy
}

fn drain_budget(limit: usize, pending: usize) -> usize {
    if limit == 0 {
        return pending;
    }
    limit.min(pending)
}

struct ActiveRequestGuard<'a, W> {
    shared: &'a SharedQueue<W>,
}

impl<W> Drop for ActiveRequestGuard<'_, W> {
    fn drop(&mut self) {
        let mut status = self
            .shared
            .status
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        status.active = None;
    }
}
