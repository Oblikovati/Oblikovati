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
    pub(super) corners: SheetMetalCornerRule,
}

#[derive(Clone, Debug)]
pub(super) struct SheetMetalCornerRule {
    pub(super) corner_relief_shape: String,
    pub(super) corner_relief_size_cm: f64,
    pub(super) corner_relief_placement: String,
    pub(super) three_bend_relief_shape: String,
    pub(super) three_bend_relief_size_cm: f64,
    pub(super) bend_transition: String,
    pub(super) bend_transition_arc_radius_cm: f64,
}

impl Default for SheetMetalCornerRule {
    fn default() -> Self {
        let t = 0.1; // 1 mm in cm
        Self {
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
            corners: SheetMetalCornerRule::default(),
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
        let len = |cm| format_sheet_length(params, cm);
        let mut info = SheetMetalStyleInfo {
            name: self.name.clone(),
            thickness: self.thickness_expr.clone(),
            bend_radius: self.bend_radius_expr.clone(),
            relief_shape: self.relief_shape.clone(),
            relief_width: len(self.relief_width_cm),
            relief_depth: len(self.relief_depth_cm),
            mind_gap: len(self.minimum_gap_cm),
            unfold_method: self.unfold_method.clone(),
            k_factor: self.k_factor,
            bend_allowance: self.bend_allowance(HALF_PI, None),
            ..Default::default()
        };
        self.fill_corner_wire(&mut info, params);
        info
    }

    fn fill_corner_wire(&self, info: &mut SheetMetalStyleInfo, params: &ParameterSheet) {
        let len = |cm| format_sheet_length(params, cm);
        let c = &self.corners;
        info.corner_relief_shape = c.corner_relief_shape.clone();
        info.corner_relief_size = len(c.corner_relief_size_cm);
        info.corner_relief_placement = c.corner_relief_placement.clone();
        info.three_bend_relief_shape = c.three_bend_relief_shape.clone();
        info.three_bend_relief_size = len(c.three_bend_relief_size_cm);
        info.bend_transition = c.bend_transition.clone();
        info.bend_transition_arc_radius = len(c.bend_transition_arc_radius_cm);
    }
}

fn format_sheet_length(params: &ParameterSheet, cm: f64) -> String {
    let units = params.units();
    let v = units.to_preferred(Quantity::new(cm, Dimension::Length));
    let u = units.preferred_name(Dimension::Length);
    format!("{v:.4} {u}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
        .replace("  ", " ")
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
        METHOD_SHEET_METAL_GET_STYLE => style_reply(params, rule),
        METHOD_SHEET_METAL_SET_STYLE => set_style(params, rule, method, request),
        METHOD_SHEET_METAL_BEND_ALLOWANCE => {
            let args: BendAllowanceArgs = crate::host::decode_wire_arguments(method, request)?;
            bend_allowance(params, rule, args)
        }
        METHOD_SHEET_METAL_BENDS => bends_result(),
        _ => Err(Error(format!("sheetMetal: unsupported method {method:?}"))),
    }
}

fn style_reply(params: &ParameterSheet, rule: &SheetMetalRuleState) -> Result<Vec<u8>, Error> {
    crate::host::encode_wire_reply(&SheetMetalStyleResult {
        style: rule.to_wire(params),
    })
}

fn set_style(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SetSheetMetalStyleArgs = crate::host::decode_wire_arguments(method, request)?;
    apply_style_edits(params, rule, args)?;
    style_reply(params, rule)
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

fn set_length_if_present(params: &ParameterSheet, expr: &str, slot: &mut f64) -> Result<(), Error> {
    if !expr.trim().is_empty() {
        *slot = resolve_qty(params, expr, Dimension::Length)?;
    }
    Ok(())
}

fn set_enum_if_present(
    field: &str,
    raw: &str,
    allowed: &[&str],
    slot: &mut String,
) -> Result<(), Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if !allowed.contains(&trimmed) {
        let joined = allowed.join("|");
        return Err(Error(format!(
            "sheetMetal {field} {trimmed:?}: want {joined}"
        )));
    }
    *slot = trimmed.into();
    Ok(())
}

fn apply_thickness_and_radius(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    args: &SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    apply_thickness(params, rule, &args.thickness)?;
    apply_bend_radius(params, rule, &args.bend_radius)
}

fn apply_thickness(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    raw: &str,
) -> Result<(), Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let v = resolve_qty(params, raw, Dimension::Length)?;
    if v <= 0.0 {
        return Err(Error(format!(
            "sheetMetal thickness {raw:?}: must be positive"
        )));
    }
    rule.thickness_cm = v;
    rule.thickness_expr = trimmed.into();
    Ok(())
}

