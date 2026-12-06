// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration test verifying vertical-slice completeness across all 24 `PartFeatureKind`
//! variants: `ui.search`, `commands.execute`, `commandLine.submit`, typed wire round-trip
//! (`features.add`/`workPlanes.create`/`workAxes.create`/`workPoints.create`/`body.delete`,
//! `features.get`, `features.edit`), Browser Edit (`edit_tool`), and ADR-0048 alias/chord rules.
#![allow(unused_crate_dependencies)]

mod slice_fixture;
mod slice_sketches;

use oblikovati_api::{
    types::BASE_ENVIRONMENT,
    wire::{
        EditFeatureArgs, ExecuteCommandArgs, FeatureDetailResult, FeatureRefArgs,
        METHOD_FEATURES_EDIT, METHOD_FEATURES_GET, SearchCommandsArgs, SubmitCommandLineArgs,
    },
};
use oblikovati_command_core::{
    CatalogState, CommandCatalog, CommandRepl, CommandSlice, KeyInputEvent, KeyModifiers,
    KeyboardRouter, PhysicalKey, RouteDecision, RouterContext, ShortcutChord, ToolStepOutcome,
};
use oblikovati_foundation::FeatureId;
use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
use slice_fixture::{PartFixture, edit_scalars_for};

fn part_catalog_state() -> CatalogState {
    CatalogState {
        has_active_document: true,
        active_environment: BASE_ENVIRONMENT,
        has_selection: false,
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
    assert_eq!(PartFeatureKind::ALL.len(), 24);

    for &kind in PartFeatureKind::ALL {
        let slice = PartFeatureSlice::new(kind);
        let desc = slice
            .command_descriptor()
            .into_option()
            .expect("provided descriptor");
        let grammar = slice
            .command_bar_grammar()
            .into_option()
            .expect("provided grammar");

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
                    .any(|item| item.id == desc.id),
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
                "commandLine.submit({trigger:?}) failed for {}: {started:?}",
                desc.id
            );
            assert!(
                started.awaiting && repl.active_tool().is_some(),
                "commandLine.submit({trigger:?}) must activate tool for {}",
                desc.id
            );
            let initial_prompt = started.prompt.clone();
            let first_opt = grammar
                .prompt_options
                .first()
                .expect("slice declares at least one prompt option");
            let advanced = repl.submit(&SubmitCommandLineArgs {
                line: first_opt.clone(),
            });
            assert!(
                advanced.error.is_empty(),
                "advancing prompt with {first_opt:?} failed for {}: {advanced:?}",
                desc.id
            );
            assert_ne!(
                advanced.prompt, initial_prompt,
                "prompt must advance for {}",
                desc.id
            );
            let _ = repl.escape();
        }
    }
}

#[test]
fn every_part_feature_kind_roundtrips_wire_add_get_edit_and_browser_edit() {
    for &kind in PartFeatureKind::ALL {
        let mut fixture = PartFixture::new(kind);
        let feature_id = fixture.wire_create(kind);

        // `features.get` round-trip.
        let get_req = serde_json::to_string(&FeatureRefArgs { id: feature_id }).unwrap();
        let got_json = PartFeatureSlice::dispatch_wire(
            &mut fixture.doc,
            &mut fixture.eval,
            METHOD_FEATURES_GET,
            &get_req,
        )
        .unwrap_or_else(|e| panic!("features.get failed for {kind:?}: {e}"));
        let got: FeatureDetailResult = serde_json::from_str(&got_json).unwrap();
        assert_eq!(got.feature.feature_info.id, feature_id);

        // `features.edit` round-trip.
        let edit_req = serde_json::to_string(&EditFeatureArgs {
            id: feature_id,
            scalars: edit_scalars_for(kind),
            ..EditFeatureArgs::default()
        })
        .unwrap();
        let edited_json = PartFeatureSlice::dispatch_wire(
            &mut fixture.doc,
            &mut fixture.eval,
            METHOD_FEATURES_EDIT,
            &edit_req,
        )
        .unwrap_or_else(|e| panic!("features.edit failed for {kind:?}: {e}"));
        let edited: FeatureDetailResult = serde_json::from_str(&edited_json).unwrap();
        assert_eq!(edited.feature.feature_info.id, feature_id);

        // Browser Edit (`edit_tool(feature_id)`) opens pre-populated PropertyPanelSpec
        // identically for both right-click Edit and double-click Edit.
        let fid = FeatureId::new(feature_id).unwrap();
        let mut right_click_tool = PartFeatureSlice::edit_tool(&fixture.doc, fid)
            .unwrap_or_else(|e| panic!("right-click edit_tool failed for {kind:?}: {e}"));
        let double_click_tool = PartFeatureSlice::edit_tool(&fixture.doc, fid)
            .unwrap_or_else(|e| panic!("double-click edit_tool failed for {kind:?}: {e}"));

        let panel_rc = right_click_tool.panel_spec();
        let panel_dc = double_click_tool.panel_spec();
        assert_eq!(panel_rc, panel_dc);
        assert_eq!(panel_rc.command_id, kind.command_id());
        assert!(
            panel_rc.title.starts_with("Edit "),
            "Browser Edit panel title must reflect Edit mode for {kind:?}, got {:?}",
            panel_rc.title
        );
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

    // Command Bar Aliases "E" and "R" activate Extrude and Revolve.
    for (alias, expected_id) in [("E", "Create.Extrude"), ("R", "Create.Revolve")] {
        let res = repl.submit(&SubmitCommandLineArgs { line: alias.into() });
        assert!(res.error.is_empty(), "alias {alias} failed: {res:?}");
        assert_eq!(repl.active_tool().unwrap().command_id(), expected_id);
        let _ = repl.escape();
    }

    // Bare keys 'e' and 'r' route to Command Bar typing; Shift+E and Shift+R invoke commands.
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
