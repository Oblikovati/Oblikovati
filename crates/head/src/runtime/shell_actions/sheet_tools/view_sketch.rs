// SPDX-License-Identifier: GPL-2.0-only
//! A sketch on a view of the sheet: Start Sketch, its shapes, and Finish Sketch (#4399, #4434).
//!
//! Each shape is one step of the undo. A break-out without a boundary starts a sketch too, and the
//! end of that sketch opens the panel of the break-out.

use super::pick::{self, Need};
use crate::runtime::DesktopRuntime;
use oblikovati_foundation::{SheetItem, SheetSketchShape as Shape};
use oblikovati_gui::GuiSheetPick;
use oblikovati_workspace::{DocumentFiles, WorkspaceError};

const START: &str = "Drawing.StartSketch";
const FINISH: &str = "Drawing.FinishSketch";
const SELECT_VIEW: &str = "Select a view for the sketch";
/// The commands of the shapes, with the prompts for their two clicks.
const SHAPES: [(&str, Shape, [&str; 2]); 3] = [
    (
        "Drawing.SketchLine",
        Shape::Line,
        [
            "Select the start point of the line",
            "Select the end point of the line",
        ],
    ),
    (
        "Drawing.SketchCircle",
        Shape::Circle,
        [
            "Select the center of the circle",
            "Select a point on the circle",
        ],
    ),
    (
        "Drawing.SketchRectangle",
        Shape::Rectangle,
        [
            "Select the first corner of the rectangle",
            "Select the opposite corner of the rectangle",
        ],
    ),
];

/// The sketch that is open on the sheet.
#[derive(Default)]
pub(super) enum ViewSketch {
    #[default]
    Closed,
    /// Start Sketch waits for its view.
    NeedsView,
    Open(OpenSketch),
}

