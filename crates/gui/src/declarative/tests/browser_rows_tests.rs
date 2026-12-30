// SPDX-License-Identifier: GPL-2.0-only
//! A press on a widget of the real frame asks the host for the change that the widget names.

use crate::declarative::operation_dialogs::constraint_dialog::{
    GuiConstraintDialogKind, GuiConstraintDialogState,
};
use crate::declarative::view_models::part_views::{GuiModelStateMembers, GuiPartDesignViews};
use crate::*;

pub(super) struct Probe {
    pub(super) engine: GuiFrameEngine,
    pub(super) request: GuiFrameRequest,
}

impl Probe {
    pub(super) fn new(commands: GuiCommandState) -> Self {
        let mut probe = Self {
            engine: GuiFrameEngine::new().unwrap(),
            request: GuiFrameRequest {
                extent: [1280, 900],
                status: None,
                events: Vec::new(),
                delta_seconds: 1. / 60.,
                framebuffer_scale: [1.; 2],
                commands,
            },
        };
        for _ in 0..4 {
            probe.frame(Vec::new());
        }
        probe
    }

    pub(super) fn frame(&mut self, events: Vec<GuiInputEvent>) -> GuiFrameOutput {
        self.request.events = events;
        self.engine.frame(&self.request).unwrap()
    }

    pub(super) fn find(&mut self, label: &str) -> GuiAccessibleWidget {
        self.frame(Vec::new());
        let widgets = self.frame(Vec::new()).accessible_widgets;
        let labels: Vec<_> = widgets.iter().map(|it| it.label.clone()).collect();
        let found = widgets.into_iter().rfind(|it| it.label == label);
        found.unwrap_or_else(|| panic!("no {label:?} in {labels:?}"))
    }

    /// The names of all widgets of one frame.
    pub(super) fn labels(&mut self) -> Vec<String> {
        self.frame(Vec::new());
        let widgets = self.frame(Vec::new()).accessible_widgets;
        widgets.into_iter().map(|widget| widget.label).collect()
    }

    pub(super) fn press(&mut self, label: &str, button: GuiPointerButton) -> Vec<GuiShellAction> {
        let [left, top, right, bottom] = self.find(label).bounds;
        // A row of the browser is as wide as its panel; its text is on the left.
        let at = [left + ((right - left) / 2.).min(60.), (top + bottom) / 2.];
        self.press_at(at, button)
    }

    pub(super) fn press_at(
        &mut self,
        at: [f32; 2],
        button: GuiPointerButton,
    ) -> Vec<GuiShellAction> {
        let mut actions = self.frame(vec![GuiInputEvent::PointerMoved(at)]).actions;
        for pressed in [true, false] {
            let event = GuiInputEvent::PointerButton { button, pressed };
            actions.extend(self.frame(vec![event]).actions);
        }
        actions
    }

    /// Open the branch below a row with a press on its arrow.
    pub(super) fn expand(&mut self, label: &str) {
        let [left, top, _, bottom] = self.find(label).bounds;
        let at = [left + 8., (top + bottom) / 2.];
        self.frame(vec![GuiInputEvent::PointerMoved(at)]);
        for pressed in [true, false] {
            let button = GuiPointerButton::Left;
            self.frame(vec![GuiInputEvent::PointerButton { button, pressed }]);
        }
    }

    pub(super) fn choose(&mut self, row: &str, item: &str) -> Vec<GuiShellAction> {
        self.press(row, GuiPointerButton::Right);
        self.press(item, GuiPointerButton::Left)
    }
}

pub(super) fn asks(actions: &[GuiShellAction], expected: &GuiBrowserChoice) -> bool {
    actions.iter().any(|action| {
        matches!(action, GuiShellAction::BrowserChoice { document: 12, choice } if choice == expected)
    })
}

fn state(browser: GuiModelBrowser, authoring: GuiAuthoringContext) -> GuiCommandState {
    GuiCommandState {
        document: Some(12),
        authoring,
        browser: Some(browser),
        ..Default::default()
    }
}

pub(super) fn bolt() -> GuiBrowserOccurrence {
    GuiBrowserOccurrence {
        path: vec![(12, 1, 0)],
        name: "Bolt:1".into(),
        component: "Bolt".into(),
        suppressed: false,
        hidden: false,
        disabled: false,
        grounded: true,
        virtual_: false,
        bom_default: String::new(),
        model_state: "[Primary]".into(),
        file: "/parts/Bolt.opd".into(),
        bom_override: String::new(),
        deferred: false,
        error: None,
        ucs: Vec::new(),
        relationships: Vec::new(),
        children: Vec::new(),
    }
}

