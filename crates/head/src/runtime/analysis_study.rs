// SPDX-License-Identifier: GPL-2.0-only
//! Study projection, readiness evaluation, and persisted `ShapeGeneratorStudy` bridge (#4432).

use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::GuiBrowserFeature;
use serde_json::{Value, json};

/// Synthetic browser ID base for Shape Generator study nodes (high range away from part features).
pub(super) const ANALYSIS_BROWSER_ID_BASE: u64 = 0x7FFF_0000_0000_0000;

/// Category of an item stored in the active Shape Generator study.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AnalysisItemKind {
    FixedConstraint,
    PinConstraint,
    FrictionlessConstraint,
    Force,
    Pressure,
    BearingLoad,
    Moment,
    Gravity,
    SymmetryPlane,
    PreserveRegion,
}

const KIND_META: &[(AnalysisItemKind, &str, &str)] = &[
    (
        AnalysisItemKind::FixedConstraint,
        "Analysis.Fixed",
        "Fixed Constraint",
    ),
    (
        AnalysisItemKind::PinConstraint,
        "Analysis.Pin",
        "Pin Constraint",
    ),
    (
        AnalysisItemKind::FrictionlessConstraint,
        "Analysis.Frictionless",
        "Frictionless Constraint",
    ),
    (AnalysisItemKind::Force, "Analysis.Force", "Force"),
    (AnalysisItemKind::Pressure, "Analysis.Pressure", "Pressure"),
    (
        AnalysisItemKind::BearingLoad,
        "Analysis.BearingLoad",
        "Bearing Load",
    ),
    (AnalysisItemKind::Moment, "Analysis.Moment", "Moment"),
    (AnalysisItemKind::Gravity, "Analysis.Gravity", "Gravity"),
    (
        AnalysisItemKind::SymmetryPlane,
        "Analysis.SymmetryPlane",
        "Symmetry Plane",
    ),
    (
        AnalysisItemKind::PreserveRegion,
        "Analysis.PreserveRegion",
        "Preserve Region",
    ),
];

impl AnalysisItemKind {
    pub(super) fn from_command_id(command_id: &str) -> Option<Self> {
        KIND_META.iter().find(|r| r.1 == command_id).map(|r| r.0)
    }

    pub(super) fn command_id(self) -> &'static str {
        KIND_META.iter().find(|r| r.0 == self).map_or("", |r| r.1)
    }

    pub(super) fn label_prefix(self) -> &'static str {
        KIND_META.iter().find(|r| r.0 == self).map_or("", |r| r.2)
    }

    pub(super) fn is_constraint(self) -> bool {
        matches!(
            self,
            Self::FixedConstraint | Self::PinConstraint | Self::FrictionlessConstraint
        )
    }

    pub(super) fn is_load(self) -> bool {
        matches!(
            self,
            Self::Force | Self::Pressure | Self::BearingLoad | Self::Moment | Self::Gravity
        )
    }
}

/// One projected constraint, load, symmetry plane, or preserve region from the persisted study.
#[derive(Clone, Debug)]
pub(super) struct AnalysisItem {
    pub(super) browser_id: u64,
    pub(super) kind: AnalysisItemKind,
    pub(super) name: String,
    pub(super) refs: Vec<String>,
    pub(super) magnitude: String,
}

/// Result summary projected from the persisted `ShapeGeneratorStudy`.
#[derive(Clone, Debug)]
pub(super) struct AnalysisResult {
    pub(super) original_mass_kg: f64,
    pub(super) new_mass_kg: f64,
    pub(super) reduction_pct: f64,
}

/// Ephemeral UI projection of the active part's persisted `ShapeGeneratorStudy`.
#[derive(Clone, Debug)]
pub(super) struct AnalysisStudyState {
    pub(super) revision: u64,
    pub(super) items: Vec<AnalysisItem>,
    pub(super) pending_refs: Vec<String>,
    pub(super) editing_id: Option<u64>,
    pub(super) result: Option<AnalysisResult>,
    pub(super) promoted: bool,
    pub(super) show_details: bool,
    pub(super) last_run_error: Option<String>,
}

