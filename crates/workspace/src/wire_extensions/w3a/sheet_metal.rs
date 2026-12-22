// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `sheetMetal.*` and the sheet-metal rule of each part document.
use crate::wire_extensions::WorkspaceWireDocAccess;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{Dimension, Quantity};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

/// All `sheetMetal.*` wire methods.
pub const SHEET_METAL_METHODS: [&str; 4] = [
    METHOD_SHEET_METAL_BEND_ALLOWANCE,
    METHOD_SHEET_METAL_BENDS,
    METHOD_SHEET_METAL_GET_STYLE,
    METHOD_SHEET_METAL_SET_STYLE,
];

const HALF_PI: f64 = std::f64::consts::FRAC_PI_2;

#[derive(Clone, Debug)]
pub(crate) struct SheetMetalRuleState {
    pub(super) name: String,
    pub(super) thickness_expr: String,
    pub(super) thickness_cm: f64,
    pub(super) bend_radius_expr: String,
    pub(super) bend_radius_cm: f64,
    pub(super) relief_shape: String,
    pub(super) relief_width_cm: f64,
    pub(super) relief_depth_cm: f64,
    pub(super) minimum_gap_cm: f64,
    pub(super) unfold_method: String,
    pub(super) k_factor: f64,
    pub(super) corner_relief_shape: String,
    pub(super) corner_relief_size_cm: f64,
    pub(super) corner_relief_placement: String,
    pub(super) three_bend_relief_shape: String,
    pub(super) three_bend_relief_size_cm: f64,
    pub(super) bend_transition: String,
    pub(super) bend_transition_arc_radius_cm: f64,
}

impl Default for SheetMetalRuleState {
    fn default() -> Self {
        let t = 0.1; // 1 mm in cm
        Self {
            name: "Default".into(),
            thickness_expr: "1 mm".into(),
            thickness_cm: t,
            bend_radius_expr: "1 mm".into(),
            bend_radius_cm: t,
            relief_shape: "round".into(),
            relief_width_cm: 0.5 * t,
            relief_depth_cm: 1.5 * t,
            minimum_gap_cm: t,
            unfold_method: "kFactor".into(),
            k_factor: 0.44,
            corner_relief_shape: "trimToBend".into(),
            corner_relief_size_cm: 4.0 * t,
            corner_relief_placement: "bendTangent".into(),
            three_bend_relief_shape: "roundWithRadius".into(),
            three_bend_relief_size_cm: t,
            bend_transition: "none".into(),
            bend_transition_arc_radius_cm: t,
        }
    }
}

impl SheetMetalRuleState {
    pub(super) fn bend_allowance(&self, angle_rad: f64, radius_override_cm: Option<f64>) -> f64 {
        let r = radius_override_cm
            .filter(|v| *v > 0.0)
            .unwrap_or(self.bend_radius_cm);
        angle_rad * (r + self.k_factor * self.thickness_cm)
    }

    pub(super) fn bend_deduction(&self, angle_rad: f64, radius_override_cm: Option<f64>) -> f64 {
        let r = radius_override_cm
            .filter(|v| *v > 0.0)
            .unwrap_or(self.bend_radius_cm);
        let ossb = (angle_rad * 0.5).tan() * (r + self.thickness_cm);
        2.0 * ossb - self.bend_allowance(angle_rad, Some(r))
    }

