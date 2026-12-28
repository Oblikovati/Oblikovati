// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for additional command search breadcrumbs.

use super::super::{CatalogState, CommandCatalog};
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
fn seeds_only_live_sketch3d_driven_dimension_without_unimplemented_stubs() {
    let mut catalog = CommandCatalog::new();
    catalog.seed_missing_defaults();
    catalog.set_catalog_state(CatalogState {
        active_environment: SKETCH3_D_ENVIRONMENT,
        ..CatalogState::default()
    });

    let driven_hits = search_names_and_cats(&catalog, "Driven Dimension");
    assert!(
        driven_hits
            .iter()
            .any(|(n, c)| n == "Driven Dimension" && c == "3D Sketch | Format"),
        "expected Sketch3D.DrivenDimension in live search hits: {driven_hits:?}"
    );
    for unimplemented in [
        "Route.Coincident",
        "Route.Collinear",
        "Route.Perpendicular",
        "Route.Dimension",
        "WorkAxis.OnLineOrEdge",
        "WorkAxis.ParallelToLineThroughPoint",
        "Sketch3D.WorkAxisParallelToLineThroughPoint",
        "WorkPlane.TangentToSurfaceAndParallelToPlane",
        "Sketch3D.WorkPlaneTangentToSurfaceAndParallelToPlane",
    ] {
        assert!(
            catalog.get(unimplemented).is_none(),
            "unimplemented command {unimplemented:?} must not be seeded into live CommandCatalog"
        );
    }
}
