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

    pub(crate) fn is_ready(&self) -> bool {
        matches!(self.state, ProducerDigestState::Ready(_))
    }

    pub(crate) fn is_pending(&self) -> bool {
        matches!(self.state, ProducerDigestState::Pending { .. })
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

    /// Start hashing on a background worker once and invoke `wake` when the digest finishes.
    pub(crate) fn start(&mut self, wake: impl FnOnce() + Send + 'static) {
        let _ = self.poll();
        if !matches!(self.state, ProducerDigestState::Idle) {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        #[cfg(test)]
        let job: Box<dyn FnOnce() -> Result<String, String> + Send + 'static> = self
            .loader
            .take()
            .unwrap_or_else(|| Box::new(current_executable_digest));
        #[cfg(not(test))]
        let job = current_executable_digest;
        match std::thread::Builder::new()
            .name("assembly-producer".into())
            .spawn(move || {
                let result = job();
                let _ = sender.send(result);
                wake();
            }) {
            Ok(_) => self.state = ProducerDigestState::Pending { receiver },
            Err(error) => {
                self.state = ProducerDigestState::Ready(Err(format!(
                    "assembly producer worker: expected a background thread: {error}"
                )));
            }
        }
    }

    /// Return the cached digest, waiting for an active background job or computing synchronously.
    pub(crate) fn blocking_get(&mut self) -> Result<String, String> {
        let _ = self.poll();
        match std::mem::take(&mut self.state) {
            ProducerDigestState::Ready(result) => {
                self.state = ProducerDigestState::Ready(result.clone());
                result
            }
            ProducerDigestState::Pending { receiver } => {
                let result = receiver.recv().unwrap_or_else(|_| {
                    Err("assembly producer worker stopped before returning a digest".into())
                });
                self.state = ProducerDigestState::Ready(result.clone());
                result
            }
            ProducerDigestState::Idle => {
                #[cfg(test)]
                let result = match self.loader.take() {
                    Some(job) => job(),
                    None => current_executable_digest(),
                };
                #[cfg(not(test))]
                let result = current_executable_digest();
                self.state = ProducerDigestState::Ready(result.clone());
                result
            }
        }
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

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn open_executable() -> Result<std::fs::File, String> {
    let exe = std::env::current_exe().map_err(|error| {
        format!("assembly producer current_exe: expected a running image path: {error}")
    })?;
    std::fs::File::open(&exe).map_err(|error| {
        format!(
            "assembly producer {}: expected a readable running image: {error}",
            exe.display()
        )
    })
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
fn open_executable() -> Result<std::fs::File, String> {
    Err(unsupported_platform_error(std::env::consts::OS))
}

#[cfg(any(
    not(any(target_os = "linux", target_os = "macos", target_os = "windows")),
    test
))]
fn unsupported_platform_error(platform: &str) -> String {
    format!(
        "assembly producer on {}: expected a verified running executable handle; Express cache is unavailable",
        platform
    )
}

fn digest_reader(mut reader: impl Read) -> Result<String, String> {
    let mut digest = Sha256::new();
    let mut buffer = [0_u8; 65536];
    let mut total = 0_u64;
    loop {
        let count = match reader.read(&mut buffer) {
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.to_string()),
        };
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
        total += count as u64;
    }
    if total == 0 {
        return Err("expected a nonempty executable".into());
    }
    Ok(format!("{:x}", digest.finalize()))
}

#[cfg(test)]
mod tests;
