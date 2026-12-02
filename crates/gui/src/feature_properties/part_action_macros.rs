// SPDX-License-Identifier: GPL-2.0-only
//! Declarative macros for Part feature action enablement, dialog synchronization, and preview refresh.

/// Implement `enabled(&self, state: &GuiCommandState) -> bool` for standard Part feature actions.
macro_rules! impl_part_action_enabled {
    (
        $action:ty,
        $(check_commit_gen: $check_gen:expr,)?
        edits_field: $edits:ident,
        preview_field: $preview:ident,
        ready_pat: $ready:pat,
        avail_field: $avail:ident,
        passthrough: [ $($pass:pat),* $(,)? ]
        $(, extra_arms: |$st:ident, $ok:ident| { $($extra:tt)* })?
    ) => {
        crate::feature_properties::part_action_macros::impl_part_action_enabled_core! {
            $action, true, true,
            crate::feature_properties::part_action_macros::or_false!($($check_gen)?),
            $edits, $preview, $ready, $avail, [ $($pass),* ], |_| true,
            { $( $( $extra )* )? } $(, extra_ctx: $st, $ok )?
        }
    };
}
pub(crate) use impl_part_action_enabled;

/// Implement `enabled(&self, state: &GuiCommandState) -> bool` for Part feature actions
/// whose `Open` / `Preview` only require `part_open` (while `Commit` requires `state.$avail`).
macro_rules! impl_part_action_enabled_commit_gated {
    (
        $action:ty,
        $(open_gated: $open_gate:expr,)?
        edits_field: $edits:ident,
        preview_field: $preview:ident,
        ready_pat: $ready:pat,
        avail_field: $avail:ident,
        passthrough: [ $($pass:pat),* $(,)? ]
        $(, commit_guard: $guard:expr)?
    ) => {
        crate::feature_properties::part_action_macros::impl_part_action_enabled_core! {
            $action,
            crate::feature_properties::part_action_macros::or_false!($($open_gate)?),
            false, false, $edits, $preview, $ready, $avail, [ $($pass),* ],
            crate::feature_properties::part_action_macros::or_always_true!($($guard)?), {}
        }
    };
}
pub(crate) use impl_part_action_enabled_commit_gated;

macro_rules! or_false {
    () => {
        false
    };
    ($val:expr) => {
        $val
    };
}
pub(crate) use or_false;

macro_rules! or_always_true {
    () => {
        |_| true
    };
    ($guard:expr) => {
        $guard
    };
}
pub(crate) use or_always_true;

macro_rules! impl_part_action_enabled_core {
    (
        $action:ty, $gate_open:expr, $gate_edit_preview:expr, $check_commit_gen:expr,
        $edits:ident, $preview:ident, $ready:pat, $avail:ident,
        [ $($pass:pat),* ], $guard:expr, { $($extra:tt)* }
        $(, extra_ctx: $st:ident, $ok:ident )?
    ) => {
        impl $action {
            /// Whether this feature action is enabled in the current desktop command state.
            pub fn enabled(&self, state: &crate::GuiCommandState) -> bool {
                let part_open = state.document.is_some()
                    && state.authoring == crate::GuiAuthoringContext::Part
                    && !state.transaction_open;
                let open_ok = part_open && (!$gate_open || state.$avail);
                let ep_ok = part_open && (!$gate_edit_preview || state.$avail);
                $( let $st = state; let $ok = open_ok; )?
                match self {
                    Self::Open => open_ok,
                    Self::OpenEdit(feature) => {
                        ep_ok
                            && state
                                .browser
                                .as_ref()
                                .is_some_and(|browser| browser.$edits.contains_key(feature))
                    }
                    Self::Clear $(| $pass)* => true,
                    Self::Preview(request) => {
                        ep_ok
                            && state.document == Some(request.document)
                            && state.document_generation == Some(request.generation)
                    }
                    Self::Commit(request) => {
                        part_open
                            && state.$avail
                            && state.document == Some(request.document)
                            && (!$check_commit_gen
                                || state.document_generation == Some(request.generation))
                            && ($guard)(request)
                            && state.$preview.as_ref().is_some_and(|preview| {
                                preview.request == **request && matches!(preview.result, $ready)
                            })
                    }
                    $($extra)*
                }
            }
        }
    };
}
pub(crate) use impl_part_action_enabled_core;

/// Implement `sync_before_docking` (or `synchronize`) and `refresh_preview` for Part feature dialogs with `presets`.
macro_rules! impl_part_dialog_sync_and_preview {
    (
        $ty:ty,
        shell_variant: $variant:ident,
        action: $action:ty,
        reopen_with_actions: $reopen_actions:expr
    ) => {
        crate::feature_properties::part_action_macros::impl_part_sync_and_preview_core! {
            $ty, sync_before_docking, true, $variant, $action, reopen_field: reopen_after_commit, $reopen_actions
        }
    };
    (
        $ty:ty,
        sync_fn: $sync_fn:ident,
        shell_variant: $variant:ident,
        action: $action:ty,
        reopen_with_actions: $reopen_actions:expr
    ) => {
        crate::feature_properties::part_action_macros::impl_part_sync_and_preview_core! {
            $ty, $sync_fn, true, $variant, $action, reopen_field: reopen_after_commit, $reopen_actions
        }
    };
}
pub(crate) use impl_part_dialog_sync_and_preview;