#[derive(Clone)]
pub(super) struct OpenSketch {
    view: String,
    name: String,
    /// The index of the shape command that runs.
    shape: Option<usize>,
    first: Option<[f64; 2]>,
    /// The break-out command asked for this sketch.
    for_break_out: bool,
    /// The section whose cutting line is this sketch.
    cuts: Option<String>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of the sketch; `false` for a different command.
    pub(super) fn run_view_sketch_command(&mut self, id: &str) -> Result<bool, String> {
        let shape = SHAPES.iter().position(|(command, ..)| *command == id);
        match (id, shape) {
            (START, _) => self.start_view_sketch()?,
            (FINISH, _) => self.finish_view_sketch()?,
            (_, Some(shape)) => {
                let sketch = self.open_sketch(id)?;
                (sketch.shape, sketch.first) = (Some(shape), None);
                self.show_sketch_prompt();
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn open_sketch(&mut self, command: &str) -> Result<&mut OpenSketch, String> {
        match &mut self.frame.sheet_tool.sketch {
            ViewSketch::Open(sketch) => Ok(sketch),
            _ => Err(format!(
                "{command}: expected an open sketch, use Start Sketch first"
            )),
        }
    }

    fn start_view_sketch(&mut self) -> Result<(), String> {
        if self.workspace.active_drawing_views().is_none() {
            return Err(format!("{START}: expected a drawing in front"));
        }
        self.dismiss_all_domain_panels(true);
        self.frame.sheet_tool.end();
        if let Some(view) = self.selected_sheet_view() {
            self.drawing_canvas.select(None);
            return self.sketch_on(&view, false);
        }
        self.frame.sheet_tool.sketch = ViewSketch::NeedsView;
        self.status_message = SELECT_VIEW.into();
        Ok(())
    }

    /// Start a new sketch on a view.
    pub(super) fn sketch_on(&mut self, view: &str, for_break_out: bool) -> Result<(), String> {
        let name = self.workspace.start_view_sketch(view);
        let name = name.map_err(|cause| cause.to_string())?;
        self.open_view_sketch(view, &name, for_break_out);
        self.sync_display_from_workspace().map(drop)
    }

    /// Open a sketch that is on the view, or a new one.
    pub(super) fn open_view_sketch(&mut self, view: &str, name: &str, for_break_out: bool) {
        self.enter_sketch(OpenSketch {
            view: view.to_owned(),
            name: name.to_owned(),
            shape: None,
            first: None,
            for_break_out,
            cuts: None,
        });
    }

    /// Open the cutting line of a section as a sketch of its parent view.
    pub(super) fn open_section_line(&mut self, section: &str) -> Result<(), WorkspaceError> {
        let (view, name, _) = self.workspace.section_line_sketch(section)?;
        self.shell.close_property_panel();
        self.enter_sketch(OpenSketch {
            view,
            name,
            shape: None,
            first: None,
            for_break_out: false,
            cuts: Some(section.to_owned()),
        });
        Ok(())
    }

    fn enter_sketch(&mut self, sketch: OpenSketch) {
        self.frame.sheet_tool.end();
        self.frame.sheet_tool.sketch = ViewSketch::Open(sketch);
        self.show_sketch_prompt();
    }

    fn show_sketch_prompt(&mut self) {
        let ViewSketch::Open(sketch) = &self.frame.sheet_tool.sketch else {
            return;
        };
        self.status_message = match sketch.shape {
            Some(shape) => SHAPES[shape].2[usize::from(sketch.first.is_some())].into(),
            None if sketch.cuts.is_some() => format!(
                "Drawing Sketch {} of view {}: select Line to make the cutting line longer, or Finish Sketch",
                sketch.name, sketch.view
            ),
            None => format!(
                "Drawing Sketch {} of view {}: select Line, Circle, Rectangle, or Finish Sketch",
                sketch.name, sketch.view
            ),
        };
    }

    fn finish_view_sketch(&mut self) -> Result<(), String> {
        let OpenSketch {
            view,
            name,
            for_break_out,
            ..
        } = self.open_sketch(FINISH)?.clone();
        self.frame.sheet_tool.sketch = ViewSketch::Closed;
        self.status_message = format!("Finished {name} of view {view}");
        if for_break_out {
            self.start_break_out(&view, &name);
        }
        Ok(())
    }

    /// Another command ends the sketch; its curves stay in the drawing.
    pub(in crate::runtime) fn close_view_sketch(&mut self) {
        self.frame.sheet_tool.sketch = ViewSketch::Closed;
    }

    /// The next click gives the second point of a shape.
    pub(super) fn draws_sketch_shape(&self) -> bool {
        matches!(&self.frame.sheet_tool.sketch, ViewSketch::Open(sketch) if sketch.first.is_some())
    }

    /// Give a click to the open sketch; `false` when none takes it.
    pub(super) fn give_view_sketch_click(&mut self, click: &GuiSheetPick) -> bool {
        let given = match &self.frame.sheet_tool.sketch {
            ViewSketch::Closed => return false,
            ViewSketch::NeedsView => match self.view_under(click) {
                Some(view) => self.sketch_on(&view, false),
                None => Err(format!("{SELECT_VIEW}: nothing to select at this point")),
            },
            // The second press of a double-click is not a second point.
            ViewSketch::Open(open) if click.double_click && open.first.is_some() => Ok(()),
            ViewSketch::Open(_) => self.draw_view_sketch(click),
        };
        if let Err(reason) = given {
            self.status_message = reason;
        }
        true
    }

    fn draw_view_sketch(&mut self, click: &GuiSheetPick) -> Result<(), String> {
        let at = click.sheet_mm;
        let sketch = self.open_sketch(FINISH)?;
        let Some(shape) = sketch.shape else {
            return Err("expected a shape: select Line, Circle, or Rectangle".into());
        };
        let Some(first) = sketch.first.take() else {
            sketch.first = Some(at);
            self.show_sketch_prompt();
            return Ok(());
        };
        let sketch = sketch.clone();
        let reach = super::REACH_PX * click.mm_per_pixel;
        self.draw_shape(&sketch, SHAPES[shape].1, [first, at], reach)?;
        self.show_sketch_prompt();
        self.sync_display_from_workspace().map(drop)
    }

    fn draw_shape(
        &mut self,
        sketch: &OpenSketch,
        shape: Shape,
        points: [[f64; 2]; 2],
        reach: f64,
    ) -> Result<(), String> {
        let place = (sketch.view.as_str(), sketch.name.as_str());
        let drawn = match &sketch.cuts {
            None => self.workspace.draw_in_view_sketch(place, shape, points),
            Some(section) if shape == Shape::Line => {
                self.workspace.extend_section_line(section, points, reach)
            }
            Some(_) => return Err(cutting_line_error(&sketch.name, shape)),
        };
        drawn.map_err(|cause| cause.to_string())
    }

    /// Escape ends the shape, and then the sketch stays open.
    pub(super) fn end_sketch_shape(&mut self) -> bool {
        let sketch = &mut self.frame.sheet_tool.sketch;
        let ended = match sketch {
            ViewSketch::Closed => false,
            ViewSketch::NeedsView => {
                *sketch = ViewSketch::Closed;
                self.status_message = "Ready".into();
                return true;
            }
            ViewSketch::Open(open) => {
                open.first = None;
                open.shape.take().is_some()
            }
        };
        self.show_sketch_prompt();
        ended
    }

    /// The shape at the pointer, before its second click.
    pub(super) fn sketch_ghost(&self) -> Option<Vec<[f64; 2]>> {
        let ViewSketch::Open(sketch) = &self.frame.sheet_tool.sketch else {
            return None;
        };
        let (a, b) = sketch.first.zip(self.frame.sheet_tool.pointer)?;
        Some(match SHAPES[sketch.shape?].1 {
            Shape::Line => vec![a, b],
            Shape::Circle => super::view_panels::fence(a, b, false),
            Shape::Rectangle => vec![a, [b[0], a[1]], b, [a[0], b[1]], a],
        })
    }

    /// The curves of the open sketch, thus the user sees which ones belong to it.
    pub(super) fn open_sketch_lines(&self) -> Vec<Vec<[f64; 2]>> {
        let ViewSketch::Open(sketch) = &self.frame.sheet_tool.sketch else {
            return Vec::new();
        };
        if let Some(section) = &sketch.cuts {
            let line = self.workspace.section_line_sketch(section);
            return line.map(|(.., points)| vec![points]).unwrap_or_default();
        }
        let item = self.sheet_item(&sketch.view, &sketch.name);
        item.map(|item| item.marks).unwrap_or_default()
    }

    pub(super) fn sheet_item(&self, view: &str, name: &str) -> Option<SheetItem> {
        let scene = self.active_sheet()?;
        let mut items = scene.items.iter();
        items
            .find(|item| item.view == view && item.name == name)
            .cloned()
    }

    fn view_under(&self, click: &GuiSheetPick) -> Option<String> {
        let scene = self.active_sheet()?;
        let reach = super::REACH_PX * click.mm_per_pixel;
        let view = pick::find(&scene, Need::View, click.sheet_mm, reach)?.view?;
        Some(scene.views[view].0.clone())
    }
}

fn cutting_line_error(name: &str, shape: Shape) -> String {
    format!("{name}: expected a Line in a cutting line, got {shape:?}")
}
