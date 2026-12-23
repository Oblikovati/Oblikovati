// SPDX-License-Identifier: GPL-2.0-only
//! The windows, the task panels, and the dialogs around the controls.

use super::panel_window::{PanelWindow, control, window_specs};
use crate::DeclarativeGuiEvent;
use oblikovati_api::{types::*, wire::*};
use oblikovati_command_core::{AddInModalAction, AddInPanelEvent, AddInPanelSpecs};
use std::boxed::Box;

fn answer(event: AddInPanelEvent) -> Vec<DeclarativeGuiEvent> {
    vec![DeclarativeGuiEvent::AddInPanel(event)]
}

fn docked(dock: DockingState) -> AddInPanelSpecs {
    let mut specs = window_specs(vec![control(PANEL_LABEL, "", "Content")]);
    specs.windows[0].dock = dock;
    specs
}

#[test]
fn a_window_gets_its_first_place_at_the_declared_side() {
    let mut window = PanelWindow::new(docked(DOCK_RIGHT));
    let right = window.widget("Acme").bounds;
    assert!(right[0] > 700. && right[2] > 1200., "{right:?}");
    // The person can move the window, thus a later side has no effect.
    window.show(docked(DOCK_BOTTOM));
    assert_eq!(window.widget("Acme").bounds, right);
}

#[test]
fn the_bottom_and_the_left_are_places_of_a_window() {
    let mut window = PanelWindow::new(docked(DOCK_BOTTOM));
    let bottom = window.widget("Acme").bounds;
    assert!(bottom[1] > 450. && bottom[3] > 800., "{bottom:?}");
    drop(window);
    let mut window = PanelWindow::new(docked(DOCK_LEFT));
    let left = window.widget("Acme").bounds;
    assert!(left[0] < 60. && left[2] < 640., "{left:?}");
}

#[test]
fn a_window_that_the_addin_removes_is_gone() {
    let mut window = PanelWindow::new(docked(DOCK_FLOATING));
    assert!(window.has("Content"));
    window.show(AddInPanelSpecs::default());
    assert!(!window.has("Content"));
}

#[test]
fn a_window_has_breadcrumbs_header_buttons_and_a_footer() {
    let mut specs = docked(DOCK_FLOATING);
    let shown = &mut specs.windows[0];
    shown.breadcrumbs = Some(vec![BreadcrumbItem {
        id: "root".into(),
        label: "Study".into(),
    }]);
    shown.header_command_i_ds = Some(vec!["Acme.Refresh".into()]);
    shown.footer = Some(Box::new(PanelFooterSpec {
        primary_label: "Solve".into(),
        primary_command_id: "Acme.Solve".into(),
        help_context_id: "acme".into(),
        ..Default::default()
    }));
    let mut window = PanelWindow::new(specs);
    let run = |id: &str| vec![DeclarativeGuiEvent::ExecuteCommand(id.into())];
    let breadcrumb = "root".into();
    let clicked = AddInPanelEvent::BreadcrumbClicked {
        window: "win".into(),
        breadcrumb,
    };
    assert_eq!(window.click("Study"), answer(clicked));
    assert_eq!(window.click("Acme.Refresh"), run("Acme.Refresh"));
    assert_eq!(window.click("Solve"), run("Acme.Solve"));
    let context = "acme".into();
    assert_eq!(
        window.click("?"),
        answer(AddInPanelEvent::HelpRequested { context })
    );
}

fn task(ok_disabled: bool) -> AddInPanelSpecs {
    AddInPanelSpecs {
        task_panels: vec![TaskPanelSpec {
            id: "task".into(),
            title: "Bolt".into(),
            controls: Some(vec![control(PANEL_LABEL, "", "Select a hole")]),
            apply_new_label: "Next bolt".into(),
            ok_disabled,
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn a_task_panel_answers_with_ok_apply_and_cancel() {
    let mut window = PanelWindow::new(task(false));
    assert!(window.has("Select a hole"));
    let panel = || "task".to_owned();
    let closed = |accepted| AddInPanelEvent::TaskPanelClosed {
        panel: panel(),
        accepted,
    };
    assert_eq!(window.click("OK"), answer(closed(true)));
    assert_eq!(window.click("Cancel"), answer(closed(false)));
    let applied = AddInPanelEvent::TaskPanelApplied { panel: panel() };
    assert_eq!(window.click("Next bolt"), answer(applied));
    window.show(task(true));
    assert_eq!(window.click("OK"), []);
}

fn dialog(navigation: ModalNavigationKind, active: &str) -> AddInPanelSpecs {
    let page = |id: &str, text: &str| ModalPageSpec {
        id: id.into(),
        title: format!("Page {id}"),
        controls: Some(vec![control(PANEL_LABEL, "", text)]),
        ..Default::default()
    };
    AddInPanelSpecs {
        modals: vec![ModalDialogSpec {
            id: "dlg".into(),
            title: "Setup".into(),
            navigation,
            active_page_id: active.into(),
            pages: Some(vec![page("one", "First"), page("two", "Second")]),
            apply_label: "Apply".into(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn went_to(page: &str) -> Vec<DeclarativeGuiEvent> {
    answer(AddInPanelEvent::ModalAction {
        dialog: "dlg".into(),
        action: AddInModalAction::PageChanged,
        page: page.into(),
    })
}

fn closed(accepted: bool) -> Vec<DeclarativeGuiEvent> {
    let dialog = "dlg".into();
    answer(AddInPanelEvent::ModalClosed { dialog, accepted })
}

#[test]
fn a_dialog_with_pages_shows_the_active_one() {
    for navigation in [MODAL_NAV_TABS, MODAL_NAV_SIDEBAR] {
        let mut window = PanelWindow::new(dialog(navigation, "one"));
        assert!(window.has("First") && !window.has("Second"));
        assert_eq!(window.click("Page two"), went_to("two"));
        assert_eq!(window.click("OK"), closed(true));
        assert_eq!(window.click("Cancel"), closed(false));
    }
}

#[test]
fn a_wizard_ends_only_on_its_last_page() {
    let mut window = PanelWindow::new(dialog(MODAL_NAV_WIZARD, "one"));
    assert!(window.has("Step 1 of 2: Page one") && !window.has("OK"));
    assert_eq!(window.click("Next"), went_to("two"));
    window.show(dialog(MODAL_NAV_WIZARD, "two"));
    assert_eq!(window.click("Back"), went_to("one"));
    assert_eq!(window.click("OK"), closed(true));
}

#[test]
fn a_dialog_that_the_addin_closes_gives_the_window_back() {
    let mut specs = docked(DOCK_FLOATING);
    specs.windows[0].controls = Some(vec![control(PANEL_CHECK_BOX, "on", "Fine")]);
    let mut both = specs.clone();
    both.modals = dialog(MODAL_NAV_TABS, "one").modals;
    let mut window = PanelWindow::new(both);
    assert_eq!(
        window.click("Fine"),
        [],
        "a dialog blocks the window below it"
    );
    window.show(specs);
    assert!(!window.has("First"));
    assert_eq!(window.click("Fine").len(), 1);
}