    pub(super) fn to_wire(&self, params: &ParameterSheet) -> SheetMetalStyleInfo {
        let fmt_len = |cm: f64| {
            let units = params.units();
            let v = units.to_preferred(Quantity::new(cm, Dimension::Length));
            let u = units.preferred_name(Dimension::Length);
            format!("{v:.4} {u}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
                .replace("  ", " ")
        };
        SheetMetalStyleInfo {
            name: self.name.clone(),
            thickness: self.thickness_expr.clone(),
            bend_radius: self.bend_radius_expr.clone(),
            relief_shape: self.relief_shape.clone(),
            relief_width: fmt_len(self.relief_width_cm),
            relief_depth: fmt_len(self.relief_depth_cm),
            mind_gap: fmt_len(self.minimum_gap_cm),
            unfold_method: self.unfold_method.clone(),
            k_factor: self.k_factor,
            bend_allowance: self.bend_allowance(HALF_PI, None),
            corner_relief_shape: self.corner_relief_shape.clone(),
            corner_relief_size: fmt_len(self.corner_relief_size_cm),
            corner_relief_placement: self.corner_relief_placement.clone(),
            three_bend_relief_shape: self.three_bend_relief_shape.clone(),
            three_bend_relief_size: fmt_len(self.three_bend_relief_size_cm),
            bend_transition: self.bend_transition.clone(),
            bend_transition_arc_radius: fmt_len(self.bend_transition_arc_radius_cm),
        }
    }
}

pub(crate) fn dispatch(
    files: &dyn WorkspaceWireDocAccess,
    rules: &mut BTreeMap<u64, SheetMetalRuleState>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let (doc_id, params) = files.active_sheet_metal_part()?;
    let rule = rules.entry(doc_id).or_default();
    match method {
        METHOD_SHEET_METAL_GET_STYLE => crate::host::encode_wire_reply(&SheetMetalStyleResult {
            style: rule.to_wire(params),
        }),
        METHOD_SHEET_METAL_SET_STYLE => {
            let args: SetSheetMetalStyleArgs = crate::host::decode_wire_arguments(method, request)?;
            apply_style_edits(params, rule, args)?;
            crate::host::encode_wire_reply(&SheetMetalStyleResult {
                style: rule.to_wire(params),
            })
        }
        METHOD_SHEET_METAL_BEND_ALLOWANCE => {
            let args: BendAllowanceArgs = crate::host::decode_wire_arguments(method, request)?;
            bend_allowance(params, rule, args)
        }
        METHOD_SHEET_METAL_BENDS => bends_result(),
        _ => Err(Error(format!("sheetMetal: unsupported method {method:?}"))),
    }
}

fn resolve_qty(params: &ParameterSheet, expr: &str, dim: Dimension) -> Result<f64, Error> {
    let mut quantity = params
        .evaluate_expression(expr.trim())
        .map_err(|cause| Error(cause.to_string()))?;
    if quantity.dimension == Dimension::Unitless && dim != Dimension::Unitless {
        quantity = params.units().from_preferred(quantity.value, dim);
    }
    if quantity.dimension != dim {
        return Err(Error(format!(
            "expression {expr:?} has incompatible dimension {:?}",
            quantity.dimension
        )));
    }
    if !quantity.value.is_finite() {
        return Err(Error(format!("expression {expr:?} resolved to non-finite")));
    }
    Ok(quantity.value)
}

fn apply_style_edits(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    args: SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    if !args.thickness.trim().is_empty() {
        let v = resolve_qty(params, &args.thickness, Dimension::Length)?;
        if v <= 0.0 {
            return Err(Error(format!(
                "sheetMetal thickness {:?}: must be positive",
                args.thickness
            )));
        }
        rule.thickness_cm = v;
        rule.thickness_expr = args.thickness.trim().into();
    }
    if !args.bend_radius.trim().is_empty() {
        let v = resolve_qty(params, &args.bend_radius, Dimension::Length)?;
        if v < 0.0 {
            return Err(Error(format!(
                "sheetMetal bendRadius {:?}: must be non-negative",
                args.bend_radius
            )));
        }
        rule.bend_radius_cm = v;
        rule.bend_radius_expr = args.bend_radius.trim().into();
    }
    if !args.relief_shape.trim().is_empty() {
        match args.relief_shape.trim() {
            "round" | "straight" | "tear" => rule.relief_shape = args.relief_shape.trim().into(),
            other => {
                return Err(Error(format!(
                    "sheetMetal reliefShape {other:?}: want round|straight|tear"
                )));
            }
        }
    }
    if !args.relief_width.trim().is_empty() {
        rule.relief_width_cm = resolve_qty(params, &args.relief_width, Dimension::Length)?;
    }
    if !args.relief_depth.trim().is_empty() {
        rule.relief_depth_cm = resolve_qty(params, &args.relief_depth, Dimension::Length)?;
    }
    if !args.minimum_gap.trim().is_empty() {
        rule.minimum_gap_cm = resolve_qty(params, &args.minimum_gap, Dimension::Length)?;
    }
    apply_corner_and_transition_edits(params, rule, &args)?;
    apply_unfold_edits(rule, &args)
}

fn apply_corner_and_transition_edits(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    args: &SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    let valid_corner = |s: &str| {
        matches!(
            s,
            "trimToBend"
                | "round"
                | "square"
                | "tear"
                | "fullRound"
                | "roundWithRadius"
                | "intersection"
        )
    };
    if !args.corner_relief_shape.trim().is_empty() {
        let s = args.corner_relief_shape.trim();
        if !valid_corner(s) {
            return Err(Error(format!(
                "sheetMetal cornerReliefShape {s:?}: want trimToBend|round|square|tear|fullRound|roundWithRadius|intersection"
            )));
        }
        rule.corner_relief_shape = s.into();
    }
    if !args.three_bend_relief_shape.trim().is_empty() {
        let s = args.three_bend_relief_shape.trim();
        if !valid_corner(s) {
            return Err(Error(format!(
                "sheetMetal threeBendReliefShape {s:?}: want trimToBend|round|square|tear|fullRound|roundWithRadius|intersection"
            )));
        }
        rule.three_bend_relief_shape = s.into();
    }
    if !args.corner_relief_placement.trim().is_empty() {
        match args.corner_relief_placement.trim() {
            "bendTangent" | "bendIntersection" | "alongBend" => {
                rule.corner_relief_placement = args.corner_relief_placement.trim().into();
            }
            other => {
                return Err(Error(format!(
                    "sheetMetal cornerReliefPlacement {other:?}: want bendTangent|bendIntersection|alongBend"
                )));
            }
        }
    }
    if !args.corner_relief_size.trim().is_empty() {
        rule.corner_relief_size_cm =
            resolve_qty(params, &args.corner_relief_size, Dimension::Length)?;
    }
    if !args.three_bend_relief_size.trim().is_empty() {
        rule.three_bend_relief_size_cm =
            resolve_qty(params, &args.three_bend_relief_size, Dimension::Length)?;
    }
    if !args.bend_transition.trim().is_empty() {
        match args.bend_transition.trim() {
            "none" | "intersection" | "straightLine" | "arc" | "trimToBend" => {
                rule.bend_transition = args.bend_transition.trim().into();
            }
            other => {
                return Err(Error(format!(
                    "sheetMetal bendTransition {other:?}: want none|intersection|straightLine|arc|trimToBend"
                )));
            }
        }
    }
    if !args.bend_transition_arc_radius.trim().is_empty() {
        rule.bend_transition_arc_radius_cm =
            resolve_qty(params, &args.bend_transition_arc_radius, Dimension::Length)?;
    }
    Ok(())
}

fn apply_unfold_edits(
    rule: &mut SheetMetalRuleState,
    args: &SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    let method = args.unfold_method.trim();
    if method.is_empty() && args.k_factor == 0.0 {
        return Ok(());
    }
    if !method.is_empty() && method != "kFactor" {
        return Err(Error(format!(
            "sheetMetal unfoldMethod {method:?}: only \"kFactor\" is settable via setStyle"
        )));
    }
    if args.k_factor != 0.0 {
        if !args.k_factor.is_finite() || args.k_factor < 0.0 || args.k_factor > 1.0 {
            return Err(Error(format!(
                "sheetMetal kFactor {}: expected value in [0, 1]",
                args.k_factor
            )));
        }
        rule.k_factor = args.k_factor;
    }
    rule.unfold_method = "kFactor".into();
    Ok(())
}

fn bend_allowance(
    params: &ParameterSheet,
    rule: &SheetMetalRuleState,
    args: BendAllowanceArgs,
) -> Result<Vec<u8>, Error> {
    if args.angle.trim().is_empty() {
        return Err(Error("sheetMetal.bendAllowance: angle is required".into()));
    }
    let angle_rad = resolve_qty(params, &args.angle, Dimension::Angle)?;
    let radius_cm = if args.radius.trim().is_empty() {
        None
    } else {
        Some(resolve_qty(params, &args.radius, Dimension::Length)?)
    };
    crate::host::encode_wire_reply(&BendAllowanceResult {
        bend_allowance: rule.bend_allowance(angle_rad, radius_cm),
        bend_deduction: rule.bend_deduction(angle_rad, radius_cm),
    })
}

/// No bend feature exists yet (#4308), thus a sheet-metal part has no bends to report.
fn bends_result() -> Result<Vec<u8>, Error> {
    crate::host::encode_wire_reply(&BendsResult {
        bends: Some(Vec::new()),
        total_allowance: 0.0,
    })
}
