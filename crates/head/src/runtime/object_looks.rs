// SPDX-License-Identifier: GPL-2.0-only
//! How the view draws the bodies: as a bounding box, with transparent faces, and with the line
//! width of the curves (#4405). The document stays as it is.

use super::{
    DesktopRuntime, scene_upload, selected_strokes::SELECTED_WIDTH,
    shell_actions::requests::WireRequest,
};
use oblikovati_api::{
    types::Rgba,
    wire::{BodyInfo, BodyRangeBoxArgs, BodyRangeBoxResult, METHOD_BODY_RANGE_BOX},
};
use oblikovati_command_core::{ModelItem, PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, DocumentId, Severity};
use oblikovati_viewport::ViewportScene;
use oblikovati_workspace::{DocumentFiles, WorkspaceDisplaySnapshot};
use std::collections::BTreeSet;

mod anti_alias;

const BOUNDING_BOX: &str = "View.BoundingBox";
const TRANSPARENCY: &str = "View.Transparency";
const DRAW_STYLE: &str = "View.DrawStyle";
/// The labels of the fields, which are also their names.
const SURFACES: &str = "Surfaces";
const LINE_WIDTH: &str = "Curve Line Width";
const COLOR: &str = "Reference Color";
/// How opaque the faces are while Toggle Translucent is on.
const TRANSLUCENT_FORM: f32 = 0.5;
const CURVE_WIDTH: f32 = 2.0;
const MOST_CURVE_WIDTH: f32 = 20.0;
/// How far from a line of a box a click still takes the box.
const PICK_RADIUS_PIXELS: f64 = 8.0;
const REFERENCE_COLOR: Rgba = Rgba {
    r: 0.6,
    g: 0.4,
    b: 0.2,
    a: 1.0,
};

type Segments = Vec<[[f64; 3]; 2]>;

/// The bodies of one document that the view draws as boxes.
#[derive(Clone, Debug, Default, PartialEq)]
struct BoxedBodies {
    document: Option<DocumentId>,
    keys: BTreeSet<String>,
}

impl BoxedBodies {
    /// The boxes of another document go away.
    fn toggle(&mut self, document: Option<DocumentId>, picked: BTreeSet<String>) {
        if self.document != document {
            self.document = document;
            self.keys.clear();
        }
        if picked.is_subset(&self.keys) {
            self.keys.retain(|key| !picked.contains(key));
        } else {
            self.keys.extend(picked);
        }
    }
}

/// The lines of one body in the picture.
#[derive(Clone, Debug, PartialEq)]
struct DrawnItem {
    item: String,
    lines: Segments,
}

pub(super) struct ObjectLooks {
    /// From 0 for opaque faces to 100 for faces that the view does not draw.
    transparency: f32,
    curve_width: f32,
    /// The line width of the picked objects.
    pub(super) picked_width: f32,
    anti_alias: anti_alias::AntiAlias,
    /// The color of the templates.
    reference: Rgba,
    boxed: BoxedBodies,
    drawn: Vec<DrawnItem>,
    /// The templates in the picture as items of the browser.
    templates: BTreeSet<String>,
}

impl Default for ObjectLooks {
    fn default() -> Self {
        Self {
            transparency: 0.0,
            curve_width: CURVE_WIDTH,
            picked_width: SELECTED_WIDTH,
            anti_alias: anti_alias::AntiAlias::default(),
            reference: REFERENCE_COLOR,
            boxed: BoxedBodies::default(),
            drawn: Vec::new(),
            templates: BTreeSet::new(),
        }
    }
}

/// What the lines over the model depend on.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ShownLines {
    pub(super) curve_width: f32,
    pub(super) picked_width: f32,
    pub(super) boxes: Segments,
    pub(super) templates: BTreeSet<String>,
    pub(super) reference: Rgba,
    /// How opaque a curve behind a face is.
    pub(super) xray: Option<f32>,
}

impl ObjectLooks {
    pub(super) fn shown_lines(&self) -> ShownLines {
        let boxes = self.drawn.iter().flat_map(|it| it.lines.iter().copied());
        ShownLines {
            curve_width: self.curve_width,
            picked_width: self.picked_width,
            boxes: boxes.collect(),
            templates: self.templates.clone(),
            reference: self.reference.clone(),
            xray: None,
        }
    }

    fn color_templates(&self, scene: &mut ViewportScene, faces: &BTreeSet<usize>) {
        let is_template = |face| faces.contains(&face);
        let &Rgba { r, g, b, .. } = &self.reference;
        for triangle in &mut scene.triangles {
            if triangle.face_index.is_some_and(is_template) {
                triangle.color = [r, g, b, triangle.color[3]];
            }
        }
    }

