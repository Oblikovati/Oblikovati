// SPDX-License-Identifier: GPL-2.0-only
//! View Flip and View Both: the mirror image of the model across an origin plane (#4405).
//!
//! Only the picture is mirrored. The document stays as it is, and nothing can be picked in the
//! image that View Both adds.

use super::{DesktopRuntime, work_overlay::WorkOverlay};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_viewport::{ViewRay, ViewportScene, ViewportTriangle};
use oblikovati_workspace::DocumentFiles;

const FLIP: &str = "View.Flip";
const BOTH: &str = "View.Both";
const TITLE: &str = "View Flip/Both Options";
const AXIS: &str = "axis";
const RESET: &str = "reset";

/// What the view shows of the model.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Shown {
    #[default]
    Model,
    Image,
    ModelAndImage,
}

/// The origin plane that the image is on the other side of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum MirrorPlane {
    #[default]
    Xz,
    Xy,
    Yz,
}

impl MirrorPlane {
    /// The plane that a change of the panel asks for.
    fn of_field(field: &str, value: &PanelValue) -> Option<Self> {
        match value {
            PanelValue::Choice(label) if field == AXIS => {
                let mut planes = Self::ALL.into_iter();
                planes.find(|plane| plane.label() == label)
            }
            _ => (field == RESET).then(Self::default),
        }
    }

    const ALL: [Self; 3] = [Self::Xz, Self::Xy, Self::Yz];

