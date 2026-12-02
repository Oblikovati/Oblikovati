// SPDX-License-Identifier: GPL-2.0-only
//! Declarative macros implementing standard Freeform dialog trait boilerplate.

macro_rules! impl_freeform_shell_methods {
    ($ty:ty, $pick_field:ident, $open_action:expr) => {
        impl $ty {
            pub(crate) fn register_dockable(
                &self,
                registry: &mut crate::dockable_lifecycle::DockRegistry,
            ) -> Result<(), String> {
                self.shell.register::<Self>(
                    registry,
                    <Self as crate::feature_properties::freeform::FreeformPanelDialog>::TITLE,
                )
            }

            pub(crate) fn open(
                &mut self,
                state: &crate::GuiCommandState,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                let allowed = (if <Self as crate::feature_properties::freeform::FreeformPanelDialog>::ALLOW_PART {
                    crate::feature_properties::freeform::allows_part_or_freeform(state)
                } else {
                    state.document.is_some()
                        && state.authoring == crate::GuiAuthoringContext::Freeform
                }) && <Self as crate::feature_properties::freeform::FreeformPanelDialog>::extra_context_valid(self, state);
                if !allowed {
                    return;
                }
                *self = Self::default();
                self.shell.begin_open(
                    state.document,
                    state.$pick_field.as_ref().map_or(0, |p| p.sequence),
                );
                actions.push($open_action);
            }

            pub(crate) fn close(&mut self, actions: &mut Vec<crate::GuiShellAction>) {
                crate::feature_properties::freeform::close_freeform_dialog(self, actions);
            }

            pub(crate) fn panel(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                ctx: (
                    crate::application::document_creation::workspaces::WorkspaceArea,
                    &crate::icons::GuiRibbonIcons,
                ),
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                crate::feature_properties::freeform::run_freeform_panel(
                    self, ui, state, ctx, actions,
                );
            }
        }
    };
}
pub(crate) use impl_freeform_shell_methods;

macro_rules! impl_freeform_primitive_dialog {
    (
        dialog: $ty:ty,
        request: $req:ty,
        title: $title:expr,
        adv: $adv:expr,
        size: $size:expr,
        shell_variant: $variant:ident,
        action: $action:ty,
        pick_field: $pick_field:ident,
        pick_target: $pick_target:ty,
        preview_field: $preview_field:ident,
        preview: $preview:ty,
        current_request: |$self_id:ident, $state_id:ident| $req_body:expr
    ) => {
        impl crate::feature_properties::freeform::FreeformPanelDialog for $ty {
            type Request = $req;
            const TITLE: &'static str = $title;
            const ADV_POPUP_ID: &'static str = $adv;
            const SIZE: (f32, f32, f32) = $size;

            fn shell(
                &self,
            ) -> &crate::feature_properties::freeform::FreeformDialogShell<Self::Request> {
                &self.shell
            }

            fn shell_mut(
                &mut self,
            ) -> &mut crate::feature_properties::freeform::FreeformDialogShell<Self::Request> {
                &mut self.shell
            }

            fn clear_action(&self) -> crate::GuiShellAction {
                crate::GuiShellAction::$variant(<$action>::Clear)
            }

            fn preview_action(&self, req: Self::Request) -> crate::GuiShellAction {
                crate::GuiShellAction::$variant(<$action>::Preview(Box::new(req)))
            }

            fn commit_action(&self, req: Self::Request) -> crate::GuiShellAction {
                crate::GuiShellAction::$variant(<$action>::Commit(Box::new(req)))
            }

            fn consume_pick(&mut self, state: &crate::GuiCommandState) {
                let Some(pick) = state.$pick_field.as_ref() else {
                    return;
                };
                if self.placement.consume_pick(
                    self.shell.document,
                    pick.document,
                    pick.sequence,
                    &mut self.shell.consumed_pick_seq,
                    pick.plane.as_ref(),
                    pick.center_cm,
                ) {
                    self.pick_target = <$pick_target>::Center;
                }
            }

            fn current_request(&self, state: &crate::GuiCommandState) -> Option<Self::Request> {
                let $self_id = self;
                let $state_id = state;
                $req_body
            }

            fn is_preview_ready(
                &self,
                state: &crate::GuiCommandState,
                req: &Self::Request,
            ) -> bool {
                state.$preview_field.as_ref().is_some_and(|preview| {
                    preview.request == *req && matches!(preview.result, <$preview>::Ready)
                })
            }

            fn draw_body(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                self.draw_controls(ui, state, actions);
            }
        }

        crate::feature_properties::freeform_macros::impl_freeform_shell_methods!(
            $ty,
            $pick_field,
            crate::GuiShellAction::$variant(<$action>::Open)
        );
    };
}
pub(crate) use impl_freeform_primitive_dialog;

