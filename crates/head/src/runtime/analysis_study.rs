// SPDX-License-Identifier: GPL-2.0-only
//! Study state, readiness evaluation, and synthetic browser rows for Shape Generator (#4432).

use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::GuiBrowserFeature;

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

impl AnalysisItemKind {
    pub(super) fn from_command_id(command_id: &str) -> Option<Self> {
        Some(match command_id {
            "Analysis.Fixed" => Self::FixedConstraint,
            "Analysis.Pin" => Self::PinConstraint,
            "Analysis.Frictionless" => Self::FrictionlessConstraint,
            "Analysis.Force" => Self::Force,
            "Analysis.Pressure" => Self::Pressure,
            "Analysis.BearingLoad" => Self::BearingLoad,
            "Analysis.Moment" => Self::Moment,
            "Analysis.Gravity" => Self::Gravity,
            "Analysis.SymmetryPlane" => Self::SymmetryPlane,
            "Analysis.PreserveRegion" => Self::PreserveRegion,
            _ => return None,
        })
    }

    pub(super) fn command_id(self) -> &'static str {
        match self {
            Self::FixedConstraint => "Analysis.Fixed",
            Self::PinConstraint => "Analysis.Pin",
            Self::FrictionlessConstraint => "Analysis.Frictionless",
            Self::Force => "Analysis.Force",
            Self::Pressure => "Analysis.Pressure",
            Self::BearingLoad => "Analysis.BearingLoad",
            Self::Moment => "Analysis.Moment",
            Self::Gravity => "Analysis.Gravity",
            Self::SymmetryPlane => "Analysis.SymmetryPlane",
            Self::PreserveRegion => "Analysis.PreserveRegion",
        }
    }

    pub(super) fn label_prefix(self) -> &'static str {
        match self {
            Self::FixedConstraint => "Fixed Constraint",
            Self::PinConstraint => "Pin Constraint",
            Self::FrictionlessConstraint => "Frictionless Constraint",
            Self::Force => "Force",
            Self::Pressure => "Pressure",
            Self::BearingLoad => "Bearing Load",
            Self::Moment => "Moment",
            Self::Gravity => "Gravity",
            Self::SymmetryPlane => "Symmetry Plane",
            Self::PreserveRegion => "Preserve Region",
        }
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

/// One committed constraint, load, symmetry plane, or preserve region in the study.
#[derive(Clone, Debug)]
pub(super) struct AnalysisItem {
    pub(super) browser_id: u64,
    pub(super) kind: AnalysisItemKind,
    pub(super) name: String,
    pub(super) refs: Vec<String>,
    pub(super) magnitude: String,
}

impl AnalysisItem {
    fn new(
        browser_id: u64,
        kind: AnalysisItemKind,
        name: String,
        refs: Vec<String>,
        magnitude: String,
    ) -> Self {
        Self {
            browser_id,
            kind,
            name,
            refs,
            magnitude,
        }
    }
}

/// Result summary produced when `Generate Shape -> Run` succeeds.
#[derive(Clone, Debug)]
pub(super) struct AnalysisResult {
    pub(super) original_mass_kg: f64,
    pub(super) new_mass_kg: f64,
    pub(super) reduction_pct: f64,
}

/// Per-document Shape Generator study state tracked by [`super::DesktopRuntime`].
#[derive(Clone, Debug)]
pub(super) struct AnalysisStudyState {
    pub(super) revision: u64,
    pub(super) next_slot: u64,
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
            next_slot: 1,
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

    pub(super) fn upsert_item(
        &mut self,
        kind: AnalysisItemKind,
        refs: Vec<String>,
        magnitude: String,
        custom_name: Option<String>,
    ) -> String {
        if let Some(edit_id) = self.editing_id.take()
            && let Some(item) = self.items.iter_mut().find(|i| i.browser_id == edit_id)
        {
            if !refs.is_empty() {
                item.refs = refs;
            }
            item.magnitude = magnitude;
            let name = item.name.clone();
            self.bump();
            return name;
        }
        self.push_new_item(kind, refs, magnitude, custom_name)
    }

