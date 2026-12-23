// SPDX-License-Identifier: GPL-2.0-only
//! Assembly Express producer-digest wiring on [`DesktopRuntime`] (#3964, #3966).

use super::DesktopRuntime;
use crate::assembly_producer::AsyncProducerDigest;
use oblikovati_workspace::{DocumentFiles, Workspace};
use std::sync::{Arc, Mutex};

pub(super) type SharedProducerDigest = Arc<Mutex<AsyncProducerDigest>>;

/// Attach a shared [`AsyncProducerDigest`] to `workspace` so every Express open validates provenance
/// before registering the document.
pub(super) fn attach_producer_digest<F: DocumentFiles>(
    workspace: &mut Workspace<F>,
) -> SharedProducerDigest {
    let shared = Arc::new(Mutex::new(AsyncProducerDigest::default()));
    let provider_handle = Arc::clone(&shared);
    workspace.set_producer_digest_provider(move || resolve_shared_digest(&provider_handle));
    shared
}

fn resolve_shared_digest(shared: &SharedProducerDigest) -> Result<String, String> {
    let mut guard = shared
        .lock()
        .map_err(|_| "assembly producer digest lock poisoned".to_owned())?;
    guard.blocking_get()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Hash the executable in the background, thus the first Express open does not wait (#4083).
    pub(super) fn start_producer_digest(&mut self) {
        if let Ok(mut guard) = self.producer_digest.lock() {
            guard.start();
        }
    }

    /// Resolve the verified running-executable SHA-256 digest used to validate Express caches (#3964).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _digest = rt.producer_digest();
    /// ```
    pub fn producer_digest(&mut self) -> Result<String, String> {
        resolve_shared_digest(&self.producer_digest)
    }

    #[cfg(test)]
    pub(crate) fn set_test_producer_digest(&mut self, digest: Result<String, String>) {
        if let Ok(mut guard) = self.producer_digest.lock() {
            guard.set_test_result(digest);
        }
    }
}
