// SPDX-License-Identifier: GPL-2.0-only
use super::GuiParameterAck;
pub(super) struct ParameterEditRequest<Packet> {
    pub(super) last_request: u64,
    pub(super) pending: Option<Packet>,
    pub(super) issue: Option<String>,
}
impl<Packet> Default for ParameterEditRequest<Packet> {
    fn default() -> Self {
        Self {
            last_request: 0,
            pending: None,
            issue: None,
        }
    }
}
impl<Packet: PartialEq> ParameterEditRequest<Packet> {
    pub(super) fn prepare(&self) -> Result<u64, String> {
        if self.pending.is_some() {
            return Err(format!(
                "GUI parameter request {}: expected an idle editor before submission",
                self.last_request
            ));
        }
        self.last_request.checked_add(1).ok_or_else(|| {
            format!(
                "GUI parameter request {}: expected an unused request identity",
                self.last_request
            )
        })
    }
    pub(super) fn publish(&mut self, request: u64, packet: Packet) -> Result<(), String> {
        let expected = self.prepare()?;
        if request != expected {
            return Err(format!(
                "GUI parameter request {request}: expected next request {expected}"
            ));
        }
        self.last_request = request;
        self.pending = Some(packet);
        self.issue = None;
        Ok(())
    }
    pub(super) fn acknowledge(
        &mut self,
        packet: &Packet,
        result: Result<(), String>,
    ) -> GuiParameterAck {
        if self.pending.as_ref() != Some(packet) {
            return GuiParameterAck::Obsolete;
        }
        self.pending = None;
        if let Err(cause) = result {
            self.issue = Some(cause);
            return GuiParameterAck::Failed;
        }
        self.issue = None;
        GuiParameterAck::Applied
    }
    pub(super) fn retire(&mut self) {
        self.pending = None;
        self.issue = None;
    }
}

macro_rules! impl_parameter_modal_methods {
    (
        $ty:ty,
        title: $title:expr,
        size: $size:expr,
        edit: $edit:ty,
        action_variant: $variant:ident,
        clear_extra: |$s_clr:ident| $clear_extra:expr,
        draw_fields: |$s_ui:ident, $ui:ident| $draw_fields:expr
    ) => {
        impl $ty {
            pub(super) fn register_dockable(
                &self,
                registry: &mut crate::dockable_lifecycle::DockRegistry,
            ) -> Result<(), String> {
                registry.register::<Self>($title, &self.dock_state)
            }

            pub(super) fn synchronize(&mut self, snapshot: Option<&super::GuiParameterSnapshot>) {
                let valid = self.target.is_some_and(|target| {
                    snapshot.is_some_and(|view| {
                        view.document == target.document
                            && view
                                .rows
                                .iter()
                                .any(|row| row.parameter == target.parameter)
                    })
                });
                if !valid {
                    self.close();
                }
            }

            pub(super) fn close(&mut self) {
                self.target = None;
                self.dock_state.set_open(false);
                self.request.retire();
                let $s_clr = self;
                $clear_extra;
            }

            pub(super) fn is_shown(&self) -> bool {
                self.target.is_some()
            }

            pub(super) fn acknowledge(
                &mut self,
                edit: &$edit,
                result: Result<(), String>,
            ) -> super::GuiParameterAck {
                let outcome = self.request.acknowledge(edit, result);
                if outcome == super::GuiParameterAck::Applied {
                    self.close();
                }
                outcome
            }

            pub(super) fn draw(
                &mut self,
                ui: &imgui::Ui,
                actions: &mut Vec<super::GuiParameterAction>,
            ) {
                if self.target.is_none() {
                    return;
                }
                let mut open = true;
                crate::widget_abi::window_size(ui, $size, imgui::Condition::FirstUseEver);
                <Self as crate::dockable_window::DockableWindow>::dockable_window(
                    ui, $title, &mut open,
                )
                .build(|| self.draw_body(ui, actions));
                if !open {
                    self.close();
                }
            }

            fn draw_body(&mut self, ui: &imgui::Ui, actions: &mut Vec<super::GuiParameterAction>) {
                let Some(target) = self.target else { return };
                let _identity = super::parameter_controls_identity(
                    ui,
                    Some(target.document),
                    Some(target.parameter),
                );
                let _disabled = ui.begin_disabled(self.request.pending.is_some());
                {
                    let $s_ui = &mut *self;
                    let $ui = ui;
                    $draw_fields;
                }
                self.draw_body_footer(ui, actions);
            }

            fn draw_body_footer(
                &mut self,
                ui: &imgui::Ui,
                actions: &mut Vec<super::GuiParameterAction>,
            ) {
                if crate::widget_abi::button(ui, "OK", [0.; 2]) {
                    self.enqueue(actions);
                }
                ui.same_line();
                if crate::widget_abi::button(ui, "Cancel", [0.; 2]) {
                    self.close();
                }
                if let Some(issue) = &self.request.issue {
                    ui.plain_text_wrapped(issue.replace('\0', "\\0"));
                }
            }

            fn enqueue(&mut self, actions: &mut Vec<super::GuiParameterAction>) {
                match self.submit() {
                    Ok(Some(edit)) => actions.push(super::GuiParameterAction::$variant(edit)),
                    Ok(None) => {}
                    Err(issue) => self.request.issue = Some(issue),
                }
            }
        }
    };
}
pub(super) use impl_parameter_modal_methods;
#[cfg(test)]
#[path = "request_state/tests.rs"]
mod tests;
