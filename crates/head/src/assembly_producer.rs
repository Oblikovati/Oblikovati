// SPDX-License-Identifier: GPL-2.0-only
//! The persisted view is valid only for the binary that produced it.
use sha2::{Digest, Sha256};
use std::io::Read;
#[cfg(any(unix, windows, target_arch = "wasm32"))]
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[cfg(any(unix, windows, target_arch = "wasm32"))]
#[derive(Default)]
enum ProducerDigestState {
    #[default]
    Idle,
    Pending {
        receiver: Receiver<Result<String, String>>,
    },
    Ready(Result<String, String>),
}

/// Asynchronous executable-digest cache so Express opens never block the owner thread (#4083).
#[cfg(any(unix, windows, target_arch = "wasm32"))]
#[derive(Default)]
pub(crate) struct AsyncProducerDigest {
    state: ProducerDigestState,
    #[cfg(test)]
    loader: Option<Box<dyn FnOnce() -> Result<String, String> + Send + 'static>>,
}

#[cfg(any(unix, windows, target_arch = "wasm32"))]
impl AsyncProducerDigest {
    #[cfg(test)]
    pub(crate) fn set_test_result(&mut self, digest: Result<String, String>) {
        self.loader = None;
        self.state = ProducerDigestState::Ready(digest);
    }

    #[cfg(test)]
    pub(crate) fn set_test_loader(
        &mut self,
        loader: impl FnOnce() -> Result<String, String> + Send + 'static,
    ) {
        self.state = ProducerDigestState::Idle;
        self.loader = Some(Box::new(loader));
    }

    #[cfg(test)]
    pub(crate) fn is_started(&self) -> bool {
        !matches!(self.state, ProducerDigestState::Idle)
    }

    /// Advance a running background digest job without blocking; returns true on completion.
    pub(crate) fn poll(&mut self) -> bool {
        let ProducerDigestState::Pending { receiver } = &self.state else {
            return false;
        };
        match receiver.try_recv() {
            Ok(result) => {
                self.state = ProducerDigestState::Ready(result);
                true
            }
            Err(TryRecvError::Empty) => false,
            Err(TryRecvError::Disconnected) => {
                self.state = ProducerDigestState::Ready(Err(
                    "assembly producer worker stopped before returning a digest".into(),
                ));
                true
            }
        }
    }

    /// Start hashing on a background worker once.
    pub(crate) fn start(&mut self) {
        let _ = self.poll();
        if !matches!(self.state, ProducerDigestState::Idle) {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        let job = self.take_digest_job();
        let spawned = std::thread::Builder::new()
            .name("assembly-producer".into())
            .spawn(move || {
                let _ = sender.send(job());
            });
        self.state = match spawned {
            Ok(_) => ProducerDigestState::Pending { receiver },
            Err(error) => ProducerDigestState::Ready(Err(format!(
                "assembly producer worker: expected a background thread: {error}"
            ))),
        };
    }

    fn take_digest_job(&mut self) -> Box<dyn FnOnce() -> Result<String, String> + Send + 'static> {
        #[cfg(test)]
        if let Some(loader) = self.loader.take() {
            return loader;
        }
        Box::new(current_executable_digest)
    }

    /// Return the cached digest, waiting for an active background job or computing synchronously.
    pub(crate) fn blocking_get(&mut self) -> Result<String, String> {
        let _ = self.poll();
        let result = match std::mem::take(&mut self.state) {
            ProducerDigestState::Ready(result) => result,
            ProducerDigestState::Pending { receiver } => receiver.recv().unwrap_or_else(|_| {
                Err("assembly producer worker stopped before returning a digest".into())
            }),
            ProducerDigestState::Idle => (self.take_digest_job())(),
        };
        self.state = ProducerDigestState::Ready(result.clone());
        result
    }
}

pub(crate) fn current_executable_digest() -> Result<String, String> {
    let file = open_executable()?;
    digest_reader(file).map_err(|error| format!("assembly producer executable: {error}"))
}

#[cfg(target_os = "linux")]
fn open_executable() -> Result<std::fs::File, String> {
    std::fs::File::open("/proc/self/exe").map_err(|error| {
        format!("assembly producer /proc/self/exe: expected a readable running image: {error}")
    })
}

// Do not hash `std::env::current_exe()` by pathname on macOS/Windows without proving the opened
// handle matches the mapped process image (#3964, #3966; see assembly-cache-producer.md).
// Fail closed so Express cache is cleanly refused while ordinary full opening remains available.
#[cfg(not(target_os = "linux"))]
fn open_executable() -> Result<std::fs::File, String> {
    Err(unsupported_platform_error(std::env::consts::OS))
}

#[cfg(any(not(target_os = "linux"), test))]
fn unsupported_platform_error(platform: &str) -> String {
    format!(
        "assembly producer on {}: expected a verified running executable handle; Express cache is unavailable",
        platform
    )
}

fn digest_reader(mut reader: impl Read) -> Result<String, String> {
    let (mut digest, mut buffer, mut total) = (Sha256::new(), [0_u8; 65536], 0_u64);
    loop {
        let count = read_chunk(&mut reader, &mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
        total += count as u64;
    }
    if total == 0 {
        return Err("expected a nonempty executable".into());
    }
    Ok(digest
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

fn read_chunk(reader: &mut impl Read, buffer: &mut [u8]) -> Result<usize, String> {
    loop {
        match reader.read(buffer) {
            Ok(count) => return Ok(count),
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err.to_string()),
        }
    }
}

#[cfg(test)]
mod tests;
