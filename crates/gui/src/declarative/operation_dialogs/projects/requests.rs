// SPDX-License-Identifier: GPL-2.0-only
//! The requests of the Projects dialog, and the answers of the host to them (#4429).

use crate::{GuiProjectReply, GuiShellAction};
use std::path::PathBuf;

/// The request that waits for its answer.
struct WaitingRequest {
    action: GuiShellAction,
    /// The answer that the host gave last before the request.
    seen: u64,
}

/// One request at a time: a second one could hide why the first one was refused.
#[derive(Default)]
pub(super) struct ProjectRequests {
    asked: Option<GuiShellAction>,
    waiting: Option<WaitingRequest>,
    pub(super) refusal: String,
}

impl ProjectRequests {
    /// Example: `self.requests.ask(GuiShellAction::OpenProject(file))`.
    pub(super) fn ask(&mut self, action: GuiShellAction) {
        self.refusal.clear();
        self.asked = Some(action);
    }

    pub(super) fn open_project(&mut self, file: PathBuf) {
        self.ask(GuiShellAction::OpenProject(file));
    }

    pub(super) fn is_waiting(&self) -> bool {
        self.asked.is_some() || self.waiting.is_some()
    }

    /// The new request for the host.
    pub(super) fn send(&mut self, reply: &GuiProjectReply) -> Option<GuiShellAction> {
        let action = self.asked.take()?;
        self.waiting = Some(WaitingRequest {
            action: action.clone(),
            seen: reply.revision,
        });
        Some(action)
    }

    /// The request that the host did since the last frame. A refusal stays for the window.
    pub(super) fn take_done(&mut self, reply: &GuiProjectReply) -> Option<GuiShellAction> {
        let answered = |it: &mut WaitingRequest| it.seen != reply.revision;
        let done = self.waiting.take_if(answered)?;
        self.refusal.clone_from(&reply.refusal);
        self.refusal.is_empty().then_some(done.action)
    }
}
