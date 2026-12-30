// SPDX-License-Identifier: GPL-2.0-only
//! Box, Cylinder, Sphere, and Torus: a plane, the points of the shape, then the panel of the feature
//! (#4432).
//!
//! A primitive has no feature of its own. As in Inventor, the command draws the sketch and leaves it,
//! and Extrude or Revolve makes the solid. Thus each size stays editable in the sketch.

use super::{
    DesktopRuntime,
    primitive_sketch::{add_diameter, add_torus_axis},
    sketch_tool_input::LINE,
};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::{DocumentKind, DocumentSketchId};
use oblikovati_gui::PartPanelKind;
use oblikovati_workspace::DocumentFiles;

const CIRCLE: &str = "Sketch.Circle";
/// The field of Extrude that tells that its solid is a primitive, which has no surface output.
const PRIMITIVE_FIELD: &str = "primitive";
const PLANE_PROMPT: &str = "Select a plane or a planar face for the";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PrimitiveShape {
    Box,
    Cylinder,
    Sphere,
    Torus,
}

impl PrimitiveShape {
    fn of_command(command: &str) -> Option<Self> {
        Some(match command {
            "Create.Primitive.Box" => Self::Box,
            "Create.Primitive.Cylinder" => Self::Cylinder,
            "Create.Primitive.Sphere" => Self::Sphere,
            "Create.Primitive.Torus" => Self::Torus,
            _ => return None,
        })
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Box => "box",
            Self::Cylinder => "cylinder",
            Self::Sphere => "sphere",
            Self::Torus => "torus",
        }
    }

    /// The first sketch tool. The line of a torus goes from its center to the center of its section.
    const fn first_tool(self) -> &'static str {
        match self {
            Self::Box => "Sketch.Rectangle.Center",
            Self::Cylinder | Self::Sphere => CIRCLE,
            Self::Torus => LINE,
        }
    }

    const fn panel(self) -> PartPanelKind {
        match self {
            Self::Box | Self::Cylinder => PartPanelKind::Extrude,
            Self::Sphere | Self::Torus => PartPanelKind::Revolve,
        }
    }
}

/// The open primitive command. It has no sketch until the user selects the plane.
#[derive(Clone, Copy, Debug)]
pub(super) struct PrimitiveCommand {
    shape: PrimitiveShape,
    sketch: Option<DocumentSketchId>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_start_primitive(&mut self, command: &str) -> Result<bool, String> {
        // Each other command ends the primitive, thus its next circle is only a circle.
        self.frame.primitive = None;
        let Some(shape) = PrimitiveShape::of_command(command) else {
            return Ok(false);
        };
        self.require_place_for_primitive(command)?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.clear_model_items();
        let sketch = None;
        self.frame.primitive = Some(PrimitiveCommand { shape, sketch });
        self.status_message = plane_prompt(shape);
        Ok(true)
    }

    fn require_place_for_primitive(&self, command: &str) -> Result<(), String> {
        if !self.is_active_kind(DocumentKind::Part) {
            return Err(format!("{command}: expected an open part in front"));
        }
        if self.active_sketch().is_some() {
            return Err(format!(
                "{command}: expected no open sketch; finish it first"
            ));
        }
        Ok(())
    }

    fn primitive_without_plane(&self) -> Option<PrimitiveShape> {
        let command = self.frame.primitive?;
        command.sketch.is_none().then_some(command.shape)
    }

    /// Escape before the plane: nothing is created.
    pub(super) fn cancel_primitive_plane(&mut self) -> bool {
        let waited = self.primitive_without_plane().is_some();
        self.frame.primitive = None;
        if waited {
            self.status_message = "Ready".into();
        }
        waited
    }

    /// A click in the view while the primitive waits for its plane.
    pub(super) fn try_pick_primitive_plane(&mut self, position: [i32; 2]) -> bool {
        let Some(shape) = self.primitive_without_plane() else {
            return false;
        };
        if self.view_is_covered(position) {
            return false;
        }
        let drawn = match self.item_at(SelectorKind::WorkPlane, position) {
            Ok(Some(item)) => self.draw_primitive_on(shape, &item),
            Ok(None) => Err("No plane at this point".into()),
            Err(cause) => Err(cause),
        };
        if let Err(cause) = drawn {
            self.status_message = format!("{cause}. {}", plane_prompt(shape));
        }
        true
    }

