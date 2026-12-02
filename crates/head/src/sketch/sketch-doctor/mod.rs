// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Diagnostics (Sketch Doctor) and Close Loop state and highlight sampling.
pub(crate) mod diagnose;

use crate::HeadSketchEdit;
use oblikovati_gui::{
    GuiCloseLoopPanel, GuiSketchDoctorChecks, GuiSketchDoctorFinding, GuiSketchDoctorHighlight,
    GuiSketchDoctorKind, GuiSketchDoctorModal, GuiSketchDoctorPanel, GuiSketchDoctorStage,
    GuiSketchDoctorTreatment,
};
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};

/// One diagnostic finding retained by the owner, including affected entities and crossing points.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchDoctorFindingRecord {
    pub id: usize,
    pub kind: GuiSketchDoctorKind,
    pub label: String,
    pub explanation: String,
    pub treatments: Vec<GuiSketchDoctorTreatment>,
    pub entities: Vec<SketchEntityId>,
    pub crossings: Vec<[f64; 2]>,
}

impl SketchDoctorFindingRecord {
    pub(crate) fn to_gui(&self) -> GuiSketchDoctorFinding {
        GuiSketchDoctorFinding {
            id: self.id,
            kind: self.kind,
            label: self.label.clone(),
            explanation: self.explanation.clone(),
            treatments: self.treatments.clone(),
        }
    }
}

/// Active Sketch Diagnostics wizard state on one sketch.
pub(crate) struct SketchDoctorState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub stage: GuiSketchDoctorStage,
    pub checks: GuiSketchDoctorChecks,
    pub findings: Vec<SketchDoctorFindingRecord>,
    pub selected_finding: Option<usize>,
    pub highlighted: bool,
    pub selected_treatment: Option<GuiSketchDoctorTreatment>,
    pub modal: Option<GuiSketchDoctorModal>,
}

impl SketchDoctorState {
    pub(crate) fn new(edit: HeadSketchEdit, generation: u64) -> Self {
        Self {
            edit,
            generation,
            stage: GuiSketchDoctorStage::Select,
            checks: GuiSketchDoctorChecks::all(),
            findings: Vec::new(),
            selected_finding: None,
            highlighted: true,
            selected_treatment: None,
            modal: None,
        }
    }

    pub(crate) fn selected(&self) -> Option<&SketchDoctorFindingRecord> {
        let id = self.selected_finding?;
        self.findings.iter().find(|finding| finding.id == id)
    }

    pub(crate) fn select_finding(&mut self, id: usize) {
        if let Some(finding) = self.findings.iter().find(|item| item.id == id) {
            self.selected_finding = Some(id);
            self.selected_treatment = finding.treatments.first().copied();
            self.highlighted = true;
        }
    }

    pub(crate) fn to_gui_panel(&self) -> GuiSketchDoctorPanel {
        GuiSketchDoctorPanel {
            stage: self.stage,
            findings: self
                .findings
                .iter()
                .map(SketchDoctorFindingRecord::to_gui)
                .collect(),
            selected_finding: self.selected_finding,
            highlighted: self.highlighted,
            selected_treatment: self.selected_treatment,
            modal: self.modal.clone(),
        }
    }
}

/// Active Close Loop interactive selection state.
pub(crate) struct CloseLoopState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub instruction_open: bool,
    pub selected_curves: Vec<SketchEntityId>,
}

impl CloseLoopState {
    pub(crate) fn new(edit: HeadSketchEdit, generation: u64) -> Self {
        Self {
            edit,
            generation,
            instruction_open: true,
            selected_curves: Vec::new(),
        }
    }

    pub(crate) fn to_gui_panel(&self) -> GuiCloseLoopPanel {
        GuiCloseLoopPanel {
            instruction_open: self.instruction_open,
            selected_curve_count: self.selected_curves.len(),
        }
    }
}

/// Sample 2D sketch polylines and crossing points for the highlighted finding.
pub(crate) fn sample_highlight(
    geometry: &Sketch2D,
    finding: &SketchDoctorFindingRecord,
) -> GuiSketchDoctorHighlight {
    let mut sketch_polylines = Vec::new();
    for &entity in &finding.entities {
        if let Ok(line) = geometry.line(entity)
            && let (Ok(a), Ok(b)) = (
                geometry.point(line.endpoints[0]),
                geometry.point(line.endpoints[1]),
            )
        {
            sketch_polylines.push(vec![a.position, b.position]);
            continue;
        }
        if let Ok(arc) = geometry.arc(entity)
            && let (Ok(c), Ok(s), Ok(e)) = (
                geometry.point(arc.center),
                geometry.point(arc.start),
                geometry.point(arc.end),
            )
        {
            sketch_polylines.push(sample_arc(
                c.position,
                s.position,
                e.position,
                arc.counter_clockwise,
            ));
        }
    }
    GuiSketchDoctorHighlight {
        sketch_polylines,
        sketch_crossings: finding.crossings.clone(),
        screen_polylines: Vec::new(),
        screen_crossings: Vec::new(),
    }
}

fn sample_arc(center: [f64; 2], start: [f64; 2], end: [f64; 2], ccw: bool) -> Vec<[f64; 2]> {
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    let from = (start[1] - center[1]).atan2(start[0] - center[0]);
    let to = (end[1] - center[1]).atan2(end[0] - center[0]);
    let sweep = if ccw {
        (to - from).rem_euclid(std::f64::consts::TAU)
    } else {
        -(from - to).rem_euclid(std::f64::consts::TAU)
    };
    let steps = 24usize;
    (0..=steps)
        .map(|i| {
            let angle = from + sweep * (i as f64 / steps as f64);
            [
                center[0] + radius * angle.cos(),
                center[1] + radius * angle.sin(),
            ]
        })
        .collect()
}
