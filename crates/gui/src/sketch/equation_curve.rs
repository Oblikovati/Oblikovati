// SPDX-License-Identifier: GPL-2.0-only
//! Floating 2D Sketch Equation Curve panel, unit-warning details window, and GUI actions.
use crate::declarative::view_models::sketch::{
    GuiSketchEquationCoordinateSystem as SketchEquationCoordinateSystem,
    GuiSketchEquationRepresentation as SketchEquationRepresentation,
};
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, StyleColor, Ui, WindowFlags};
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId as SketchEntityId};

/// Which input field is currently focused in the 2D Equation Curve panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiEquationCurveField {
    #[default]
    ExprA,
    ExprB,
    Min,
    Max,
}

/// Live state of the 2D Sketch Equation Curve floating panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchEquationCurveStatus {
    pub editing_entity: Option<SketchEntityId>,
    pub representation: SketchEquationRepresentation,
    pub coordinate_system: SketchEquationCoordinateSystem,
    pub expr_a: String,
    pub expr_b: String,
    pub expr_a_display: String,
    pub expr_b_display: String,
    pub min_expr: String,
    pub max_expr: String,
    pub min_display: String,
    pub max_display: String,
    pub expr_a_syntax_error: bool,
    pub expr_b_syntax_error: bool,
    pub expr_a_warning: Option<String>,
    pub expr_b_warning: Option<String>,
    pub min_error: bool,
    pub max_error: bool,
    pub can_accept: bool,
    pub show_units: bool,
    pub show_transform: bool,
    pub transform_x: String,
    pub transform_y: String,
    pub transform_rotation: String,
    pub active_field: GuiEquationCurveField,
    pub expr_a_selected: bool,
    pub warning_details_open: bool,
    pub warning_details_text: String,
    pub options_open: bool,
    pub pinned: bool,
    pub auto_fade: bool,
    pub apply_tooltip_shown: bool,
}

/// Actions dispatched by the 2D Sketch Equation Curve panel and browser/context menus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchEquationCurveAction {
    SetRepresentation(SketchEquationRepresentation),
    SetCoordinateSystem(SketchEquationCoordinateSystem),
    SetExprA(String),
    SetExprB(String),
    SetMin(String),
    SetMax(String),
    FocusField(GuiEquationCurveField),
    SetShowUnits(bool),
    SetShowTransform(bool),
    OpenWarningDetails,
    CloseWarningDetails,
    SetOptionsOpen(bool),
    TogglePin,
    ToggleAutoFade,
    HoverApply(bool),
    Apply,
    Accept,
    Cancel,
    EditExisting {
        sketch: DocumentSketchId,
        entity: SketchEntityId,
    },
    EditSelected,
}

const RED_BG: [f32; 4] = [0.55, 0.14, 0.14, 0.90];
const WARN_BG: [f32; 4] = [0.60, 0.45, 0.08, 0.90];

/// Render the floating 2D Equation Curve panel and separate warning details window when active.
pub(crate) fn draw(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(status) = state.sketch_equation_curve.as_ref() else {
        return;
    };
    let flags =
        WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_COLLAPSE | WindowFlags::NO_SAVED_SETTINGS;
    ui.window("Equation Curve")
        .position([280.0, 120.0], Condition::FirstUseEver)
        .flags(flags)
        .build(|| {
            draw_header(ui, status, actions);
            ui.separator();
            draw_expressions(ui, status, actions);
            draw_bounds(ui, status, actions);
            draw_toggles_and_transform(ui, status, actions);
            ui.separator();
            draw_footer(ui, status, actions);
        });
    if status.warning_details_open {
        ui.window("Equation Curve Warning")
            .position([340.0, 310.0], Condition::FirstUseEver)
            .flags(flags)
            .build(|| {
                ui.text_wrapped(&status.warning_details_text);
                if ui.button("Close") {
                    actions.push(GuiShellAction::SketchEquationCurve(
                        GuiSketchEquationCurveAction::CloseWarningDetails,
                    ));
                }
            });
    }
}

fn draw_header(ui: &Ui, st: &GuiSketchEquationCurveStatus, actions: &mut Vec<GuiShellAction>) {
    let is_param = st.representation == SketchEquationRepresentation::Parametric;
    if ui.radio_button_bool("Parametric", is_param) && !is_param {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::SetRepresentation(
                SketchEquationRepresentation::Parametric,
            ),
        ));
    }
    ui.same_line();
    if ui.radio_button_bool("Explicit", !is_param) && is_param {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Explicit),
        ));
    }
    ui.same_line();
    let is_cart = st.coordinate_system == SketchEquationCoordinateSystem::Cartesian;
    if ui.radio_button_bool("Cartesian", is_cart) && !is_cart {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::SetCoordinateSystem(
                SketchEquationCoordinateSystem::Cartesian,
            ),
        ));
    }
    ui.same_line();
    if ui.radio_button_bool("Polar", !is_cart) && is_cart {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::SetCoordinateSystem(
                SketchEquationCoordinateSystem::Polar,
            ),
        ));
    }
    ui.same_line();
    if ui.button("Options") {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::SetOptionsOpen(!st.options_open),
        ));
    }
    if st.options_open {
        let mut pin = st.pinned;
        if ui.checkbox("Pin Mini-Toolbar Position", &mut pin) {
            actions.push(GuiShellAction::SketchEquationCurve(
                GuiSketchEquationCurveAction::TogglePin,
            ));
        }
        let mut fade = st.auto_fade;
        if ui.checkbox("Auto Fade", &mut fade) {
            actions.push(GuiShellAction::SketchEquationCurve(
                GuiSketchEquationCurveAction::ToggleAutoFade,
            ));
        }
    }
}

