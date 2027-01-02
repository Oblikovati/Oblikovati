// SPDX-License-Identifier: GPL-2.0-only
//! Display Control: show the control vertices and the hulls of the picked objects, or of all
//! objects (#4405). The document keeps the choice for each body.

use super::{DesktopRuntime, body_flags::BodyFlag, object_looks::options_panel};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

const COMMAND: &str = "View.DisplayControl";
const TITLE: &str = "Display Control";
const SCOPE: &str = "Scope";
const PICKED: &str = "Active";
const ALL: &str = "All";
/// The label of each switch, which is also the name of its field.
const PARTS: [(&str, BodyFlag); 2] = [
    ("CVs", BodyFlag::ControlVertices),
    ("Hulls", BodyFlag::Hulls),
];

fn display_panel() -> PropertyPanelSpec {
    let scope = PanelControlSpec::EnumChoice {
        id: SCOPE.into(),
        label: SCOPE.into(),
        options: [PICKED, ALL].map(String::from).into(),
        selected: PICKED.into(),
        radio: false,
    };
    let switches = PARTS.map(|(label, _)| PanelControlSpec::Toggle {
        id: label.into(),
        label: label.into(),
        checked: true,
    });
    let controls = [scope].into_iter().chain(switches).collect();
    options_panel([COMMAND, TITLE], controls)
}

fn takes_all(panel: &PropertyPanelSpec) -> bool {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls
        .any(|it| matches!(it, PanelControlSpec::EnumChoice { selected, .. } if selected == ALL))
}

fn shows(panel: &PropertyPanelSpec, part: &str) -> bool {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls
        .any(|it| matches!(it, PanelControlSpec::Toggle { id, checked: true, .. } if id == part))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Start Xray, Display Control, or a command for groups or the construction plane.
    pub(super) fn try_display_panel_command(&mut self, command: &str) -> Result<bool, String> {
        Ok(self.try_xray_command(command)?
            || self.try_display_control(command)?
            || self.try_group_command(command)?
            || self.try_construction_plane_command(command)?)
    }

    /// The panel of one of these commands is open.
    pub(super) fn display_panel_is_open(&self) -> bool {
        self.xray_panel_is_open() || self.display_control_is_open() || self.group_panel_is_open()
    }

    fn try_display_control(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        if !self.is_active_part() {
            return Err("Display Control: expected an open part".into());
        }
        self.dismiss_all_domain_panels(true);
        self.shell.open_property_panel(display_panel());
        Ok(true)
    }

    fn display_control_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| spec.command_id == COMMAND)
    }

    /// Accept Xray or Display Control; `false` when another panel is open.
    pub(super) fn commit_display_panel(&mut self, keep_open: bool) -> bool {
        self.commit_xray_panel(keep_open) || self.commit_display_control(keep_open)
    }

    /// `false` when another panel is open. The panel stays open when no object is picked.
    fn commit_display_control(&mut self, keep_open: bool) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.display_control_is_open()) else {
            return false;
        };
        match self.apply_display_control(&panel) {
            Err(cause) => {
                let diagnostic = Diagnostic::new(Severity::Error, COMMAND, &cause);
                self.shell.property_panel_mut().push_diagnostic(diagnostic);
                self.status_message = cause;
            }
            Ok(()) if keep_open => {}
            Ok(()) => self.shell.close_property_panel(),
        }
        true
    }

    fn apply_display_control(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let bodies = if takes_all(panel) {
            self.listed_bodies()?
        } else {
            self.picked_bodies()?
        };
        if bodies.is_empty() {
            return Err("Display Control: nothing selected".into());
        }
        let keys: BTreeSet<String> = bodies.into_iter().map(|body| body.key).collect();
        self.in_one_step(TITLE, |rt| {
            let mut parts = PARTS.into_iter();
            parts.try_for_each(|(label, flag)| rt.flag_bodies(flag, &keys, shows(panel, label)))
        })
    }
}