impl Default for AnalysisStudyState {
    fn default() -> Self {
        Self {
            revision: 0,
            items: Vec::new(),
            pending_refs: Vec::new(),
            editing_id: None,
            result: None,
            promoted: false,
            show_details: true,
            last_run_error: None,
        }
    }
}

impl AnalysisStudyState {
    pub(super) fn reset(&mut self) {
        let rev = self.revision.wrapping_add(1);
        *self = Self {
            revision: rev,
            ..Self::default()
        };
    }

    pub(super) fn bump(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub(super) fn sync_from_json(&mut self, study: Option<&Value>) {
        self.items.clear();
        self.result = None;
        self.promoted = false;
        if let Some(val) = study {
            project_constraints(val, &mut self.items);
            project_loads(val, &mut self.items);
            project_regions_and_planes(val, &mut self.items);
            self.result = project_result(val);
            self.promoted = val
                .pointer("/result/promotedToPart")
                .and_then(Value::as_bool)
                .unwrap_or(false);
        }
        self.bump();
    }

    pub(super) fn find_item(&self, browser_id: u64) -> Option<&AnalysisItem> {
        self.items.iter().find(|i| i.browser_id == browser_id)
    }

    pub(super) fn has_constraint(&self) -> bool {
        self.items.iter().any(|i| i.kind.is_constraint())
    }

    pub(super) fn has_load(&self) -> bool {
        self.items.iter().any(|i| i.kind.is_load())
    }

    pub(super) fn has_load_on_fixed_face(&self) -> bool {
        let fixed = self.fixed_face_refs();
        self.items
            .iter()
            .filter(|i| i.kind.is_load())
            .any(|l| l.refs.iter().any(|r| fixed.contains(&r.as_str())))
    }

    pub(super) fn has_unconstrained_load(&self) -> bool {
        let fixed = self.fixed_face_refs();
        self.items.iter().filter(|i| i.kind.is_load()).any(|l| {
            l.kind == AnalysisItemKind::Gravity
                || l.refs.is_empty()
                || l.refs.iter().any(|r| !fixed.contains(&r.as_str()))
        })
    }

    fn fixed_face_refs(&self) -> Vec<&str> {
        self.items
            .iter()
            .filter(|i| i.kind == AnalysisItemKind::FixedConstraint)
            .flat_map(|i| i.refs.iter().map(String::as_str))
            .collect()
    }

    pub(super) fn browser_rows(&self, in_shape_generator: bool) -> Vec<GuiBrowserFeature> {
        let mut rows = Vec::new();
        if self.promoted {
            rows.push(synthetic_row(0, "Shape Generator Mesh", "Mesh", None));
        }
        if in_shape_generator {
            self.push_study_groups(&mut rows);
        }
        rows
    }

    fn push_study_groups(&self, rows: &mut Vec<GuiBrowserFeature>) {
        rows.push(synthetic_row(1, "Constraints", "Folder", None));
        self.push_matching(rows, |k| k.is_constraint());
        rows.push(synthetic_row(2, "Loads", "Folder", None));
        self.push_matching(rows, |k| k.is_load());
        rows.push(synthetic_row(3, "Symmetry Planes", "Folder", None));
        self.push_matching(rows, |k| k == AnalysisItemKind::SymmetryPlane);
        self.push_matching(rows, |k| k == AnalysisItemKind::PreserveRegion);
        if let Some(row) = self.result_row() {
            rows.push(row);
        }
    }

    fn result_row(&self) -> Option<GuiBrowserFeature> {
        let res = self.result.as_ref()?;
        let ext = format!(
            "Mass: {:.3} kg -> {:.3} kg (-{:.0}%)",
            res.original_mass_kg, res.new_mass_kg, res.reduction_pct
        );
        Some(synthetic_row(
            4,
            "Shape Generator Result",
            "Shape Generator",
            Some(ext),
        ))
    }

    fn push_matching(
        &self,
        rows: &mut Vec<GuiBrowserFeature>,
        pred: impl Fn(AnalysisItemKind) -> bool,
    ) {
        for item in self.items.iter().filter(|i| pred(i.kind)) {
            rows.push(GuiBrowserFeature {
                id: DatumFeatureId(item.browser_id),
                name: item.name.clone(),
                suppressed: false,
                extended: None,
                kind: item.kind.label_prefix(),
                perf_summary: None,
            });
        }
    }
}

pub(super) struct StudyItemDraft<'a> {
    pub(super) editing_id: Option<u64>,
    pub(super) kind: AnalysisItemKind,
    pub(super) refs: &'a [String],
    pub(super) magnitude: &'a str,
    pub(super) custom_name: Option<&'a str>,
}