/// Implement `synchronize` (or `sync_before_docking`) and `refresh_preview` for Part dialogs WITHOUT `presets`.
macro_rules! impl_part_simple_sync_and_preview {
    (
        $ty:ty,
        sync_fn: $sync_fn:ident,
        shell_variant: $variant:ident,
        action: $action:ty
        $(, reopen_field: $reopen_field:ident)?
        $(, reopen_with_actions: $reopen_actions:expr)?
    ) => {
        crate::feature_properties::part_action_macros::impl_part_sync_and_preview_dispatch! {
            $ty, $sync_fn, $variant, $action,
            $(reopen_field: $reopen_field,)?
            $(reopen_with_actions: $reopen_actions)?
        }
    };
}
pub(crate) use impl_part_simple_sync_and_preview;

macro_rules! impl_part_sync_and_preview_dispatch {
    ($ty:ty, $sync_fn:ident, $variant:ident, $action:ty,) => {
        crate::feature_properties::part_action_macros::impl_part_sync_and_preview_core! {
            $ty, $sync_fn, false, $variant, $action, no_reopen
        }
    };
    ($ty:ty, $sync_fn:ident, $variant:ident, $action:ty, reopen_with_actions: $reopen_actions:expr) => {
        crate::feature_properties::part_action_macros::impl_part_sync_and_preview_core! {
            $ty, $sync_fn, false, $variant, $action, reopen_field: reopen_after_commit, $reopen_actions
        }
    };
    ($ty:ty, $sync_fn:ident, $variant:ident, $action:ty, reopen_field: $reopen_field:ident, reopen_with_actions: $reopen_actions:expr) => {
        crate::feature_properties::part_action_macros::impl_part_sync_and_preview_core! {
            $ty, $sync_fn, false, $variant, $action, reopen_field: $reopen_field, $reopen_actions
        }
    };
}
pub(crate) use impl_part_sync_and_preview_dispatch;

macro_rules! impl_part_refresh_preview {
    ($ty:ty, $variant:ident, $action:ty) => {
        impl $ty {
            fn refresh_preview(
                &mut self,
                state: &crate::GuiCommandState,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                let candidate = self.request(state);
                crate::feature_properties::part_dialog::refresh_part_preview(
                    &mut self.attempted,
                    candidate,
                    state,
                    actions,
                    |req| crate::GuiShellAction::$variant(<$action>::Preview(Box::new(req))),
                    || crate::GuiShellAction::$variant(<$action>::Clear),
                );
            }
        }
    };
}
pub(crate) use impl_part_refresh_preview;

macro_rules! impl_part_sync_and_preview_core {
    ($ty:ty, $sync_fn:ident, $has_presets:tt, $variant:ident, $action:ty, no_reopen) => {
        crate::feature_properties::part_action_macros::impl_part_refresh_preview!(
            $ty, $variant, $action
        );
        impl $ty {
            pub(crate) fn $sync_fn(
                &mut self,
                state: &crate::GuiCommandState,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                if !matches!(
                    crate::feature_properties::part_dialog::check_part_dialog_sync(
                        self.document,
                        state,
                        self.submitted.as_ref().map(|s| s.generation),
                        false,
                    ),
                    crate::feature_properties::part_dialog::PartDialogSync::Keep
                ) {
                    self.close(actions);
                }
            }
        }
    };
    ($ty:ty, $sync_fn:ident, $has_presets:tt, $variant:ident, $action:ty, reopen_field: $reopen_field:ident, $reopen_actions:expr) => {
        crate::feature_properties::part_action_macros::impl_part_refresh_preview!(
            $ty, $variant, $action
        );
        impl $ty {
            pub(crate) fn $sync_fn(
                &mut self,
                state: &crate::GuiCommandState,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                match crate::feature_properties::part_dialog::check_part_dialog_sync(
                    self.document,
                    state,
                    self.submitted.as_ref().map(|s| s.generation),
                    self.$reopen_field,
                ) {
                    crate::feature_properties::part_dialog::PartDialogSync::Close => {
                        self.close(actions);
                    }
                    crate::feature_properties::part_dialog::PartDialogSync::CommittedReopen => {
                        crate::feature_properties::part_action_macros::maybe_record_preset!(
                            self,
                            $has_presets
                        );
                        self.$reopen_field = false;
                        $reopen_actions(self, state, actions);
                    }
                    crate::feature_properties::part_dialog::PartDialogSync::CommittedClose => {
                        crate::feature_properties::part_action_macros::maybe_record_preset!(
                            self,
                            $has_presets
                        );
                        self.close(actions);
                    }
                    crate::feature_properties::part_dialog::PartDialogSync::Keep => {}
                }
            }
        }
    };
}
pub(crate) use impl_part_sync_and_preview_core;

