// SPDX-License-Identifier: GPL-2.0-only
//! Commands that hide and show the surfaces, the solids and the curves of a part (#4405).
//!
//! They change the state of each body only. A hidden layer keeps its bodies hidden.

use super::WireRequest;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    BodyInfo, BodyListResult, BodySetVisibleArgs, METHOD_BODY_LIST, METHOD_BODY_SET_VISIBLE,
    METHOD_MODEL_CLEAR_SELECTION, METHOD_MODEL_SELECTION, SelectionResult,
};
use oblikovati_command_core::{
    GeometryKind, ModelItem, PanelControlSpec, PanelSection, PropertyPanelSpec,
};
use oblikovati_workspace::DocumentFiles;
use serde::de::DeserializeOwned;

pub(in crate::runtime) const VISIBLE: &str = "View.Visible";
const SCOPE: &str = "scope";
const PICKED: &str = "Active";
const ALL: &str = "All";

/// Which bodies a command changes, and how.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    HidePicked,
    HideOthers,
    Swap,
    ShowPicked,
    ShowAll,
}

impl Change {
    fn of_command(command: &str) -> Option<Self> {
        Some(match command {
            "View.Invisible" => Self::HidePicked,
            "View.HideUnselected" => Self::HideOthers,
            "View.ToggleVisibility" => Self::Swap,
            _ => return None,
        })
    }

    const fn label(self) -> &'static str {
        match self {
            Self::HidePicked => "Invisible",
            Self::HideOthers => "Hide Unselected",
            Self::Swap => "Toggle Visibility",
            Self::ShowPicked | Self::ShowAll => "Visible",
        }
    }

    /// The new state of a body, or `None` when it stays as it is.
    fn new_state(self, visible: bool, picked: bool) -> Option<bool> {
        let new = match self {
            Self::HidePicked => visible && !picked,
            Self::HideOthers => visible && picked,
            Self::Swap => !visible,
            Self::ShowPicked => visible || picked,
            Self::ShowAll => true,
        };
        (new != visible).then_some(new)
    }

    const fn needs_pick(self) -> bool {
        matches!(self, Self::HidePicked | Self::HideOthers | Self::ShowPicked)
    }
}

/// An item of the selection is the body, a part of its boundary, or the row of its feature.
pub(in crate::runtime) fn is_picked(body: &BodyInfo, items: &[String]) -> bool {
    let has = |keys: &Option<Vec<String>>, key: &str| keys.iter().flatten().any(|it| it == key);
    items.iter().any(|item| match ModelItem::of(item) {
        ModelItem::FeatureRow(feature) => body.feature_id == feature,
        ModelItem::Geometry(it) => match it.kind {
            GeometryKind::Face => has(&body.face_keys, it.key),
            GeometryKind::Edge => has(&body.edge_keys, it.key),
            GeometryKind::Body => it.key == body.key,
            GeometryKind::Vertex => false,
        },
        ModelItem::Other(row) => row == format!("body/{}", body.index),
        _ => false,
    })
}

fn scope_panel() -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(VISIBLE, Change::ShowAll.label());
    let scope = PanelControlSpec::EnumChoice {
        id: SCOPE.into(),
        label: "Scope".into(),
        options: [PICKED, ALL].map(str::to_owned).to_vec(),
        selected: PICKED.into(),
        radio: false,
    };
    panel.sections.push(PanelSection {
        id: "main".into(),
        title: "Visible".into(),
        collapsed: false,
        controls: vec![scope],
    });
    panel
}