    /// A row of the browser while the primitive waits for its plane.
    pub(super) fn offer_primitive_plane(&mut self, row: &str) -> Option<Result<(), String>> {
        let shape = self.primitive_without_plane()?;
        let item = self.workspace.row_item(SelectorKind::WorkPlane, row);
        let item = item.map_err(|cause| format!("{cause}. {}", plane_prompt(shape)));
        Some(item.and_then(|item| self.draw_primitive_on(shape, &item)))
    }

    fn draw_primitive_on(&mut self, shape: PrimitiveShape, plane: &str) -> Result<(), String> {
        self.start_sketch_on_plane(sketch_plane(plane))?;
        self.start_primitive_tool(shape, shape.first_tool())
    }

    fn start_primitive_tool(&mut self, shape: PrimitiveShape, tool: &str) -> Result<(), String> {
        if !self.try_start_repl_tool(tool) {
            return Err(format!("{}: expected the tool {tool}", shape.name()));
        }
        let sketch = self.active_sketch();
        self.frame.primitive = Some(PrimitiveCommand { shape, sketch });
        Ok(())
    }

    /// Go on after a step of the sketch tool. True when the primitive used the step.
    pub(super) fn advance_primitive(&mut self, tool: &str, is_done: bool) -> bool {
        let sketch = self.active_sketch();
        let command = self.frame.primitive.filter(|it| it.sketch == sketch);
        let Some((shape, sketch)) = command.map(|it| it.shape).zip(sketch) else {
            return false;
        };
        let advanced = match (shape, tool) {
            (PrimitiveShape::Torus, LINE) if self.drawn_line(sketch).is_some() => {
                self.draw_torus_section(sketch)
            }
            _ if is_done => self.finish_primitive(shape, sketch),
            _ => return false,
        };
        if let Err(cause) = advanced {
            self.frame.primitive = None;
            self.status_message = format!("{}: {cause}", shape.name());
        }
        true
    }

    /// The end of the line is the center of the circle, thus the user gives only its radius.
    fn draw_torus_section(&mut self, sketch: DocumentSketchId) -> Result<(), String> {
        let line = self.drawn_line(sketch);
        let line = line.ok_or("expected the line to the center of the section")?;
        drop(self.workspace.escape_command_line());
        self.workspace.select_all_sketch_entities();
        self.make_construction()?;
        self.clear_sketch_selection();
        self.start_primitive_tool(PrimitiveShape::Torus, CIRCLE)?;
        self.give_sketch_point(line.ends[1], 0.0);
        Ok(())
    }

    fn finish_primitive(
        &mut self,
        shape: PrimitiveShape,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        self.frame.primitive = None;
        let axis = self.add_primitive_axis(shape, sketch)?;
        self.frame.pending_part_panel = Some(shape.panel());
        self.finish_active_sketch_shell_action();
        let Some(axis) = axis else {
            return self.mark_primitive_panel();
        };
        self.store_items("profile", vec![format!("sketch:{}/profile/0", sketch.0)])?;
        self.store_items("axis", vec![format!("sketch:{}/entity/{axis}", sketch.0)])
    }

    fn mark_primitive_panel(&mut self) -> Result<(), String> {
        let is_primitive = PanelValue::Toggle(true);
        let edited = self
            .workspace
            .edit_active_tool_field(PRIMITIVE_FIELD, is_primitive);
        if !edited.error.is_empty() {
            return Err(edited.error);
        }
        self.show_tool_panel();
        Ok(())
    }

    /// The line about which Revolve turns the profile. An extruded shape has none.
    fn add_primitive_axis(
        &mut self,
        shape: PrimitiveShape,
        sketch: DocumentSketchId,
    ) -> Result<Option<u64>, String> {
        let index = self.sketch_index(sketch)?;
        match shape {
            PrimitiveShape::Box | PrimitiveShape::Cylinder => Ok(None),
            PrimitiveShape::Sphere => {
                let circle = self.drawn_circle(sketch);
                add_diameter(self, index, circle.ok_or("expected a circle")?).map(Some)
            }
            PrimitiveShape::Torus => {
                let line = self.drawn_line(sketch);
                add_torus_axis(self, index, line.ok_or("expected a line")?).map(Some)
            }
        }
    }
}

fn plane_prompt(shape: PrimitiveShape) -> String {
    format!("{PLANE_PROMPT} {}", shape.name())
}

/// The name of a selected plane for a new sketch.
pub(super) fn sketch_plane(item: &str) -> &str {
    match item {
        "origin/plane/xy" => "XY",
        "origin/plane/xz" => "XZ",
        "origin/plane/yz" => "YZ",
        other => other,
    }
}
