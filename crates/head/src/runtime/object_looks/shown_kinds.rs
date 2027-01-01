// SPDX-License-Identifier: GPL-2.0-only
//! Toggles and Show: the kinds of objects that one window, or each window, does not show (#4405).
//!
//! The settings are a filter for the picture of a window. They never show an object that is hidden
//! itself or through its layer. The view of the window keeps them, thus the file of the document has
//! them.

use super::{DesktopRuntime, ShownLines, is_checked, options_panel};
use crate::runtime::object_looks::camera_icons::CAMERA;
use oblikovati_api::wire::ObjectVisibilityView;
use oblikovati_command_core::{ModelItem, PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::{CameraState, DocumentFiles};
use std::collections::BTreeSet;

pub(super) const TOGGLES: &str = "View.Toggles";
pub(super) const SHOW: &str = "View.Show";
/// The labels of the fields, which are also their names.
const WINDOWS: &str = "Windows";
const ALL_WINDOWS: &str = "All Windows";
const CURRENT_WINDOW: &str = "Current Window";
const MODE: &str = "Mode";
const MODE_SHOW: &str = "Show";
const MODE_TOGGLE: &str = "Toggle";

/// A group of objects that a window can leave out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::runtime) enum ShownKind {
    /// The bodies and the curves.
    Model,
    Curves,
    Grid,
    /// The work planes, axes, and points.
    Construction,
    /// The icons of the cameras of the document.
    Cameras,
}

impl ShownKind {
    const ALL: [Self; 5] = [
        Self::Model,
        Self::Curves,
        Self::Grid,
        Self::Construction,
        Self::Cameras,
    ];

    const fn label(self) -> &'static str {
        match self {
            Self::Model => "Model",
            Self::Curves => "Curves",
            Self::Grid => "Grid",
            Self::Construction => "Construction Objects",
            Self::Cameras => "Cameras",
        }
    }

    /// The mark in the view `camera` that it does not show this kind.
    fn mark(self, camera: &mut CameraState) -> &mut bool {
        let hidden = &mut camera.optics.hidden;
        match self {
            Self::Model => &mut hidden.model,
            Self::Curves => &mut hidden.curves,
            Self::Grid => &mut hidden.grid,
            Self::Construction => &mut hidden.construction,
            Self::Cameras => &mut hidden.cameras,
        }
    }
}

type Kinds = BTreeSet<ShownKind>;

fn hidden_by(camera: &CameraState) -> Kinds {
    let mut camera = camera.clone();
    let kinds = ShownKind::ALL.into_iter();
    kinds.filter(|kind| *kind.mark(&mut camera)).collect()
}

/// The new state of each kind that the panel changes. `now` has the kinds that are in view.
fn changes(panel: &PropertyPanelSpec, now: &Kinds) -> Vec<(ShownKind, bool)> {
    let is_toggle = chosen(panel, MODE) == Some(MODE_TOGGLE);
    let change = |kind: ShownKind| {
        let is_checked = is_checked(panel, kind.label());
        let was_shown = now.contains(&kind);
        match panel.command_id == SHOW {
            true if is_toggle => is_checked.then_some((kind, !was_shown)),
            true => Some((kind, is_checked)),
            false => (is_checked != was_shown).then_some((kind, is_checked)),
        }
    };
    ShownKind::ALL.into_iter().filter_map(change).collect()
}

fn chosen<'a>(panel: &'a PropertyPanelSpec, field: &str) -> Option<&'a str> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } if id == field => Some(selected.as_str()),
        _ => None,
    })
}

fn check_box(label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: label.into(),
        label: label.into(),
        checked,
    }
}

fn choice(label: &str, options: [&str; 2], selected: &str, radio: bool) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: label.into(),
        label: label.into(),
        options: options.map(String::from).into(),
        selected: selected.into(),
        radio,
    }
}

fn window_choice(is_for_all: bool) -> PanelControlSpec {
    let windows = [ALL_WINDOWS, CURRENT_WINDOW];
    choice(WINDOWS, windows, windows[usize::from(!is_for_all)], true)
}

