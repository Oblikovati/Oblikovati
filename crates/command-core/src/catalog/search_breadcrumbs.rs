// SPDX-License-Identifier: GPL-2.0-only
//! Additional command search breadcrumbs and keyword enrichments for 3D Sketch and Work Features.

use super::{CommandAvailability, CommandCatalog, CommandDescriptor};
use oblikovati_api::types::{Environment, SKETCH3_D_ENVIRONMENT};

struct SearchEntry {
    id: &'static str,
    display_name: &'static str,
    tab: &'static str,
    category: &'static str,
    environment: Option<Environment>,
    keywords: &'static [&'static str],
}

const EXTRA_SEARCH_ENTRIES: &[SearchEntry] = &[
    SearchEntry {
        id: "Route.Coincident",
        display_name: "Coincident",
        tab: "Route",
        category: "Constrain",
        environment: None,
        keywords: &["coincident", "route"],
    },
    SearchEntry {
        id: "Route.Collinear",
        display_name: "Colinear",
        tab: "Route",
        category: "Constrain",
        environment: None,
        keywords: &["colinear", "collinear", "route"],
    },
    SearchEntry {
        id: "Route.Perpendicular",
        display_name: "Perpendicular",
        tab: "Route",
        category: "Constrain",
        environment: None,
        keywords: &["perpendicular", "route"],
    },
    SearchEntry {
        id: "Route.Dimension",
        display_name: "Dimension",
        tab: "Route",
        category: "Constrain",
        environment: None,
        keywords: &["dimension", "route"],
    },
    SearchEntry {
        id: "Sketch3D.DrivenDimension",
        display_name: "Driven Dimension",
        tab: "3D Sketch",
        category: "Format",
        environment: Some(SKETCH3_D_ENVIRONMENT),
        keywords: &["driven", "dimension"],
    },
    SearchEntry {
        id: "WorkAxis.OnLineOrEdge",
        display_name: "On Line or Edge",
        tab: "3D Model",
        category: "3D Model > Work Features > Axis > On Line or Edge",
        environment: None,
        keywords: &["colinear", "collinear", "axis", "line", "edge"],
    },
    SearchEntry {
        id: "WorkAxis.ParallelToLineThroughPoint",
        display_name: "Parallel to Line through Point",
        tab: "3D Model",
        category: "3D Model > Work Features > Axis > Parallel to Line through Point",
        environment: None,
        keywords: &["parallel", "axis"],
    },
    SearchEntry {
        id: "Sketch3D.WorkAxisParallelToLineThroughPoint",
        display_name: "Parallel to Line through Point",
        tab: "3D Sketch",
        category: "3D Sketch > Work Features > Axis > Parallel to Line through Point",
        environment: Some(SKETCH3_D_ENVIRONMENT),
        keywords: &["parallel", "axis"],
    },
    SearchEntry {
        id: "WorkPlane.TangentToSurfaceAndParallelToPlane",
        display_name: "Tangent to Surface and Parallel to Plane",
        tab: "3D Model",
        category: "3D Model > Work Features > Plane > Tangent to Surface and Parallel to Plane",
        environment: None,
        keywords: &["tangent", "plane"],
    },
    SearchEntry {
        id: "Sketch3D.WorkPlaneTangentToSurfaceAndParallelToPlane",
        display_name: "Tangent to Surface and Parallel to Plane",
        tab: "3D Sketch",
        category: "3D Sketch > Work Features > Plane > Tangent to Surface and Parallel to Plane",
        environment: Some(SKETCH3_D_ENVIRONMENT),
        keywords: &["tangent", "plane"],
    },
];

pub(super) fn enrich_search_breadcrumbs(
    catalog: &mut CommandCatalog,
    predicate: &impl Fn(&str) -> bool,
) {
    enrich_existing_entries(catalog);
    for entry in EXTRA_SEARCH_ENTRIES {
        if predicate(entry.id) && catalog.get(entry.id).is_none() {
            catalog
                .register(descriptor_for(entry))
                .expect("static search breadcrumb entries are unique and valid");
        }
    }
}

fn enrich_existing_entries(catalog: &mut CommandCatalog) {
    if let Some(mirror) = catalog.entries.get_mut("Pattern.Mirror")
        && !mirror
            .keywords
            .iter()
            .any(|kw| kw.eq_ignore_ascii_case("equal"))
    {
        mirror.keywords.push("equal".into());
    }
    if let Some(perp) = catalog.entries.get_mut("Sketch.Perpendicular") {
        perp.category = "Sketch > Constrain > Perpendicular".into();
    }
    if let Some(eq) = catalog.entries.get_mut("Sketch.EquationCurve") {
        eq.category = "Sketch > Create > Line > Equation Curve".into();
    }
}

fn descriptor_for(entry: &SearchEntry) -> CommandDescriptor {
    let mut desc = CommandDescriptor::builtin(entry.id, entry.display_name);
    desc.tab = entry.tab.into();
    desc.category = entry.category.into();
    desc.tooltip_title = desc.display_name.clone();
    desc.keywords = entry.keywords.iter().map(|kw| (*kw).to_owned()).collect();
    if let Some(env) = entry.environment {
        desc.environment = env;
        desc.availability = CommandAvailability::RequiresEnvironment(env);
    } else {
        desc.availability = CommandAvailability::RequiresActiveDocument;
    }
    desc
}

#[cfg(test)]
#[path = "search_breadcrumbs_tests.rs"]
mod tests;
