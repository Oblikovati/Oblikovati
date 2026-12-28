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

const EXTRA_SEARCH_ENTRIES: &[SearchEntry] = &[SearchEntry {
    id: "Sketch3D.DrivenDimension",
    display_name: "Driven Dimension",
    tab: "3D Sketch",
    category: "Format",
    environment: Some(SKETCH3_D_ENVIRONMENT),
    keywords: &["driven", "dimension"],
}];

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
