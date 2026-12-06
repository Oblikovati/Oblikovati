// SPDX-License-Identifier: GPL-2.0-only
//! Worker-side bounded [`QueuedCaller`] implementation for cross-thread dispatch.

use super::*;

/// Cloneable worker transport; only copied method names and payload bytes cross to the owner.
pub struct QueuedCaller<W: DispatchWakeup> {
    pub(super) shared: Arc<SharedQueue<W>>,
}

impl<W: DispatchWakeup> Clone for QueuedCaller<W> {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

impl<W: DispatchWakeup> Caller for QueuedCaller<W> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        self.reject_owner_reentry(method)?;
        let deadline = self.deadline(method)?;
        let (reply, response) = mpsc::channel();
        let state = Arc::new(AtomicU8::new(STATE_QUEUED));
        let queued = build_request(method, request, reply, Arc::clone(&state));
        let id = self.enqueue(queued, deadline)?;
        self.wait_reply(method, id, state, response, deadline)
    }
}

fn build_request(
    method: &str,
    request: &[u8],
    reply: Sender<Result<Vec<u8>, Error>>,
    state: Arc<AtomicU8>,
) -> QueuedRequest {
    QueuedRequest {
        id: 0,
        method: method.into(),
        arguments: request.to_vec(),
        reply,
        state,
    }
}

impl<W: DispatchWakeup> QueuedCaller<W> {
    /// Report the currently executing owner request and its elapsed duration, if any (#4217).
    pub fn in_progress(&self) -> Result<Option<(String, Duration)>, Error> {
        self.shared.in_progress_snapshot("in-progress query")
    }

    /// Signal the owner loop when background work finishes without enqueueing a call (#4083).
    pub fn wake(&self) -> Result<(), String> {
        self.shared.wakeup.wake()
    }

    fn reject_owner_reentry(&self, method: &str) -> Result<(), Error> {
        if thread::current().id() == self.shared.owner {
            return Err(Error(format!(
                "dispatch method {method:?}: expected a worker caller; synchronous owner reentry is refused"
            )));
        }
        Ok(())
    }

    fn deadline(&self, method: &str) -> Result<Instant, Error> {
        Instant::now()
            .checked_add(self.shared.timeout)
            .ok_or_else(|| {
                Error(format!(
                    "dispatch method {method:?} timeout {:?}: expected a representable monotonic deadline",
                    self.shared.timeout
                ))
            })
    }

    fn enqueue(&self, request: QueuedRequest, deadline: Instant) -> Result<u64, Error> {
        let method = request.method.clone();
        let id = self.admit_request(request, deadline, &method)?;
        self.signal_owner(&method)?;
        Ok(id)
    }

    fn admit_request(
        &self,
        mut request: QueuedRequest,
        deadline: Instant,
        method: &str,
    ) -> Result<u64, Error> {
        let mut status = self.shared.lock(method)?;
        while !status.closed && status.requests.len() >= self.shared.capacity {
            status = self.shared.wait_capacity(status, deadline, method)?;
        }
        self.validate_admission(&status, deadline, method)?;
        let id = status.next_id;
        status.next_id = status.next_id.wrapping_add(1);
        request.id = id;
        status.requests.push_back(request);
        Ok(id)
    }

    fn validate_admission(
        &self,
        status: &QueueStatus,
        deadline: Instant,
        method: &str,
    ) -> Result<(), Error> {
        if status.closed {
            return Err(self.shared.closed_error(method));
        }
        if Instant::now() >= deadline {
            return Err(self.shared.timeout_error(method, false));
        }
        Ok(())
    }

    fn signal_owner(&self, method: &str) -> Result<(), Error> {
        // Admission is complete before wakeup. Failure cannot revoke the accepted mutation (#1493).
        self.shared.wakeup.wake().map_err(|cause| {
            Error(format!(
                "dispatch method {method:?} wake failed: {cause}; expected an owner signal; accepted request may still execute"
            ))
        })
    }

    fn wait_reply(
        &self,
        method: &str,
        id: u64,
        state: Arc<AtomicU8>,
        response: Receiver<Result<Vec<u8>, Error>>,
        deadline: Instant,
    ) -> Result<Vec<u8>, Error> {
        let remaining = deadline.saturating_duration_since(Instant::now());
        match response.recv_timeout(remaining) {
            Ok(reply) => reply,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                self.handle_timeout(method, id, state, response)
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(self.shared.closed_error(method)),
        }
    }

    fn handle_timeout(
        &self,
        method: &str,
        id: u64,
        state: Arc<AtomicU8>,
        response: Receiver<Result<Vec<u8>, Error>>,
    ) -> Result<Vec<u8>, Error> {
        if let Some(err) = self.try_cancel_queued(method, id, &state)? {
            return Err(err);
        }
        response
            .recv()
            .unwrap_or_else(|_| Err(self.shared.closed_error(method)))
    }

    fn try_cancel_queued(
        &self,
        method: &str,
        id: u64,
        state: &AtomicU8,
    ) -> Result<Option<Error>, Error> {
        let mut status = self.shared.lock(method)?;
        let exchanged = state.compare_exchange(
            STATE_QUEUED,
            STATE_CANCELLED,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
        if exchanged.is_err() {
            return Ok(None);
        }
        self.remove_cancelled(&mut status, id);
        let active = status.active.as_ref();
        Ok(Some(self.shared.timeout_cancelled_error(method, active)))
    }

    fn remove_cancelled(&self, status: &mut QueueStatus, id: u64) {
        if let Some(pos) = status.requests.iter().position(|req| req.id == id) {
            status.requests.remove(pos);
            self.shared.capacity_available.notify_one();
        }
    }
}
