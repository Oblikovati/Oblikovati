// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn wheel_moves_between_visible_tabs_without_wrapping() {
    let mut ribbon = DocumentRibbon::default();
    let mut state = part_state();
    let frame = ribbon.prepare(&state);
    ribbon.scroll_tabs(&frame.tabs, 1.);
    assert_eq!(ribbon.active, RibbonTab::Model);
    ribbon.scroll_tabs(&frame.tabs, -1.);
    assert_eq!(ribbon.active, RibbonTab::Sketch);
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::Sketch));
    ribbon.scroll_tabs(&frame.tabs, 1.);
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::Model));
    ribbon.active = *frame.tabs.last().unwrap();
    ribbon.scroll_tabs(&frame.tabs, -1.);
    assert_eq!(ribbon.active, *frame.tabs.last().unwrap());
    ribbon.scroll_tabs(&frame.tabs, 1.);
    state.document_type = Some(DOCUMENT_DRAWING);
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::PlaceViews));
}
fn part_state() -> GuiCommandState {
    GuiCommandState {
        document: Some(7),
        document_type: Some(DOCUMENT_PART),
        authoring: GuiAuthoringContext::Part,
        ..Default::default()
    }
}
const DOCUMENT_RIBBON_CASES: [(oblikovati_api::types::DocumentType, RibbonKey); 4] = [
    (DOCUMENT_PART, PART_RIBBON),
    (DOCUMENT_ASSEMBLY, ASSEMBLY_RIBBON),
    (DOCUMENT_DRAWING, DRAWING_RIBBON),
    (DOCUMENT_PRESENTATION, PRESENTATION_RIBBON),
];
#[test]
fn each_document_selects_the_canonical_contract_ribbon() {
    let mut state = part_state();
    for (kind, key) in DOCUMENT_RIBBON_CASES {
        state.document_type = Some(kind);
        assert_eq!(document_ribbon_key(&state), key);
    }
}
#[test]
fn no_document_and_unresolved_document_kinds_have_distinct_ribbons() {
    let empty = GuiCommandState::default();
    assert_eq!(document_ribbon_key(&empty), ZERO_DOC_RIBBON);
    let mut state = part_state();
    state.document_type = None;
    assert_eq!(document_ribbon_key(&state), UNKNOWN_DOCUMENT_RIBBON);
}
#[test]
fn manual_selection_is_preserved_between_environment_changes() {
    let mut ribbon = DocumentRibbon::default();
    let mut state = part_state();
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::Model));
    state.authoring = GuiAuthoringContext::Sketch;
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::Sketch));
    ribbon.active = RibbonTab::Manage;
    assert_eq!(ribbon.prepare(&state).select, None);
    assert_eq!(ribbon.active, RibbonTab::Manage);
    state.authoring = GuiAuthoringContext::Part;
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::Manage));
}
#[test]
fn changing_document_identity_keeps_the_tab_but_changing_kind_selects_its_base() {
    let mut ribbon = DocumentRibbon::default();
    let mut state = part_state();
    ribbon.prepare(&state);
    ribbon.active = RibbonTab::View;
    state.document = Some(8);
    assert_eq!(ribbon.prepare(&state).select, None);
    assert_eq!(ribbon.active, RibbonTab::View);
    state.document_type = Some(DOCUMENT_DRAWING);
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::PlaceViews));
}

#[test]
fn home_restores_the_documents_tab_and_placement_and_clears_flyouts() {
    use crate::application::ribbon_display::TemporaryPanel;
    let mut ribbon = DocumentRibbon::default();
    let part = part_state();
    ribbon.prepare_workspace(&part, None);
    ribbon.select_tab(RibbonTab::View);
    ribbon.display.placement = RibbonPlacement::Left;
    ribbon.display.open_temporary(TemporaryPanel::WholeTab);

    let home = ribbon.prepare_workspace(&GuiCommandState::default(), part.document);
    assert_eq!(home.tabs, [RibbonTab::GetStarted, RibbonTab::Tools]);
    assert_eq!(home.select, Some(RibbonTab::GetStarted));
    assert_eq!(ribbon.display.placement, RibbonPlacement::Top);
    assert!(ribbon.display.temporary.is_none());

    ribbon.select_tab(RibbonTab::Tools);
    ribbon.display.open_temporary(TemporaryPanel::WholeTab);
    let returned = ribbon.prepare_workspace(&part, None);
    assert_eq!(returned.select, Some(RibbonTab::View));
    assert_eq!(ribbon.display.placement, RibbonPlacement::Left);
    assert!(ribbon.display.temporary.is_none());
}

