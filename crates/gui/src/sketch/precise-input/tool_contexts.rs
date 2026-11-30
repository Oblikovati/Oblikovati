// SPDX-License-Identifier: GPL-2.0-only
//! Tool-context synchronization for Move, Copy, Rotate, and Scale Precise Input options.
use super::PreciseInputBar;
use crate::GuiShellAction;

impl PreciseInputBar {
    pub(crate) fn sync_move_context(&mut self, active: bool) {
        if active && !self.move_active {
            self.move_option = self.open.is_requested();
        }
        self.move_active = active;
    }

    pub(crate) fn move_option(&self) -> bool {
        self.move_option
    }

    pub(crate) fn set_move_option(&mut self, enabled: bool) {
        self.move_option = enabled;
        self.open.set_open(enabled);
    }

    pub(crate) fn sync_copy_context(&mut self, status: Option<crate::GuiSketchCopyStatus>) {
        let Some(status) = status else {
            self.copy_active = false;
            return;
        };
        if !self.copy_active {
            if self.open.is_requested() {
                self.copy_option = true;
            } else {
                self.open.set_open(self.copy_option);
            }
            self.copy_base_generation = status.base_generation;
            self.copy_active = true;
        } else if status.base_generation != self.copy_base_generation {
            self.copy_base_generation = status.base_generation;
            if status.stage == crate::GuiSketchCopyStage::Target {
                self.set_reference(true);
            }
        }
    }

    pub(crate) fn copy_option(&self) -> bool {
        self.copy_option
    }

    pub(crate) fn set_copy_option(&mut self, enabled: bool) {
        self.copy_option = enabled;
        self.open.set_open(enabled);
    }

    pub(crate) fn sync_rotate_context(&mut self, status: Option<&crate::GuiSketchRotateStatus>) {
        let Some(_status) = status else {
            self.rotate_active = false;
            return;
        };
        if !self.rotate_active {
            if self.open.is_requested() {
                self.rotate_option = true;
            } else {
                self.open.set_open(self.rotate_option);
            }
            self.rotate_active = true;
        }
    }

    pub(crate) fn rotate_option(&self) -> bool {
        self.rotate_option
    }

    pub(crate) fn set_rotate_option(&mut self, enabled: bool) {
        self.rotate_option = enabled;
        self.open.set_open(enabled);
    }

    pub(crate) fn sync_scale_context(&mut self, status: Option<&crate::GuiSketchScaleStatus>) {
        let Some(_status) = status else {
            self.scale_active = false;
            return;
        };
        if !self.scale_active {
            if self.open.is_requested() {
                self.scale_option = true;
            } else {
                self.open.set_open(self.scale_option);
            }
            self.scale_active = true;
        }
    }

    pub(crate) fn scale_option(&self) -> bool {
        self.scale_option
    }

    pub(crate) fn set_scale_option(&mut self, enabled: bool) {
        self.scale_option = enabled;
        self.open.set_open(enabled);
    }

    pub(crate) fn sync_stretch_context(&mut self, status: Option<crate::GuiSketchStretchStatus>) {
        let Some(status) = status else {
            self.stretch_active = false;
            return;
        };
        if !self.stretch_active {
            if self.open.is_requested() {
                self.stretch_option = true;
            } else {
                self.open.set_open(self.stretch_option);
            }
            self.stretch_base_generation = status.base_generation;
            self.stretch_active = true;
        } else if status.base_generation != self.stretch_base_generation {
            self.stretch_base_generation = status.base_generation;
        }
    }

    pub(crate) fn stretch_option(&self) -> bool {
        self.stretch_option
    }

    pub(crate) fn set_stretch_option(&mut self, enabled: bool) {
        self.stretch_option = enabled;
        self.open.set_open(enabled);
    }

    pub(super) fn toggle_visibility(&mut self) {
        self.open.set_open(!self.open.is_requested());
        let requested = self.open.is_requested();
        if self.move_active {
            self.move_option = requested;
        }
        if self.copy_active {
            self.copy_option = requested;
        }
        if self.rotate_active {
            self.rotate_option = requested;
        }
        if self.scale_active {
            self.scale_option = requested;
        }
        if self.stretch_active {
            self.stretch_option = requested;
        }
    }

    pub(super) fn handle_toolbar_close(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.open.set_open(false);
        if self.copy_active {
            self.copy_option = false;
        }
        if self.scale_active {
            self.scale_option = false;
        }
        if self.stretch_active {
            self.stretch_option = false;
        }
        if self.rotate_active {
            actions.push(GuiShellAction::SketchRotate(
                crate::GuiSketchRotateAction::ConfirmPreciseCenter,
            ));
        }
    }
}