pub(super) fn assembly() -> Probe {
    let browser = GuiModelBrowser {
        name: "Frame".into(),
        kind: GuiBrowserKind::Assembly,
        occurrences: vec![bolt()],
        ..Default::default()
    };
    Probe::new(state(browser, GuiAuthoringContext::OtherDocument))
}

#[test]
fn the_relationships_of_an_assembly_are_rows_of_its_tree() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.assembly_relationships = vec![mate()];
    let row = probe.find("Mate:1");
    assert_eq!((row.label.as_str(), row.enabled), ("Mate:1", true));
    assert_eq!(row.value.as_deref(), Some("5.000 mm"));
}

fn mate() -> crate::GuiBrowserRelationship {
    crate::GuiBrowserRelationship {
        id: crate::GuiRelationshipId::Constraint(1),
        name: "Mate:1".into(),
        value: "5.000 mm".into(),
        suppressed: false,
        shown: true,
        moves: true,
        drives: true,
        healthy: true,
        other_half: None,
        guards: None,
        lock_rotation: None,
    }
}

#[test]
fn the_menu_of_a_relationship_changes_it() {
    use crate::GuiRelationshipChoice::{Delete, Edit, OtherHalf, Suppress};
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.occurrences[0].relationships = vec![crate::GuiBrowserRelationship {
        other_half: Some(7),
        ..mate()
    }];
    probe.expand("Bolt:1");
    for (label, choice) in [
        ("Edit", Edit),
        ("Suppress", Suppress(true)),
        ("Other Half", OtherHalf(7)),
        ("Delete", Delete),
    ] {
        let id = mate().id;
        let wanted = GuiBrowserChoice::Relationship { id, choice };
        assert!(asks(&probe.choose("Mate:1", label), &wanted), "{label}");
    }
}

/// A reader does not see the color of the row, thus the value tells about the conflict (#4433).
#[test]
fn a_relationship_in_conflict_tells_it_in_its_value() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.assembly_relationships = vec![crate::GuiBrowserRelationship {
        healthy: false,
        ..mate()
    }];
    let _ = probe.labels();
    let row = probe.find("Mate:1");
    assert_eq!(row.value.as_deref(), Some("5.000 mm (conflict)"));
}

/// The scenarios of the joint dialog: a Ball joint has no Drive, and a Rigid joint has no motion to
/// lock (#4433).
#[test]
fn a_joint_without_a_motion_has_no_drive() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.assembly_relationships = vec![crate::GuiBrowserRelationship {
        drives: false,
        guards: Some(crate::GuiJointGuards::default()),
        ..mate()
    }];
    let _ = probe.choose("Mate:1", "Lock");
    assert!(!probe.find("Lock").enabled);
    assert!(probe.find("Modify").enabled);
    let widgets = probe.frame(Vec::new()).accessible_widgets;
    assert!(widgets.iter().all(|widget| widget.label != "Drive"));
}

/// The feature of an assembly has its own menu, because it is not a feature of a part (#4428).
#[test]
fn the_menu_of_an_assembly_feature_edits_and_suppresses_it() {
    use crate::GuiAssemblyFeatureChoice::{Edit, Suppress};
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.assembly_features = vec![crate::GuiAssemblyFeature {
        id: 4,
        name: "Cut:1".into(),
        ..Default::default()
    }];
    for (label, choice) in [("Edit Feature", Edit), ("Suppress", Suppress(true))] {
        let wanted = GuiBrowserChoice::AssemblyFeature { id: 4, choice };
        assert!(asks(&probe.choose("Cut:1", label), &wanted), "{label}");
    }
}

#[test]
fn a_component_row_selects_and_its_menu_changes_the_component() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let path = bolt().path;
    let chosen = probe.press("Bolt:1", GuiPointerButton::Left);
    assert!(asks(&chosen, &GuiBrowserChoice::Occurrence(path.clone())));
    let hide = GuiBrowserChoice::SetOccurrenceVisible {
        path: path.clone(),
        visible: false,
    };
    assert!(asks(&probe.choose("Bolt:1", "Visibility"), &hide));
    let free = GuiBrowserChoice::SetOccurrenceGrounded {
        path,
        grounded: false,
    };
    assert!(asks(&probe.choose("Bolt:1", "Grounded"), &free));
}

