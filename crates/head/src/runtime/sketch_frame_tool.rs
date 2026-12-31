// SPDX-License-Identifier: GPL-2.0-only
//! Edit Coordinate System in the view: the triad of 3D Transform at the frame of a finished sketch
//! (#4430).
//!
//! The panel owns the values. A click on a part of the triad says what the next reference is for,
//! and the triad is always at the frame that the values give. The sketch stays until OK.

use super::{
    DesktopRuntime,
    marking_menu::OpenMenu,
    sketch3d_panels::dynamic::transform::{
        pointer::{lines_only, nearest_handle},
        triad::{TriadFrame, TriadHandle},
    },
};
use oblikovati_api::wire::SketchCoordinateFrameView;
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{
    GuiMarkingSector, GuiSheetNotice, GuiShellAction, GuiViewportMenu, GuiViewportMenuRow,
    declarative::sketch3d_panels::transform_bar::{GuiTransformBar, GuiTransformHandle},
};
use oblikovati_viewport::{ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

pub(super) const EDIT_FRAME: &str = "Sketch.EditCoordinateSystem";
/// The rows of the menu run these names; they are not commands of the catalog.
const FLIP_AXIS: &str = "Sketch.EditCoordinateSystem.FlipAxis";
const ACCEPT: &str = "Sketch.EditCoordinateSystem.Accept";
const TITLE: &str = "Edit Coordinate System";
const FINISH_FIRST: &str =
    "Finish the sketch to edit its coordinate system from the browser context menu.";
const START_PROMPT: &str = "Select Origin, X-axis, or Y-axis to align";
const ORIGIN_PROMPT: &str = "Select vertex, circular edge, or WorkPoint for the origin";
const AXIS_PROMPT: &str = "Select Edge, WorkAxis or SketchLine";
const WANTED_AXIS: &str = "expected an origin axis or a work axis; an edge and a sketch line cannot \
     align a sketch yet";
/// The pointer holds the origin when it is at most this far from it, in pixels.
const ORIGIN_REACH: f64 = 9.0;
const ORIGIN_COLOR: [f32; 4] = [0.95, 0.85, 0.3, 1.0];
const FORWARD: &str = "Forward";
const REVERSE: &str = "Reverse";

/// A part of the triad that takes a reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FramePart {
    Origin,
    X,
    Y,
}

impl FramePart {
    const fn name(self) -> &'static str {
        match self {
            Self::Origin => "Sketch Origin",
            Self::X => "Sketch X Axis",
            Self::Y => "Sketch Y Axis",
        }
    }

    const fn prompt(self) -> &'static str {
        match self {
            Self::Origin => ORIGIN_PROMPT,
            Self::X | Self::Y => AXIS_PROMPT,
        }
    }

    const fn of_handle(handle: TriadHandle) -> Option<Self> {
        match handle {
            TriadHandle::Axis(0) => Some(Self::X),
            TriadHandle::Axis(1) => Some(Self::Y),
            _ => None,
        }
    }

    const fn handle(self) -> Option<TriadHandle> {
        match self {
            Self::Origin => None,
            Self::X => Some(TriadHandle::Axis(0)),
            Self::Y => Some(TriadHandle::Axis(1)),
        }
    }
}

/// The document state and the values of the panel that gave the triad.
type FrameKey = (Option<(DocumentId, u64)>, BTreeMap<String, PanelValue>);

#[derive(Default)]
pub(super) struct SketchFrameTool {
    key: Option<FrameKey>,
    shown: Option<TriadFrame>,
    part: Option<FramePart>,
    hovered: Option<FramePart>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn edits_sketch_frame(&self) -> bool {
        self.active_sketch_tool().as_deref() == Some(EDIT_FRAME)
    }

