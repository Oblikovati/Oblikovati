// SPDX-License-Identifier: GPL-2.0-only
//! Owner state, status, and GUI dispatch for the 2D Sketch Equation Curve tool.
#[path = "owner_sketch_equation_curve_ops.rs"]
pub(in crate::owner) mod ops;

use crate::owner::*;
use crate::{HeadSketchEdit, sketch_tool::SketchToolState};
use oblikovati_gui::{
    GuiEquationCurveField, GuiSketchEquationCurveAction, GuiSketchEquationCurveStatus,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{
        EquationExprStatus, ExpectedEquationUnit, SketchEntityId, SketchEquationCoordinateSystem,
        SketchEquationCurve2D, SketchEquationCurveInput, SketchEquationRepresentation,
        evaluate_sketch_equation_curve, format_bound_with_unit,
    },
};
use oblikovati_viewport::ViewportSketchPreview;

/// Session-scoped 2D Equation Curve settings remembered across invocations.
#[derive(Clone, Debug)]
pub(in crate::owner) struct SketchEquationCurveSession {
    pub representation: SketchEquationRepresentation,
    pub coordinate_system: SketchEquationCoordinateSystem,
    pub pinned: bool,
    pub auto_fade: bool,
}

impl Default for SketchEquationCurveSession {
    fn default() -> Self {
        Self {
            representation: SketchEquationRepresentation::Parametric,
            coordinate_system: SketchEquationCoordinateSystem::Cartesian,
            pinned: false,
            auto_fade: false,
        }
    }
}

/// Active 2D Sketch Equation Curve invocation state.
pub(crate) struct SketchEquationCurveState {
    pub(crate) edit: HeadSketchEdit,
    pub(crate) generation: u64,
    pub(in crate::owner) editing_entity: Option<SketchEntityId>,
    pub(in crate::owner) representation: SketchEquationRepresentation,
    pub(in crate::owner) coordinate_system: SketchEquationCoordinateSystem,
    pub(in crate::owner) expr_a: String,
    pub(in crate::owner) expr_b: String,
    pub(in crate::owner) min_expr: String,
    pub(in crate::owner) max_expr: String,
    pub(in crate::owner) offset: [f64; 2],
    pub(in crate::owner) rotation_deg: f64,
    pub(in crate::owner) show_units: bool,
    pub(in crate::owner) show_transform: bool,
    pub(in crate::owner) active_field: GuiEquationCurveField,
    pub(in crate::owner) expr_a_selected: bool,
    pub(in crate::owner) warning_details_open: bool,
    pub(in crate::owner) options_open: bool,
    pub(in crate::owner) apply_tooltip_shown: bool,
    pub(crate) preview: Option<ViewportSketchPreview>,
}

impl SketchEquationCurveState {
    pub(super) fn new_creation(
        edit: HeadSketchEdit,
        generation: u64,
        session: &SketchEquationCurveSession,
    ) -> Self {
        let (min_expr, max_expr) =
            default_bounds(session.representation, session.coordinate_system);
        Self {
            edit,
            generation,
            editing_entity: None,
            representation: session.representation,
            coordinate_system: session.coordinate_system,
            expr_a: "0".to_owned(),
            expr_b: "0".to_owned(),
            min_expr: min_expr.to_owned(),
            max_expr: max_expr.to_owned(),
            offset: [0.0, 0.0],
            rotation_deg: 0.0,
            show_units: false,
            show_transform: false,
            active_field: GuiEquationCurveField::ExprA,
            expr_a_selected: true,
            warning_details_open: false,
            options_open: false,
            apply_tooltip_shown: false,
            preview: None,
        }
    }

