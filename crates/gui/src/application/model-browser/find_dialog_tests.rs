// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for FindDialog criteria building, saved searches, and prompts.
use super::*;
use crate::{GuiBrowserFeature, GuiBrowserKind};
use oblikovati_foundation::DatumFeatureId;

#[test]
fn find_dialog_renders_criteria_rows_and_all_prompts() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 800.];
    ctx.fonts().build_rgba32_texture();

    let mut dialog = FindDialog::default();
    dialog.request();
    dialog.pending = PendingCriterion {
        property: NAME,
        condition: "contains",
        value: "Extrusion".into(),
        join: FindJoin::And,
    };
    dialog.criteria.push(dialog.pending.criterion());
    dialog.criteria.push(FindCriterion {
        property: NAME,
        condition: "is",
        value: "Fillet1".into(),
        join: FindJoin::Or,
    });
    dialog.selected = Some(0);
    dialog.saved.push(SavedSearch {
        name: "My Search".into(),
        object: FindObject::Features,
        match_case: true,
        criteria: dialog.criteria.clone(),
    });
    assert!(dialog.pending.complete());

    let state = GuiCommandState {
        document: Some(1),
        ..Default::default()
    };
    let browser = GuiModelBrowser {
        name: "Part1.opd".into(),
        kind: GuiBrowserKind::Part,
        has_origin: true,
        features: vec![
            GuiBrowserFeature {
                id: DatumFeatureId(1),
                name: "Extrusion1".into(),
                kind: "Extrusion",
                suppressed: false,
                extended: None,
                perf_summary: None,
            },
            GuiBrowserFeature {
                id: DatumFeatureId(2),
                name: "Fillet1".into(),
                kind: "Fillet",
                suppressed: false,
                extended: None,
                perf_summary: None,
            },
        ],
        ..Default::default()
    };
    let mut actions = Vec::new();
    for prompt in [
        None,
        Some(GROUP_TITLE),
        Some(NO_MATCH_TITLE),
        Some(SAVE_TITLE),
        Some(OPEN_TITLE),
    ] {
        dialog.opening_prompt = prompt;
        let _ = dialog.needs_frame();
        for _ in 0..2 {
            let ui = ctx.frame();
            dialog.panel(ui, &state, &browser, &mut actions);
            ctx.render();
        }
    }
    dialog.set_suspended(true);
    dialog.set_suspended(false);
}