#[test]
fn home_tools_stays_selected_when_returning_to_a_tabs_only_part() {
    let mut ribbon = DocumentRibbon::default();
    let part = part_state();
    ribbon.prepare_workspace(&part, None);
    ribbon.display.mode = RibbonDisplay::Tabs;
    ribbon.prepare_workspace(&GuiCommandState::default(), part.document);
    ribbon.select_tab(RibbonTab::Tools);
    let returned = ribbon.prepare_workspace(&part, None);
    assert_eq!(returned.select, Some(RibbonTab::Tools));
    assert_eq!(ribbon.display.mode, RibbonDisplay::Tabs);
    assert!(ribbon.display.temporary.is_none());
}
#[test]
fn document_tabs_keep_sketch_context_off_other_document_types() {
    for (key, tabs) in [
        (
            DRAWING_RIBBON,
            &[
                RibbonTab::PlaceViews,
                RibbonTab::Annotate,
                RibbonTab::Tools,
                RibbonTab::View,
            ][..],
        ),
        (
            PRESENTATION_RIBBON,
            &[RibbonTab::Presentation, RibbonTab::Tools, RibbonTab::View][..],
        ),
        (
            UNKNOWN_DOCUMENT_RIBBON,
            &[RibbonTab::Tools, RibbonTab::View][..],
        ),
    ] {
        assert_eq!(
            document_tabs(&key, true, false, false, false, false, false),
            tabs
        );
    }
    let zero_tabs = document_tabs(&ZERO_DOC_RIBBON, true, false, false, false, false, false);
    assert_eq!(zero_tabs, [RibbonTab::GetStarted, RibbonTab::Tools]);
    assert!(
        document_tabs(&PART_RIBBON, false, false, false, false, false, false)
            .contains(&RibbonTab::Sketch)
    );
    assert!(
        document_tabs(&PART_RIBBON, false, true, false, false, false, false)
            .contains(&RibbonTab::Sketch3D)
    );
    assert!(
        document_tabs(&ASSEMBLY_RIBBON, true, false, false, false, false, false)
            .contains(&RibbonTab::Sketch)
    );
    assert!(
        !document_tabs(&ASSEMBLY_RIBBON, false, false, false, false, false, false)
            .contains(&RibbonTab::Sketch)
    );
    assert!(
        document_tabs(&PART_RIBBON, false, false, true, false, false, false)
            .contains(&RibbonTab::Freeform)
    );
    assert!(
        document_tabs(&PART_RIBBON, false, false, false, true, false, false)
            .contains(&RibbonTab::Analysis)
    );
}
#[test]
fn tab_names_match_the_go_command_registry() {
    for (tab, label) in [
        (RibbonTab::GetStarted, "Get Started"),
        (RibbonTab::Model, "3D Model"),
        (RibbonTab::Sketch, "Sketch"),
        (RibbonTab::Tools, "Tools"),
        (RibbonTab::Manage, "Manage"),
        (RibbonTab::View, "View"),
    ] {
        assert_eq!(tab.label(), label);
    }
}
#[test]
fn each_document_kind_opens_on_its_own_tab() {
    for (key, sheet_metal, expected) in [
        (PART_RIBBON, false, RibbonTab::Model),
        (PART_RIBBON, true, RibbonTab::SheetMetal),
        (ASSEMBLY_RIBBON, false, RibbonTab::Assemble),
        (DRAWING_RIBBON, false, RibbonTab::PlaceViews),
        (PRESENTATION_RIBBON, false, RibbonTab::Presentation),
    ] {
        let tabs = document_tabs(&key, false, false, false, false, sheet_metal, false);
        assert_eq!(
            contextual_tab(&tabs, false, false, false, false, false),
            expected
        );
    }
    let analysis_tabs = document_tabs(&PART_RIBBON, false, false, false, true, false, false);
    assert_eq!(
        contextual_tab(&analysis_tabs, false, false, false, true, false),
        RibbonTab::Analysis
    );
}

