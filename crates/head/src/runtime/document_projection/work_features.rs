// SPDX-License-Identifier: GPL-2.0-only
//! The browser rows of the work features that belong to an assembly itself (#4428).

use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    ListWorkAxesResult, ListWorkPlanesResult, ListWorkPointsResult, METHOD_WORK_AXES_LIST,
    METHOD_WORK_PLANES_LIST, METHOD_WORK_POINTS_LIST,
};
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::GuiBrowserFeature;
use oblikovati_workspace::DocumentFiles;

/// The reference such as `plane/4`, the name, and the problem.
type Row = (String, String, String);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// In the order of creation. The origin has its own branch in the browser.
    pub(super) fn read_work_features(
        &mut self,
        issues: &mut Vec<String>,
    ) -> Vec<GuiBrowserFeature> {
        let planes: Option<ListWorkPlanesResult> = self.query(METHOD_WORK_PLANES_LIST, issues);
        let axes: Option<ListWorkAxesResult> = self.query(METHOD_WORK_AXES_LIST, issues);
        let points: Option<ListWorkPointsResult> = self.query(METHOD_WORK_POINTS_LIST, issues);
        let planes = planes.and_then(|reply| reply.planes).unwrap_or_default();
        let axes = axes.and_then(|reply| reply.axes).unwrap_or_default();
        let points = points.and_then(|reply| reply.points).unwrap_or_default();
        let planes = planes.into_iter().map(|it| (it.ref_, it.name, it.reason));
        let axes = axes.into_iter().map(|it| (it.ref_, it.name, it.reason));
        let points = points.into_iter().map(|it| (it.ref_, it.name, it.reason));
        let mut rows: Vec<_> = planes.chain(axes).chain(points).filter_map(row).collect();
        rows.extend(self.read_assembly_ucs_features());
        rows.sort_by_key(|row| row.id.0);
        rows
    }

    fn read_assembly_ucs_features(&self) -> Vec<GuiBrowserFeature> {
        let doc = self.workspace.active_document();
        let Some(asm) = doc.and_then(|d| d.as_assembly()) else {
            return Vec::new();
        };
        asm.document()
            .ucs_feature_rows()
            .into_iter()
            .map(ucs_row)
            .collect()
    }
}

fn ucs_row((id, name, suppressed): (DatumFeatureId, String, bool)) -> GuiBrowserFeature {
    GuiBrowserFeature {
        id,
        name,
        suppressed,
        extended: None,
        kind: "UCS",
        problem: None,
    }
}

fn row((reference, name, problem): Row) -> Option<GuiBrowserFeature> {
    let (kind, number) = reference.split_once('/')?;
    let kind = match kind {
        "plane" => "Work Plane",
        "axis" => "Work Axis",
        "point" => "Work Point",
        _ => return None,
    };
    let problem = Some(problem).filter(|text| !text.is_empty());
    Some(GuiBrowserFeature {
        id: DatumFeatureId(number.parse().ok()?),
        name,
        suppressed: false,
        extended: problem.clone(),
        kind,
        problem,
    })
}
