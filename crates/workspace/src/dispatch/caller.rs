// SPDX-License-Identifier: GPL-2.0-only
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
        if thread::current().id() == self.shared.owner {
            return Err(Error(format!(
                "dispatch method {method:?}: expected a worker caller; synchronous owner reentry is refused"
            )));
        }
        let deadline = self.deadline(method)?;
        let (reply, response) = mpsc::channel();
        let state = Arc::new(AtomicU8::new(STATE_QUEUED));
        let queued = QueuedRequest {
            id: 0,
            method: method.into(),
            arguments: request.to_vec(),
            reply,
            state: Arc::clone(&state),
        };
        let id = self.enqueue(queued, deadline)?;
        self.wait_reply(method, id, state, response, deadline)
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
    fn deadline(&self, method: &str) -> Result<Instant, Error> {
        Instant::now().checked_add(self.shared.timeout).ok_or_else(|| Error(format!(
            "dispatch method {method:?} timeout {:?}: expected a representable monotonic deadline", self.shared.timeout
        )))
    }
    fn enqueue(&self, mut request: QueuedRequest, deadline: Instant) -> Result<u64, Error> {
        let method = request.method.clone();
        let mut status = self.shared.lock(&method)?;
        while !status.closed && status.requests.len() >= self.shared.capacity {
            status = self.shared.wait_capacity(status, deadline, &method)?;
        }
        if status.closed {
            return Err(self.shared.closed_error(&method));
        }
        if Instant::now() >= deadline {
            return Err(self.shared.timeout_error(&method, false));
        }
        let id = status.next_id;
        status.next_id = status.next_id.wrapping_add(1);
        request.id = id;
        status.requests.push_back(request);
        drop(status);
        // Admission is complete before wakeup. Failure cannot revoke the accepted mutation (#1493).
        self.shared.wakeup.wake().map_err(|cause| Error(format!(
            "dispatch method {method:?} wake failed: {cause}; expected an owner signal; accepted request may still execute"
        )))?;
        Ok(id)
    }
    fn wait_reply(
        &self,
        method: &str,
        id: u64,
        state: Arc<AtomicU8>,
        response: Receiver<Result<Vec<u8>, Error>>,
        deadline: Instant,
    ) -> Result<Vec<u8>, Error> {
        match response.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(reply) => reply,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // Cancel queued requests before execution; if the owner already started running
                // this request, wait for its completion so model state and caller never diverge (#4210).
                let mut status = self.shared.lock(method)?;
                if state
                    .compare_exchange(
                        STATE_QUEUED,
                        STATE_CANCELLED,
                        Ordering::AcqRel,
                        Ordering::Acquire,
                    )
                    .is_ok()
                {
                    if let Some(pos) = status.requests.iter().position(|req| req.id == id) {
                        status.requests.remove(pos);
                        self.shared.capacity_available.notify_one();
                    }
                    let error = self
                        .shared
                        .timeout_cancelled_error(method, status.active.as_ref());
                    drop(status);
                    return Err(error);
                }
                drop(status);
                match response.recv() {
                    Ok(reply) => reply,
                    Err(_) => Err(self.shared.closed_error(method)),
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(self.shared.closed_error(method)),
        }
    }
}