#[test]
fn finishing_sketch_keeps_a_manually_selected_tab_or_returns_from_sketch() {
    for selected in [
        RibbonTab::Model,
        RibbonTab::Tools,
        RibbonTab::Manage,
        RibbonTab::View,
        RibbonTab::Annotate,
        RibbonTab::Sketch,
    ] {
        let mut ribbon = DocumentRibbon::default();
        let mut state = part_state();
        ribbon.prepare(&state);
        state.authoring = GuiAuthoringContext::Sketch;
        ribbon.prepare(&state);
        ribbon.active = selected;
        state.authoring = GuiAuthoringContext::Part;
        let expected = if selected == RibbonTab::Sketch {
            RibbonTab::Model
        } else {
            selected
        };
        assert_eq!(ribbon.prepare(&state).select, Some(expected));
    }
}

#[test]
fn finishing_sketch_restores_the_previously_selected_part_tab() {
    let mut ribbon = DocumentRibbon::default();
    let mut state = part_state();
    ribbon.prepare(&state);
    ribbon.active = RibbonTab::Tools;
    state.authoring = GuiAuthoringContext::Sketch;
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::Sketch));
    state.authoring = GuiAuthoringContext::Part;
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::Tools));
}

#[test]
fn sketch_tab_restoration_does_not_cross_documents() {
    let mut ribbon = DocumentRibbon::default();
    let mut state = part_state();
    ribbon.prepare(&state);
    ribbon.active = RibbonTab::Tools;
    state.authoring = GuiAuthoringContext::Sketch;
    ribbon.prepare(&state);
    state.document = Some(8);
    state.authoring = GuiAuthoringContext::Part;
    assert_eq!(ribbon.prepare(&state).select, Some(RibbonTab::Model));
}

#[test]
fn advanced_surfaces_tab_is_gated_to_part_documents_with_key_tip_u() {
    let mut ribbon = DocumentRibbon::default();
    let mut state = part_state();
    // G1: Part documents expose Advanced Surfaces by default.
    let tabs = ribbon.prepare(&state).tabs;
    assert!(tabs.contains(&RibbonTab::AdvancedSurfaces));
    assert_eq!(RibbonTab::AdvancedSurfaces.label(), "Advanced Surfaces");
    assert_eq!(
        crate::ribbon_key_tips::tab_tip(RibbonTab::AdvancedSurfaces),
        'U'
    );

    // Explicitly disabling workspace_enabled hides the tab on Part documents.
    state.advanced_surfacing.workspace_enabled = false;
    assert!(
        !ribbon
            .prepare(&state)
            .tabs
            .contains(&RibbonTab::AdvancedSurfaces)
    );

    // Re-enabling shows it again on Part, while Assemblies and Drawings never expose it.
    state.advanced_surfacing.workspace_enabled = true;
    assert!(
        ribbon
            .prepare(&state)
            .tabs
            .contains(&RibbonTab::AdvancedSurfaces)
    );
    state.document_type = Some(DOCUMENT_ASSEMBLY);
    assert!(
        !ribbon
            .prepare(&state)
            .tabs
            .contains(&RibbonTab::AdvancedSurfaces)
    );
    state.document_type = Some(DOCUMENT_DRAWING);
    assert!(
        !ribbon
            .prepare(&state)
            .tabs
            .contains(&RibbonTab::AdvancedSurfaces)
    );
}
