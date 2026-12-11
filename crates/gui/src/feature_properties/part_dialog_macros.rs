// SPDX-License-Identifier: GPL-2.0-only
//! Declarative macros for standard Part feature dialog lifecycle, panels, and footers.

pub(crate) use super::part_action_macros::{
    impl_part_action_enabled, impl_part_action_enabled_commit_gated,
    impl_part_dialog_sync_and_preview, impl_part_edit_preset_wiring, impl_part_refresh_preview,
    impl_part_simple_sync_and_preview, impl_sketch_part_sync,
};

/// Implement `DockableWindow` and `register_dockable` for a dialog with a `dock: DockableState` field.
macro_rules! impl_part_dockable {
    (@reg $ty:ty, $title:expr, $field:ident) => {
        impl $ty {
            pub(crate) fn register_dockable(
                &self,
                registry: &mut crate::dockable_lifecycle::DockRegistry,
            ) -> Result<(), String> {
                registry.register::<Self>($title, &self.$field)
            }
        }
    };
    ($ty:ty, $title:expr) => {
        crate::feature_properties::part_dialog_macros::impl_part_dockable!(@reg $ty, $title, dock);
    };
    ($ty:ty, $title:expr, open_field: $field:ident) => {
        crate::feature_properties::part_dialog_macros::impl_part_dockable!(@reg $ty, $title, $field);
        impl $ty {
            pub(crate) fn set_open(&mut self, open: bool) {
                self.$field.set_open(open);
            }
            pub(crate) fn is_open(&self) -> bool {
                self.$field.is_open()
            }
            pub(crate) fn open(&mut self) {
                self.$field.set_open(true);
            }
        }
    };
}
pub(crate) use impl_part_dockable;

/// Implement `close(&mut self, actions: &mut Vec<GuiShellAction>)` for a docked dialog.
macro_rules! impl_part_close {
    ($ty:ty, $clear:expr $(, |$s:ident| $reset:block)?) => {
        impl $ty {
            pub(crate) fn close(&mut self, actions: &mut Vec<crate::GuiShellAction>) {
                if self.document.take().is_some() {
                    self.dock.set_open(false);
                    actions.push($clear);
                }
                $(
                    let $s = self;
                    $reset
                )?
            }
        }
    };
}
pub(crate) use impl_part_close;

/// Implement `panel(&mut self, ui, state, ctx, actions)` with optional `sync` + `document.is_none()` guard.
macro_rules! impl_part_panel {
    (
        $ty:ty,
        $(sync: $sync_fn:ident,)?
        |$s:ident, $ui:ident, $st:ident, $ctx:ident, $act:ident| $body:block
    ) => {
        impl $ty {
            pub(crate) fn panel(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                ctx: crate::feature_properties::PanelCtx<'_>,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                $(self.$sync_fn(state, actions);)?
                if self.document.is_none() {
                    return;
                }
                let ($s, $ui, $st, $ctx, $act) = (self, ui, state, ctx, actions);
                $body
            }
        }
    };
}
pub(crate) use impl_part_panel;

/// Implement `open(&mut self, state, edit [, actions])` with standard document/editing/dock/attempted/submitted reset.
macro_rules! impl_part_open {
    (@reset $this:ident, $state:ident, $edit:ident) => {
        $this.document = $state.document;
        $this.editing = $edit;
        $this.dock.set_open($this.document.is_some());
        $this.attempted = None;
        $this.submitted = None;
    };
    ($ty:ty, |$s:ident, $st:ident, $ed:ident| $body:block) => {
        impl $ty {
            pub(crate) fn open(
                &mut self,
                state: &crate::GuiCommandState,
                edit: Option<oblikovati_foundation::DatumFeatureId>,
            ) {
                crate::feature_properties::part_dialog_macros::impl_part_open!(@reset self, state, edit);
                let ($s, $st, $ed) = (self, state, edit);
                $body
            }
        }
    };
    ($ty:ty, with_actions, |$s:ident, $st:ident, $ed:ident, $act:ident| $body:block) => {
        impl $ty {
            pub(crate) fn open(
                &mut self,
                state: &crate::GuiCommandState,
                edit: Option<oblikovati_foundation::DatumFeatureId>,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                crate::feature_properties::part_dialog_macros::impl_part_open!(@reset self, state, edit);
                let ($s, $st, $ed, $act) = (self, state, edit, actions);
                $body
            }
        }
    };
}
pub(crate) use impl_part_open;

