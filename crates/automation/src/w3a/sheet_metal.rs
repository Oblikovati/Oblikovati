// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `sheetMetal.*` (5 methods) and per-document sheet-metal state.
use oblikovati_api::{
    Error,
    types::{Box2d, Point2d, SUB_TYPE_SHEET_METAL_PART},
    wire::*,
};
use oblikovati_model::{
    history::DocumentSnapshot,
    quantity::{Dimension, Quantity},
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

/// All `sheetMetal.*` wire methods.
pub const SHEET_METAL_METHODS: [&str; 5] = [
    METHOD_SHEET_METAL_BEND_ALLOWANCE,
    METHOD_SHEET_METAL_BENDS,
    METHOD_SHEET_METAL_GET_STYLE,
    METHOD_SHEET_METAL_SET_STYLE,
    METHOD_SHEET_METAL_UNFOLD,
];

const HALF_PI: f64 = std::f64::consts::FRAC_PI_2;

#[derive(Clone, Debug)]
pub(super) struct SheetMetalRuleState {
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

    pub(super) fn to_wire(&self, snapshot: &DocumentSnapshot) -> SheetMetalStyleInfo {
        let fmt_len = |cm: f64| {
            let units = snapshot.parameters.units();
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

#[derive(Clone, Debug)]
pub(super) struct OrientationRecord {
    pub(super) name: String,
    pub(super) alignment_type: String,
    pub(super) alignment_rotation_deg: f64,
    pub(super) alignment_axis_hex: String,
    pub(super) flip_alignment_axis: bool,
    pub(super) flip_base_face: bool,
}

#[derive(Clone, Debug)]
pub(super) struct CenterlineRecord {
    pub(super) start: Point2d,
    pub(super) end: Point2d,
}

#[derive(Clone, Debug)]
pub(super) struct BendRecord {
    pub(super) feature: String,
    pub(super) angle_deg: f64,
    pub(super) radius_cm: f64,
    pub(super) fold_down: bool,
}

#[derive(Clone, Debug)]
pub(super) struct SheetMetalDocState {
    pub(super) rule: SheetMetalRuleState,
    pub(super) orientations: Vec<OrientationRecord>,
    pub(super) active_orientation: String,
    pub(super) defer_update: bool,
    pub(super) centerlines: Vec<CenterlineRecord>,
    pub(super) bends: Vec<BendRecord>,
    pub(super) bend_order: Vec<String>,
    pub(super) flat_width_cm: f64,
    pub(super) flat_height_cm: f64,
    pub(super) unfolded: bool,
}

impl Default for SheetMetalDocState {
    fn default() -> Self {
        Self {
            rule: SheetMetalRuleState::default(),
            orientations: vec![OrientationRecord {
                name: "Default".into(),
                alignment_type: "horizontal".into(),
                alignment_rotation_deg: 0.0,
                alignment_axis_hex: String::new(),
                flip_alignment_axis: false,
                flip_base_face: false,
            }],
            active_orientation: "Default".into(),
            defer_update: false,
            centerlines: Vec::new(),
            bends: Vec::new(),
            bend_order: Vec::new(),
            flat_width_cm: 10.0,
            flat_height_cm: 5.0,
            unfolded: false,
        }
    }
}

pub(super) fn require_sheet_metal_part<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
) -> Result<u64, Error> {
    let doc_id = crate::part_owner::active_part(files)?;
    let info = files
        .document_info(doc_id)
        .map_err(|cause| Error(cause.to_string()))?;
    if info.sub_type != SUB_TYPE_SHEET_METAL_PART.0 {
        return Err(Error(format!(
            "sheetMetal: the active part is not a sheet-metal part (create it with subType {:?})",
            SUB_TYPE_SHEET_METAL_PART.0
        )));
    }
    Ok(doc_id)
}

pub(super) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    docs: &mut BTreeMap<u64, SheetMetalDocState>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let doc_id = require_sheet_metal_part(files)?;
    let snapshot = files
        .workspace()
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let state = docs.entry(doc_id).or_default();
    match method {
        METHOD_SHEET_METAL_GET_STYLE => crate::encode(&SheetMetalStyleResult {
            style: state.rule.to_wire(snapshot),
        }),
        METHOD_SHEET_METAL_SET_STYLE => {
            let args: SetSheetMetalStyleArgs = crate::decode(method, request)?;
            apply_style_edits(snapshot, &mut state.rule, args)?;
            crate::encode(&SheetMetalStyleResult {
                style: state.rule.to_wire(snapshot),
            })
        }
        METHOD_SHEET_METAL_BEND_ALLOWANCE => {
            let args: BendAllowanceArgs = crate::decode(method, request)?;
            bend_allowance(snapshot, &state.rule, args)
        }
        METHOD_SHEET_METAL_BENDS => bends_result(state),
        METHOD_SHEET_METAL_UNFOLD => {
            state.unfolded = true;
            crate::encode(&UnfoldResult {
                flat: flat_info(state),
            })
        }
        _ => Err(Error(format!("sheetMetal: unsupported method {method:?}"))),
    }
}

fn resolve_qty(snapshot: &DocumentSnapshot, expr: &str, dim: Dimension) -> Result<f64, Error> {
    let mut quantity = snapshot
        .parameters
        .evaluate_expression(expr.trim())
        .map_err(|cause| Error(cause.to_string()))?;
    if quantity.dimension == Dimension::Unitless && dim != Dimension::Unitless {
        quantity = snapshot
            .parameters
            .units()
            .from_preferred(quantity.value, dim);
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
    snapshot: &DocumentSnapshot,
    rule: &mut SheetMetalRuleState,
    args: SetSheetMetalStyleArgs,
) -> Result<(), Error> {
    if !args.thickness.trim().is_empty() {
        let v = resolve_qty(snapshot, &args.thickness, Dimension::Length)?;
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
        let v = resolve_qty(snapshot, &args.bend_radius, Dimension::Length)?;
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
        rule.relief_width_cm = resolve_qty(snapshot, &args.relief_width, Dimension::Length)?;
    }
    if !args.relief_depth.trim().is_empty() {
        rule.relief_depth_cm = resolve_qty(snapshot, &args.relief_depth, Dimension::Length)?;
    }
    if !args.minimum_gap.trim().is_empty() {
        rule.minimum_gap_cm = resolve_qty(snapshot, &args.minimum_gap, Dimension::Length)?;
    }
    apply_corner_and_transition_edits(snapshot, rule, &args)?;
    apply_unfold_edits(rule, &args)
}

fn apply_corner_and_transition_edits(
    snapshot: &DocumentSnapshot,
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
            resolve_qty(snapshot, &args.corner_relief_size, Dimension::Length)?;
    }
    if !args.three_bend_relief_size.trim().is_empty() {
        rule.three_bend_relief_size_cm =
            resolve_qty(snapshot, &args.three_bend_relief_size, Dimension::Length)?;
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
        rule.bend_transition_arc_radius_cm = resolve_qty(
            snapshot,
            &args.bend_transition_arc_radius,
            Dimension::Length,
        )?;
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
    snapshot: &DocumentSnapshot,
    rule: &SheetMetalRuleState,
    args: BendAllowanceArgs,
) -> Result<Vec<u8>, Error> {
    if args.angle.trim().is_empty() {
        return Err(Error("sheetMetal.bendAllowance: angle is required".into()));
    }
    let angle_rad = resolve_qty(snapshot, &args.angle, Dimension::Angle)?;
    let radius_cm = if args.radius.trim().is_empty() {
        None
    } else {
        Some(resolve_qty(snapshot, &args.radius, Dimension::Length)?)
    };
    crate::encode(&BendAllowanceResult {
        bend_allowance: rule.bend_allowance(angle_rad, radius_cm),
        bend_deduction: rule.bend_deduction(angle_rad, radius_cm),
    })
}

fn bends_result(state: &SheetMetalDocState) -> Result<Vec<u8>, Error> {
    let mut bends = Vec::with_capacity(state.bends.len());
    let mut total_allowance = 0.0;
    for b in &state.bends {
        let rad = b.angle_deg.to_radians();
        let allowance = state.rule.bend_allowance(rad, Some(b.radius_cm));
        let deduction = state.rule.bend_deduction(rad, Some(b.radius_cm));
        total_allowance += allowance;
        bends.push(BendInfo {
            feature: b.feature.clone(),
            angle: b.angle_deg,
            radius: b.radius_cm,
            thickness: state.rule.thickness_cm,
            allowance,
            deduction,
        });
    }
    crate::encode(&BendsResult {
        bends: Some(bends),
        total_allowance,
    })
}

pub(super) fn flat_info(state: &SheetMetalDocState) -> FlatPatternInfo {
    let w = state.flat_width_cm;
    let h = state.flat_height_cm;
    let bends: Vec<FlatBendLineInfo> = state
        .bends
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let x = (i as f64 + 1.0) * (w / (state.bends.len() as f64 + 1.0));
            FlatBendLineInfo {
                start: Point2d { x, y: 0.0 },
                end: Point2d { x, y: h },
                angle: b.angle_deg,
            }
        })
        .collect();
    FlatPatternInfo {
        extents: Box2d {
            min: Point2d { x: 0.0, y: 0.0 },
            max: Point2d { x: w, y: h },
        },
        thickness: state.rule.thickness_cm,
        area: w * h,
        bends: Some(bends),
        punches: None,
    }
}
