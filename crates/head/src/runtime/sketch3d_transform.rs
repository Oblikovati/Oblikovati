// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch -> 3D Transform: a toolbar in the view and a triad that moves and rotates the selected
//! geometry (#4430). OK makes the changes as one Undo entry; before that, the view shows a preview.

use super::super::super::{
    DesktopRuntime,
    sketch3d_panels_commit::{commit_text, encode_wire_cmd},
    sketch3d_panels_helpers::{named_direction_vec, picked_entity_ids},
};
use oblikovati_api::wire::{METHOD_SKETCH3_D_TRANSFORM, Transform3DArgs};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::{Dimension, Quantity, UnitsOfMeasure, Vec3};
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_gui::declarative::sketch3d_panels::transform_bar::{
    GuiTransformBar, GuiTransformField, GuiTransformStep as Step,
};
use oblikovati_workspace::{DocumentFiles, WorkspaceError};

#[path = "sketch3d_transform_pointer.rs"]
pub(in crate::runtime) mod pointer;
#[path = "sketch3d_transform_triad.rs"]
pub(in crate::runtime) mod triad;
use triad::{
    Line, TriadFrame, TriadHandle, TriadMotion, WORLD_AXES, axes_along, direction_of, middle_of,
};

const KIND: Sketch3DPanelKind = Sketch3DPanelKind::Transform;
const VALUE_PROMPT: &str = "Select a dimension to reference the parameter";
const LOCATE_PROMPT: &str = "Select point, line, arc, vertex, edge or face";
const ORIENT_PROMPT: &str =
    "Orient triad axis direction to vertex, point, edge, line, axis, or plane normal";
/// The fields show and keep this part of a unit.
const STEPS_PER_UNIT: f64 = 1000.0;

/// The id, the label, and the name for assistive tools of each value.
const FIELDS: [[&str; 3]; 6] = [
    ["moveX", "X:", "X"],
    ["moveY", "Y:", "Y"],
    ["moveZ", "Z:", "Z"],
    ["turnX", "X:", "X Angle"],
    ["turnY", "Y:", "Y Angle"],
    ["turnZ", "Z:", "Z Angle"],
];

/// A drag of a handle: the value where it started, and the motion before it.
#[derive(Clone, Copy, Debug)]
struct HandleDrag {
    held: TriadMotion,
    before: TriadMotion,
}

/// The state of the running command.
pub(in crate::runtime) struct SpatialTransformTool {
    mode: &'static str,
    space: &'static str,
    step: Step,
    /// The place and the axes that Locate and Orient gave.
    own_origin: Option<[f64; 3]>,
    own_axes: Option<[[f64; 3]; 3]>,
    /// The selected geometry in the sketch, before all motions.
    outline: Vec<Line>,
    /// The motions before the last change of the triad.
    placed: Vec<(TriadFrame, TriadMotion)>,
    /// The triad of `motion`. It is fixed while the motion is not zero.
    frame: TriadFrame,
    motion: TriadMotion,
    /// The text of a value while the user types it.
    typed: [Option<String>; 6],
    handle: TriadHandle,
    drag: Option<HandleDrag>,
    hovered: Option<TriadHandle>,
}

impl Default for SpatialTransformTool {
    fn default() -> Self {
        let [mode, ..] = GuiTransformBar::MODES;
        let [space, ..] = GuiTransformBar::SPACES;
        Self {
            mode,
            space,
            step: Step::Geometry,
            own_origin: None,
            own_axes: None,
            outline: Vec::new(),
            placed: Vec::new(),
            frame: TriadFrame::default(),
            motion: TriadMotion::default(),
            typed: Default::default(),
            handle: TriadHandle::Axis(0),
            drag: None,
            hovered: None,
        }
    }
}

impl SpatialTransformTool {
    fn offers(&self, handle: TriadHandle) -> bool {
        match self.mode {
            "Translation" => !handle.turns(),
            "Rotation" => handle.turns(),
            _ => true,
        }
    }

    /// The motions that OK makes, in their order.
    fn motions(&self) -> impl Iterator<Item = (TriadFrame, TriadMotion)> {
        let last = std::iter::once((self.frame, self.motion));
        let all = self.placed.iter().copied().chain(last);
        all.filter(|(_, motion)| !motion.is_zero())
    }

