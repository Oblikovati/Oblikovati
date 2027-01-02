// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration test verifying vertical-slice completeness across all `PartFeatureKind`
//! variants: `ui.search`, `commands.execute`, `commandLine.submit`, typed wire round-trip
//! (`features.add`/`workPlanes.create`/`workAxes.create`/`workPoints.create`/`body.delete`,
//! `features.get`, `features.edit` with measurable mutation), Browser Edit (`edit_tool`),
//! and ADR-0048 alias/chord rules.
#![allow(unused_crate_dependencies)]

mod curve_fixture;
mod dressup_fixture;
mod linked_datum_fixture;
mod mesh_sample;
mod modify_fixture;
mod part_kinds_fixture;
mod repair_fixture;
mod slice_fixture;
mod slice_sketches;
mod surfacing_fixture;

use oblikovati_api::{
    types::BASE_ENVIRONMENT,
    wire::{
        ExecuteCommandArgs, FeatureDetailResult, FeatureRefArgs, METHOD_FEATURES_EDIT,
        METHOD_FEATURES_GET, SearchCommandsArgs, SubmitCommandLineArgs,
    },
};
use oblikovati_command_core::{
    CatalogState, CommandCatalog, CommandRepl, CommandSlice, KeyInputEvent, KeyModifiers,
    KeyboardRouter, PhysicalKey, RouteDecision, RouterContext, ShortcutChord, ToolStepOutcome,
};
use oblikovati_foundation::FeatureId;
use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
use slice_fixture::PartFixture;

fn part_catalog_state() -> CatalogState {
    CatalogState {
        has_active_document: true,
        active_environment: BASE_ENVIRONMENT,
        has_selection: false,
        ..CatalogState::default()
    }
}

fn setup_command_spine() -> (CommandCatalog, CommandRepl, KeyboardRouter) {
    let mut catalog = CommandCatalog::new();
    catalog.set_catalog_state(part_catalog_state());
    PartFeatureSlice::register_slices(&mut catalog).expect("register part slices");

    let mut repl_catalog = CommandCatalog::new();
    repl_catalog.set_catalog_state(part_catalog_state());
    PartFeatureSlice::register_slices(&mut repl_catalog).expect("register repl part slices");
    let mut repl = CommandRepl::new(repl_catalog);
    PartFeatureSlice::register_tool_factories(&mut repl);

    let mut router = KeyboardRouter::new();
    PartFeatureSlice::register_bindings(&mut router).expect("register part bindings");
    (catalog, repl, router)
}

#[test]
fn every_part_feature_kind_is_searchable_executable_and_command_bar_driven() {
    let (catalog, mut repl, _) = setup_command_spine();
    for &kind in PartFeatureKind::ALL {
        let slice = PartFeatureSlice::new(kind);
        let desc = slice
            .command_descriptor()
            .into_option()
            .expect("descriptor");
        let grammar = slice.command_bar_grammar().into_option().expect("grammar");

        // 1. `ui.search` finds it by display name AND by alias.
        for query in [desc.display_name.as_str(), desc.alias.as_str()] {
            let found = catalog.search(&SearchCommandsArgs {
                query: query.into(),
            });
            assert!(
                found
                    .commands
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .any(|i| i.id == desc.id),
                "ui.search({query:?}) must find {}",
                desc.id
            );
        }

        // 2. `commands.execute` launches its tool when preconditions hold.
        let exec = catalog
            .execute(&ExecuteCommandArgs {
                id: desc.id.clone(),
            })
            .unwrap_or_else(|e| panic!("commands.execute({}) failed: {e}", desc.id));
        assert_eq!(exec.command_id, desc.id);

        // 3. `commandLine.submit` starts it by alias AND by primary word and advances prompts.
        for trigger in [desc.alias.as_str(), grammar.primary_word.as_str()] {
            let started = repl.submit(&SubmitCommandLineArgs {
                line: trigger.into(),
            });
            assert!(
                started.error.is_empty(),
                "submit({trigger:?}) failed: {started:?}"
            );
            assert!(started.awaiting && repl.active_tool().is_some());
            let initial_prompt = started.prompt.clone();
            // A tool without options goes on with a number for its first size.
            let options = &grammar.prompt_options;
            let needs_only_picks = options.is_empty() && !grammar.syntax.contains('<');
            if needs_only_picks {
                let _ = repl.escape();
                continue;
            }
            let first_step = options.first().cloned().unwrap_or_else(|| "3".into());
            let advanced = repl.submit(&SubmitCommandLineArgs {
                line: first_step.clone(),
            });
            assert!(
                advanced.error.is_empty(),
                "step {first_step:?} failed: {advanced:?}"
            );
            assert_ne!(advanced.prompt, initial_prompt);
            let _ = repl.escape();
        }
    }
}

