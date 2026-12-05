// SPDX-License-Identifier: GPL-2.0-only
//! Bounded copied requests; model state stays in the owner-thread `Caller` supplied to drain.

use oblikovati_api::{Error, client::Caller};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    collections::VecDeque,
    marker::PhantomData,
    rc::Rc,
    sync::{
        Arc, Condvar, Mutex, MutexGuard,
        atomic::{AtomicU8, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread::{self, ThreadId},
    time::{Duration, Instant},
};

mod caller;
mod owner;
mod shared;

pub use caller::QueuedCaller;

/// Wake an idle owner after admission; implementations must not block or panic.
pub trait DispatchWakeup: Send + Sync + 'static {
    fn wake(&self) -> Result<(), String>;
}

/// Explicit polling mode for headless/CLI owners that drain without native window wakeups.
pub struct PollingDispatchWakeup;

impl DispatchWakeup for PollingDispatchWakeup {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

const STATE_QUEUED: u8 = 0;
const STATE_RUNNING: u8 = 1;
const STATE_CANCELLED: u8 = 2;

struct QueuedRequest {
    id: u64,
    method: String,
    arguments: Vec<u8>,
    reply: Sender<Result<Vec<u8>, Error>>,
    state: Arc<AtomicU8>,
}

struct ActiveRequest {
    method: String,
    started: Instant,
}

struct QueueStatus {
    closed: bool,
    next_id: u64,
    requests: VecDeque<QueuedRequest>,
    active: Option<ActiveRequest>,
}

struct SharedQueue<W> {
    status: Mutex<QueueStatus>,
    capacity_available: Condvar,
    capacity: usize,
    timeout: Duration,
    owner: ThreadId,
    wakeup: W,
}

/// A non-Send drain capability, created and used on the model owner thread.
/// ```compile_fail
/// use oblikovati_workspace::dispatch::{owner_dispatch, PollingDispatchWakeup};
/// let (mut owner, _) = owner_dispatch(1, std::time::Duration::from_secs(1), PollingDispatchWakeup);
/// std::thread::spawn(move || owner.close());
/// ```
pub struct OwnerDispatch<W: DispatchWakeup> {
    shared: Arc<SharedQueue<W>>,
    owner_thread: PhantomData<Rc<()>>,
}

/// Create bounded admission and a typed-client transport; zero capacity clamps to one.
pub fn owner_dispatch<W: DispatchWakeup>(
    capacity: usize,
    timeout: Duration,
    wakeup: W,
) -> (OwnerDispatch<W>, QueuedCaller<W>) {
    let shared = Arc::new(SharedQueue {
        status: Mutex::new(QueueStatus {
            closed: false,
            next_id: 1,
            requests: VecDeque::new(),
            active: None,
        }),
        capacity_available: Condvar::new(),
        capacity: capacity.max(1),
        timeout,
        owner: thread::current().id(),
        wakeup,
    });
    let owner = OwnerDispatch {
        shared: Arc::clone(&shared),
        owner_thread: PhantomData,
    };
    (owner, QueuedCaller { shared })
}

/// Decode a canonical JSON wire argument object (or null -> `Default`).
pub fn decode_wire_arguments<T: DeserializeOwned + Default>(
    method: &str,
    request: &[u8],
) -> Result<T, Error> {
    serde_json::from_slice::<serde_json::Value>(request)
        .and_then(|value| {
            if !value.is_object() && !value.is_null() {
                return Err(serde::de::Error::custom("expected a JSON object or null"));
            }
            serde_json::from_value::<Option<T>>(value).map(Option::unwrap_or_default)
        })
        .map_err(|error| {
            Error(format!(
                "method {method:?} request {:?}: expected its canonical JSON argument object: {error}",
                String::from_utf8_lossy(request)
            ))
        })
}

/// Serialize a canonical JSON wire reply.
pub fn encode_wire_reply<T: Serialize>(response: &T) -> Result<Vec<u8>, Error> {
    serde_json::to_vec(response).map_err(|error| {
        Error(format!(
            "query response: expected canonical serializable JSON: {error}"
        ))
    })
}
