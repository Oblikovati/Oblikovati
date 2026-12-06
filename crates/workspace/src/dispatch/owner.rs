// SPDX-License-Identifier: GPL-2.0-only
//! Owner-thread drain loop for [`OwnerDispatch`].

use super::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

impl<W: DispatchWakeup> OwnerDispatch<W> {
    /// Run at most the frame budget; zero drains the current admission snapshot, not future arrivals.
    pub fn drain<C: Caller>(&mut self, limit: usize, caller: &C) -> Result<usize, Error> {
        self.drain_ready(limit, caller, |_, _| true)
    }

    /// Run at most the frame budget, deferring requests for which `ready` returns `false` (#4083).
    pub fn drain_ready<C: Caller, F: FnMut(&str, &[u8]) -> bool>(
        &mut self,
        limit: usize,
        caller: &C,
        mut ready: F,
    ) -> Result<usize, Error> {
        let budget = drain_budget(limit, self.pending()?);
        let mut ran = 0;
        while ran < budget {
            let Some(request) = self.take_ready_request(&mut ready)? else {
                break;
            };
            ran += 1;
            if !self.run_guarded(caller, request) {
                self.close();
                break;
            }
        }
        Ok(ran)
    }

    /// Inspect queued requests without capturing model state.
    pub fn pending(&self) -> Result<usize, Error> {
        Ok(self.shared.lock("pending count")?.requests.len())
    }

    /// Report the currently executing owner request and its elapsed time, if any (#4217).
    pub fn in_progress(&self) -> Result<Option<(String, Duration)>, Error> {
        self.shared.in_progress_snapshot("in-progress query")
    }

    /// Stop admission and release all undrained waiters; repeated close is harmless.
    pub fn close(&mut self) {
        self.shared.close();
    }

    fn run_guarded<C: Caller>(&self, caller: &C, request: QueuedRequest) -> bool {
        let _guard = ActiveRequestGuard {
            shared: &self.shared,
        };
        execute_request(caller, request)
    }

    fn take_ready_request(
        &self,
        ready: &mut impl FnMut(&str, &[u8]) -> bool,
    ) -> Result<Option<QueuedRequest>, Error> {
        let mut status = self.shared.lock("owner drain")?;
        let mut index = 0;
        while index < status.requests.len() {
            if let Some(req) = self.try_claim_slot(&mut status, &mut index, ready) {
                return Ok(Some(req));
            }
        }
        Ok(None)
    }

    fn try_claim_slot(
        &self,
        status: &mut QueueStatus,
        index: &mut usize,
        ready: &mut impl FnMut(&str, &[u8]) -> bool,
    ) -> Option<QueuedRequest> {
        if self.prune_if_cancelled(status, *index) {
            return None;
        }
        let item = &status.requests[*index];
        if !ready(&item.method, &item.arguments) {
            *index += 1;
            return None;
        }
        let request = status.requests.remove(*index)?;
        self.shared.capacity_available.notify_one();
        claim_for_execution(status, request)
    }

    fn prune_if_cancelled(&self, status: &mut QueueStatus, index: usize) -> bool {
        if status.requests[index].state.load(Ordering::Acquire) == STATE_QUEUED {
            return false;
        }
        status.requests.remove(index);
        self.shared.capacity_available.notify_one();
        true
    }
}

fn claim_for_execution(status: &mut QueueStatus, request: QueuedRequest) -> Option<QueuedRequest> {
    let claimed = request
        .state
        .compare_exchange(
            STATE_QUEUED,
            STATE_RUNNING,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .is_ok();
    if !claimed {
        return None;
    }
    status.active = Some(ActiveRequest {
        method: request.method.clone(),
        started: Instant::now(),
    });
    Some(request)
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
        Err(_) => (panic_reply(&request.method), false),
    };
    let _ = request.reply.send(reply);
    healthy
}

fn panic_reply(method: &str) -> Result<Vec<u8>, Error> {
    Err(Error(format!(
        "dispatch method {method:?} panicked: expected a normal host result; admission stopped"
    )))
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