fn parameter_sources(doc: &oblikovati_part::PartDocument) -> Vec<String> {
    let names = (0..40).map(|number| format!("d{number}"));
    let ids = names.filter_map(|name| doc.parameters().find(&name));
    let states = ids.filter_map(|id| doc.parameters().get(id));
    states.map(|state| state.source.clone()).collect()
}

/// The kind whose panel changes the feature that the fixture of `kind` makes.
fn edit_panel_of(kind: PartFeatureKind) -> PartFeatureKind {
    match kind {
        PartFeatureKind::WorkPlaneFromGeometry => PartFeatureKind::WorkPlaneMidplane,
        PartFeatureKind::WorkPointFromGeometry => PartFeatureKind::WorkPointIntersection,
        // The tool makes a feature of Detach or of Attach.
        PartFeatureKind::BreakJoin => PartFeatureKind::Detach,
        PartFeatureKind::PlaceTool => PartFeatureKind::MoveBody,
        PartFeatureKind::ShellStitch => PartFeatureKind::Stitch,
        PartFeatureKind::SetPlanar => PartFeatureKind::BoundaryPatch,
        other => other,
    }
}

#[test]
fn every_part_feature_kind_roundtrips_wire_add_get_mutating_edit_and_browser_edit() {
    for &kind in PartFeatureKind::ALL {
        let mut fixture = PartFixture::new(kind);
        let feature_id = fixture.wire_create(kind);
        let fid = FeatureId::new(feature_id).unwrap();

        // Capture authored definition and `features.get` BEFORE edit.
        let before_def = fixture
            .doc
            .features()
            .features()
            .iter()
            .find(|f| f.id().0 == feature_id)
            .expect("created feature")
            .definition()
            .clone();
        assert!(
            before_def.same_recipe(&before_def.clone()),
            "{kind:?} must equal its own copy, or each change evaluates it again"
        );
        let before_state = (before_def, parameter_sources(&fixture.doc));
        let get_req = serde_json::to_string(&FeatureRefArgs { id: feature_id }).unwrap();
        let got: FeatureDetailResult = serde_json::from_str(
            &PartFeatureSlice::dispatch_wire(
                &mut fixture.doc,
                &mut fixture.eval,
                METHOD_FEATURES_GET,
                &get_req,
            )
            .unwrap_or_else(|e| panic!("features.get failed for {kind:?}: {e}")),
        )
        .unwrap();
        assert_eq!(got.feature.feature_info.id, feature_id);
        assert!(got.feature.feature_info.health.is_empty());

        // `features.edit` MUST measurably mutate every PartFeatureKind.
        let edit_req = serde_json::to_string(&fixture.edit_args_for(kind, feature_id)).unwrap();
        let edited: FeatureDetailResult = serde_json::from_str(
            &PartFeatureSlice::dispatch_wire(
                &mut fixture.doc,
                &mut fixture.eval,
                METHOD_FEATURES_EDIT,
                &edit_req,
            )
            .unwrap_or_else(|e| panic!("features.edit failed for {kind:?}: {e}")),
        )
        .unwrap();
        assert_eq!(edited.feature.feature_info.id, feature_id);
        assert!(
            edited.feature.feature_info.health.is_empty(),
            "edited {kind:?} must remain healthy: {}",
            edited.feature.feature_info.health
        );
        let after_def = fixture
            .doc
            .features()
            .features()
            .iter()
            .find(|f| f.id().0 == feature_id)
            .expect("edited feature")
            .definition();
        // A size that a parameter drives changes in the parameter, and not in the definition.
        let after_state = (after_def.clone(), parameter_sources(&fixture.doc));
        assert_ne!(
            after_state, before_state,
            "features.edit must measurably mutate {kind:?} (zero silent no-ops)"
        );
        if let (Some(before_s), Some(after_s)) = (&got.feature.scalars, &edited.feature.scalars) {
            assert_ne!(
                before_s, after_s,
                "features.edit must update reported scalars for {kind:?}"
            );
        }

        // Browser Edit (`edit_tool(feature_id)`) opens identical pre-populated PropertyPanelSpec
        // for both right-click Edit and double-click Edit.
        let mut right_click_tool = PartFeatureSlice::edit_tool(&fixture.doc, fid)
            .unwrap_or_else(|e| panic!("right-click edit_tool failed for {kind:?}: {e}"));
        let double_click_tool = PartFeatureSlice::edit_tool(&fixture.doc, fid)
            .unwrap_or_else(|e| panic!("double-click edit_tool failed for {kind:?}: {e}"));

        let panel_rc = right_click_tool.panel_spec();
        assert_eq!(panel_rc, double_click_tool.panel_spec());
        // A general command makes a feature with the panel of its own construction.
        let edit_kind = PartFeatureKind::from_definition(&after_state.0);
        assert_eq!(panel_rc.command_id, edit_panel_of(kind).command_id());
        assert_eq!(edit_kind, Some(edit_panel_of(kind)));
        assert!(panel_rc.title.starts_with("Edit "));
        // These features do not keep their input: points of the API, a file, or a source body.
        let without_input = [
            PartFeatureKind::NetworkSurface,
            PartFeatureKind::Mesh,
            PartFeatureKind::ConvertToBaseFeature,
        ];
        if without_input.contains(&kind) {
            assert!(
                !panel_rc.is_valid(),
                "{kind:?} shows an input that it does not have"
            );
            continue;
        }
        assert!(
            panel_rc.is_valid(),
            "hydrated Browser Edit panel for {kind:?} must be valid: {:?}",
            panel_rc.validate()
        );
        assert!(
            matches!(
                right_click_tool.on_enter(),
                ToolStepOutcome::Committed { .. }
            ),
            "hydrated Browser Edit tool for {kind:?} must commit cleanly"
        );
    }
}