    const fn label(self) -> &'static str {
        match self {
            Self::Xz => "XZ Plane",
            Self::Xy => "XY Plane",
            Self::Yz => "YZ Plane",
        }
    }

    /// The coordinate that changes its sign.
    const fn normal(self) -> usize {
        match self {
            Self::Yz => 0,
            Self::Xz => 1,
            Self::Xy => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct ViewMirror {
    shown: Shown,
    plane: MirrorPlane,
}

/// The mirror of one document, and the one from before its panel opened, for Cancel.
#[derive(Default)]
pub(super) struct ViewMirrorState {
    document: Option<DocumentId>,
    mirror: ViewMirror,
    before: ViewMirror,
}

impl ViewMirror {
    fn image_of<T: std::ops::Neg<Output = T> + Copy>(self, mut at: [T; 3]) -> [T; 3] {
        let normal = self.plane.normal();
        at[normal] = -at[normal];
        at
    }

    /// The first and the last corner change places, else the image shows its back sides.
    fn image_of_triangle(self, triangle: &ViewportTriangle) -> ViewportTriangle {
        let image = |mut corners: [[f32; 3]; 3]| {
            corners.reverse();
            corners.map(|corner| self.image_of(corner))
        };
        ViewportTriangle {
            positions: image(triangle.positions),
            normals: triangle.normals.map(image),
            face_index: triangle.face_index.filter(|_| self.shown == Shown::Image),
            ..*triangle
        }
    }

    pub(super) fn scene(self, mut scene: ViewportScene) -> ViewportScene {
        if self.shown == Shown::Model {
            return scene;
        }
        let images = scene.triangles.iter();
        let images: Vec<_> = images.map(|it| self.image_of_triangle(it)).collect();
        if self.shown == Shown::Image {
            scene.triangles.clear();
        }
        scene.triangles.extend(images);
        scene
    }

    pub(super) fn overlay(self, mut overlay: WorkOverlay) -> WorkOverlay {
        if self.shown == Shown::Model {
            return overlay;
        }
        let mut lines = overlay.lines.clone();
        for line in &mut lines {
            line.endpoints = line.endpoints.map(|at| self.image_of(at));
        }
        let mut planes = overlay.planes.clone();
        for plane in &mut planes {
            plane.corners = plane.corners.map(|at| self.image_of(at));
        }
        if self.shown == Shown::Image {
            overlay.lines.clear();
            overlay.planes.clear();
        }
        overlay.lines.extend(lines);
        overlay.planes.extend(planes);
        overlay
    }

    /// The place in the picture of a point of the model.
    pub(super) fn shown_point(self, point: [f64; 3]) -> [f64; 3] {
        if self.shown == Shown::Image {
            self.image_of(point)
        } else {
            point
        }
    }

    /// The line in the model that a line in the picture shows.
    pub(super) fn model_ray(self, ray: ViewRay) -> ViewRay {
        if self.shown != Shown::Image {
            return ray;
        }
        ViewRay {
            origin: self.image_of(ray.origin),
            direction: self.image_of(ray.direction),
        }
    }

    fn status(self) -> String {
        let plane = self.plane.label();
        match self.shown {
            Shown::Model => "The view shows the model without a mirror image".into(),
            Shown::Image => format!("View Flip: the mirror image across the {plane}"),
            Shown::ModelAndImage => {
                format!("View Both: the model and its image across the {plane}")
            }
        }
    }
}

fn mirror_controls(plane: MirrorPlane) -> Vec<PanelControlSpec> {
    let axis = PanelControlSpec::EnumChoice {
        id: AXIS.into(),
        label: "Axis".into(),
        options: MirrorPlane::ALL.map(|it| it.label().to_owned()).to_vec(),
        selected: plane.label().into(),
        radio: false,
    };
    let reset = PanelControlSpec::Button {
        id: RESET.into(),
        label: "Reset".into(),
        enabled: true,
    };
    vec![axis, reset]
}

fn mirror_panel(plane: MirrorPlane) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(FLIP, TITLE);
    panel.sections.push(PanelSection {
        id: "main".into(),
        title: "Options".into(),
        collapsed: false,
        controls: mirror_controls(plane),
    });
    panel
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The mirror of the document in front; another document has none.
    pub(super) fn view_mirror(&self) -> ViewMirror {
        let state = &self.frame.view_mirror;
        let is_active = state.document == self.workspace.active_document_id();
        if is_active {
            state.mirror
        } else {
            ViewMirror::default()
        }
    }

    /// The same command again shows the model as usual.
    pub(super) fn try_mirror_command(&mut self, command: &str) -> Result<bool, String> {
        let asked = match command {
            FLIP => Shown::Image,
            BOTH => Shown::ModelAndImage,
            _ => return Ok(false),
        };
        if !self.is_active_part() {
            return Err(format!("{command}: expected an active part"));
        }
        self.toggle_mirror(asked)?;
        Ok(true)
    }

    fn toggle_mirror(&mut self, asked: Shown) -> Result<(), String> {
        let before = self.view_mirror();
        let is_on = before.shown == asked;
        let shown = if is_on { Shown::Model } else { asked };
        self.set_mirror(ViewMirror { shown, ..before })?;
        self.frame.view_mirror.before = before;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        if !is_on {
            self.shell.open_property_panel(mirror_panel(before.plane));
        }
        Ok(())
    }

    fn set_mirror(&mut self, mirror: ViewMirror) -> Result<(), String> {
        self.frame.view_mirror.document = self.workspace.active_document_id();
        self.frame.view_mirror.mirror = mirror;
        self.show_accepted_scene()?;
        self.status_message = mirror.status();
        Ok(())
    }

    pub(super) fn mirror_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| spec.command_id == FLIP)
    }

    /// The picture follows the panel at once. `false` when another panel is open.
    pub(super) fn edit_mirror_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        if !self.mirror_panel_is_open() {
            return false;
        }
        if field == RESET {
            let panel = mirror_panel(MirrorPlane::default());
            self.shell.update_property_panel(panel);
        }
        if let Some(plane) = MirrorPlane::of_field(field, value) {
            let mirror = self.view_mirror();
            self.report_mirror(ViewMirror { plane, ..mirror });
        }
        true
    }

    /// The picture is already as the panel tells. `false` when another panel is open.
    pub(super) fn commit_mirror_panel(&mut self, keep_open: bool) -> bool {
        let is_open = self.mirror_panel_is_open();
        if is_open {
            self.frame.view_mirror.before = self.view_mirror();
        }
        if is_open && !keep_open {
            self.shell.close_property_panel();
        }
        is_open
    }

    /// Cancel shows the view from before the command.
    pub(super) fn cancel_mirror_panel(&mut self) {
        if self.mirror_panel_is_open() {
            self.report_mirror(self.frame.view_mirror.before);
        }
    }

    fn report_mirror(&mut self, mirror: ViewMirror) {
        if let Err(cause) = self.set_mirror(mirror) {
            self.status_message = cause;
        }
    }
}

#[cfg(test)]
mod tests;