    fn from_existing(edit: HeadSketchEdit, generation: u64, curve: &SketchEquationCurve2D) -> Self {
        Self {
            edit,
            generation,
            editing_entity: Some(curve.id),
            representation: curve.representation,
            coordinate_system: curve.coordinate_system,
            expr_a: curve.expr_a.clone(),
            expr_b: curve.expr_b.clone().unwrap_or_else(|| "0".to_owned()),
            min_expr: curve.min_expr.clone(),
            max_expr: curve.max_expr.clone(),
            offset: curve.offset,
            rotation_deg: curve.rotation_deg,
            show_units: false,
            show_transform: false,
            active_field: GuiEquationCurveField::ExprA,
            expr_a_selected: true,
            warning_details_open: false,
            options_open: false,
            apply_tooltip_shown: false,
            preview: None,
        }
    }

    pub(super) fn to_input(&self) -> SketchEquationCurveInput {
        SketchEquationCurveInput {
            representation: self.representation,
            coordinate_system: self.coordinate_system,
            expr_a: self.expr_a.clone(),
            expr_b: (self.representation == SketchEquationRepresentation::Parametric)
                .then(|| self.expr_b.clone()),
            min_expr: self.min_expr.clone(),
            max_expr: self.max_expr.clone(),
            offset: self.offset,
            rotation_deg: self.rotation_deg,
        }
    }

    fn reset_for_mode(&mut self) {
        self.expr_a = "0".to_owned();
        self.expr_b = "0".to_owned();
        let (lo, hi) = default_bounds(self.representation, self.coordinate_system);
        self.min_expr = lo.to_owned();
        self.max_expr = hi.to_owned();
        self.active_field = GuiEquationCurveField::ExprA;
        self.expr_a_selected = true;
        self.warning_details_open = false;
        self.preview = None;
    }
}

fn default_bounds(
    repr: SketchEquationRepresentation,
    coords: SketchEquationCoordinateSystem,
) -> (&'static str, &'static str) {
    match (repr, coords) {
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Polar) => {
            ("0", "360deg")
        }
        _ => ("0", "1"),
    }
}

fn bound_unit(
    repr: SketchEquationRepresentation,
    coords: SketchEquationCoordinateSystem,
) -> ExpectedEquationUnit {
    match (repr, coords) {
        (SketchEquationRepresentation::Parametric, _) => ExpectedEquationUnit::Dimensionless,
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Cartesian) => {
            ExpectedEquationUnit::Length
        }
        (SketchEquationRepresentation::Explicit, SketchEquationCoordinateSystem::Polar) => {
            ExpectedEquationUnit::Angle
        }
    }
}

fn format_comma_3(v: f64, suffix: &str) -> String {
    format!("{v:.3} {suffix}").replace('.', ",")
}