macro_rules! impl_part_preset_panel {
    (
        dialog: $ty:ty,
        preset: $preset:ty,
        body_out: $out:ty,
        apply_preset: |$s1:ident, $p:ident, $a1:ident| $apply:expr,
        draw_body: |$s2:ident, $u2:ident, $st2:ident, $a2:ident| $body:expr,
        finish: |$s3:ident, $u3:ident, $st3:ident, $o3:ident, $pop3:ident, $a3:ident| $finish:expr
    ) => {
        impl crate::feature_properties::part_dialog::PartPresetPanel for $ty {
            type Preset = $preset;
            type BodyOut = $out;

            fn presets(&mut self) -> &mut crate::feature_properties::SessionPresets<Self::Preset> {
                &mut self.presets
            }

            fn current_preset(&self) -> Self::Preset {
                self.current_preset()
            }

            fn apply_preset(
                &mut self,
                preset: Self::Preset,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                let ($s1, $p, $a1) = (self, preset, actions);
                $apply
            }

            fn preview_hidden(&self) -> bool {
                self.preview_hidden
            }

            fn set_preview_hidden(&mut self, hidden: bool) {
                self.preview_hidden = hidden;
            }

            fn draw_panel_body(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                actions: &mut Vec<crate::GuiShellAction>,
            ) -> Self::BodyOut {
                let ($s2, $u2, $st2, $a2) = (self, ui, state, actions);
                $body
            }

            fn finish_panel(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                out: Self::BodyOut,
                popup_active: bool,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                let ($s3, $u3, $st3, $o3, $pop3, $a3) =
                    (self, ui, state, out, popup_active, actions);
                $finish
            }
        }
    };
}
pub(crate) use impl_part_preset_panel;

/// Implement `draw_footer_controls` for Part feature dialogs with `submitted`, `reopen_after_commit`, and an edit-error field.
macro_rules! impl_part_commit_footer {
    (
        dialog: $ty:ty,
        shell_variant: $variant:ident,
        action: $action:ty,
        preview_field: $preview_field:ident,
        preview_ty: $preview_ty:ident,
        error_field: $error_field:ident,
        complete: |$sc:tt| $complete:expr,
        enter_submitted: |$se:tt| $enter:expr
    ) => {
        impl $ty {
            pub(super) fn draw_footer_controls(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                popup_active: bool,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                let complete = {
                    let $sc = &*self;
                    $complete
                };
                let ready_request = complete
                    .then(|| self.request(state))
                    .flatten()
                    .filter(|req| {
                        crate::GuiShellAction::$variant(<$action>::Commit(Box::new(req.clone())))
                            .dispatchable(state)
                    });
                let failed_edit_cause = (self.editing.is_some() && complete)
                    .then(|| {
                        state.$preview_field.as_ref().and_then(|preview| {
                            let req = self.request(state)?;
                            if preview.request != req {
                                return None;
                            }
                            match &preview.result {
                                $preview_ty::Failed(msg) => Some(msg.clone()),
                                _ => None,
                            }
                        })
                    })
                    .flatten();
                let enter_submitted = {
                    let $se = &*self;
                    $enter
                };
                if crate::feature_properties::feature_controls::handle_commit_footer(
                    ui,
                    ready_request,
                    failed_edit_cause,
                    &mut self.submitted,
                    &mut self.reopen_after_commit,
                    |cause| self.$error_field = Some(cause),
                    (enter_submitted, popup_active, "+"),
                    actions,
                    |req| crate::GuiShellAction::$variant(<$action>::Commit(Box::new(req))),
                ) {
                    self.close(actions);
                }
            }
        }
    };
}
pub(crate) use impl_part_commit_footer;