    /// Toggle Translucent fades only `forms`, the faces of the freeform bodies. Full transparency
    /// removes the faces, because the view cannot draw them.
    fn fade(&self, scene: &mut ViewportScene, forms: &BTreeSet<usize>) {
        let opacity = 1.0 - self.transparency / 100.0;
        if opacity <= 0.0 {
            scene.triangles.retain(|it| it.face_index.is_none());
        }
        for triangle in &mut scene.triangles {
            let is_form = triangle
                .face_index
                .is_some_and(|face| forms.contains(&face));
            let form_opacity = if is_form { TRANSLUCENT_FORM } else { 1.0 };
            triangle.color[3] *= opacity * form_opacity;
        }
    }
}

/// The 12 edges of the box from `low` to `high`. A flat box has fewer edges with a length.
fn box_edges([low, high]: [[f64; 3]; 2]) -> Segments {
    let corner = |bits: usize| std::array::from_fn(|axis| [low, high][bits >> axis & 1][axis]);
    let from = |axis: usize| (0..8).filter(move |bits| bits >> axis & 1 == 0);
    let edges = (0..3).flat_map(|axis| from(axis).map(move |bits| [bits, bits | 1 << axis]));
    let edges = edges.map(|ends| ends.map(corner));
    edges.filter(|[start, end]| start != end).collect()
}

/// Distance in pixels from `at` to the line between two pixels.
fn distance_to_line(at: [i32; 2], ends: [[i32; 2]; 2]) -> f64 {
    let [at, start, end] = [at, ends[0], ends[1]].map(|pixel| pixel.map(f64::from));
    let along = [end[0] - start[0], end[1] - start[1]];
    let to_place = [at[0] - start[0], at[1] - start[1]];
    let length = along[0] * along[0] + along[1] * along[1];
    let part = if length > 0.0 {
        ((to_place[0] * along[0] + to_place[1] * along[1]) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let gap = [to_place[0] - part * along[0], to_place[1] - part * along[1]];
    gap[0].hypot(gap[1])
}

fn row_of(body: &BodyInfo) -> String {
    format!("body/{}", body.index)
}

/// The positions in the snapshot of the faces that belong to `bodies`.
fn faces_of(bodies: &[BodyInfo], snapshot: &WorkspaceDisplaySnapshot) -> BTreeSet<usize> {
    let keys = bodies
        .iter()
        .flat_map(|body| body.face_keys.iter().flatten());
    let keys: BTreeSet<&String> = keys.collect();
    if keys.is_empty() {
        return BTreeSet::new();
    }
    let faces = snapshot.faces.iter().enumerate();
    let own = faces.filter(|(_, face)| keys.contains(&hex(&face.face_key)));
    own.map(|(index, _)| index).collect()
}

fn hex(key: &[u8]) -> String {
    key.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn looks_panel(command: &str, title: &str, fields: &[(&str, String)]) -> PropertyPanelSpec {
    let field = |(label, value): &(&str, String)| PanelControlSpec::TextInput {
        id: (*label).into(),
        label: (*label).into(),
        value: value.clone(),
        required: true,
    };
    options_panel([command, title], fields.iter().map(field).collect())
}

/// A panel with one group of options.
pub(super) fn options_panel(
    [command, title]: [&str; 2],
    controls: Vec<PanelControlSpec>,
) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(command, title);
    panel.sections.push(PanelSection {
        id: "main".into(),
        title: "Options".into(),
        collapsed: false,
        controls,
    });
    panel
}

pub(super) fn text_of<'a>(panel: &'a PropertyPanelSpec, field: &str) -> Result<&'a str, String> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    let found = controls.find_map(|control| match control {
        PanelControlSpec::TextInput { id, value, .. } if id == field => Some(value.trim()),
        _ => None,
    });
    found.ok_or_else(|| format!("{}: expected the field {field:?}", panel.title))
}

pub(super) fn number_of(
    panel: &PropertyPanelSpec,
    field: &str,
    most: [f32; 2],
) -> Result<f32, String> {
    let [least, most] = most;
    let value = text_of(panel, field)?;
    let number = value.parse().ok();
    let number = number.filter(|number| (least..=most).contains(number));
    number.ok_or_else(|| format!("{field} {value:?}: expected a number from {least} to {most}"))
}

/// Read "0 0 255" as red, green, and blue.
fn color_of(panel: &PropertyPanelSpec, field: &str) -> Result<Rgba, String> {
    let value = text_of(panel, field)?;
    let parts: Result<Vec<u8>, _> = value.split_whitespace().map(str::parse).collect();
    let Ok(&[r, g, b]) = parts.as_deref() else {
        return Err(format!(
            "{field} {value:?}: expected red, green and blue from 0 to 255"
        ));
    };
    let [r, g, b] = [r, g, b].map(|part| f32::from(part) / 255.0);
    Ok(Rgba { r, g, b, a: 1.0 })
}