    /// Run a row of the menu, or refuse the start of the command. False for other commands.
    pub(super) fn runs_frame_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            EDIT_FRAME => return Ok(self.refuses_frame_of_open_sketch()),
            FLIP_AXIS | ACCEPT if !self.edits_sketch_frame() => {
                return Err(format!("{command}: expected an active {TITLE}"));
            }
            FLIP_AXIS => self.flip_sketch_axis()?,
            ACCEPT => self.finish_sketch_tool(false),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// An open sketch cannot get a new frame: tell what to do. False when the command can start.
    fn refuses_frame_of_open_sketch(&mut self) -> bool {
        if self.active_sketch().is_none() {
            return false;
        }
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: TITLE,
            text: FINISH_FIRST.into(),
            answer: "OK",
        });
        true
    }

    /// Start without a chosen part: the prompt tells about all three.
    pub(super) fn begin_sketch_frame(&mut self) {
        self.frame.sketch_frame = SketchFrameTool::default();
        self.follow_sketch_frame();
        if self.edits_sketch_frame() {
            self.status_message = START_PROMPT.into();
        }
    }

    /// Read the frame again when the document or a value of the panel changed.
    pub(super) fn follow_sketch_frame(&mut self) {
        if !self.edits_sketch_frame() {
            if self.frame.sketch_frame.key.is_some() {
                self.frame.sketch_frame = SketchFrameTool::default();
            }
            return;
        }
        let key = self.sketch_frame_key();
        if self.frame.sketch_frame.key.as_ref() == Some(&key) {
            return;
        }
        self.frame.sketch_frame.key = Some(key);
        if let Err(cause) = self.read_sketch_frame() {
            self.status_message = cause;
        }
    }

    fn sketch_frame_key(&self) -> FrameKey {
        let tool = self.workspace.repl().active_tool();
        let values = tool.map(|tool| tool.commit_values()).unwrap_or_default();
        (self.document_state(), values)
    }

    /// A refused value keeps the last frame in the view.
    fn read_sketch_frame(&mut self) -> Result<(), String> {
        let read = self.workspace.preview_sketch_frame();
        let shown = read.map_err(|cause| cause.to_string())?;
        self.frame.sketch_frame.shown = shown.as_ref().and_then(triad_of);
        Ok(())
    }

    /// The triad for the window; `None` for each other command.
    pub(super) fn sketch_frame_bar(&self) -> Option<GuiTransformBar> {
        let tool = &self.frame.sketch_frame;
        let origin = tool.shown?.origin;
        let center = self.view_pixel(origin)?;
        let mut handles = lines_only(self.frame_axis_lines());
        handles.push(GuiTransformHandle {
            name: FramePart::Origin.name(),
            path: Vec::new(),
            grip: center,
            color: ORIGIN_COLOR,
            active: tool.part == Some(FramePart::Origin),
        });
        Some(GuiTransformBar {
            center: Some(center),
            handles,
            tip: tool.hovered.map(FramePart::prompt),
            in_panel: true,
            ..GuiTransformBar::default()
        })
    }

    /// The two arms that the view does not show as a point.
    fn frame_axis_lines(&self) -> Vec<(TriadHandle, GuiTransformHandle)> {
        let tool = &self.frame.sketch_frame;
        let triad = tool.shown;
        let triad = triad.and_then(|frame| Some((frame, self.triad_arm(frame.origin)?)));
        let Some(triad) = triad else {
            return Vec::new();
        };
        let offered = [FramePart::X, FramePart::Y].into_iter();
        let offered = offered.filter_map(FramePart::handle);
        let active = tool.part.and_then(FramePart::handle);
        let mut lines = self.lines_of_handles(&triad, offered, active);
        for (handle, line) in &mut lines {
            line.name = FramePart::of_handle(*handle).map_or(line.name, FramePart::name);
        }
        lines
    }

    fn frame_part_at(&self, position: [i32; 2]) -> Option<FramePart> {
        let origin = self.frame.sketch_frame.shown?.origin;
        let center = self.view_pixel(origin)?;
        let apart = [0, 1].map(|axis| f64::from(position[axis] - center[axis]));
        if apart[0].hypot(apart[1]) <= ORIGIN_REACH {
            return Some(FramePart::Origin);
        }
        nearest_handle(self.frame_axis_lines(), position).and_then(FramePart::of_handle)
    }

    pub(super) fn hover_sketch_frame(&mut self, event: &ViewportEvent) {
        let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event else {
            return;
        };
        if self.edits_sketch_frame() {
            self.frame.sketch_frame.hovered = self.frame_part_at(*position);
        }
    }

    /// A click chooses a part of the triad, or it gives the reference for the chosen part.
    pub(super) fn click_sketch_frame(&mut self, position: [i32; 2]) -> bool {
        // The grips of the triad are in the list of widgets, thus only the window can tell that
        // it has the pointer.
        let is_covered = self.frame.navigation.gui_has_pointer || self.frame.popup_open;
        if !self.edits_sketch_frame() || is_covered {
            return false;
        }
        let done = match (self.frame_part_at(position), self.frame.sketch_frame.part) {
            (Some(part), _) => self.choose_frame_part(part),
            (None, Some(part)) => self.pick_frame_reference(part, position),
            (None, None) => Err(START_PROMPT.to_owned()),
        };
        if let Err(cause) = done {
            self.status_message = cause;
        }
        true
    }

    fn choose_frame_part(&mut self, part: FramePart) -> Result<(), String> {
        self.frame.sketch_frame.part = Some(part);
        self.status_message = part.prompt().into();
        Ok(())
    }

    fn pick_frame_reference(&mut self, part: FramePart, position: [i32; 2]) -> Result<(), String> {
        let kinds: &[SelectorKind] = match part {
            FramePart::Origin => &[SelectorKind::Vertex, SelectorKind::Edge],
            FramePart::X | FramePart::Y => &[SelectorKind::Axis, SelectorKind::Edge],
        };
        for kind in kinds {
            if let Some(item) = self.item_at(*kind, position)? {
                return self.use_frame_reference(part, &item);
            }
        }
        Err(part.prompt().to_owned())
    }

    /// Give a browser row to the chosen part of the triad.
    pub(super) fn offer_row_to_sketch_frame(&mut self, row: &str) -> Option<Result<(), String>> {
        if !self.edits_sketch_frame() {
            return None;
        }
        let Some(part) = self.frame.sketch_frame.part else {
            return Some(Err(START_PROMPT.into()));
        };
        let kind = match part {
            FramePart::Origin => SelectorKind::Vertex,
            FramePart::X | FramePart::Y => SelectorKind::Axis,
        };
        let item = self.workspace.row_item(kind, row);
        let item = item.map_err(|cause| cause.to_string());
        Some(item.and_then(|item| self.use_frame_reference(part, &item)))
    }

    fn use_frame_reference(&mut self, part: FramePart, item: &str) -> Result<(), String> {
        let values = match part {
            FramePart::Origin => vec![("origin", PanelValue::Text(origin_text(item)))],
            FramePart::X | FramePart::Y => axis_values(part, item)?,
        };
        self.change_sketch_frame(values)?;
        self.status_message = part.prompt().into();
        Ok(())
    }

    /// Change the values and the triad. Values that the model refuses go away again.
    fn change_sketch_frame(&mut self, values: Vec<(&str, PanelValue)>) -> Result<(), String> {
        let (_, before) = self.sketch_frame_key();
        self.write_frame_values(values.clone())?;
        let read = self.read_sketch_frame();
        if read.is_err() {
            let old = |id: &str| before.get(id).cloned();
            let empty = || PanelValue::Text(String::new());
            let old = values
                .iter()
                .map(|(id, _)| (*id, old(id).unwrap_or_else(empty)));
            self.write_frame_values(old.collect())?;
        }
        self.frame.sketch_frame.key = Some(self.sketch_frame_key());
        self.show_tool_panel();
        read
    }

    fn write_frame_values(&mut self, values: Vec<(&str, PanelValue)>) -> Result<(), String> {
        for (field, value) in values {
            let edited = self.workspace.edit_active_tool_field(field, value);
            if !edited.error.is_empty() {
                return Err(edited.error);
            }
        }
        Ok(())
    }

    fn frame_choice(&self, field: &str) -> Option<String> {
        let (_, values) = self.sketch_frame_key();
        match values.get(field)? {
            PanelValue::Choice(text) | PanelValue::Text(text) => Some(text.clone()),
            _ => None,
        }
    }

    /// Turn the aligned axis to the other direction of its reference.
    fn flip_sketch_axis(&mut self) -> Result<(), String> {
        let is_reverse = self.frame_choice("direction").as_deref() == Some(REVERSE);
        let next = if is_reverse { FORWARD } else { REVERSE };
        self.change_sketch_frame(vec![("direction", PanelValue::Choice(next.into()))])
    }

    pub(super) fn open_sketch_frame_menu(&mut self, position: [i32; 2]) -> bool {
        let opens = self.edits_sketch_frame() && !self.pixel_is_over_ui(position);
        if opens {
            self.frame.viewport_menu.show(OpenMenu::SketchFrame, None);
        }
        opens
    }

    pub(super) fn sketch_frame_menu(&self) -> GuiViewportMenu {
        let is_set = |field| {
            self.frame_choice(field)
                .is_some_and(|text| !text.is_empty())
        };
        let has_axis = is_set("axis");
        let run = |command: &str| GuiShellAction::RunCommand(command.into());
        let accept = menu_row("OK", run(ACCEPT), has_axis || is_set("origin"));
        let cancel = GuiShellAction::Command("Tool.Cancel");
        let sectors = [(0, accept), (4, menu_row("Cancel (ESC)", cancel, true))];
        let sectors = sectors.map(|(quadrant, row)| GuiMarkingSector { quadrant, row });
        let flip = menu_row("Flip Axis", run(FLIP_AXIS), has_axis);
        self.menu_of(sectors.into(), vec![flip])
    }
}