/// Shared `panel` for modal Part feature dialogs (`MarkDialog`, `ThreadDialog`).
macro_rules! impl_modal_part_panel {
    (
        dialog: $ty:ty,
        title: $title:expr,
        adv_id: $adv_id:expr,
        body_id: $body_id:expr,
        size: $size:expr,
        close_outcome: $close_pat:pat,
        consume_pick: |$sp:ident, $stp:ident| $pick:expr,
        draw_body: |$sb:ident, $ub:ident, $stb:ident, $ab:ident| $body:expr,
        draw_footer: |$sf:ident, $uf:ident, $stf:ident, $out:ident, $pop:ident, $af:ident| $footer:expr
    ) => {
        impl $ty {
            pub(crate) fn panel(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                ctx: crate::feature_properties::PanelCtx<'_>,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                self.synchronize(state, actions);
                if self.document.is_none() {
                    self.modals.draw(ui);
                    return;
                }
                {
                    let ($sp, $stp) = (&mut *self, state);
                    $pick;
                }
                let popup_active = crate::widget_abi::any_popup_open(ui);
                let (mut presets_shown, mut preview_hidden) =
                    (self.presets_shown, self.preview_hidden);
                let open = crate::feature_properties::part_dialog::draw_part_properties_window::<
                    Self,
                >(
                    ui,
                    ctx,
                    $title,
                    $title,
                    $adv_id,
                    $size,
                    &mut presets_shown,
                    &mut preview_hidden,
                    |ui| {
                        let mut body_out = Default::default();
                        crate::feature_properties::part_dialog::draw_scrollable_body(
                            ui,
                            $body_id,
                            44.0,
                            120.0,
                            || {
                                let ($sb, $ub, $stb, $ab) = (&mut *self, ui, state, &mut *actions);
                                body_out = $body;
                            },
                        );
                        self.refresh_preview(state, actions);
                        ui.separator();
                        let ($sf, $uf, $stf, $out, $pop, $af) =
                            (&mut *self, ui, state, body_out, popup_active, &mut *actions);
                        $footer;
                    },
                );
                self.presets_shown = presets_shown;
                self.preview_hidden = preview_hidden;
                if matches!(self.modals.draw(ui), $close_pat) || !open {
                    self.close(actions);
                }
            }
        }
    };
}
pub(crate) use impl_modal_part_panel;

/// Shared `consume_picks`, `panel`, `draw_footer_controls`, `PartPresetPanel`, and `close`
/// wiring for `HoleDialog` and `SlotDialog`.
macro_rules! impl_fastener_dialog_wiring {
    (
        dialog: $ty:ty,
        preset: $preset:ty,
        shell_variant: $variant:ident,
        action: $action:ty,
        pick_field: $pick_field:ident,
        title: $title:expr,
        id: $id:expr,
        size: $size:expr
    ) => {
        impl $ty {
            fn consume_picks(
                &mut self,
                state: &crate::GuiCommandState,
                browser_plane: Option<&str>,
            ) {
                crate::feature_properties::fastener_common::consume_fastener_pick(
                    self.editing.is_none(),
                    self.termination,
                    browser_plane,
                    &mut self.termination_surface,
                    state.$pick_field.as_ref(),
                    &mut self.consumed_pick,
                    state.selected_model_face.as_ref(),
                    &mut self.face,
                    |pick, face| {
                        self.body = Some(pick.body.clone());
                        *face = Some(pick.face.clone());
                        self.position = pick.position;
                    },
                );
            }

            pub(crate) fn panel(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                area: crate::application::document_creation::workspaces::WorkspaceArea,
                icons: &crate::icons::GuiRibbonIcons,
                browser_plane: Option<&str>,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                self.sync_before_docking(state, actions);
                if self.document.is_none() {
                    return;
                }
                self.consume_picks(state, browser_plane);
                if !crate::feature_properties::part_dialog::run_standard_part_preset_window(
                    self,
                    ui,
                    state,
                    (area, icons),
                    $title,
                    $id,
                    $size,
                    120.0,
                    actions,
                ) {
                    self.close(actions);
                }
            }

            fn draw_footer_controls(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                enter_commit: bool,
                popup_active: bool,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                let ready_request = catalog::validate_fields(self)
                    .is_none()
                    .then(|| self.request(state))
                    .flatten()
                    .filter(|req| {
                        crate::GuiShellAction::$variant(<$action>::Commit(Box::new(req.clone())))
                            .dispatchable(state)
                    });
                if crate::feature_properties::feature_controls::handle_commit_footer(
                    ui,
                    ready_request,
                    None,
                    &mut self.submitted,
                    &mut self.reopen_after_commit,
                    |_| {},
                    (enter_commit, popup_active, "+"),
                    actions,
                    |req| crate::GuiShellAction::$variant(<$action>::Commit(Box::new(req))),
                ) {
                    self.close(actions);
                }
            }
        }

        crate::feature_properties::part_dialog_macros::impl_part_preset_panel! {
            dialog: $ty,
            preset: $preset,
            body_out: bool,
            apply_preset: |this, preset, _actions| this.apply_preset(preset),
            draw_body: |this, ui, state, _actions| this.draw_body(ui, state),
            finish: |this, ui, state, enter_commit, popup_active, actions| {
                this.refresh_preview(state, actions);
                ui.separator();
                this.draw_footer_controls(ui, state, enter_commit, popup_active, actions);
            }
        }

        crate::feature_properties::part_dialog_macros::impl_part_close!(
            $ty,
            crate::GuiShellAction::$variant(<$action>::Clear),
            |this| {
                this.editing = None;
                this.attempted = None;
                this.submitted = None;
                this.reopen_after_commit = false;
            }
        );
    };
}
pub(crate) use impl_fastener_dialog_wiring;