fn is_for_all_windows(panel: &PropertyPanelSpec) -> bool {
    is_checked(panel, ALL_WINDOWS) || chosen(panel, WINDOWS) == Some(ALL_WINDOWS)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn shown_kinds_panel(&self, command: &str) -> Option<PropertyPanelSpec> {
        let now = self.kinds_in_view();
        let boxes = ShownKind::ALL.map(|kind| check_box(kind.label(), now.contains(&kind)));
        let is_for_all = self.frame.object_looks.is_for_all_windows;
        let mut controls = boxes.to_vec();
        let title = match command {
            TOGGLES => {
                controls.push(window_choice(is_for_all));
                "Toggles"
            }
            SHOW => {
                let modes = [MODE_TOGGLE, MODE_SHOW];
                controls.insert(0, choice(MODE, modes, MODE_SHOW, false));
                controls.push(check_box(ALL_WINDOWS, is_for_all));
                "Show"
            }
            _ => return None,
        };
        Some(options_panel([command, title], controls))
    }

    pub(super) fn apply_shown_kinds(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let front = self.front_window_id();
        let front = front.ok_or_else(|| format!("{}: expected an open document", panel.title))?;
        let changes = changes(panel, &self.kinds_in_view());
        let is_for_all = is_for_all_windows(panel);
        let windows = match is_for_all {
            true => self.open_windows(),
            false => vec![front],
        };
        if changes.contains(&(ShownKind::Grid, true)) {
            self.start_part_grid()?;
        }
        self.frame.object_looks.is_for_all_windows = is_for_all;
        for window in windows {
            self.show_kinds_in(window, &changes)?;
        }
        self.drop_hidden_picks();
        self.show_accepted_scene()
    }

    fn show_kinds_in(&mut self, window: u64, changes: &[(ShownKind, bool)]) -> Result<(), String> {
        let view = self.workspace.window_view(window);
        let (mut camera, _, _) = view.map_err(|cause| cause.to_string())?;
        for (kind, is_shown) in changes {
            *kind.mark(&mut camera) = !is_shown;
        }
        let kept = self.workspace.set_window_camera(window, &camera);
        kept.map_err(|cause| cause.to_string())
    }

    /// The kinds that the view of `window` does not show.
    pub(in crate::runtime) fn hidden_in(&self, window: u64) -> Kinds {
        if self.front_window_id() == Some(window) {
            return hidden_by(self.workspace.camera());
        }
        let view = self.workspace.window_view(window);
        view.map_or_else(|_| Kinds::new(), |(camera, ..)| hidden_by(&camera))
    }

    /// The identity of each window; the first window of a document has the number of the document.
    fn open_windows(&self) -> Vec<u64> {
        let first = self.workspace.documents().keys().map(|id| id.raw());
        let other = self.workspace.document_windows().into_iter();
        first.chain(other.map(|window| window.id())).collect()
    }

    /// The kinds that the front window shows. A part has no grid before the first use of one.
    fn kinds_in_view(&self) -> Kinds {
        let is_in_view = |kind: &ShownKind| {
            let has_objects = *kind != ShownKind::Grid || self.has_part_grid();
            has_objects && !self.hides(*kind)
        };
        ShownKind::ALL.into_iter().filter(is_in_view).collect()
    }

    /// The front window does not show `kind`.
    pub(in crate::runtime) fn hides(&self, kind: ShownKind) -> bool {
        hidden_by(self.workspace.camera()).contains(&kind)
    }

    /// What the scene leaves out: all except the open sketch, and the model.
    pub(in crate::runtime) fn scene_filters(&self) -> [bool; 2] {
        [self.shows_only_sketch(), self.hides(ShownKind::Model)]
    }

    /// The looks of the lines in the window, without the lines of its hidden kinds.
    pub(in crate::runtime) fn lines_in(&self, window: u64) -> ShownLines {
        let hidden = self.hidden_in(window);
        let looks = self.workspace.view_looks();
        let mut lines = self.frame.object_looks.shown_lines(&looks);
        if hidden.contains(&ShownKind::Model) {
            lines.boxes.clear();
        }
        lines.cameras = self.camera_lines_in(window);
        lines.has_curves = hidden.is_disjoint(&[ShownKind::Model, ShownKind::Curves].into());
        lines
    }

    /// The work features that the window shows.
    pub(in crate::runtime) fn shown_work_features(&self, window: u64) -> ObjectVisibilityView {
        let mut visible = self.workspace.object_visibility().clone();
        let hidden = self.hidden_in(window);
        let is_shown = !hidden.contains(&ShownKind::Construction);
        visible.work_planes &= is_shown;
        visible.work_axes &= is_shown;
        visible.work_points &= is_shown;
        visible
    }

    pub(in crate::runtime) fn front_work_features(&self) -> ObjectVisibilityView {
        self.shown_work_features(self.front_window_id().unwrap_or_default())
    }

    /// The front window does not show `item`, thus a click there does not pick it.
    pub(in crate::runtime) fn is_of_hidden_kind(&mut self, item: &str) -> bool {
        if item.starts_with(CAMERA) {
            return self.hides(ShownKind::Cameras);
        }
        let parsed = ModelItem::of(item);
        if parsed.datum_kind().is_some() {
            return self.hides(ShownKind::Construction);
        }
        let is_model = parsed.geometry().is_some() || item.starts_with("body/");
        if is_model && self.hides(ShownKind::Model) {
            return true;
        }
        is_model && self.hides(ShownKind::Curves) && self.is_of_curve(item)
    }

    /// A curve is a body without a face.
    fn is_of_curve(&mut self, item: &str) -> bool {
        let items = [item.to_owned()];
        let bodies = self.listed_bodies().unwrap_or_else(|cause| {
            self.status_message = format!("Show: {cause}");
            Vec::new()
        });
        bodies.iter().any(|body| {
            let has_faces = body.face_keys.as_ref().is_some_and(|keys| !keys.is_empty());
            !has_faces && crate::runtime::shell_actions::body_visibility::is_picked(body, &items)
        })
    }

    fn drop_hidden_picks(&mut self) {
        let picked = self.selected_model_items().to_vec();
        let hidden = picked.iter().filter(|item| self.is_of_hidden_kind(item));
        let hidden: BTreeSet<String> = hidden.cloned().collect();
        if !hidden.is_empty() {
            self.leave_model_items(&hidden);
        }
    }
}

#[cfg(test)]
#[path = "shown_kinds_tests.rs"]
mod tests;