fn menu_row(label: &str, action: GuiShellAction, enabled: bool) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        enabled,
        ..GuiViewportMenuRow::new(label, action)
    }
}

/// An edge has the name of its topology; a vertex has the text of its place in centimeters.
fn origin_text(item: &str) -> String {
    if let Some(key) = item.strip_prefix("edge:") {
        return key.to_owned();
    }
    let is_place = item.contains(',');
    let values = item.split(',').map(|value| match is_place {
        true => format!("{} cm", value.trim()),
        false => value.to_owned(),
    });
    values.collect::<Vec<_>>().join(", ")
}

fn axis_values(part: FramePart, item: &str) -> Result<Vec<(&'static str, PanelValue)>, String> {
    if !item.starts_with("origin/axis/") && !item.starts_with("axis/") {
        return Err(format!("{TITLE}: {WANTED_AXIS}"));
    }
    let own = if part == FramePart::X { "X" } else { "Y" };
    Ok(vec![
        ("axis", PanelValue::Text(item.to_owned())),
        ("frameAxis", PanelValue::Choice(own.into())),
        ("direction", PanelValue::Choice(FORWARD.into())),
    ])
}

fn triad_of(view: &SketchCoordinateFrameView) -> Option<TriadFrame> {
    let place = |values: &Option<Vec<f64>>| <[f64; 3]>::try_from(values.as_deref()?).ok();
    Some(TriadFrame {
        origin: place(&view.origin)?,
        axes: [
            place(&view.x_axis)?,
            place(&view.y_axis)?,
            place(&view.normal)?,
        ],
    })
}

#[cfg(test)]
#[path = "tests/sketch_frame_tool_tests.rs"]
mod tests;