pub(super) fn upsert_study_item_json(study: &mut Value, draft: StudyItemDraft<'_>) -> String {
    let face_ref = draft.refs.first().cloned().unwrap_or_default();
    let mag = parse_leading_number(draft.magnitude);
    if let Some(bid) = draft.editing_id {
        let id = bid.saturating_sub(ANALYSIS_BROWSER_ID_BASE);
        if let Some(name) = update_existing_entry(study, id, &face_ref, mag) {
            return name;
        }
    }
    let id = allocate_study_id(study);
    let name = choose_item_name(study, draft.kind, draft.custom_name);
    push_study_entry(study, id, &name, draft.kind, &face_ref, mag);
    name
}

fn allocate_study_id(study: &mut Value) -> u64 {
    let next = study
        .get("nextId")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .max(1);
    study["nextId"] = json!(next.saturating_add(1));
    next
}

fn choose_item_name(study: &Value, kind: AnalysisItemKind, custom: Option<&str>) -> String {
    if let Some(name) = custom.map(str::trim).filter(|s| !s.is_empty()) {
        return name.to_owned();
    }
    if kind == AnalysisItemKind::Gravity {
        return "Gravity".into();
    }
    let prefix = kind.label_prefix();
    let count = ["constraints", "loads", "preserveRegions", "symmetryPlanes"]
        .iter()
        .flat_map(|key| json_array(study, key))
        .filter(|e| {
            e.get("name")
                .and_then(Value::as_str)
                .is_some_and(|n| n.starts_with(prefix))
        })
        .count();
    format!("{prefix}:{}", count + 1)
}

fn update_existing_entry(study: &mut Value, id: u64, face_ref: &str, mag: f64) -> Option<String> {
    for section in ["constraints", "loads", "preserveRegions", "symmetryPlanes"] {
        let Some(arr) = study.get_mut(section).and_then(Value::as_array_mut) else {
            continue;
        };
        if let Some(entry) = arr.iter_mut().find(|e| e.get("id") == Some(&json!(id))) {
            patch_entry(entry, face_ref, mag);
            return entry.get("name").and_then(Value::as_str).map(str::to_owned);
        }
    }
    None
}

fn patch_entry(entry: &mut Value, face_ref: &str, mag: f64) {
    if !face_ref.is_empty() {
        patch_entry_ref(entry, face_ref);
    }
    let fields = [
        "magnitude_n",
        "magnitude_mpa",
        "magnitude_mm_s2",
        "magnitude_n_mm",
    ];
    if let Some(kind) = entry.get_mut("kind").and_then(Value::as_object_mut) {
        for field in fields {
            if kind.contains_key(field) {
                kind.insert(field.into(), json!(mag));
            }
        }
    }
}

fn patch_entry_ref(entry: &mut Value, face_ref: &str) {
    if let Some(kind) = entry.get_mut("kind").and_then(Value::as_object_mut)
        && kind.contains_key("face_ref")
    {
        kind.insert("face_ref".into(), json!(face_ref));
    } else if entry.get("faceRef").is_some() {
        entry["faceRef"] = json!(face_ref);
    }
}