macro_rules! maybe_record_preset {
    ($self:ident, true) => {
        $self.presets.record_accepted($self.current_preset());
    };
    ($self:ident, false) => {};
}
pub(crate) use maybe_record_preset;

/// Shared `PartPresetPanel` + `close` (+ optional standard `panel`) wiring for
/// Part feature dialogs with `editing`, `attempted`, `submitted`, `reopen_after_commit`,
/// and an edit-error modal (`$err` / `$err_open`).
macro_rules! impl_part_edit_preset_wiring {
    (
        dialog: $ty:ty,
        preset: $preset:ty,
        shell_variant: $variant:ident,
        action: $action:ty,
        error: ($err:ident, $err_open:ident),
        apply_preset: |$s1:tt, $p1:tt, $a1:tt| $apply:expr,
        draw_body: |$s2:tt, $u2:tt, $st2:tt, $a2:tt| $body:expr
        $(, panel: {
            sync: $sync:ident,
            id: $id:expr,
            size: $size:expr,
            min_body_h: $min_h:expr,
            modal: |$sm:tt, $um:tt, $stm:tt| $modal:expr
            $(, pre: |$sp:tt, $stp:tt, $ap:tt| $pre:expr)?
        })?
    ) => {
        crate::feature_properties::part_dialog_macros::impl_part_preset_panel! {
            dialog: $ty,
            preset: $preset,
            body_out: (),
            apply_preset: |$s1, $p1, $a1| $apply,
            draw_body: |$s2, $u2, $st2, $a2| $body,
            finish: |this, ui, state, _out, popup_active, actions| {
                this.refresh_preview(state, actions);
                ui.separator();
                let blocked = popup_active || this.$err.is_some();
                this.draw_footer_controls(ui, state, blocked, actions);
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
                this.$err = None;
                this.$err_open = false;
            }
        );

        $(
            crate::feature_properties::part_dialog_macros::impl_part_panel!(
                $ty,
                sync: $sync,
                |this, ui, state, ctx, actions| {
                    let (area, icons) = ctx;
                    $(
                        {
                            let ($sp, $stp, $ap) = (&mut *this, state, &mut *actions);
                            $pre;
                        }
                    )?
                    let open = crate::feature_properties::part_dialog::run_standard_part_preset_window(
                        this,
                        ui,
                        state,
                        (area, icons),
                        PANEL_WINDOW_TITLE,
                        $id,
                        $size,
                        $min_h,
                        actions,
                    );
                    let modal_closed = {
                        let ($sm, $um, $stm) = (&mut *this, ui, state);
                        $modal
                    };
                    if modal_closed || !open {
                        this.close(actions);
                    }
                }
            );
        )?
    };
}
pub(crate) use impl_part_edit_preset_wiring;

/// Shared `synchronize` (+ optional `take_sketch_plane_request`) for sketch-based
/// Part feature dialogs (`CoilDialog`, `RevolveDialog`, `EmbossDialog`, `RibDialog`).
macro_rules! impl_sketch_part_sync {
    (
        dialog: $ty:ty,
        action: $action:ty,
        preview_field: $preview_field:ident
        $(, pre: |$sp:ident, $stp:ident| $pre:expr)?
        $(, wait_sketch: $wait_field:ident, request_plane: $req_plane:ident)?
        , on_commit: |$sc:ident, $req:ident| $on_commit:block
    ) => {
        impl $ty {
            $(
                pub(crate) fn take_sketch_plane_request(&mut self) -> bool {
                    std::mem::take(&mut self.$req_plane)
                }
            )?

            pub(crate) fn synchronize(
                &mut self,
                state: &crate::GuiCommandState,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                $(
                    {
                        let ($sp, $stp) = (&mut *self, state);
                        $pre;
                    }
                )?
                $(
                    if let Some(ready) = crate::feature_properties::poll_waiting_for_sketch(
                        &mut self.$wait_field,
                        state,
                    ) {
                        if ready {
                            self.open(state, None);
                        }
                        return;
                    }
                )?
                if self.document.is_none() {
                    return;
                }
                if self.document != state.document || !<$action>::Open.enabled(state) {
                    self.close(actions);
                    return;
                }
                if state.$preview_field.is_none()
                    && let Some($req) = self.submitted.take()
                    && state.document_generation != Some($req.generation)
                {
                    let $sc = self;
                    $on_commit
                }
            }
        }
    };
}
pub(crate) use impl_sketch_part_sync;