#[test]
fn bare_e_and_r_are_command_bar_aliases_not_unmodified_shortcuts() {
    let (_, mut repl, router) = setup_command_spine();
    assert!(ShortcutChord::parse("E").is_err());
    assert!(ShortcutChord::parse("R").is_err());

    for (alias, expected_id) in [("E", "Create.Extrude"), ("R", "Create.Revolve")] {
        let res = repl.submit(&SubmitCommandLineArgs { line: alias.into() });
        assert!(res.error.is_empty(), "alias {alias} failed: {res:?}");
        assert_eq!(repl.active_tool().unwrap().command_id(), expected_id);
        let _ = repl.escape();
    }

    let ctx = RouterContext {
        active_environment: BASE_ENVIRONMENT,
        ..Default::default()
    };
    for (key, ch, expected_id) in [
        (PhysicalKey::E, 'e', "Create.Extrude"),
        (PhysicalKey::R, 'r', "Create.Revolve"),
    ] {
        let bare = KeyInputEvent {
            key,
            modifiers: KeyModifiers::default(),
            text: Some(ch),
            pressed: true,
            repeat: false,
        };
        assert!(matches!(
            router.route(&bare, &ctx),
            RouteDecision::BeginCommandTyping { .. }
        ));
        let shifted = KeyInputEvent {
            key,
            modifiers: KeyModifiers {
                shift: true,
                ..Default::default()
            },
            text: None,
            pressed: true,
            repeat: false,
        };
        assert!(matches!(
            router.route(&shifted, &ctx),
            RouteDecision::InvokeOperation { ref operation_id, .. } if operation_id == expected_id
        ));
    }
}
