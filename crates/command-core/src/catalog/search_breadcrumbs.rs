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
        id: "Sketch3D.DrivenDimension",
        display_name: "Driven Dimension",
        tab: "3D Sketch",
        category: "Format",
        environment: Some(SKETCH3_D_ENVIRONMENT),
        keywords: &["driven", "dimension"],
    },
    part_work(
        "Work.Axis.OnLine",
        "On Line or Edge",
        ON_LINE,
        &["colinear"],
    ),
    part_work(
        "Work.Axis.ParallelLine",
        "Parallel to Line through Point",
        PARALLEL_LINE,
        &[],
    ),
    part_work(
        "Work.Plane.TangentParallel",
        "Tangent to Surface and Parallel to Plane",
        TANGENT_PARALLEL,
        &[],
    ),
    spatial_work(
        "Sketch3D.WorkAxisParallelLine",
        "Parallel to Line through Point",
        SPATIAL_PARALLEL_LINE,
    ),
    spatial_work(
        "Sketch3D.WorkPlaneTangentParallel",
        "Tangent to Surface and Parallel to Plane",
        SPATIAL_TANGENT_PARALLEL,
    ),
];

const ON_LINE: &str = "3D Model > Work Features > Axis > On Line or Edge";
const PARALLEL_LINE: &str = "3D Model > Work Features > Axis > Parallel to Line through Point";
const TANGENT_PARALLEL: &str =
    "3D Model > Work Features > Plane > Tangent to Surface and Parallel to Plane";

const SPATIAL_PARALLEL_LINE: &str =
    "3D Sketch > Work Features > Axis > Parallel to Line through Point";
const SPATIAL_TANGENT_PARALLEL: &str =
    "3D Sketch > Work Features > Plane > Tangent to Surface and Parallel to Plane";

/// Search words of commands that a slice registers. A word of the Command Window is an exact
/// keyword, thus one word here must not be the name of another command (#4430).
const EXTRA_KEYWORDS: &[(&str, &str)] = &[("Pattern.Mirror", "equal halves")];

/// A row of the lists of Axis and Plane in the Work Features panel. The path is complete,
/// because the panel has one more level than the other panels.
const fn part_work(
    id: &'static str,
    display_name: &'static str,
    path: &'static str,
    keywords: &'static [&'static str],
) -> SearchEntry {
    SearchEntry {
        id,
        display_name,
        tab: "3D Model",
        category: path,
        environment: None,
        keywords,
    }
}

/// The same command in the Work Features panel of an open 3D sketch.
const fn spatial_work(
    id: &'static str,
    display_name: &'static str,
    path: &'static str,
) -> SearchEntry {
    SearchEntry {
        id,
        display_name,
        tab: "3D Sketch",
        category: path,
        environment: Some(SKETCH3_D_ENVIRONMENT),
        keywords: &[],
    }
}

pub(super) fn enrich_search_breadcrumbs(
    catalog: &mut CommandCatalog,
    predicate: &impl Fn(&str) -> bool,
) {
    for entry in EXTRA_SEARCH_ENTRIES {
        if predicate(entry.id) && catalog.get(entry.id).is_none() {
            catalog
                .register(descriptor_for(entry))
                .expect("static search breadcrumb entries are unique and valid");
        }
    }
    add_keywords(catalog);
}

fn add_keywords(catalog: &mut CommandCatalog) {
    for (id, keyword) in EXTRA_KEYWORDS {
        let entry = catalog.entries.get_mut(*id);
        let entry = entry.filter(|it| !it.keywords.iter().any(|known| known == keyword));
        if let Some(entry) = entry {
            entry.keywords.push((*keyword).to_owned());
        }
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
