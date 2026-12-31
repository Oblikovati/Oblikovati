// SPDX-License-Identifier: GPL-2.0-only
//! The tools Dynamic Section and Visual Clip (#4405).
//!
//! The document keeps the settings. This file takes the clicks and the drags, and it keeps the
//! last sections, thus the kernel cuts only after a change and not in each frame.

use super::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::{
    types::{Point, SectionPlane, Vector},
    wire::{DynamicSectionConfig, METHOD_FEATURES_ADD},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::ViewRay;
use oblikovati_workspace::DocumentFiles;

#[path = "dynamic_section_plane.rs"]
mod plane;

const SECTION: [f32; 4] = [0.2, 0.95, 0.45, 1.0];
const COMB: [f32; 4] = [0.95, 0.55, 0.2, 1.0];
/// How near to a section, in pixels, a press takes the planes.
const REACH: f64 = 6.0;
/// A pointer that moves less than this, in pixels, makes a click and not a drag.
const DRAG_START: i32 = 4;
/// The least square of the sine between the view and the way of the planes.
const LEAST_SLOPE: f64 = 1.0e-6;
const TITLE: &str = "Dynamic Section";
const PROMPT: &str = "Select surfaces to examine, or drag a section";

/// One section in centimeters.
struct DrawnSection {
    path: Vec<[f64; 3]>,
    /// The lines of the comb; none for a straight section.
    comb: Vec<Vec<[f64; 3]>>,
}

impl DrawnSection {
    /// A line at the ends of the comb lines makes the change of the curvature visible.
    fn new(path: Vec<[f64; 3]>, quills: &[[[f64; 3]; 2]], max_curvature: f64) -> Self {
        let tips = quills.iter().map(|[_, tip]| *tip).collect();
        let lines = quills.iter().map(|quill| quill.to_vec());
        let is_bent = max_curvature > f64::EPSILON;
        let comb = lines.chain([tips]).filter(|_| is_bent).collect();
        Self { path, comb }
    }
}

/// What the view shows for the current settings.
#[derive(Default)]
struct DrawnSections {
    sections: Vec<DrawnSection>,
    /// A place on the first plane, and the normal of all planes.
    plane: [[f64; 3]; 2],
    clip: Option<[[f64; 3]; 2]>,
}

impl DrawnSections {
    /// The settings with all planes `way` cm further, free of the work plane that they followed.
    fn moved(&self, from: &DynamicSectionConfig, way: f64) -> DynamicSectionConfig {
        let [origin, normal] = self.plane;
        let start = from.origin.clone().and_then(|at| at.try_into().ok());
        let origin = Vec3::add(start.unwrap_or(origin), Vec3::scale(normal, way));
        DynamicSectionConfig {
            plane_ref: String::new(),
            origin: Some(origin.to_vec()),
            normal: Some(normal.to_vec()),
            ..from.clone()
        }
    }
}

struct SectionTool {
    command: String,
    document: DocumentId,
}

/// The planes that the pointer holds.
struct SectionDrag {
    press: [i32; 2],
    /// The held place, which gives the line of the movement.
    held: [f64; 3],
    from: DynamicSectionConfig,
    moves: bool,
}

#[derive(Clone, PartialEq)]
struct SectionKey {
    document: DocumentId,
    generation: u64,
    config: DynamicSectionConfig,
}

#[derive(Default)]
pub(super) struct DynamicSections {
    tool: Option<SectionTool>,
    drag: Option<SectionDrag>,
    /// The settings during a drag, which the document gets at its end.
    dragged: Option<DynamicSectionConfig>,
    key: Option<SectionKey>,
    shown: DrawnSections,
    /// The clip that this tool gave to the view.
    clip: Option<[[f64; 3]; 2]>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_dynamic_section_command(&mut self, command: &str) -> Result<bool, String> {
        let front = self.workspace.active_document();
        let part = front.and_then(|document| document.as_part());
        let is_it = part.is_some_and(|it| it.document().dynamic_section_panel(command).is_some());
        let (true, Some(document)) = (is_it, self.workspace.active_document_id()) else {
            return Ok(false);
        };
        // The other of the two tools must not end the sections.
        self.frame.dynamic_sections.tool = None;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.show_first_sections(document)?;
        let command = command.to_owned();
        self.frame.dynamic_sections.tool = Some(SectionTool { command, document });
        if let Some(panel) = self.section_panel() {
            self.shell.open_property_panel(panel);
        }
        self.status_message = PROMPT.into();
        Ok(true)
    }

    fn show_first_sections(&mut self, document: DocumentId) -> Result<(), String> {
        if self.section_settings().is_some() {
            return Ok(());
        }
        let items = self.selected_model_items().iter();
        let faces = items.filter_map(|item| item.strip_prefix("face:").map(str::to_owned));
        let faces: Vec<String> = faces.collect();
        let evaluated = self.workspace.evaluate_part(document);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let front = self.workspace.active_document();
        let part = front.and_then(|document| document.as_part());
        let part = part.ok_or("Dynamic Section: expected an open part")?;
        let first = evaluated.first_dynamic_section(part.document(), &faces);
        self.store_sections(document, Some(first.map_err(|cause| cause.to_string())?))
    }

    fn store_sections(
        &mut self,
        document: DocumentId,
        config: Option<DynamicSectionConfig>,
    ) -> Result<(), String> {
        let edited = self
            .workspace
            .edit_part(document, TITLE, |part| part.set_dynamic_section(config));
        edited.map(|_| ()).map_err(|cause| cause.to_string())
    }

    fn section_settings(&self) -> Option<&DynamicSectionConfig> {
        let part = self.workspace.active_document()?.as_part()?;
        part.document().dynamic_section()
    }

    fn section_panel(&self) -> Option<oblikovati_command_core::PropertyPanelSpec> {
        let tool = self.running_section_tool()?;
        let part = self.workspace.active_document()?.as_part()?;
        part.document().dynamic_section_panel(&tool.command)
    }

    fn running_section_tool(&self) -> Option<&SectionTool> {
        let front = self.workspace.active_document_id();
        let tool = self.frame.dynamic_sections.tool.as_ref();
        tool.filter(|tool| Some(tool.document) == front)
    }

    /// Cut again when the model or a setting is new. Many moves of the pointer in one frame give
    /// one cut.
    pub(super) fn refresh_dynamic_section(&mut self) {
        let key = self.section_key();
        if self.frame.dynamic_sections.key == key {
            return;
        }
        self.frame.dynamic_sections.key.clone_from(&key);
        let shown = key.map_or_else(|| Ok(DrawnSections::default()), |key| self.cut(&key));
        self.frame.dynamic_sections.shown = shown.unwrap_or_else(|cause| {
            self.status_message = format!("{TITLE}: {cause}");
            DrawnSections::default()
        });
        if let Err(cause) = self.follow_section_clip() {
            self.status_message = format!("Visual Clip: {cause}");
        }
    }

    fn section_key(&self) -> Option<SectionKey> {
        let document = self.workspace.active_document()?;
        let saved = document.as_part()?.document().dynamic_section()?;
        let dragged = self.frame.dynamic_sections.dragged.as_ref();
        Some(SectionKey {
            document: document.id(),
            generation: document.generation(),
            config: dragged.unwrap_or(saved).clone(),
        })
    }

    fn cut(&mut self, key: &SectionKey) -> Result<DrawnSections, String> {
        let evaluated = self.workspace.evaluate_part(key.document);
        let evaluated = evaluated.map_err(|cause| cause.to_string())?;
        let front = self.workspace.active_document();
        let part = front.and_then(|document| document.as_part());
        let part = part.ok_or("expected an open part")?.document();
        let shown = evaluated.dynamic_section(part, &key.config);
        let shown = shown.map_err(|cause| cause.to_string())?;
        let sections = shown.sections.into_iter();
        let sections = sections.map(|it| DrawnSection::new(it.path, &it.quills, it.max_curvature));
        Ok(DrawnSections {
            sections: sections.collect(),
            plane: [shown.origin, shown.normal],
            clip: shown.clip,
        })
    }

    /// The clip of the user stays, because only a change of this clip changes the view.
    fn follow_section_clip(&mut self) -> Result<(), String> {
        let clip = self.frame.dynamic_sections.shown.clip;
        if self.frame.dynamic_sections.clip == clip {
            return Ok(());
        }
        self.frame.dynamic_sections.clip = clip;
        self.set_clipping(clip.map(|plane| vec![section_plane(plane)]))
    }

    pub(super) fn drag_evaluation(&mut self, position: [i32; 2]) {
        self.drag_section(position);
        self.drag_locator_label(position);
        self.drag_locator_marker(position);
    }

    pub(super) fn release_evaluation(&mut self, position: [i32; 2]) {
        self.release_section(position);
        self.release_locator_label(position);
        self.release_locator_marker();
    }

    /// Give a click to the running tool that evaluates the model.
    pub(super) fn try_route_evaluation_click(&mut self, position: [i32; 2]) -> bool {
        self.try_route_locator_click(position) || self.try_route_section_click(position)
    }

    pub(super) fn try_route_section_click(&mut self, position: [i32; 2]) -> bool {
        if self.running_section_tool().is_none() || self.view_is_covered(position) {
            return false;
        }
        if self.section_awaits_plane() {
            self.pick_section_plane(position);
        } else {
            self.press_section(position);
        }
        true
    }

    /// Hold the planes at the pixel, or select the surface there.
    fn press_section(&mut self, position: [i32; 2]) {
        // The planes leave the work plane that they followed, and they start at its place.
        let shown = &self.frame.dynamic_sections.shown;
        let from = self.section_settings().map(|from| shown.moved(from, 0.0));
        let drag = self.held_section(position).zip(from);
        self.frame.dynamic_sections.drag = drag.map(|(held, from)| SectionDrag {
            press: position,
            held,
            from,
            moves: false,
        });
        if self.frame.dynamic_sections.drag.is_none() {
            self.pick_section_surface(position);
        }
    }

    /// The place of a section under the pointer.
    fn held_section(&self, position: [i32; 2]) -> Option<[f64; 3]> {
        let sections = self.frame.dynamic_sections.shown.sections.iter();
        let parts = sections.flat_map(|section| section.path.windows(2));
        let near = parts.filter_map(|ends| {
            let pixels = [self.badge_pixel(ends[0])?, self.badge_pixel(ends[1])?];
            let (part, distance) = nearest_part(pixels, position);
            Some((Vec3::lerp(ends[0], ends[1], part), distance))
        });
        let nearest = near.min_by(|(_, a), (_, b)| a.total_cmp(b))?;
        (nearest.1 <= REACH).then_some(nearest.0)
    }

    fn pick_section_surface(&mut self, position: [i32; 2]) {
        self.status_message = match self.take_section_surface(position) {
            Ok(()) => PROMPT.into(),
            Err(reason) => reason,
        };
    }

    /// The planes go to the selected place.
    fn take_section_surface(&mut self, position: [i32; 2]) -> Result<(), String> {
        let hit = self.pick_surface_at(position)?;
        let (Some(hit), Some(config)) = (hit, self.section_settings()) else {
            return Ok(());
        };
        let config = self.frame.dynamic_sections.shown.moved(config, 0.0);
        let front = self.workspace.active_document();
        let part = front.and_then(|document| document.as_part());
        let part = part.ok_or("expected an open part")?.document();
        let config = part.section_with_face(config, &hit.face_key, hit.point);
        let config = config.map_err(|cause| cause.to_string())?;
        self.change_sections(config)
    }

    fn change_sections(&mut self, config: DynamicSectionConfig) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        self.store_sections(document.ok_or("expected an open part")?, Some(config))?;
        if let Some(panel) = self.section_panel() {
            self.shell.update_property_panel(panel);
        }
        Ok(())
    }

    pub(super) fn drag_section(&mut self, position: [i32; 2]) {
        let Some(ray) = self.section_ray(position) else {
            return;
        };
        let sections = &mut self.frame.dynamic_sections;
        let Some(drag) = &mut sections.drag else {
            return;
        };
        let far = |axis: usize| (position[axis] - drag.press[axis]).abs() >= DRAG_START;
        drag.moves |= far(0) || far(1);
        if !drag.moves {
            return;
        }
        // The shown planes move during the drag, thus the way starts at the saved settings.
        if let Some(way) = way_along(drag.held, sections.shown.plane[1], &ray) {
            sections.dragged = Some(sections.shown.moved(&drag.from, way));
        }
    }

    fn section_ray(&self, position: [i32; 2]) -> Option<ViewRay> {
        self.frame.dynamic_sections.drag.as_ref()?;
        let (ray, _) = self.view_line_at(position).ok()?;
        Some(ViewRay {
            origin: ray.origin,
            direction: ray.direction,
        })
    }

    pub(super) fn release_section(&mut self, position: [i32; 2]) {
        self.drag_section(position);
        let sections = &mut self.frame.dynamic_sections;
        let (drag, dragged) = (sections.drag.take(), sections.dragged.take());
        match (drag, dragged) {
            (Some(_), Some(config)) => {
                if let Err(reason) = self.change_sections(config) {
                    self.status_message = reason;
                }
            }
            (Some(drag), None) if !drag.moves => self.pick_section_surface(drag.press),
            _ => {}
        }
    }

    pub(super) fn apply_dynamic_section(&self, commands: &mut GuiCommandState) {
        let front = self.workspace.active_document_id();
        let sections = &self.frame.dynamic_sections;
        if sections.key.as_ref().map(|key| key.document) != front {
            return;
        }
        for section in &sections.shown.sections {
            self.draw_section(section, commands);
        }
    }

    fn draw_section(&self, section: &DrawnSection, commands: &mut GuiCommandState) {
        let comb = section.comb.iter().map(|path| (path, COMB));
        for (path, color) in comb.chain([(&section.path, SECTION)]) {
            let pixels: Option<Vec<_>> = path.iter().map(|at| self.badge_pixel(*at)).collect();
            let pixels = pixels.filter(|pixels| pixels.len() > 1);
            let line = pixels.map(|pixels| (pixels, color, String::new()));
            commands.gizmo_lines.extend(line);
        }
    }

    pub(super) fn section_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        let tool = self.frame.dynamic_sections.tool.as_ref();
        tool.is_some_and(|tool| spec.is_some_and(|spec| spec.command_id == tool.command))
    }

    /// Give a field to the open panel that evaluates the model. `false` when another one is open.
    pub(super) fn edit_evaluation_panel(&mut self, field_id: &str, value: &PanelValue) -> bool {
        self.edit_badge_panel(field_id, value)
            || self.edit_locator_panel(field_id, value)
            || self.edit_clean_up_panel(field_id, value)
            || self.edit_section_panel(field_id, value)
    }

    /// The sections follow a field at once. `false` when another panel is open.
    pub(super) fn edit_section_panel(&mut self, field: &str, value: &PanelValue) -> bool {
        if !self.section_panel_is_open() {
            return false;
        }
        // A number that the user did not complete is no setting, and the last sections stay.
        if let Err(reason) = self.set_section_field(field, value) {
            self.status_message = reason;
        }
        true
    }

    fn set_section_field(&mut self, field: &str, value: &PanelValue) -> Result<(), String> {
        let front = self.workspace.active_document();
        let part = front.and_then(|document| document.as_part());
        let part = part.ok_or("expected an open part")?.document();
        let config = self.section_settings().ok_or("expected shown sections")?;
        // A new direction, and a removed plane, keep the place of the planes.
        let before = match field {
            "direction" | "plane" => self.frame.dynamic_sections.shown.moved(config, 0.0),
            _ => config.clone(),
        };
        let edited = part.edited_dynamic_section(before, field, value);
        self.change_sections(edited.map_err(|cause| cause.to_string())?)
    }

    /// OK ends the tool as Escape does, because each change is already in the view.
    pub(super) fn commit_section_panel(&mut self) -> bool {
        self.section_panel_is_open() && self.end_dynamic_section()
    }

    /// End the tool. Persistent Sections leaves a contour, and Persistent Visual Clip leaves the
    /// sections with their clip. `false` when the tool does not run.
    pub(super) fn end_dynamic_section(&mut self) -> bool {
        let Some(tool) = self.frame.dynamic_sections.tool.take() else {
            return false;
        };
        self.frame.dynamic_sections.drag = None;
        self.frame.dynamic_sections.dragged = None;
        self.shell.close_property_panel();
        self.status_message = match self.leave_sections(tool.document) {
            Ok(()) => "Ready".into(),
            Err(cause) => format!("{TITLE}: {cause}"),
        };
        true
    }

    fn leave_sections(&mut self, document: DocumentId) -> Result<(), String> {
        let part = self.workspace.document(document);
        let Some(part) = part.and_then(|document| document.as_part()) else {
            return Ok(());
        };
        let contour = part.document().persistent_section_args();
        let config = part.document().dynamic_section();
        if config.is_some_and(|it| !(it.visual_clip && it.persistent_clip)) {
            self.store_sections(document, None)?;
        }
        contour.map_or(Ok(()), |contour| {
            self.run_request(&WireRequest::new(METHOD_FEATURES_ADD, &contour)?)
        })
    }
}

