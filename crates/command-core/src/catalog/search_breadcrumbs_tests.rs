// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for additional command search breadcrumbs.

use super::super::{CatalogState, CommandCatalog, CommandDescriptor};
use oblikovati_api::{types::SKETCH3_D_ENVIRONMENT, wire::SearchCommandsArgs};

fn search_names_and_cats(catalog: &CommandCatalog, query: &str) -> Vec<(String, String)> {
    catalog
        .search(&SearchCommandsArgs {
            query: query.into(),
        })
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|c| (c.display_name, format!("{} | {}", c.tab, c.category)))
        .collect()
}

#[test]
fn seeds_route_work_feature_and_mirror_search_breadcrumbs() {
    let mut catalog = CommandCatalog::new();
    let mut mirror = CommandDescriptor::builtin("Pattern.Mirror", "Mirror");
    mirror.tab = "3D Model".into();
    mirror.category = "Pattern".into();
    catalog.register(mirror).unwrap();
    let mut eq2d = CommandDescriptor::builtin("Sketch.EquationCurve", "Equation Curve");
    eq2d.tab = "Sketch".into();
    eq2d.category = "Create".into();
    catalog.register(eq2d).unwrap();
    catalog.seed_missing_defaults();
    catalog.set_catalog_state(CatalogState {
        active_environment: SKETCH3_D_ENVIRONMENT,
        ..CatalogState::default()
    });

    let equal_hits = search_names_and_cats(&catalog, "Equal");
    assert!(equal_hits.iter().any(|(n, _)| n == "Mirror"));
    let colinear_hits = search_names_and_cats(&catalog, "Colinear");
    assert!(
        colinear_hits
            .iter()
            .any(|(n, c)| n == "Colinear" && c.starts_with("Route |"))
    );
    assert!(colinear_hits.iter().any(|(n, _)| n == "On Line or Edge"));
    let parallel_hits = search_names_and_cats(&catalog, "Parallel");
    assert_eq!(
        parallel_hits
            .iter()
            .filter(|(n, _)| n == "Parallel to Line through Point")
            .count(),
        2
    );
    let tangent_hits = search_names_and_cats(&catalog, "Tangent");
    assert_eq!(
        tangent_hits
            .iter()
            .filter(|(n, _)| n == "Tangent to Surface and Parallel to Plane")
            .count(),
        2
    );
    assert_eq!(
        catalog.get("Sketch.EquationCurve").unwrap().category,
        "Sketch > Create > Line > Equation Curve"
    );
}