fn color_text(color: &Rgba) -> String {
    let parts = [color.r, color.g, color.b].map(|part| (part * 255.0).round().to_string());
    parts.join(" ")
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_object_look_command(&mut self, command: &str) -> Result<bool, String> {
        if command == BOUNDING_BOX {
            return self.toggle_boxes().map(|()| true);
        }
        let Some(panel) = self.object_look_panel(command) else {
            return Ok(false);
        };
        self.dismiss_all_domain_panels(true);
        self.shell.open_property_panel(panel);
        Ok(true)
    }

    fn object_look_panel(&self, command: &str) -> Option<PropertyPanelSpec> {
        let looks = &self.frame.object_looks;
        match command {
            TRANSPARENCY => {
                let fields = [(SURFACES, looks.transparency.to_string())];
                Some(looks_panel(command, "Transparency", &fields))
            }
            DRAW_STYLE => {
                let width = (LINE_WIDTH, looks.curve_width.to_string());
                let color = (COLOR, color_text(&looks.reference));
                Some(looks_panel(command, "Draw Style", &[width, color]))
            }
            _ => self.anti_alias_panel(command),
        }
    }

    /// Draw the picked bodies as boxes, or as usual when all of them are boxes already.
    fn toggle_boxes(&mut self) -> Result<(), String> {
        let picked: BTreeSet<_> = self.picked_bodies()?.into_iter().map(|it| it.key).collect();
        if picked.is_empty() {
            return Err("Bounding Box: expected a picked surface or solid, got none".into());
        }
        let document = self.workspace.active_document_id();
        self.frame.object_looks.boxed.toggle(document, picked);
        self.show_accepted_scene()?;
        self.status_message = format!(
            "Bounding Box: {} objects have a box",
            self.frame.object_looks.drawn.len()
        );
        Ok(())
    }

    pub(super) fn object_look_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let commands = [TRANSPARENCY, DRAW_STYLE];
        self.anti_alias_panel_is_open()
            || spec.is_some_and(|it| commands.contains(&it.command_id.as_str()))
    }

    /// Accept the panel; `false` when another panel is open. A wrong number keeps it open.
    pub(super) fn commit_object_look_panel(&mut self, keep_open: bool) -> bool {
        if self.commit_anti_alias_panel(keep_open) {
            return true;
        }
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.object_look_panel_is_open()) else {
            return false;
        };
        match self.apply_object_look(&panel) {
            Err(cause) => {
                let diagnostic = Diagnostic::new(Severity::Error, &panel.command_id, &cause);
                self.shell.property_panel_mut().push_diagnostic(diagnostic);
                self.status_message = cause;
            }
            Ok(()) if keep_open => {}
            Ok(()) => self.shell.close_property_panel(),
        }
        true
    }

    fn apply_object_look(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let looks = &mut self.frame.object_looks;
        if panel.command_id == TRANSPARENCY {
            looks.transparency = number_of(panel, SURFACES, [0.0, 100.0])?;
        } else {
            let width = number_of(panel, LINE_WIDTH, [1.0, MOST_CURVE_WIDTH])?;
            looks.reference = color_of(panel, COLOR)?;
            looks.curve_width = width;
        }
        self.show_accepted_scene()
    }

    /// The scene of a snapshot with the looks of its bodies, cut by the active sections.
    pub(super) fn dressed_scene(&mut self, snapshot: &WorkspaceDisplaySnapshot) -> ViewportScene {
        let mut scene = scene_upload::build_viewport_scene(snapshot);
        let templates = self.template_bodies();
        let boxed = self.boxed_bodies();
        let forms = faces_of(&self.translucent_forms(), snapshot);
        let looks = &mut self.frame.object_looks;
        looks.color_templates(&mut scene, &faces_of(&templates, snapshot));
        looks.templates = templates.iter().map(row_of).collect();
        let faces = faces_of(&boxed, snapshot);
        let is_boxed = |face| faces.contains(&face);
        let triangles = &mut scene.triangles;
        triangles.retain(|triangle| !triangle.face_index.is_some_and(is_boxed));
        looks.fade(&mut scene, &forms);
        self.frame.object_looks.drawn = self.boxes_of(&boxed);
        self.clip_display_scene(scene)
    }

    /// The freeform bodies while Toggle Translucent is on.
    fn translucent_forms(&mut self) -> Vec<BodyInfo> {
        if !self.shows_translucent_form() {
            return Vec::new();
        }
        let bodies = self.listed_bodies().unwrap_or_else(|cause| {
            self.status_message = format!("Toggle Translucent: {cause}");
            Vec::new()
        });
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let features = part.map(|part| part.document().features().features());
        let forms = features.into_iter().flatten();
        let forms = forms.filter(|it| it.definition().kind() == "freeform");
        let forms: BTreeSet<u64> = forms.map(|it| it.id().0).collect();
        let is_form = |body: &BodyInfo| forms.contains(&body.feature_id);
        bodies.into_iter().filter(is_form).collect()
    }

    /// The visible bodies that have a box now. Without one, the view does not list the bodies.
    fn boxed_bodies(&mut self) -> Vec<BodyInfo> {
        let boxed = self.frame.object_looks.boxed.clone();
        if boxed.keys.is_empty() || boxed.document != self.workspace.active_document_id() {
            return Vec::new();
        }
        let bodies = self.listed_bodies().unwrap_or_else(|cause| {
            self.status_message = format!("Bounding Box: {cause}");
            Vec::new()
        });
        let is_boxed = |body: &BodyInfo| body.visible && boxed.keys.contains(&body.key);
        bodies.into_iter().filter(is_boxed).collect()
    }

    fn boxes_of(&mut self, bodies: &[BodyInfo]) -> Vec<DrawnItem> {
        let mut drawn = Vec::new();
        for body in bodies {
            match self.range_of(body.index) {
                Ok(range) => drawn.push(DrawnItem {
                    item: row_of(body),
                    lines: box_edges(range),
                }),
                Err(cause) => self.status_message = format!("Bounding Box: {cause}"),
            }
        }
        drawn
    }

    fn range_of(&mut self, body_index: i64) -> Result<[[f64; 3]; 2], String> {
        let method = METHOD_BODY_RANGE_BOX;
        let args = BodyRangeBoxArgs {
            body_index,
            precise: true,
            ..Default::default()
        };
        let reply = self.request_reply(&WireRequest::new(method, &args)?)?;
        let reply: BodyRangeBoxResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{method} reply: expected its API result: {cause}"))?;
        let corner = |given: Option<Vec<f64>>| {
            let given = given.unwrap_or_default();
            <[f64; 3]>::try_from(given)
                .map_err(|given| format!("{method} corner {given:?}: expected three numbers"))
        };
        Ok([corner(reply.min)?, corner(reply.max)?])
    }

    /// The boxed body whose box has a line at the pixel.
    pub(super) fn boxed_item_at(&self, at: [i32; 2]) -> Option<String> {
        let mut boxes = self.frame.object_looks.drawn.iter();
        let found = boxes.find(|drawn| self.has_line_at(&drawn.lines, at));
        found.map(|drawn| drawn.item.clone())
    }

    fn has_line_at(&self, lines: &[[[f64; 3]; 2]], at: [i32; 2]) -> bool {
        let Some(extent) = self.frame.pick.extent else {
            return false;
        };
        let mirror = self.view_mirror();
        let pixel = |point: [f64; 3]| {
            let point = mirror.shown_point(point);
            self.current_camera.model_pixel(point, extent).ok()?
        };
        lines.iter().any(|[start, end]| {
            let ends = pixel(*start).zip(pixel(*end));
            ends.is_some_and(|(a, b)| distance_to_line(at, [a, b]) <= PICK_RADIUS_PIXELS)
        })
    }

    /// The faces are not in the picture when they are fully transparent.
    fn faces_are_clear(&self) -> bool {
        self.frame.object_looks.transparency >= 100.0
    }

    /// The item that the picture shows at the pixel in place of `item`, which the model has there.
    pub(super) fn seen_item(&mut self, item: Option<String>, at: [i32; 2]) -> Option<String> {
        let item = item.filter(|item| !self.is_in_box(item));
        let is_face = item
            .as_deref()
            .is_some_and(|it| ModelItem::of(it).is_own_face());
        if is_face && self.faces_are_clear() {
            return self.curve_at(at);
        }
        if is_face && self.xray_opacity().is_some() {
            return self.curve_at(at).or(item);
        }
        item
    }

    /// The visible curve that has a line at the pixel, also behind a face.
    fn curve_at(&mut self, at: [i32; 2]) -> Option<String> {
        let curves = self.shown_curves().items;
        curves.into_iter().find(|item| {
            // The view already told about a curve that has no lines.
            let lines = self.workspace.item_outline(item);
            lines.is_ok_and(|lines| self.has_line_at(&lines, at))
        })
    }

    /// A click inside a box is on a face or an edge that the view does not draw.
    pub(super) fn is_in_box(&mut self, item: &str) -> bool {
        let items = [item.to_owned()];
        let mut bodies = self.boxed_bodies().into_iter();
        bodies.any(|body| super::shell_actions::body_visibility::is_picked(&body, &items))
    }
}

#[cfg(test)]
mod tests;
