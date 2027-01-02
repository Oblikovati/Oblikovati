// SPDX-License-Identifier: GPL-2.0-only

//! The options of a locator with their names in a request (#4405).
//!
//! One table reads a request and writes a reply, thus the two always have the same names.

use crate::locators::{
    Locator, LocatorKind, LocatorOptions,
    angle_comb::AUTO_SCALE,
    angular::CHAIN_SELECT,
    comb_options::{
        AUTO_RANGE, CUT, INFLECTIONS, INVERT, LIMIT_MAX, LIMIT_MIN, SHOW_RADIUS_LIMIT,
        SURFACE_RELATIVE, TORSION,
    },
    continuity::{EDGE_LABELS, MAX_LABELS, PERSISTENCE},
    curve_continuity::SIMPLE,
    curve_deviation::CONNECT,
    deviation::{COMB, MAX, MEAN, MIN},
    deviation_map::{ABSOLUTE, BANDS},
    gap::{CHAIN, GUIDE, MODIFY_RANGE},
    interior::INTERIOR,
    list_field::*,
    number_field::*,
    panel::{MODE, PREFIX, START, TEXT},
};
use oblikovati_command_core::PanelControlSpec;
use oblikovati_foundation::UnitsOfMeasure;

/// How a request gives an option.
#[derive(Clone, Copy)]
pub(super) enum OptionForm {
    Switch(&'static str),
    /// A button that turns the comb.
    Turn,
    Number(&'static NumberField),
    /// In 1/cm, or in 1/cm² for the Gaussian curvature.
    Curvature,
    /// The words of a request in the sequence of the list.
    Word(&'static ListField, &'static [&'static str]),
    /// Three numbers of one place or direction.
    Triple([&'static NumberField; 3]),
    Projection,
    Prefix,
    Text,
    Range,
}

type OptionRow = (&'static str, OptionForm);

const LEVELS: &[&str] = &["g0", "g1", "g2"];
const CURVATURES: &[&str] = &["mean", "gaussian", "principalMin", "principalMax"];

/// A later row can need an earlier one: the type of the curvature gives the unit of its value.
pub(super) const ROWS: &[OptionRow] = {
    use OptionForm::{
        Curvature, Number, Prefix, Projection, Range, Switch, Text, Triple, Turn, Word,
    };
    &[
        ("projectedAlong", Projection),
        ("showPrefix", Prefix),
        ("text", Text),
        ("modifyRange", Switch(MODIFY_RANGE)),
        ("range", Range),
        ("spacing", Word(&SPACING, &["arcLength", "perSpan"])),
        ("perSpan", Number(&PER_SPAN)),
        ("arcLength", Number(&STEP)),
        ("arcLength", Number(&ANGLE_STEP)),
        ("samples", Number(&SAMPLES)),
        ("combSamples", Number(&COMB_SAMPLES)),
        ("showMin", Switch(MIN)),
        ("showMean", Switch(MEAN)),
        ("showMax", Switch(MAX)),
        ("showComb", Switch(COMB)),
        ("minThreshold", Number(&LEAST_SHOWN)),
        ("maxThreshold", Number(&MOST_SHOWN)),
        ("checkInterior", Switch(INTERIOR)),
        ("continuity", Word(&FIND, LEVELS)),
        ("gapTolerance", Number(&GAP_LIMIT)),
        ("angleTolerance", Number(&ANGLE_LIMIT)),
        ("curvatureTolerance", Number(&RATIO_LIMIT)),
        (
            "display",
            Word(&DISPLAY, &["position", "tangent", "curvature"]),
        ),
        ("chainSelect", Switch(CHAIN_SELECT)),
        ("connected", Word(&CONNECTED, LEVELS)),
        ("connect", Switch(CONNECT)),
        ("scope", Word(&SCOPE, &["active", "all"])),
        ("checkRadius", Number(&RADIUS)),
        ("guideCurve", Switch(GUIDE)),
        ("surfaces", Switch(CHAIN)),
        (
            "plotValue",
            Word(&PLOT, &["curvature", "radius", "unitNormal"]),
        ),
        (
            "combDisplay",
            Word(&COMB_LOOK, &["combAndOutline", "outline", "comb"]),
        ),
        ("combScale", Number(&COMB_SCALE)),
        ("autoScale", Switch(AUTO_SCALE)),
        ("tangencyScale", Number(&TANGENCY_SCALE)),
        ("curvatureScale", Number(&CURVATURE_SCALE)),
        ("deviationScale", Number(&DEVIATION_SCALE)),
        ("surfaceRelative", Switch(SURFACE_RELATIVE)),
        ("invert", Turn),
        ("torsion", Switch(TORSION)),
        ("inflections", Switch(INFLECTIONS)),
        ("showRadiusLimit", Switch(SHOW_RADIUS_LIMIT)),
        ("radiusMin", Switch(LIMIT_MIN)),
        ("radiusMinimum", Number(&RADIUS_MIN)),
        ("radiusMax", Switch(LIMIT_MAX)),
        ("radiusMaximum", Number(&RADIUS_MAX)),
        ("enableCombCutoff", Switch(CUT)),
        ("combCutoff", Number(&CUTOFF)),
        ("acceptableDistance", Number(&ACCEPTABLE)),
        ("rampDistance", Number(&RAMP)),
        ("autoRange", Switch(AUTO_RANGE)),
        ("absolute", Switch(ABSOLUTE)),
        ("bands", Switch(BANDS)),
        ("sphereRadius", Number(&SPHERE_RADIUS)),
        ("smallestRadius", Number(&CONTACT_RADIUS)),
        ("triangleAngle", Number(&TRIANGLE_ANGLE)),
        ("curvatureType", Word(&CURVATURE, CURVATURES)),
        ("curvatureType", Word(&ISO_CURVATURE, CURVATURES)),
        ("curvatureValue", Curvature),
        ("isoparmsU", Number(&ISOPARMS_U)),
        ("isoparmsV", Number(&ISOPARMS_V)),
        ("subdivisions", Number(&SUBDIVISIONS)),
        (
            "horizonType",
            Word(&HORIZON, &["perspective", "orthogonal"]),
        ),
        ("viewPoint", Triple(EYE)),
        ("viewDirection", Triple(DIRECTION)),
        ("persistent", Switch(PERSISTENCE)),
        ("showMaxLabels", Switch(MAX_LABELS)),
        ("showEdgeLabels", Switch(EDGE_LABELS)),
        ("simpleDisplay", Switch(SIMPLE)),
    ]
};

impl OptionForm {
    /// The field of the panel that has the option.
    fn field(&self) -> &'static str {
        match self {
            Self::Switch(id) => id,
            Self::Turn => INVERT,
            Self::Number(field) | Self::Triple([field, ..]) => field.id,
            Self::Curvature => CURVATURE_VALUE.id,
            Self::Word(list, _) => list.id,
            Self::Projection => MODE,
            Self::Prefix => PREFIX,
            Self::Text => TEXT,
            Self::Range => START,
        }
    }

    /// Two kinds can have a different field for one name.
    fn is_of(&self, kind: LocatorKind) -> bool {
        let field = self.field();
        if field == STEP.id || field == ANGLE_STEP.id {
            return (kind == LocatorKind::AngularDeviation) == (field == ANGLE_STEP.id);
        }
        if field == CURVATURE.id || field == ISO_CURVATURE.id {
            return (kind == LocatorKind::CurvatureCurves) == (field == ISO_CURVATURE.id);
        }
        true
    }
}

/// The rows that a locator of this `kind` can have.
pub(super) fn rows_of(kind: LocatorKind) -> impl Iterator<Item = &'static OptionRow> {
    ROWS.iter().filter(move |(_, form)| form.is_of(kind))
}

/// The fields that have an effect on a locator now.
pub(super) struct ReadFields(Vec<String>);

impl ReadFields {
    /// The fields that the user can change in the panel, and the ones that a different panel has.
    pub(super) fn of(locator: &Locator, units: &UnitsOfMeasure) -> Self {
        let (tool, options) = (locator.kind.tool(), &locator.options);
        let mut fields: Vec<String> = unseen_fields(locator.kind, options)
            .iter()
            .map(|field| (*field).to_owned())
            .collect();
        if let Some(panel) = tool.panel_spec(options, units, locator.anchors.len()) {
            let controls = panel.sections.iter().flat_map(|section| &section.controls);
            let ids = controls.map(PanelControlSpec::id).map(str::to_owned);
            fields.extend(ids.filter(|id| !panel.disabled_fields.contains(id)));
        }
        Self(fields)
    }

    pub(super) fn has(&self, form: &OptionForm) -> bool {
        self.0.iter().any(|field| field == form.field())
    }
}

/// The options that a locator reads and that its own panel does not have.
fn unseen_fields(kind: LocatorKind, options: &LocatorOptions) -> &'static [&'static str] {
    let is_on = |item| kind.shows(options, item);
    match kind {
        LocatorKind::Radius | LocatorKind::Diameter => &[PREFIX],
        LocatorKind::Deviation => &[MODE, PREFIX],
        LocatorKind::PatchPrecision => &[ISOPARMS_U.id, ISOPARMS_V.id],
        LocatorKind::SurfaceContinuity | LocatorKind::CurveContinuity => &LIMITS,
        LocatorKind::AngularDeviation => &[ANGLE_LIMIT.id],
        LocatorKind::GapCheck => &[],
        LocatorKind::CurveDeviation if is_on(CHAIN_SELECT) && is_on(CONNECT) => match is_on(COMB) {
            true => &COMB_AND_LIMITS,
            false => &LIMITS,
        },
        kind if kind.has_range() && is_on(COMB) => &COMB_FIELDS,
        _ => &[],
    }
}

const LIMITS: [&str; 3] = [GAP_LIMIT.id, ANGLE_LIMIT.id, RATIO_LIMIT.id];
const COMB_FIELDS: [&str; 3] = [DEVIATION_SCALE.id, LEAST_SHOWN.id, MOST_SHOWN.id];
const COMB_AND_LIMITS: [&str; 6] = [
    LIMITS[0],
    LIMITS[1],
    LIMITS[2],
    COMB_FIELDS[0],
    COMB_FIELDS[1],
    COMB_FIELDS[2],
];