fn apply_bend_radius(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    raw: &str,
) -> Result<(), Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let v = resolve_qty(params, raw, Dimension::Length)?;
    if v < 0.0 {
        return Err(Error(format!(
            "sheetMetal bendRadius {raw:?}: must be non-negative"
        )));
    }
    rule.bend_radius_cm = v;
    rule.bend_radius_expr = trimmed.into();
    Ok(())
}

fn apply_style_edits(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    args: SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    apply_thickness_and_radius(params, rule, &args)?;
    set_enum_if_present(
        "reliefShape",
        &args.relief_shape,
        &["round", "straight", "tear"],
        &mut rule.relief_shape,
    )?;
    set_length_if_present(params, &args.relief_width, &mut rule.relief_width_cm)?;
    set_length_if_present(params, &args.relief_depth, &mut rule.relief_depth_cm)?;
    set_length_if_present(params, &args.minimum_gap, &mut rule.minimum_gap_cm)?;
    apply_corner_and_transition_edits(params, rule, &args)?;
    apply_unfold_edits(rule, &args)
}

const CORNER_SHAPES: &[&str] = &[
    "trimToBend",
    "round",
    "square",
    "tear",
    "fullRound",
    "roundWithRadius",
    "intersection",
];
const CORNER_PLACEMENTS: &[&str] = &["bendTangent", "bendIntersection", "alongBend"];
const BEND_TRANSITIONS: &[&str] = &["none", "intersection", "straightLine", "arc", "trimToBend"];

fn apply_corner_and_transition_edits(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    args: &SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    apply_corner_relief_edits(params, rule, args)?;
    apply_transition_edits(params, rule, args)
}

fn apply_corner_relief_edits(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    args: &SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    apply_corner_relief_shapes(rule, args)?;
    let cp = &args.corner_relief_placement;
    set_enum_if_present(
        "cornerReliefPlacement",
        cp,
        CORNER_PLACEMENTS,
        &mut rule.corners.corner_relief_placement,
    )?;
    set_length_if_present(
        params,
        &args.corner_relief_size,
        &mut rule.corners.corner_relief_size_cm,
    )
}

fn apply_corner_relief_shapes(
    rule: &mut SheetMetalRuleState,
    args: &SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    let cs = &args.corner_relief_shape;
    set_enum_if_present(
        "cornerReliefShape",
        cs,
        CORNER_SHAPES,
        &mut rule.corners.corner_relief_shape,
    )?;
    let s3 = &args.three_bend_relief_shape;
    set_enum_if_present(
        "threeBendReliefShape",
        s3,
        CORNER_SHAPES,
        &mut rule.corners.three_bend_relief_shape,
    )
}

fn apply_transition_edits(
    params: &ParameterSheet,
    rule: &mut SheetMetalRuleState,
    args: &SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    let s3 = &args.three_bend_relief_size;
    set_length_if_present(params, s3, &mut rule.corners.three_bend_relief_size_cm)?;
    let bt = &args.bend_transition;
    set_enum_if_present(
        "bendTransition",
        bt,
        BEND_TRANSITIONS,
        &mut rule.corners.bend_transition,
    )?;
    let r = &args.bend_transition_arc_radius;
    set_length_if_present(params, r, &mut rule.corners.bend_transition_arc_radius_cm)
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
        rule.k_factor = validate_k_factor(args.k_factor)?;
    }
    rule.unfold_method = "kFactor".into();
    Ok(())
}

fn validate_k_factor(k: f64) -> Result<f64, Error> {
    if !k.is_finite() || !(0.0..=1.0).contains(&k) {
        return Err(Error(format!(
            "sheetMetal kFactor {k}: expected value in [0, 1]"
        )));
    }
    Ok(k)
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