fn push_study_entry(
    study: &mut Value,
    id: u64,
    name: &str,
    kind: AnalysisItemKind,
    face_ref: &str,
    mag: f64,
) {
    let Some((section, entry)) =
        super::analysis_specs::build_study_entry(id, name, kind, face_ref, mag)
    else {
        return;
    };
    if !study[section].is_array() {
        study[section] = json!([]);
    }
    study[section].as_array_mut().unwrap().push(entry);
}

fn project_constraints(study: &Value, out: &mut Vec<AnalysisItem>) {
    for c in json_array(study, "constraints") {
        let kind = match c.pointer("/kind/kind").and_then(Value::as_str) {
            Some("fixed") => AnalysisItemKind::FixedConstraint,
            Some("frictionless") => AnalysisItemKind::FrictionlessConstraint,
            _ => AnalysisItemKind::PinConstraint,
        };
        let refs = non_empty_ref(c.pointer("/kind/face_ref").and_then(Value::as_str));
        out.push(make_item(c, kind, refs, String::new()));
    }
}

fn project_loads(study: &Value, out: &mut Vec<AnalysisItem>) {
    for l in json_array(study, "loads") {
        let kind_str = l.pointer("/kind/kind").and_then(Value::as_str);
        let (kind, ptr, unit, ref_ptr) = super::analysis_specs::load_meta(kind_str);
        let val = l.pointer(ptr).and_then(Value::as_f64).unwrap_or(0.0);
        let refs = non_empty_ref(l.pointer(ref_ptr).and_then(Value::as_str));
        out.push(make_item(l, kind, refs, format!("{val} {unit}")));
    }
}

fn project_regions_and_planes(study: &Value, out: &mut Vec<AnalysisItem>) {
    let pairs = [
        ("preserveRegions", AnalysisItemKind::PreserveRegion),
        ("symmetryPlanes", AnalysisItemKind::SymmetryPlane),
    ];
    for (key, kind) in pairs {
        for r in json_array(study, key) {
            let refs = non_empty_ref(r.get("faceRef").and_then(Value::as_str));
            out.push(make_item(r, kind, refs, String::new()));
        }
    }
}

fn json_array<'a>(study: &'a Value, key: &str) -> &'a [Value] {
    study
        .get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn make_item(
    entry: &Value,
    kind: AnalysisItemKind,
    refs: Vec<String>,
    magnitude: String,
) -> AnalysisItem {
    let id = entry.get("id").and_then(Value::as_u64).unwrap_or(0);
    let name = entry
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    AnalysisItem {
        browser_id: ANALYSIS_BROWSER_ID_BASE + id,
        kind,
        name,
        refs,
        magnitude,
    }
}

fn project_result(study: &Value) -> Option<AnalysisResult> {
    let res = study.get("result")?;
    Some(AnalysisResult {
        original_mass_kg: res.get("originalMassKg")?.as_f64()?,
        new_mass_kg: res.get("newMassKg")?.as_f64()?,
        reduction_pct: res.get("massReductionPercent")?.as_f64()?,
    })
}

fn non_empty_ref(raw: Option<&str>) -> Vec<String> {
    raw.filter(|s| !s.is_empty())
        .map(|s| vec![s.to_owned()])
        .unwrap_or_default()
}

pub(super) fn parse_leading_number(raw: &str) -> f64 {
    raw.split_whitespace()
        .next()
        .and_then(|tok| tok.replace(',', ".").parse::<f64>().ok())
        .unwrap_or(0.0)
}

fn synthetic_row(
    offset: u64,
    name: &str,
    kind: &'static str,
    extended: Option<String>,
) -> GuiBrowserFeature {
    GuiBrowserFeature {
        id: DatumFeatureId(ANALYSIS_BROWSER_ID_BASE + 0x1000_0000 + offset),
        name: name.to_owned(),
        suppressed: false,
        extended,
        kind,
        perf_summary: None,
    }
}
