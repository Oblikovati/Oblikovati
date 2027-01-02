// SPDX-License-Identifier: GPL-2.0-only
//! Close Loop: its instructions, and then the selection of the curves (#4430).

use crate::runtime::DesktopRuntime;
use oblikovati_foundation::ApplicationPrompt;
use oblikovati_workspace::DocumentFiles;

pub(in crate::runtime) const CLOSE_LOOP: &str = "Sketch.CloseLoop";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Tell how to select the loop, or start at once when the user does not want to see that.
    pub(super) fn ask_close_loop(&mut self) -> Result<(), String> {
        if self.active_sketch().is_none() {
            return Err("Close Loop: expected an open sketch; edit a sketch first".into());
        }
        if self.should_suppress_prompt(ApplicationPrompt::CloseLoop) {
            self.select_loop();
        } else {
            let document = self.workspace.active_document();
            self.frame.close_loop_notice = document.map(|document| document.id());
        }
        Ok(())
    }

    /// The instructions belong to the sketch where the user asked for them.
    pub(in crate::runtime) fn shows_close_loop_notice(&self) -> bool {
        let active = self.workspace.active_document();
        let active = active.filter(|_| self.active_sketch().is_some());
        let asked = self.frame.close_loop_notice;
        asked.is_some() && asked == active.map(|document| document.id())
    }

    /// The answer to the instructions, or OK in the menu when the user selected the curves.
    pub(in crate::runtime) fn answer_close_loop(&mut self, accepted: bool) {
        let shown = self.shows_close_loop_notice();
        self.frame.close_loop_notice = None;
        match (accepted, shown) {
            (true, true) => self.select_loop(),
            (true, false) if self.close_loop_is_active() => self.finish_sketch_tool(false),
            _ => {}
        }
    }

    /// Without its sketch, the question ends: it must not come back in the next one.
    pub(in crate::runtime) fn end_notice_without_sketch(&mut self) {
        if !self.shows_close_loop_notice() {
            self.frame.close_loop_notice = None;
        }
    }

    /// A selected curve is the first one of the loop.
    fn select_loop(&mut self) {
        self.try_start_repl_tool(CLOSE_LOOP);
        self.status_message = self.resting_status();
    }
}
