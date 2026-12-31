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

fn paths(catalog: &CommandCatalog, query: &str) -> Vec<String> {
    let args = SearchCommandsArgs {
        query: query.into(),
    };
    let found = catalog.search(&args).commands.unwrap_or_default();
    found.into_iter().map(|it| it.category).collect()
}

#[test]
fn a_work_feature_of_a_list_has_its_full_path() {
    let catalog = CommandCatalog::with_canonical_defaults();
    let axis = "3D Model > Work Features > Axis > Parallel to Line through Point";
    assert!(paths(&catalog, "Parallel").contains(&axis.to_owned()));
    let plane = "3D Model > Work Features > Plane > Tangent to Surface and Parallel to Plane";
    assert!(paths(&catalog, "Tangent").contains(&plane.to_owned()));
}

/// "Equal" in the Command Window must start the relation, not Mirror.
#[test]
fn equal_finds_mirror_but_does_not_start_it() {
    let mut catalog = CommandCatalog::new();
    let mut mirror = CommandDescriptor::builtin("Pattern.Mirror", "Mirror");
    mirror.category = "Pattern".into();
    catalog.register(mirror).expect("mirror");
    catalog.seed_missing_defaults();
    let hits = search_names_and_cats(&catalog, "Equal");
    assert!(hits.iter().any(|(name, _)| name == "Mirror"), "{hits:?}");
    let started = catalog.resolve_id_or_alias("equal").map(|it| it.id.clone());
    assert_ne!(started.as_deref(), Some("Pattern.Mirror"));
}
