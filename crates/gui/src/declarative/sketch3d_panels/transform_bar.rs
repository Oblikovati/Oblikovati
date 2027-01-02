// SPDX-License-Identifier: GPL-2.0-only
//! The toolbar, the triad, and the value fields of 3D Transform in the view (#4430).
//!
//! The host owns the camera, thus the triad comes in window pixels. The controls answer with the
//! events of a property panel, because the host handles these for each 3D sketch tool.

use crate::accessible_controls::AccessibleControls;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::declarative::DeclarativeGuiEvent;
use crate::declarative::accessible_values::record_annotation;
use crate::{GuiFrameRequest, PropertyPanelEvent};
use imgui::{Condition, DrawListMut, StyleColor, Ui, WindowFlags};
use oblikovati_command_core::PanelValue;

const TITLE: &str = "3D Sketch";
/// The name of the center of the triad for assistive tools.
const TRIAD: &str = "Transform Triad";
const TOP_GAP: f32 = 12.0;
/// The fields are beside the center, below the arms that point up.
const FIELD_GAP: f32 = 26.0;
const TIP_GAP: f32 = 18.0;
const LIST_WIDTH: f32 = 104.0;
const FIELD_WIDTH: f32 = 72.0;
const LINE: f32 = 2.5;
const ACTIVE_LINE: f32 = 4.5;
const GRIP: f32 = 5.0;
const ACCEPT_COLOR: [f32; 4] = [0.35, 0.8, 0.4, 1.0];
const CANCEL_COLOR: [f32; 4] = [0.95, 0.3, 0.3, 1.0];
const PREVIEW_COLOR: [f32; 4] = [1.0, 0.62, 0.1, 1.0];

const BAR_FLAGS: WindowFlags = WindowFlags::NO_TITLE_BAR
    .union(WindowFlags::NO_RESIZE)
    .union(WindowFlags::NO_MOVE)
    .union(WindowFlags::NO_SAVED_SETTINGS)
    .union(WindowFlags::NO_FOCUS_ON_APPEARING)
    .union(WindowFlags::ALWAYS_AUTO_RESIZE);

/// What the next click in the view gives; example: `GuiTransformStep::Locate` takes the new
/// place of the triad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiTransformStep {
    #[default]
    Geometry,
    Locate,
    Orient,
}

/// A part of the triad that the user can drag.
///
/// # Example
/// ```
/// use oblikovati_gui::declarative::sketch3d_panels::transform_bar::GuiTransformHandle;
/// let handle = GuiTransformHandle {
///     name: "Move X",
///     path: vec![[400, 300], [480, 300]],
///     grip: [480, 300],
///     color: [1.0, 0.2, 0.2, 1.0],
///     active: true,
/// };
/// assert_eq!(handle.path.last(), Some(&handle.grip));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct GuiTransformHandle {
    pub name: &'static str,
    /// The line of the handle in framebuffer pixels.
    pub path: Vec<[i32; 2]>,
    /// The place of its grip, in framebuffer pixels.
    pub grip: [i32; 2],
    pub color: [f32; 4],
    /// The value fields are for this handle.
    pub active: bool,
}

/// One value that the user can type.
///
/// # Example
/// ```
/// use oblikovati_gui::declarative::sketch3d_panels::transform_bar::GuiTransformField;
/// let field = GuiTransformField { id: "moveX", label: "X:", name: "X", text: "0.0".into() };
/// assert_eq!(field.name, "X");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiTransformField {
    pub id: &'static str,
    pub label: &'static str,
    /// The name for assistive tools, which tells an angle from a distance.
    pub name: &'static str,
    pub text: String,
}