#[test]
fn a_double_click_and_the_menu_edit_a_component_in_its_assembly() {
    let _lease = crate::test_context::acquire();
    let edit = GuiBrowserChoice::EditOccurrence(bolt().path);
    let mut probe = assembly();
    assert!(!asks(&probe.press("Bolt:1", GuiPointerButton::Left), &edit));
    assert!(asks(&probe.press("Bolt:1", GuiPointerButton::Left), &edit));
    assert!(asks(&probe.choose("Bolt:1", "Edit"), &edit));
}

#[test]
fn the_return_panel_shows_only_the_targets_that_there_are() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    probe.request.commands.document_type = Some(oblikovati_api::types::DOCUMENT_ASSEMBLY);
    let shown = |probe: &mut Probe| {
        let widgets = probe.frame(Vec::new()).accessible_widgets;
        widgets
            .iter()
            .any(|widget| widget.label == "Return Targets")
    };
    assert!(!shown(&mut probe));
    probe.request.commands.in_place_returns = GuiInPlaceReturns {
        parent: true,
        top: false,
    };
    probe.press("Return Targets", GuiPointerButton::Left);
    assert!(!probe.find("Return to Top").enabled);
    for pressed in [true, false] {
        probe.frame(vec![GuiInputEvent::Key {
            key: GuiKey::Escape,
            pressed,
        }]);
    }
    let widgets = probe.frame(Vec::new()).accessible_widgets;
    let closed = widgets.iter().all(|it| it.label != "Return to Parent");
    assert!(closed, "Escape closes the list");
    probe.press("Return Targets", GuiPointerButton::Left);
    let asked = probe.press("Return to Parent", GuiPointerButton::Left);
    assert_eq!(
        asked.last(),
        Some(&GuiShellAction::Command("Assembly.ReturnToParent"))
    );
    let asked = probe.press("Return", GuiPointerButton::Left);
    assert_eq!(
        asked.last(),
        Some(&GuiShellAction::Command("Assembly.Return"))
    );
}

#[test]
fn the_menu_waits_while_a_group_of_changes_is_open() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    probe.request.commands.transaction_open = true;
    assert!(probe.choose("Bolt:1", "Suppress").is_empty());
    assert!(!probe.find("Suppress").enabled);
}

fn part() -> Probe {
    let mut states = GuiModelStateMembers::default();
    states.insert(2, "Short").unwrap();
    let browser = GuiModelBrowser {
        name: "Plate".into(),
        model_states: Some(states),
        part_design_views: Some(GuiPartDesignViews::default()),
        ..Default::default()
    };
    Probe::new(state(browser, GuiAuthoringContext::Part))
}

/// The arrow opens a closed branch.
pub(super) fn open_branch(probe: &mut Probe, label: &str) {
    let [left, top, _, bottom] = probe.find(label).bounds;
    probe.frame(vec![GuiInputEvent::PointerMoved([
        left + 8.,
        (top + bottom) / 2.,
    ])]);
    for pressed in [true, false] {
        let button = GuiPointerButton::Left;
        probe.frame(vec![GuiInputEvent::PointerButton { button, pressed }]);
    }
}

#[test]
fn a_model_state_can_be_activated_and_duplicated() {
    let _lease = crate::test_context::acquire();
    let mut probe = part();
    open_branch(&mut probe, "Model State: Primary");
    let actions = probe.choose("Short", "Activate");
    assert!(asks(&actions, &GuiBrowserChoice::ActivateModelState(2)));
    let actions = probe.choose("Short", "Duplicate");
    assert!(asks(&actions, &GuiBrowserChoice::CopyModelState(2)));
}

#[test]
fn the_member_table_of_an_ipart_opens_and_activates_a_member() {
    let _lease = crate::test_context::acquire();
    let mut probe = part();
    let browser = probe.request.commands.browser.as_mut().unwrap();
    browser.ipart_members = vec![(1, "Plate-01".into(), true), (2, "Plate-02".into(), false)];
    let actions = probe.choose("Table", "Edit Table");
    assert_eq!(actions, [GuiShellAction::Command("Manage.CreateIPart")]);
    open_branch(&mut probe, "Table");
    let actions = probe.choose("Plate-02", "Activate");
    assert!(asks(&actions, &GuiBrowserChoice::ActivateIpartMember(2)));
    assert!(probe.choose("Plate-01 (Active)", "Activate").is_empty());
}