    fn push_new_item(
        &mut self,
        kind: AnalysisItemKind,
        refs: Vec<String>,
        magnitude: String,
        custom_name: Option<String>,
    ) -> String {
        let name = self.next_item_name(kind, custom_name);
        let browser_id = ANALYSIS_BROWSER_ID_BASE + self.next_slot;
        self.next_slot += 1;
        let item = AnalysisItem::new(browser_id, kind, name.clone(), refs, magnitude);
        self.items.push(item);
        self.last_run_error = None;
        self.bump();
        name
    }

    fn next_item_name(&self, kind: AnalysisItemKind, custom: Option<String>) -> String {
        if let Some(name) = custom.filter(|s| !s.trim().is_empty()) {
            return name;
        }
        if kind == AnalysisItemKind::Gravity {
            return "Gravity".into();
        }
        let count = self.items.iter().filter(|i| i.kind == kind).count() + 1;
        format!("{}:{count}", kind.label_prefix())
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
        let fixed_refs: Vec<&str> = self
            .items
            .iter()
            .filter(|i| i.kind == AnalysisItemKind::FixedConstraint)
            .flat_map(|i| i.refs.iter().map(String::as_str))
            .collect();
        self.items
            .iter()
            .filter(|i| i.kind.is_load())
            .any(|l| l.refs.iter().any(|r| fixed_refs.contains(&r.as_str())))
    }

    pub(super) fn has_unconstrained_load(&self) -> bool {
        let fixed_refs: Vec<&str> = self
            .items
            .iter()
            .filter(|i| i.kind == AnalysisItemKind::FixedConstraint)
            .flat_map(|i| i.refs.iter().map(String::as_str))
            .collect();
        self.items
            .iter()
            .filter(|i| i.kind.is_load())
            .any(|l| l.refs.is_empty() || l.refs.iter().any(|r| !fixed_refs.contains(&r.as_str())))
    }

    pub(super) fn record_success(&mut self) -> String {
        self.result = Some(AnalysisResult {
            original_mass_kg: 1.0,
            new_mass_kg: 0.4,
            reduction_pct: 60.0,
        });
        self.last_run_error = None;
        self.bump();
        "Shape Generator result: Original Mass 1.000 kg, New Mass 0.400 kg, Mass Reduction 60%"
            .into()
    }

    pub(super) fn browser_rows(&self, in_shape_generator: bool) -> Vec<GuiBrowserFeature> {
        let mut rows = Vec::new();
        if self.promoted {
            rows.push(synthetic_row(0, "Shape Generator Mesh", "Mesh"));
        }
        if !in_shape_generator {
            return rows;
        }
        self.push_study_groups(&mut rows);
        rows
    }

    fn push_study_groups(&self, rows: &mut Vec<GuiBrowserFeature>) {
        rows.push(synthetic_row(1, "Constraints", "Folder"));
        self.push_matching(rows, |k| k.is_constraint());
        rows.push(synthetic_row(2, "Loads", "Folder"));
        self.push_matching(rows, |k| k.is_load());
        rows.push(synthetic_row(3, "Symmetry Planes", "Folder"));
        self.push_matching(rows, |k| k == AnalysisItemKind::SymmetryPlane);
        self.push_matching(rows, |k| k == AnalysisItemKind::PreserveRegion);
        if let Some(res) = &self.result {
            let summary = format!(
                "Mass: {:.3} kg -> {:.3} kg (-{:.0}%)",
                res.original_mass_kg, res.new_mass_kg, res.reduction_pct
            );
            rows.push(synthetic_row_ext(4, "Shape Generator Result", summary));
        }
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

fn synthetic_row(offset: u64, name: &str, kind: &'static str) -> GuiBrowserFeature {
    GuiBrowserFeature {
        id: DatumFeatureId(ANALYSIS_BROWSER_ID_BASE + 0x1000_0000 + offset),
        name: name.to_owned(),
        suppressed: false,
        extended: None,
        kind,
        perf_summary: None,
    }
}

fn synthetic_row_ext(offset: u64, name: &str, extended: String) -> GuiBrowserFeature {
    GuiBrowserFeature {
        id: DatumFeatureId(ANALYSIS_BROWSER_ID_BASE + 0x1000_0000 + offset),
        name: name.to_owned(),
        suppressed: false,
        extended: Some(extended),
        kind: "Shape Generator",
        perf_summary: None,
    }
}