fn format_comma_2(v: f64, suffix: &str) -> String {
    format!("{v:.2} {suffix}").replace('.', ",")
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Start the 2D Sketch Equation Curve tool on the active planar sketch.
    pub(in crate::owner) fn start_sketch_equation_curve(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        self.select_placement_sketch(document, sketch)?;
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.clear_geometric_picks(edit)?;
        let state =
            SketchEquationCurveState::new_creation(edit, generation, &self.sketch_memory.equation);
        self.sketch_tool = Some(SketchToolState::EquationCurve(Box::new(state)));
        self.refresh_sketch_equation_curve_preview();
        Ok(())
    }

    /// Reopen an existing 2D Equation Curve for editing.
    pub(in crate::owner) fn edit_sketch_equation_curve_entity(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        entity: SketchEntityId,
    ) -> Result<(), String> {
        self.select_placement_sketch(document, sketch)?;
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        let curve = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?
            .geometry()
            .equation_curve(entity)
            .map_err(|e| e.to_string())?
            .clone();
        let state = SketchEquationCurveState::from_existing(edit, generation, &curve);
        self.sketch_tool = Some(SketchToolState::EquationCurve(Box::new(state)));
        self.refresh_sketch_equation_curve_preview();
        Ok(())
    }

    /// Build the live GUI status snapshot for the floating Equation Curve panel.
    pub(in crate::owner) fn gui_sketch_equation_curve_status(
        &self,
    ) -> Option<GuiSketchEquationCurveStatus> {
        let SketchToolState::EquationCurve(tool) = self.sketch_tool.as_ref()? else {
            return None;
        };
        let session = self.files.workspace().session(tool.edit.document).ok()?;
        let params = &session.snapshot().parameters;
        let input = tool.to_input();
        let eval = evaluate_sketch_equation_curve(&input, params);
        let expr_a_display = match &eval.status_a {
            EquationExprStatus::Valid { with_units, .. } => with_units.clone(),
            _ => tool.expr_a.clone(),
        };
        let expr_b_display = match eval.status_b.as_ref() {
            Some(EquationExprStatus::Valid { with_units, .. }) => with_units.clone(),
            _ => tool.expr_b.clone(),
        };
        let b_unit = bound_unit(tool.representation, tool.coordinate_system);
        let min_display = format_bound_with_unit(&tool.min_expr, b_unit, params);
        let max_display = format_bound_with_unit(&tool.max_expr, b_unit, params);
        let expr_a_warning = eval.status_a.unit_error_message().map(str::to_owned);
        let expr_b_warning = eval
            .status_b
            .as_ref()
            .and_then(EquationExprStatus::unit_error_message)
            .map(str::to_owned)
            .or_else(|| eval.constant_warning.clone());
        let warning_details_text = eval.unit_warning().unwrap_or_default().to_owned();
        let len_unit = params
            .units()
            .preferred_name(oblikovati_model::quantity::Dimension::Length);
        let x_pref = params
            .units()
            .to_preferred(oblikovati_model::quantity::Quantity::new(
                tool.offset[0],
                oblikovati_model::quantity::Dimension::Length,
            ));
        let y_pref = params
            .units()
            .to_preferred(oblikovati_model::quantity::Quantity::new(
                tool.offset[1],
                oblikovati_model::quantity::Dimension::Length,
            ));
        Some(GuiSketchEquationCurveStatus {
            editing_entity: tool.editing_entity,
            representation: tool.representation,
            coordinate_system: tool.coordinate_system,
            expr_a: tool.expr_a.clone(),
            expr_b: tool.expr_b.clone(),
            expr_a_display,
            expr_b_display,
            min_expr: tool.min_expr.clone(),
            max_expr: tool.max_expr.clone(),
            min_display,
            max_display,
            expr_a_syntax_error: eval.status_a.is_syntax_error(),
            expr_b_syntax_error: eval
                .status_b
                .as_ref()
                .is_some_and(EquationExprStatus::is_syntax_error),
            expr_a_warning,
            expr_b_warning,
            min_error: eval.min_error,
            max_error: eval.max_error,
            can_accept: eval.can_accept,
            show_units: tool.show_units,
            show_transform: tool.show_transform,
            transform_x: format_comma_3(x_pref, len_unit),
            transform_y: format_comma_3(y_pref, len_unit),
            transform_rotation: format_comma_2(tool.rotation_deg, "deg"),
            active_field: tool.active_field,
            expr_a_selected: tool.expr_a_selected,
            warning_details_open: tool.warning_details_open,
            warning_details_text,
            options_open: tool.options_open,
            pinned: self.sketch_memory.equation.pinned,
            auto_fade: self.sketch_memory.equation.auto_fade,
            apply_tooltip_shown: tool.apply_tooltip_shown,
        })
    }

    /// Dispatch a GUI action for the 2D Sketch Equation Curve tool.
    pub(in crate::owner) fn sketch_equation_curve_command(
        &mut self,
        action: GuiSketchEquationCurveAction,
    ) -> Result<bool, String> {
        use GuiSketchEquationCurveAction as Act;
        match action {
            Act::EditExisting { sketch, entity } => {
                let doc = self
                    .active_sketch_edit()
                    .map(|e| e.document)
                    .or_else(|| self.files.workspace().active_document())
                    .ok_or_else(|| "no active document for equation curve edit".to_owned())?;
                self.edit_sketch_equation_curve_entity(doc, sketch, entity)?;
                return Ok(true);
            }
            Act::EditSelected => {
                let edit = self
                    .active_sketch_edit()
                    .ok_or_else(|| "no active sketch for equation curve edit".to_owned())?;
                let session = self
                    .files
                    .workspace()
                    .session(edit.document)
                    .map_err(|e| e.to_string())?;
                let geom = session
                    .snapshot()
                    .sketches
                    .get(edit.sketch)
                    .map_err(|e| e.to_string())?
                    .geometry();
                let entity = session
                    .selected_sketch_picks(edit.sketch)
                    .into_iter()
                    .find_map(|p| match p.target() {
                        oblikovati_session::selection::SketchPickTarget::Entity(id)
                            if geom.equation_curve(id).is_ok() =>
                        {
                            Some(id)
                        }
                        _ => None,
                    })
                    .ok_or_else(|| "no selected equation curve to edit".to_owned())?;
                self.edit_sketch_equation_curve_entity(edit.document, edit.sketch, entity)?;
                return Ok(true);
            }
            Act::Accept => return self.commit_sketch_equation_curve(true),
            Act::Apply => return self.commit_sketch_equation_curve(false),
            Act::Cancel => {
                if let Some(SketchToolState::EquationCurve(tool)) = self.sketch_tool.take() {
                    self.clear_geometric_picks(tool.edit).ok();
                    self.command_notice = Some(DesktopCommandNotice::Ready);
                    return Ok(true);
                }
                return Ok(false);
            }
            Act::TogglePin => {
                self.sketch_memory.equation.pinned = !self.sketch_memory.equation.pinned;
                return Ok(true);
            }
            Act::ToggleAutoFade => {
                self.sketch_memory.equation.auto_fade = !self.sketch_memory.equation.auto_fade;
                return Ok(true);
            }
            _ => {}
        }
        let Some(SketchToolState::EquationCurve(tool)) = self.sketch_tool.as_mut() else {
            return Ok(false);
        };
        match action {
            Act::SetRepresentation(repr) => {
                tool.representation = repr;
                self.sketch_memory.equation.representation = repr;
                tool.reset_for_mode();
            }
            Act::SetCoordinateSystem(coords) => {
                tool.coordinate_system = coords;
                self.sketch_memory.equation.coordinate_system = coords;
                tool.reset_for_mode();
            }
            Act::SetExprA(text) => {
                tool.expr_a = text;
                tool.active_field = GuiEquationCurveField::ExprA;
                tool.expr_a_selected = false;
            }
            Act::SetExprB(text) => {
                tool.expr_b = text;
                tool.active_field = GuiEquationCurveField::ExprB;
                tool.expr_a_selected = false;
            }
            Act::SetMin(text) => {
                tool.min_expr = text;
                tool.active_field = GuiEquationCurveField::Min;
            }
            Act::SetMax(text) => {
                tool.max_expr = text;
                tool.active_field = GuiEquationCurveField::Max;
            }
            Act::FocusField(field) => {
                tool.active_field = field;
                tool.expr_a_selected = field == GuiEquationCurveField::ExprA;
            }
            Act::SetShowUnits(show) => tool.show_units = show,
            Act::SetShowTransform(show) => tool.show_transform = show,
            Act::OpenWarningDetails => tool.warning_details_open = true,
            Act::CloseWarningDetails => tool.warning_details_open = false,
            Act::SetOptionsOpen(open) => tool.options_open = open,
            Act::HoverApply(hovered) => tool.apply_tooltip_shown = hovered,
            Act::EditExisting { .. }
            | Act::EditSelected
            | Act::Accept
            | Act::Apply
            | Act::Cancel
            | Act::TogglePin
            | Act::ToggleAutoFade => {}
        }
        self.refresh_sketch_equation_curve_preview();
        Ok(true)
    }
}