#[test]
fn a_design_view_can_be_activated_saved_and_locked() {
    let _lease = crate::test_context::acquire();
    let mut probe = part();
    open_branch(&mut probe, "View: Primary");
    let actions = probe.choose("Front", "Activate");
    assert!(asks(&actions, &GuiBrowserChoice::ActivatePartView(3)));
    let actions = probe.choose("Front", "Save Camera");
    assert!(asks(&actions, &GuiBrowserChoice::SavePartViewCamera(3)));
    let lock = GuiBrowserChoice::LockPartView {
        id: 3,
        locked: true,
    };
    assert!(asks(&probe.choose("Front", "Lock"), &lock));
    if let Some(views) = probe
        .request
        .commands
        .browser
        .as_mut()
        .and_then(|b| b.part_design_views.as_mut())
    {
        for view in views.views.iter_mut() {
            if view.id == 3 {
                view.locked = true;
            }
        }
    }
    let locked_note = probe.find("Front (Locked)");
    assert_eq!(locked_note.value.as_deref(), Some("Locked"));
}

#[test]
fn the_constraint_dialog_closes_with_each_of_its_buttons() {
    let _lease = crate::test_context::acquire();
    for (kind, button) in [
        (GuiConstraintDialogKind::OverConstrained, "OK"),
        (GuiConstraintDialogKind::AlreadyExists, "Cancel"),
        (GuiConstraintDialogKind::FixedOrReference, "Cancel"),
        (GuiConstraintDialogKind::FailedToCreate, "Cancel"),
    ] {
        let mut probe = Probe::new(GuiCommandState {
            constraint_dialog: Some(GuiConstraintDialogState { kind }),
            ..Default::default()
        });
        if button == "OK" {
            probe.press("Prompts >>", GuiPointerButton::Left);
            probe.find("Prompts <<");
        }
        let actions = probe.press(button, GuiPointerButton::Left);
        assert_eq!(
            actions,
            [GuiShellAction::DismissConstraintDialog],
            "{kind:?}"
        );
    }
}

#[test]
fn the_active_constraint_tool_draws_its_mark_at_the_pointer() {
    let _lease = crate::test_context::acquire();
    let vertices = |choice| {
        let mut probe = Probe::new(GuiCommandState {
            active_sketch_constraint: choice,
            ..Default::default()
        });
        let moved = vec![GuiInputEvent::PointerMoved([600., 500.])];
        let batches = probe.frame(moved).draws.batches;
        batches
            .iter()
            .map(|batch| batch.vertices.len())
            .sum::<usize>()
    };
    let plain = vertices(None);
    assert!(vertices(Some(GuiSketchConstraint::Horizontal)) > plain);
    assert!(vertices(Some(GuiSketchConstraint::Vertical)) > plain);
}

#[test]
fn each_shell_panel_has_controls_with_their_own_names() {
    for &kind in ShellPanelKind::ALL {
        let spec = crate::declarative::shell_panel_specs::build_shell_panel_spec(kind);
        let controls = spec.sections.iter().flat_map(|section| &section.controls);
        let ids: Vec<_> = controls
            .map(oblikovati_command_core::PanelControlSpec::id)
            .collect();
        let unique: std::collections::BTreeSet<_> = ids.iter().collect();
        assert!(!ids.is_empty() && unique.len() == ids.len(), "{kind:?}");
    }
}

#[test]
fn a_scan_row_shows_its_points_or_that_it_cannot_be_read() {
    let _lease = crate::test_context::acquire();
    let mut probe = part();
    let scan = GuiBrowserScan {
        name: "Cloud1".into(),
        points: 1200,
        visible: true,
        issue: None,
    };
    let lost = GuiBrowserScan {
        name: "Cloud2".into(),
        issue: Some("no content".into()),
        ..scan.clone()
    };
    probe.request.commands.browser.as_mut().unwrap().scans = vec![scan, lost];
    probe.find("Cloud2 (the scan cannot be read)");
    let row = "Cloud1 (1200 points)";
    let hide = GuiBrowserChoice::ScanVisible {
        name: "Cloud1".into(),
        visible: false,
    };
    assert!(asks(&probe.choose(row, "Visibility"), &hide));
    let delete = GuiBrowserChoice::DeleteScan("Cloud1".into());
    assert!(asks(&probe.choose(row, "Delete"), &delete));
}

#[test]
fn an_occurrence_ucs_row_emits_occurrence_ucs_choice() {
    let _lease = crate::test_context::acquire();
    let mut probe = assembly();
    let occ = &mut probe.request.commands.browser.as_mut().unwrap().occurrences[0];
    let id = oblikovati_foundation::DatumFeatureId(4);
    occ.ucs.push((id, "UCS1".into()));
    let path = occ.path.clone();
    open_branch(&mut probe, "Bolt:1");
    let actions = probe.press("UCS1", GuiPointerButton::Left);
    let expected = GuiBrowserChoice::OccurrenceUcs { path, id };
    assert!(asks(&actions, &expected));
}