    /// The geometry after all motions.
    fn moved_outline(&self) -> Vec<Line> {
        let mut lines = self.outline.clone();
        for (frame, motion) in self.motions() {
            for point in lines.iter_mut().flatten() {
                *point = motion.apply(&frame, *point);
            }
        }
        lines
    }

    /// Keep the motion for OK, because a new triad starts at zero.
    fn hold_motion(&mut self) {
        let motion = std::mem::take(&mut self.motion);
        if !motion.is_zero() {
            self.placed.push((self.frame, motion));
        }
        self.typed = Default::default();
    }

    fn choose_mode(&mut self, name: &str) {
        let modes = GuiTransformBar::MODES;
        self.mode = modes
            .into_iter()
            .find(|mode| *mode == name)
            .unwrap_or(self.mode);
        if !self.offers(self.handle) {
            let all = TriadHandle::ALL.into_iter();
            let first = all.into_iter().find(|handle| self.offers(*handle));
            self.handle = first.unwrap_or(self.handle);
        }
    }

    fn set_motion(&mut self, motion: TriadMotion) {
        self.motion = motion;
        self.typed = Default::default();
    }

    fn prompt(&self) -> &'static str {
        match self.step {
            Step::Geometry => KIND.prompt(),
            Step::Locate => LOCATE_PROMPT,
            Step::Orient => ORIENT_PROMPT,
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// 3D Transform has a toolbar in the view, thus it opens no docked panel.
    pub(in crate::runtime) fn show_sketch3d_controls(
        &mut self,
        kind: Sketch3DPanelKind,
        mode: ToolLaunchMode,
    ) {
        if kind == Sketch3DPanelKind::Transform {
            self.shell.close_property_panel();
            self.frame.spatial_tools.transform = SpatialTransformTool::default();
            return;
        }
        let spec = self.sketch3d_spec(kind, mode);
        self.shell.open_sketch3d_panel(kind, spec);
    }

    fn transform_tool(&mut self) -> &mut SpatialTransformTool {
        &mut self.frame.spatial_tools.transform
    }

    fn tell_transform(&mut self, prompt: &str) {
        self.status_message = prompt.to_owned();
        self.workspace.set_status_text(prompt);
    }

    /// Read the selected geometry again, and put the triad at it.
    fn settle_transform_geometry(&mut self) {
        let picks = self.sketch3d_panels.selector_picks("entities");
        let items: Vec<String> = picks.iter().map(|(_, item)| item.clone()).collect();
        let outlines = items.iter().filter_map(|item| self.outline_of(item).ok());
        let outline: Vec<Line> = outlines.flat_map(|lines| lines.to_vec()).collect();
        self.transform_tool().outline = outline;
        self.settle_transform_frame();
    }

    /// A triad that moved nothing follows the geometry, the space, and the view.
    fn settle_transform_frame(&mut self) {
        let frame = self.followed_transform_frame();
        self.transform_tool().frame = frame;
    }

    fn followed_transform_frame(&self) -> TriadFrame {
        let tool = &self.frame.spatial_tools.transform;
        if !tool.motion.is_zero() || tool.drag.is_some() {
            return tool.frame;
        }
        let lines = tool.moved_outline();
        let middle = tool.own_origin.or_else(|| middle_of(&lines));
        let axes = match tool.space {
            "View" => self.axes_of_view(),
            "Local" => tool.own_axes.or_else(|| axes_of_first_line(&lines)),
            _ => None,
        };
        TriadFrame {
            origin: middle.unwrap_or_default(),
            axes: axes.unwrap_or(WORLD_AXES),
        }
    }

    /// X points to the right side of the view, Y to its top, and Z to the user.
    fn axes_of_view(&self) -> Option<[[f64; 3]; 3]> {
        let camera = &self.current_camera;
        let back = Vec3::normalize(Vec3::sub(camera.eye, camera.target), f64::EPSILON)?;
        let right = Vec3::normalize(Vec3::cross(camera.up, back), f64::EPSILON)?;
        Some([right, Vec3::cross(back, right), back])
    }

    /// Give an answer of the toolbar to the command; false when a different tool runs.
    pub(in crate::runtime) fn edit_spatial_transform(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        if self.sketch3d_panels.active_panel() != Some(KIND) {
            return false;
        }
        match (field, value) {
            ("mode", PanelValue::Choice(name)) => self.transform_tool().choose_mode(name),
            ("space", PanelValue::Choice(name)) => self.choose_transform_space(name),
            ("locate", PanelValue::Toggle(on)) => self.set_transform_step(*on, Step::Locate),
            ("orient", PanelValue::Toggle(on)) => self.set_transform_step(*on, Step::Orient),
            (_, PanelValue::Expression(text)) => self.type_transform_value(field, text),
            _ => {}
        }
        true
    }

    fn choose_transform_space(&mut self, name: &str) {
        let tool = self.transform_tool();
        let spaces = GuiTransformBar::SPACES;
        let chosen = spaces.into_iter().find(|space| *space == name);
        tool.hold_motion();
        tool.space = chosen.unwrap_or(tool.space);
        self.settle_transform_frame();
    }

    fn set_transform_step(&mut self, on: bool, step: Step) {
        let tool = self.transform_tool();
        tool.step = if on { step } else { Step::Geometry };
        let prompt = tool.prompt();
        self.tell_transform(prompt);
    }

    /// A text that has no value yet stays in the field, and the motion stays as it is.
    fn type_transform_value(&mut self, field: &str, text: &str) {
        let Some(index) = FIELDS.iter().position(|[id, ..]| *id == field) else {
            return;
        };
        let value = self.read_transform_value(index, text);
        self.settle_transform_frame();
        let tool = self.transform_tool();
        tool.typed[index] = Some(text.to_owned());
        match value {
            Ok(value) => {
                tool.motion.set_value(index, value);
                self.tell_transform(VALUE_PROMPT);
            }
            Err(reason) => self.status_message = reason,
        }
    }

    /// A number in the units of the document, or an expression with parameters.
    fn read_transform_value(&self, index: usize, text: &str) -> Result<f64, String> {
        let document = self.workspace.active_document();
        let part = document.and_then(|document| document.as_part());
        let part = part.ok_or("3D Transform: expected an open part")?;
        let sheet = part.document().parameters();
        let read = sheet.evaluate_scalar_expression(text, dimension_of(index));
        let read = read.map_err(|cause| format!("3D Transform {text:?}: {cause}"))?;
        Ok(read.value)
    }

    /// Take a row of the model browser as the reference of Locate or Orient.
    pub(in crate::runtime) fn take_transform_row(&mut self, reference: &str) -> bool {
        if self.frame.spatial_tools.transform.step != Step::Orient {
            return false;
        }
        self.orient_transform(reference);
        true
    }

    fn orient_transform(&mut self, reference: &str) {
        let origin = self.followed_transform_frame().origin;
        let named = named_direction_vec(reference);
        let along = named.or_else(|| {
            let outline = self.outline_of(reference).ok()?;
            direction_of(&outline, origin)
        });
        let Some(axes) = along.and_then(axes_along) else {
            self.status_message =
                format!("Orient: expected an item with a direction, got {reference}");
            return;
        };
        self.place_transform_triad(None, Some(axes));
    }

    /// Continue with a triad of the user, which is in the Local space.
    fn place_transform_triad(&mut self, origin: Option<[f64; 3]>, axes: Option<[[f64; 3]; 3]>) {
        let tool = self.transform_tool();
        tool.hold_motion();
        tool.own_origin = origin.or(tool.own_origin);
        tool.own_axes = axes.or(tool.own_axes);
        tool.space = "Local";
        tool.step = Step::Geometry;
        self.settle_transform_frame();
        self.tell_transform(KIND.prompt());
    }

    /// Enter in a field with a new value is OK.
    pub(in crate::runtime) fn has_spatial_transform_value(&self) -> bool {
        let is_active = self.sketch3d_panels.active_panel() == Some(KIND);
        is_active
            && self
                .frame
                .spatial_tools
                .transform
                .motions()
                .next()
                .is_some()
    }

    /// Write all motions as one Undo entry. Without a motion, OK only ends the command.
    pub(in crate::runtime) fn commit_spatial_transform(&mut self) -> Result<String, String> {
        let picks = self.sketch3d_panels.selector_picks("entities");
        let entities = picked_entity_ids(picks, "3D Transform", 1)?;
        let motions: Vec<_> = self.frame.spatial_tools.transform.motions().collect();
        if motions.is_empty() {
            return Ok("Ready".into());
        }
        let build = |sketch| {
            let requests = motions
                .iter()
                .flat_map(|it| requests_of(it, sketch, &entities));
            encode_requests(requests)
        };
        let replies = self
            .workspace
            .commit_sketch3d_batch("3D Transform", false, build);
        let replies = replies.map_err(|cause| cause.to_string())?;
        Ok(commit_text(KIND, &replies))
    }

    fn transform_fields(&self) -> Vec<GuiTransformField> {
        let tool = &self.frame.spatial_tools.transform;
        let Ok(units) = self.sketch_units() else {
            return Vec::new();
        };
        let field = |index: usize| {
            let [id, label, name] = FIELDS[index];
            let typed = tool.typed[index].clone();
            let text =
                typed.unwrap_or_else(|| shown_value(&units, index, tool.motion.value(index)));
            GuiTransformField {
                id,
                label,
                name,
                text,
            }
        };
        tool.handle.values().into_iter().map(field).collect()
    }
}

fn axes_of_first_line(lines: &[Line]) -> Option<[[f64; 3]; 3]> {
    let mut lines = lines.iter();
    lines.find_map(|[start, end]| axes_along(Vec3::sub(*end, *start)))
}

const fn dimension_of(index: usize) -> Dimension {
    if index < 3 {
        Dimension::Length
    } else {
        Dimension::Angle
    }
}

/// The value as the field shows it, with one decimal or more.
fn shown_value(units: &UnitsOfMeasure, index: usize, value: f64) -> String {
    let shown = units.to_preferred(Quantity::new(value, dimension_of(index)));
    let text = format!("{shown:.3}");
    let short = text.trim_end_matches('0');
    if short.ends_with('.') {
        format!("{short}0")
    } else {
        short.to_owned()
    }
}

/// A drag gives only values that the field can show.
pub(in crate::runtime) fn stepped_value(units: &UnitsOfMeasure, index: usize, value: f64) -> f64 {
    let dimension = dimension_of(index);
    let shown = units.to_preferred(Quantity::new(value, dimension));
    let stepped = (shown * STEPS_PER_UNIT).round() / STEPS_PER_UNIT;
    units.from_preferred(stepped, dimension).value
}

fn encode_requests(
    requests: impl Iterator<Item = Transform3DArgs>,
) -> Result<Vec<(String, Vec<u8>)>, WorkspaceError> {
    let encoded = requests.map(|it| encode_wire_cmd(METHOD_SKETCH3_D_TRANSFORM, &it));
    let encoded: Result<_, _> = encoded.collect();
    encoded.map_err(WorkspaceError::Invalid)
}

/// The wire requests of one motion: a rotation about each axis, and then the movement.
fn requests_of(
    (frame, motion): &(TriadFrame, TriadMotion),
    sketch_index: i64,
    entities: &[u64],
) -> Vec<Transform3DArgs> {
    let turned = (0..3).filter(|axis| motion.turn[*axis] != 0.0);
    let turns = turned.map(|axis| Transform3DArgs {
        center: Some(frame.origin.to_vec()),
        axis: Some(frame.axes[axis].to_vec()),
        angle: format!("{} rad", motion.turn[axis]),
        ..request_for("rotate", sketch_index, entities)
    });
    let shift = Some(motion.shift).filter(|shift| *shift != [0.0; 3]);
    let shift = shift.map(|shift| Transform3DArgs {
        vector: Some(frame.vector_to_model(shift).to_vec()),
        ..request_for("move", sketch_index, entities)
    });
    turns.chain(shift).collect()
}

fn request_for(op: &str, sketch_index: i64, entities: &[u64]) -> Transform3DArgs {
    Transform3DArgs {
        sketch_index,
        op: op.to_owned(),
        entities: Some(entities.to_vec()),
        ..Default::default()
    }
}