fn chosen_scope(panel: &PropertyPanelSpec) -> Change {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    let is_all = controls.any(|control| {
        matches!(control, PanelControlSpec::EnumChoice { id, selected, .. } if id == SCOPE && selected == ALL)
    });
    if is_all {
        Change::ShowAll
    } else {
        Change::ShowPicked
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_body_visibility_command(&mut self, command: &str) -> Result<bool, String> {
        if command == VISIBLE {
            self.start_visible()?;
            return Ok(true);
        }
        let Some(change) = Change::of_command(command) else {
            return Ok(false);
        };
        self.change_bodies(change)?;
        Ok(true)
    }

    /// Nobody can click a hidden body in the view. Thus the command shows the hidden bodies that
    /// are picked in the browser, and without one it shows all. The panel can then widen the scope.
    fn start_visible(&mut self) -> Result<(), String> {
        let items = self.picked_items()?;
        let bodies = self.listed_bodies()?;
        let mut hidden = bodies.iter().filter(|body| !body.visible);
        let change = match hidden.any(|body| is_picked(body, &items)) {
            true => Change::ShowPicked,
            false => Change::ShowAll,
        };
        self.change_bodies(change)?;
        self.dismiss_all_domain_panels(true);
        self.shell.open_property_panel(scope_panel());
        Ok(())
    }

    /// Accept the panel of Visible; `None` when another panel is open.
    pub(in crate::runtime) fn commit_visible_panel(&mut self, keep_open: bool) -> Option<()> {
        let panel = self.shell.property_panel().active_spec()?;
        if panel.command_id != VISIBLE {
            return None;
        }
        let change = chosen_scope(panel);
        match self.change_bodies(change) {
            Err(cause) => self.status_message = cause,
            Ok(()) if keep_open => {}
            Ok(()) => self.shell.close_property_panel(),
        }
        Some(())
    }

    fn change_bodies(&mut self, change: Change) -> Result<(), String> {
        let label = change.label();
        let items = self.picked_items()?;
        let bodies = self.listed_bodies()?;
        if change.needs_pick() && !bodies.iter().any(|body| is_picked(body, &items)) {
            return Err(format!(
                "{label}: expected a picked surface, solid or curve, got {items:?}"
            ));
        }
        let changes = bodies.iter().filter_map(|body| {
            let new = change.new_state(body.visible, is_picked(body, &items))?;
            Some((body, new))
        });
        let changes: Vec<_> = changes.collect();
        self.in_one_step(label, |rt| {
            let mut changes = changes.iter();
            changes.try_for_each(|(body, visible)| rt.set_body_state(body, *visible))
        })?;
        self.status_message = format!("{label}: {} objects changed", changes.len());
        if matches!(change, Change::HidePicked | Change::Swap) {
            // A picked item has an outline, and that would still show the hidden body.
            self.clear_picked_items()?;
        }
        Ok(())
    }

    /// The items that the user or an add-in picked.
    pub(in crate::runtime) fn picked_items(&mut self) -> Result<Vec<String>, String> {
        let reply: SelectionResult = self.listed(METHOD_MODEL_SELECTION)?;
        Ok(reply.refs.unwrap_or_default())
    }

    pub(in crate::runtime) fn picked_bodies(&mut self) -> Result<Vec<BodyInfo>, String> {
        let items = self.picked_items()?;
        let bodies = self.listed_bodies()?.into_iter();
        Ok(bodies.filter(|body| is_picked(body, &items)).collect())
    }

    /// The bodies with the keys of their faces and edges, which the rows of the browser do not have.
    pub(in crate::runtime) fn listed_bodies(&mut self) -> Result<Vec<BodyInfo>, String> {
        let reply: BodyListResult = self.listed(METHOD_BODY_LIST)?;
        Ok(reply.bodies.unwrap_or_default())
    }

    fn listed<T: DeserializeOwned>(&mut self, method: &'static str) -> Result<T, String> {
        let reply = self.request_reply(&WireRequest::without_arguments(method))?;
        serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))
    }

    pub(in crate::runtime) fn clear_picked_items(&mut self) -> Result<(), String> {
        self.clear_model_items();
        let clear = WireRequest::without_arguments(METHOD_MODEL_CLEAR_SELECTION);
        self.request_reply(&clear).map(drop)
    }

    fn set_body_state(&mut self, body: &BodyInfo, visible: bool) -> Result<(), String> {
        self.record_body_visibility_in_active_view(&body.key, visible)?;
        let args = BodySetVisibleArgs {
            body_index: body.index,
            visible,
        };
        let request = WireRequest::new(METHOD_BODY_SET_VISIBLE, &args)?;
        self.request_reply(&request).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn states(change: Change) -> [Option<bool>; 4] {
        let cases = [(true, true), (true, false), (false, true), (false, false)];
        cases.map(|(visible, picked)| change.new_state(visible, picked))
    }

    #[test]
    fn each_command_changes_only_its_bodies() {
        assert_eq!(states(Change::HidePicked), [Some(false), None, None, None]);
        assert_eq!(states(Change::HideOthers), [None, Some(false), None, None]);
        let swapped = [Some(false), Some(false), Some(true), Some(true)];
        assert_eq!(states(Change::Swap), swapped);
        assert_eq!(states(Change::ShowPicked), [None, None, Some(true), None]);
        let shown = [None, None, Some(true), Some(true)];
        assert_eq!(states(Change::ShowAll), shown);
    }

    #[test]
    fn a_face_an_edge_and_a_browser_row_pick_their_body() {
        let body = BodyInfo {
            index: 3,
            feature_id: 7,
            face_keys: Some(vec!["0a".into()]),
            edge_keys: Some(vec!["0b".into()]),
            ..Default::default()
        };
        for item in ["face:0a", "edge:0b", "body/3", "feature:7"] {
            assert!(is_picked(&body, &[item.to_owned()]), "{item}");
        }
        for item in ["face:0b", "edge:0a", "body/7", "feature:3", "sketch:7"] {
            assert!(!is_picked(&body, &[item.to_owned()]), "{item}");
        }
    }
}