/// The part of a line, from 0 to 1, that is nearest to `position`, and its distance in pixels.
fn nearest_part([start, end]: [[i32; 2]; 2], position: [i32; 2]) -> (f64, f64) {
    let along = [0, 1].map(|axis| f64::from(end[axis] - start[axis]));
    let to = [0, 1].map(|axis| f64::from(position[axis] - start[axis]));
    let square = along[0] * along[0] + along[1] * along[1];
    let part = if square > 0.0 {
        ((to[0] * along[0] + to[1] * along[1]) / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let distance = (to[0] - part * along[0]).hypot(to[1] - part * along[1]);
    (part, distance)
}

/// The way from `held` along `normal` to the place nearest to the view line; `None` when the user
/// looks along the normal.
fn way_along(held: [f64; 3], normal: [f64; 3], ray: &ViewRay) -> Option<f64> {
    let cosine = Vec3::dot(normal, ray.direction);
    let slope = 1.0 - cosine * cosine;
    let between = Vec3::sub(ray.origin, held);
    let along = Vec3::dot(between, normal);
    let depth = Vec3::dot(between, ray.direction);
    (slope > LEAST_SLOPE).then_some((along - depth * cosine) / slope)
}

fn section_plane([[x, y, z], [along_x, along_y, along_z]]: [[f64; 3]; 2]) -> SectionPlane {
    SectionPlane {
        origin: Point { x, y, z },
        normal: Vector {
            x: along_x,
            y: along_y,
            z: along_z,
        },
        flipped: false,
    }
}

#[cfg(test)]
#[path = "dynamic_section_tests.rs"]
mod tests;