/// Implement `enabled(&self, state: &GuiCommandState) -> bool` for Freeform primitive actions.
macro_rules! impl_freeform_primitive_action_enabled {
    (
        $action:ty,
        preview_field: $preview_field:ident,
        preview_ty: $preview_ty:ty,
        valid_req: |$req:ident| $valid:expr
    ) => {
        impl $action {
            /// Whether this Freeform primitive action is enabled in the current authoring context.
            pub(crate) fn enabled(&self, state: &crate::GuiCommandState) -> bool {
                let ready =
                    crate::feature_properties::freeform::part_or_freeform_feature_ready(state);
                match self {
                    Self::Open | Self::SetPickTarget(_) | Self::PickOriginPlane(_) => ready,
                    Self::Clear => true,
                    Self::Preview($req) => {
                        ready
                            && crate::feature_properties::freeform::matches_doc_gen(
                                state,
                                $req.document,
                                $req.generation,
                            )
                            && ($valid)
                    }
                    Self::Commit(req) => {
                        ready
                            && crate::feature_properties::freeform::matches_doc_gen(
                                state,
                                req.document,
                                req.generation,
                            )
                            && state.$preview_field.as_ref().is_some_and(|preview| {
                                preview.request == **req
                                    && matches!(preview.result, <$preview_ty>::Ready)
                            })
                    }
                }
            }
        }
    };
}
pub(crate) use impl_freeform_primitive_action_enabled;

pub(crate) fn freeform_only_feature_ready(state: &crate::GuiCommandState) -> bool {
    state.document.is_some()
        && !state.transaction_open
        && state.authoring == crate::GuiAuthoringContext::Freeform
        && state.certified_part_feature_available
}

pub(crate) fn freeform_active_feature_ready(state: &crate::GuiCommandState) -> bool {
    freeform_only_feature_ready(state) && state.active_freeform_feature.is_some()
}

pub(crate) fn draw_freeform_selector_button(ui: &imgui::Ui, caption: &str, active: bool) -> bool {
    let avail = ui.content_region_avail()[0].max(160.0);
    let color = active.then(|| {
        ui.push_style_color(
            imgui::StyleColor::Button,
            ui.style_color(imgui::StyleColor::ButtonActive),
        )
    });
    let clicked = crate::widget_abi::button(ui, caption, [avail, 24.0]);
    drop(color);
    clicked
}

macro_rules! impl_freeform_open {
    ($ty:ty, $open_action:expr, |$s:ident, $st:ident| $init:block) => {
        impl $ty {
            pub(crate) fn open(
                &mut self,
                state: &crate::GuiCommandState,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                if state.document.is_none()
                    || state.authoring != crate::GuiAuthoringContext::Freeform
                {
                    return;
                }
                self.document = state.document;
                {
                    let ($s, $st) = (&mut *self, state);
                    $init
                }
                self.dock.set_open(true);
                actions.push($open_action);
            }
        }
    };
}
pub(crate) use impl_freeform_open;

macro_rules! impl_freeform_simple_panel {
    (
        dialog: $ty:ty,
        adv_id: $adv_id:expr,
        commit: $commit:expr,
        cancel: $cancel:expr,
        prepare: |$sp:ident, $stp:ident| $prep:expr,
        size: |$sz:ident| $size:expr,
        body: |$sb:ident, $ub:ident, $pb:ident, $ab:ident| $body:expr
    ) => {
        impl $ty {
            pub(crate) fn panel(
                &mut self,
                ui: &imgui::Ui,
                state: &crate::GuiCommandState,
                ctx: crate::feature_properties::PanelCtx<'_>,
                actions: &mut Vec<crate::GuiShellAction>,
            ) {
                let prepared = {
                    let ($sp, $stp) = (&mut *self, state);
                    $prep
                };
                let size = {
                    let $sz = &prepared;
                    $size
                };
                let (mut dock, mut document, mut presets_shown) =
                    (self.dock.clone(), self.document, self.presets_shown);
                crate::feature_properties::freeform::run_simple_freeform_panel::<Self>(
                    ui,
                    state,
                    ctx,
                    WINDOW_TITLE,
                    $adv_id,
                    size,
                    &mut dock,
                    &mut document,
                    &mut presets_shown,
                    actions,
                    $commit,
                    $cancel,
                    |ui, actions| {
                        let ($sb, $ub, $pb, $ab) = (&mut *self, ui, &prepared, actions);
                        $body
                    },
                );
                self.dock = dock;
                self.document = document;
                self.presets_shown = presets_shown;
            }
        }
    };
}
pub(crate) use impl_freeform_simple_panel;
