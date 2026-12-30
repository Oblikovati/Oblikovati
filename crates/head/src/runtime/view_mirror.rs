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
            ..triangle.clone()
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

fn mirror_panel(plane: MirrorPlane) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(FLIP, TITLE);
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
    panel.sections.push(PanelSection {
        id: "main".into(),
        title: "Options".into(),
        collapsed: false,
        controls: vec![axis, reset],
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
        Ok(true)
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
        let plane = match value {
            PanelValue::Choice(label) if field == AXIS => {
                let mut planes = MirrorPlane::ALL.into_iter();
                planes.find(|plane| plane.label() == label)
            }
            _ if field == RESET => {
                self.shell
                    .update_property_panel(mirror_panel(MirrorPlane::default()));
                Some(MirrorPlane::default())
            }
            _ => None,
        };
        if let Some(plane) = plane {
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
mod tests {
    use super::*;

    fn scene() -> ViewportScene {
        ViewportScene {
            background: [0.0; 3],
            triangles: vec![ViewportTriangle {
                positions: [[0.0, 1.0, 0.0], [2.0, 1.0, 0.0], [0.0, 3.0, 0.0]],
                normals: Some([[0.0, 0.6, 0.8]; 3]),
                color: [1.0; 4],
                face_index: Some(4),
            }],
        }
    }

    fn across_xz(shown: Shown) -> ViewMirror {
        ViewMirror {
            shown,
            plane: MirrorPlane::Xz,
        }
    }

    #[test]
    fn a_flipped_scene_has_only_the_image_and_keeps_its_front_sides() {
        let flipped = across_xz(Shown::Image).scene(scene());
        let [image] = flipped.triangles.as_slice() else {
            panic!("expected one triangle, got {flipped:?}");
        };
        let corners = [[0.0, -3.0, 0.0], [2.0, -1.0, 0.0], [0.0, -1.0, 0.0]];
        assert_eq!(image.positions, corners);
        assert_eq!(image.normals, Some([[0.0, -0.6, 0.8]; 3]));
        assert_eq!(image.face_index, Some(4));
    }

    #[test]
    fn view_both_keeps_the_model_and_its_image_is_not_a_face() {
        let both = across_xz(Shown::ModelAndImage).scene(scene());
        let faces: Vec<_> = both.triangles.iter().map(|it| it.face_index).collect();
        assert_eq!(faces, [Some(4), None]);
    }

    #[test]
    fn a_click_in_a_flipped_view_goes_to_the_model_that_the_image_shows() {
        let ray = ViewRay {
            origin: [1.0, 2.0, 9.0],
            direction: [0.0, 0.5, -1.0],
        };
        let seen = across_xz(Shown::Image).model_ray(ray);
        assert_eq!(seen.origin, [1.0, -2.0, 9.0]);
        assert_eq!(seen.direction, [0.0, -0.5, -1.0]);
        let usual = across_xz(Shown::ModelAndImage).model_ray(ray);
        assert_eq!(usual.origin, ray.origin);
    }
}