/// The state of 3D Transform for one frame.
///
/// # Example
/// ```
/// use oblikovati_gui::declarative::sketch3d_panels::transform_bar::GuiTransformBar;
/// let bar = GuiTransformBar { mode: "All", space: "World", ..Default::default() };
/// assert!(bar.center.is_none());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiTransformBar {
    pub mode: &'static str,
    pub space: &'static str,
    pub step: GuiTransformStep,
    /// The center of the triad in framebuffer pixels; `None` without selected geometry.
    pub center: Option<[i32; 2]>,
    pub handles: Vec<GuiTransformHandle>,
    pub fields: Vec<GuiTransformField>,
    /// The selected geometry at its new place, in framebuffer pixels.
    pub preview: Vec<[[i32; 2]; 2]>,
    /// The help for the handle at the pointer.
    pub tip: Option<&'static str>,
    /// A property panel has the values and the answers, thus the view shows only the triad.
    pub in_panel: bool,
}

impl GuiTransformBar {
    /// The names in the Mode list.
    pub const MODES: [&'static str; 3] = ["All", "Translation", "Rotation"];
    /// The names in the Space list.
    pub const SPACES: [&'static str; 3] = ["World", "View", "Local"];
}

/// Draw the toolbar, the triad, and the fields of the active 3D Transform command.
pub(crate) fn draw(
    ui: &Ui,
    request: &GuiFrameRequest,
    front: WorkspaceArea,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    let Some(bar) = &request.commands.spatial_transform else {
        return;
    };
    let scale = request.layout_scale();
    let place = |pixel: [i32; 2]| [0, 1].map(|axis| pixel[axis] as f32 / scale[axis]);
    let mut answers = Vec::new();
    draw_triad(ui, bar, &place);
    if !bar.in_panel {
        draw_toolbar(ui, bar, front, &mut answers);
    }
    draw_fields(ui, bar, &place, &mut answers);
    draw_tip(ui, bar);
    events.extend(answers.into_iter().map(DeclarativeGuiEvent::PropertyPanel));
}

/// The lines are above the model and below all windows.
fn draw_triad(ui: &Ui, bar: &GuiTransformBar, place: &impl Fn([i32; 2]) -> [f32; 2]) {
    let list = ui.get_background_draw_list();
    for [start, end] in &bar.preview {
        let line = list.add_line(place(*start), place(*end), PREVIEW_COLOR);
        line.thickness(LINE).build();
    }
    for handle in &bar.handles {
        draw_handle(&list, handle, place);
    }
    if let Some(center) = bar.center {
        record_annotation(TRIAD, "", around(place(center)), None);
    }
}

fn draw_handle(
    list: &DrawListMut<'_>,
    handle: &GuiTransformHandle,
    place: &impl Fn([i32; 2]) -> [f32; 2],
) {
    let width = if handle.active { ACTIVE_LINE } else { LINE };
    for ends in handle.path.windows(2) {
        let line = list.add_line(place(ends[0]), place(ends[1]), handle.color);
        line.thickness(width).build();
    }
    let grip = place(handle.grip);
    let circle = list.add_circle(grip, GRIP, handle.color);
    circle.filled(true).build();
    record_annotation(handle.name, "", around(grip), Some(handle.active));
}

fn around([x, y]: [f32; 2]) -> [f32; 4] {
    [x - GRIP, y - GRIP, x + GRIP, y + GRIP]
}

fn draw_toolbar(
    ui: &Ui,
    bar: &GuiTransformBar,
    front: WorkspaceArea,
    answers: &mut Vec<PropertyPanelEvent>,
) {
    let middle = f32::midpoint(front.left, front.right);
    ui.window("##spatial-transform-bar")
        .position([middle, front.top + TOP_GAP], Condition::Always)
        .position_pivot([0.5, 0.0])
        .flags(BAR_FLAGS)
        .build(|| {
            crate::accessibility::record_dialog(ui, TITLE);
            ui.muted_text(TITLE);
            draw_choices(ui, bar, answers);
            draw_references(ui, bar, answers);
            ui.same_line();
            draw_answers(ui, bar, answers);
        });
}

fn draw_choices(ui: &Ui, bar: &GuiTransformBar, answers: &mut Vec<PropertyPanelEvent>) {
    let (modes, spaces) = (GuiTransformBar::MODES, GuiTransformBar::SPACES);
    draw_choice(ui, ("mode", "Mode"), bar.mode, &modes, answers);
    ui.same_line();
    draw_choice(ui, ("space", "Space"), bar.space, &spaces, answers);
    ui.same_line();
}

fn draw_choice(
    ui: &Ui,
    (id, label): (&str, &str),
    shown: &str,
    names: &[&str],
    answers: &mut Vec<PropertyPanelEvent>,
) {
    ui.set_next_item_width(LIST_WIDTH);
    let Some(_open) = ui.drop_list(label, shown).open() else {
        return;
    };
    for name in names {
        let is_shown = *name == shown;
        if ui.choice_row_config(name).selected(is_shown).build() {
            answers.push(changed(id, PanelValue::Choice((*name).to_owned())));
        }
    }
}

/// Locate and Orient move the triad, thus they need geometry that has one.
fn draw_references(ui: &Ui, bar: &GuiTransformBar, answers: &mut Vec<PropertyPanelEvent>) {
    let _disabled = ui.begin_disabled(bar.center.is_none());
    let rows = [
        ("locate", "Locate", GuiTransformStep::Locate),
        ("orient", "Orient", GuiTransformStep::Orient),
    ];
    for (index, (id, label, step)) in rows.into_iter().enumerate() {
        if index > 0 {
            ui.same_line();
        }
        let on = bar.step == step;
        if ui.small_toggle_button(label, on) {
            answers.push(changed(id, PanelValue::Toggle(!on)));
        }
    }
}

fn draw_answers(ui: &Ui, bar: &GuiTransformBar, answers: &mut Vec<PropertyPanelEvent>) {
    let disabled = ui.begin_disabled(bar.center.is_none());
    if colored_button(ui, "OK##transform-ok", "OK", ACCEPT_COLOR) {
        answers.push(PropertyPanelEvent::Ok);
    }
    drop(disabled);
    ui.same_line();
    if colored_button(ui, "X##transform-cancel", "Cancel", CANCEL_COLOR) {
        answers.push(PropertyPanelEvent::Cancel);
    }
}

fn colored_button(ui: &Ui, label: &str, name: &str, color: [f32; 4]) -> bool {
    let _color = ui.push_style_color(StyleColor::Text, color);
    ui.small_sign_button(label, name)
}

fn draw_fields(
    ui: &Ui,
    bar: &GuiTransformBar,
    place: &impl Fn([i32; 2]) -> [f32; 2],
    answers: &mut Vec<PropertyPanelEvent>,
) {
    let center = bar.center.filter(|_| !bar.fields.is_empty());
    let Some([x, y]) = center.map(place) else {
        return;
    };
    ui.window("##spatial-transform-fields")
        .position([x + FIELD_GAP, y + FIELD_GAP], Condition::Always)
        .flags(BAR_FLAGS)
        .build(|| {
            for field in &bar.fields {
                draw_field(ui, field, answers);
            }
        });
}

fn draw_field(ui: &Ui, field: &GuiTransformField, answers: &mut Vec<PropertyPanelEvent>) {
    ui.muted_text(field.label);
    ui.same_line();
    ui.set_next_item_width(FIELD_WIDTH);
    let mut text = field.text.clone();
    let label = format!("##transform-{}", field.id);
    let input = ui.input_text(label, &mut text).auto_select_all(true);
    if input.build() {
        answers.push(changed(field.id, PanelValue::Expression(text.clone())));
    }
    ui.tell_field(field.name, &text);
}

fn draw_tip(ui: &Ui, bar: &GuiTransformBar) {
    let Some(tip) = bar.tip else { return };
    let [x, y] = ui.io().mouse_pos;
    ui.window("##spatial-transform-tip")
        .position([x + TIP_GAP, y + TIP_GAP], Condition::Always)
        .flags(BAR_FLAGS.union(WindowFlags::NO_INPUTS))
        .build(|| ui.plain_text(tip));
}

fn changed(field: &str, value: PanelValue) -> PropertyPanelEvent {
    PropertyPanelEvent::FieldChanged {
        field_id: field.to_owned(),
        value,
    }
}
