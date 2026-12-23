// SPDX-License-Identifier: GPL-2.0-only
//! The buttons of the software update window.

use super::DesktopRuntime;
use oblikovati_gui::DeclarativeGuiEvent;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn handle_update_gui_event(&mut self, event: &DeclarativeGuiEvent) -> bool {
        match event {
            DeclarativeGuiEvent::OpenSoftwareUpdate => {
                let dirty = self.has_unsaved_documents();
                self.shell.set_update_snapshot(self.updater.snapshot(dirty));
                self.shell.software_update_mut().set_open(true);
            }
            DeclarativeGuiEvent::CheckForUpdates => self.perform_update_check(),
            DeclarativeGuiEvent::DownloadUpdate => self.perform_update_download(),
            DeclarativeGuiEvent::UpgradeViaPackageManager => {
                self.perform_package_manager_upgrade();
            }
            DeclarativeGuiEvent::ApplyUpdateAndRestart => {
                self.perform_apply_update_and_restart();
            }
            _ => return false,
        }
        true
    }

    pub(super) fn perform_update_check(&mut self) {
        let dirty = self.has_unsaved_documents();
        let (snap, msg) = self.updater.check_for_updates(dirty);
        self.shell.set_update_snapshot(snap);
        self.status_message = msg;
    }

    fn perform_update_download(&mut self) {
        let dirty = self.has_unsaved_documents();
        let (snap, msg) = self.updater.download_update(dirty);
        self.shell.set_update_snapshot(snap);
        self.status_message = msg;
    }

    fn perform_package_manager_upgrade(&mut self) {
        let dirty = self.has_unsaved_documents();
        let (snap, msg) = self.updater.upgrade_via_package_manager(dirty);
        self.shell.set_update_snapshot(snap);
        self.status_message = msg;
    }

    fn perform_apply_update_and_restart(&mut self) {
        let dirty = self.has_unsaved_documents();
        let (snap, msg, should_exit) = self.updater.apply_staged(dirty);
        self.shell.set_update_snapshot(snap);
        self.status_message = msg;
        if !dirty && should_exit {
            self.frame.exit_requested = true;
        }
    }
}