fn draw_expressions(ui: &Ui, st: &GuiSketchEquationCurveStatus, actions: &mut Vec<GuiShellAction>) {
    let (label_a, label_b) = match (st.representation, st.coordinate_system) {
        (SketchEquationRepresentation::Parametric, SketchEquationCoordinateSystem::Cartesian) => {
            ("x(t)", Some("y(t)"))
        }
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Cartesian) => {
            ("y(x)", None)
        }
        (SketchEquationRepresentation::Parametric, SketchEquationCoordinateSystem::Polar) => {
            ("r(t)", Some("a(t)"))
        }
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Polar) => {
            ("r(a)", None)
        }
    };
    draw_expr_row(
        ui,
        label_a,
        if st.show_units {
            &st.expr_a_display
        } else {
            &st.expr_a
        },
        st.expr_a_syntax_error,
        st.expr_a_warning.as_deref(),
        GuiEquationCurveField::ExprA,
        GuiSketchEquationCurveAction::SetExprA,
        actions,
    );
    if let Some(lbl_b) = label_b {
        draw_expr_row(
            ui,
            lbl_b,
            if st.show_units {
                &st.expr_b_display
            } else {
                &st.expr_b
            },
            st.expr_b_syntax_error,
            st.expr_b_warning.as_deref(),
            GuiEquationCurveField::ExprB,
            GuiSketchEquationCurveAction::SetExprB,
            actions,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_expr_row(
    ui: &Ui,
    label: &str,
    text: &str,
    syntax_err: bool,
    warning: Option<&str>,
    field: GuiEquationCurveField,
    make_action: fn(String) -> GuiSketchEquationCurveAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut buf = text.to_owned();
    let _tok = syntax_err.then(|| ui.push_style_color(StyleColor::FrameBg, RED_BG));
    ui.set_next_item_width(170.0);
    if ui.input_text(label, &mut buf).build() {
        actions.push(GuiShellAction::SketchEquationCurve(make_action(buf)));
    }
    if ui.is_item_active() {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::FocusField(field),
        ));
    }
    drop(_tok);
    if warning.is_some() {
        ui.same_line();
        let _w = ui.push_style_color(StyleColor::Button, WARN_BG);
        if ui.button(format!("!##warn-{label}")) {
            actions.push(GuiShellAction::SketchEquationCurve(
                GuiSketchEquationCurveAction::OpenWarningDetails,
            ));
        }
    }
}

fn draw_bounds(ui: &Ui, st: &GuiSketchEquationCurveStatus, actions: &mut Vec<GuiShellAction>) {
    let (min_lbl, max_lbl) = match (st.representation, st.coordinate_system) {
        (SketchEquationRepresentation::Parametric, _) => ("tmin", "tmax"),
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Cartesian) => {
            ("xmin", "xmax")
        }
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Polar) => {
            ("amin", "amax")
        }
    };
    let mut min_buf = if st.show_units {
        st.min_display.clone()
    } else {
        st.min_expr.clone()
    };
    let _min_tok = st
        .min_error
        .then(|| ui.push_style_color(StyleColor::FrameBg, RED_BG));
    ui.set_next_item_width(75.0);
    if ui.input_text(min_lbl, &mut min_buf).build() {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::SetMin(min_buf),
        ));
    }
    drop(_min_tok);
    ui.same_line();
    let mut max_buf = if st.show_units {
        st.max_display.clone()
    } else {
        st.max_expr.clone()
    };
    let _max_tok = st
        .max_error
        .then(|| ui.push_style_color(StyleColor::FrameBg, RED_BG));
    ui.set_next_item_width(75.0);
    if ui.input_text(max_lbl, &mut max_buf).build() {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::SetMax(max_buf),
        ));
    }
}

fn draw_toggles_and_transform(
    ui: &Ui,
    st: &GuiSketchEquationCurveStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut units = st.show_units;
    if ui.checkbox("Show units", &mut units) {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::SetShowUnits(units),
        ));
    }
    ui.same_line();
    let mut transform = st.show_transform;
    if ui.checkbox("Show transform", &mut transform) {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::SetShowTransform(transform),
        ));
    }
    if st.show_transform {
        ui.text(format!(
            "X: {}  Y: {}  Rotation: {}",
            st.transform_x, st.transform_y, st.transform_rotation
        ));
    }
}

fn draw_footer(ui: &Ui, st: &GuiSketchEquationCurveStatus, actions: &mut Vec<GuiShellAction>) {
    let _disabled = (!st.can_accept).then(|| ui.begin_disabled(true));
    if ui.button("OK") {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::Accept,
        ));
    }
    ui.same_line();
    if ui.button("+##apply-eq") {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::Apply,
        ));
    }
    if ui.is_item_hovered() {
        ui.tooltip_text("Apply");
    }
    drop(_disabled);
    if st.apply_tooltip_shown {
        ui.same_line();
        ui.text("Apply");
    }
    ui.same_line();
    if ui.button("Cancel") {
        actions.push(GuiShellAction::SketchEquationCurve(
            GuiSketchEquationCurveAction::Cancel,
        ));
    }
}

pub(crate) fn enabled(state: &GuiCommandState) -> bool {
    state.authoring == crate::GuiAuthoringContext::Sketch || state.sketch_equation_curve.is_some()
}

pub(super) fn delete_and_copy_rows(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let delete = GuiShellAction::DeleteSketchSelection;
    if ui
        .menu_item_config("Delete")
        .enabled(delete.enabled(state))
        .build()
    {
        actions.push(delete);
    }
    let copy = GuiShellAction::SketchCopy(crate::GuiSketchCopyAction::Start);
    if ui
        .menu_item_config("Copy")
        .enabled(copy.enabled(state))
        .build()
    {
        actions.push(copy);
    }
}
