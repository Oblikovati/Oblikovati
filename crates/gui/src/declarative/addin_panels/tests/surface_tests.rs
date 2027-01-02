// SPDX-License-Identifier: GPL-2.0-only
//! The mini-toolbars, the panes, and the layout of the add-ins (#4423).

use super::panel_window::{PanelWindow, window_specs};
use crate::DeclarativeGuiEvent;
use oblikovati_api::{types::*, wire::*};
use oblikovati_command_core::{AddInPanelEvent, AddInPanelSpecs};
use std::boxed::Box;

fn did(event: AddInPanelEvent) -> Vec<DeclarativeGuiEvent> {
    vec![DeclarativeGuiEvent::AddInPanel(event)]
}

fn toolbar(controls: Vec<MiniToolbarControlSpec>) -> MiniToolbarSpec {
    MiniToolbarSpec {
        id: "mt".into(),
        visible: true,
        heads_up_text: "Offset".into(),
        show_ok: true,
        controls: Some(controls),
        ..Default::default()
    }
}

fn shown(toolbar: MiniToolbarSpec) -> AddInPanelSpecs {
    AddInPanelSpecs {
        mini_toolbars: vec![toolbar],
        ..Default::default()
    }
}

fn control(kind: MiniToolbarControlKind, id: &str, label: &str) -> MiniToolbarControlSpec {
    MiniToolbarControlSpec {
        kind,
        id: id.into(),
        label: label.into(),
        ..Default::default()
    }
}

fn changed(control: &str, value: &str) -> Vec<DeclarativeGuiEvent> {
    did(AddInPanelEvent::MiniToolbarChanged {
        toolbar: "mt".into(),
        control: control.into(),
        value: value.into(),
    })
}

#[test]
fn a_toolbar_sends_its_values_and_its_end() {
    let mut window = PanelWindow::new(shown(toolbar(vec![
        control(MINI_TOOLBAR_BUTTON, "flip", "Flip"),
        control(MINI_TOOLBAR_CHECKBOX, "both", "Both sides"),
        control(MINI_TOOLBAR_VALUE_EDITOR, "size", "Size"),
        control(MINI_TOOLBAR_TEXT_EDITOR, "note", "Note"),
    ])));
    assert!(window.has("Offset"));
    assert_eq!(window.click("Flip"), changed("flip", ""));
    assert_eq!(window.click("Both sides"), changed("both", "true"));
    window.click("Size");
    assert_eq!(window.type_text("5"), changed("size", "5"));
    window.click("Note");
    assert_eq!(window.type_text("a"), changed("note", "a"));
    let ended = did(AddInPanelEvent::MiniToolbarCommitted {
        toolbar: "mt".into(),
        gesture: "ok",
    });
    assert_eq!(window.click("OK"), ended);
}

#[test]
fn a_toolbar_follows_its_point_and_hides_without_a_pixel() {
    let mut spec = toolbar(Vec::new());
    spec.anchor = Some(Box::default());
    let mut window = PanelWindow::new(shown(spec));
    assert!(!window.has("Offset"));
    let pixels = [("mt".to_owned(), [700, 400])];
    window.engine.set_mini_toolbar_pixels(pixels.into());
    window.frame(&[]);
    let place = window.widget("Offset").bounds;
    assert!((700.0..730.).contains(&place[0]), "{place:?}");
    assert!((400.0..430.).contains(&place[1]), "{place:?}");
}

fn pane() -> BrowserPaneSpec {
    let item = |id: &str, disabled| BrowserMenuItem {
        id: id.into(),
        label: id.into(),
        disabled,
    };
    let child = BrowserNodeSpec {
        id: "op".into(),
        label: "Pocket".into(),
        badge_text: "3".into(),
        status: BrowserNodeStatus("error".into()),
        icon_svg: "<svg xmlns='http://www.w3.org/2000/svg' width='8' height='8'>\
                   <rect width='8' height='8' fill='red'/></svg>"
            .into(),
        menu: Some(vec![item("Simulate", false), item("Post", true)]),
        ..Default::default()
    };
    let hidden = BrowserNodeSpec {
        id: "no".into(),
        label: "Hidden".into(),
        visible: Some(Box::new(false)),
        ..Default::default()
    };
    let root = BrowserNodeSpec {
        id: "root".into(),
        label: "Setup".into(),
        expanded: true,
        children: Some(vec![child, hidden]),
        ..Default::default()
    };
    BrowserPaneSpec {
        id: "cam".into(),
        title: "CAM".into(),
        nodes: Some(vec![root]),
    }
}

fn used(gesture: &'static str, menu_item: &str) -> Vec<DeclarativeGuiEvent> {
    did(AddInPanelEvent::BrowserNodeUsed {
        pane: "cam".into(),
        node: "op".into(),
        gesture,
        menu_item: menu_item.into(),
    })
}

#[test]
fn a_pane_shows_its_tree_and_sends_the_gestures() {
    let mut window = PanelWindow::new(AddInPanelSpecs {
        browser_panes: vec![pane()],
        ..Default::default()
    });
    assert!(window.widget("Setup").bounds[0] < 400.);
    assert!(!window.has("Hidden"));
    assert_eq!(window.click("Pocket [3]"), used("select", ""));
    assert_eq!(window.right_click("Pocket [3]"), Vec::new());
    assert!(!window.widget("Post").enabled);
    assert_eq!(window.click("Simulate"), used("menu", "Simulate"));
}

#[test]
fn a_browser_pane_never_overlaps_the_ribbon_and_stays_in_view() {
    // Undocked fallback (no Model browser): pane opens inside the 3D view below the ribbon.
    let mut window = PanelWindow::new(AddInPanelSpecs {
        browser_panes: vec![pane()],
        ..Default::default()
    });
    let frame = window.frame(&[]);
    let area = frame.document_area.expect("document area");
    let ribbon_bottom = area[1] as f32;
    let status_top = area[3] as f32;
    assert!(ribbon_bottom > 0., "expected ribbon above document area");
    let dialog = window.widget("CAM");
    assert!(
        dialog.bounds[1] >= ribbon_bottom,
        "pane top {} must not overlap ribbon_bottom {ribbon_bottom}",
        dialog.bounds[1]
    );
    assert!(
        dialog.bounds[3] <= status_top + 1.,
        "pane bottom {} must stay above status_top {status_top}",
        dialog.bounds[3]
    );
    drop(window);

    // Floating add-in window also opens below the ribbon, never at (60, 60) over the ribbon.
    let mut floating = PanelWindow::new(window_specs(Vec::new()));
    let float_area = floating.frame(&[]).document_area.expect("document area");
    let float_dialog = floating.widget("Acme");
    assert!(
        float_dialog.bounds[1] >= float_area[1] as f32,
        "floating window top {} must not overlap ribbon_bottom {}",
        float_dialog.bounds[1],
        float_area[1]
    );
    drop(floating);

    // With an active Part document and Model browser: pane docks into the browser dock or view below the ribbon.
    let mut docked = PanelWindow::new(AddInPanelSpecs::default());
    docked.commands.document = Some(1);
    docked.commands.authoring = crate::GuiAuthoringContext::Part;
    docked.commands.browser = Some(crate::GuiModelBrowser {
        name: "Part".into(),
        ..Default::default()
    });
    for _ in 0..3 {
        docked.frame(&[]);
    }
    docked.show(AddInPanelSpecs {
        browser_panes: vec![pane()],
        ..Default::default()
    });
    let docked_frame = docked.frame(&[]);
    let docked_area = docked_frame.document_area.expect("docked document area");
    let docked_ribbon_bottom = docked_area[1] as f32;
    if docked.has_dialog("CAM") {
        let docked_dialog = docked.widget("CAM");
        assert!(
            docked_dialog.bounds[1] >= docked_ribbon_bottom,
            "docked pane top {} must not overlap ribbon_bottom {docked_ribbon_bottom}",
            docked_dialog.bounds[1]
        );
        assert!(
            docked_dialog.bounds[3] <= 900. - 23.,
            "docked pane bottom {} must stay above status bar",
            docked_dialog.bounds[3]
        );
    } else {
        // Tabbed behind the active Model browser in the same dock node below the ribbon.
        assert!(
            docked.has("Part"),
            "expected Model browser to hold the dock"
        );
    }
}

#[test]
fn a_layout_moves_a_window_that_has_a_place() {
    let mut specs = window_specs(Vec::new());
    specs.windows[0].dock = DOCK_LEFT;
    let mut window = PanelWindow::new(specs.clone());
    assert!(window.widget("Acme").bounds[0] < 640.);
    specs.layout.right_window_i_ds = Some(vec!["win".into()]);
    specs.layout.right_width_px = 300;
    window.show(specs.clone());
    let [left, _, right, _] = window.widget("Acme").bounds;
    assert!(
        right > 1200. && (290.0..=310.).contains(&(right - left)),
        "{left} {right}"
    );
    // The host makes a dock that is too large smaller.
    specs.layout.right_width_px = 5000;
    window.show(specs);
    let [left, _, right, _] = window.widget("Acme").bounds;
    assert!(right - left <= 1280. * 0.45, "{left} {right}");
}

#[test]
fn a_layout_brings_the_active_window_to_the_front() {
    let mut specs = window_specs(Vec::new());
    let mut other = specs.windows[0].clone();
    other.id = "other".into();
    other.title = "Results".into();
    specs.windows.push(other);
    specs.layout.right_window_i_ds = Some(vec!["win".into(), "other".into()]);
    specs.layout.right_width_px = 300;
    for (id, front, back) in [("win", "Acme", "Results"), ("other", "Results", "Acme")] {
        specs.layout.right_active_id = id.into();
        let mut window = PanelWindow::new(specs.clone());
        assert!(window.has_dialog(front) && !window.has_dialog(back), "{id}");
    }
}

#[test]
fn the_lines_and_the_name_of_a_gizmo_are_over_the_view() {
    let mut window = PanelWindow::new(AddInPanelSpecs::default());
    let without = window.corners();
    let line = (vec![[600, 400], [700, 400]], [1.; 4], "Depth".to_owned());
    window.commands.gizmo_lines = vec![line.clone()];
    let named = window.corners();
    window.commands.gizmo_lines[0].2.clear();
    let bare = window.corners();
    assert!(without < bare && bare < named, "{without} {bare} {named}");
    window.commands.backed_labels = std::mem::take(&mut window.commands.gizmo_lines);
    window.commands.backed_labels[0].2 = "Depth".into();
    let backed = window.corners();
    assert!(named < backed, "{named} {backed}");
}

#[test]
fn a_context_menu_has_the_rows_for_its_node() {
    let mut window = PanelWindow::new(AddInPanelSpecs::default());
    let sketch = crate::GuiBrowserSketch {
        id: oblikovati_foundation::DocumentSketchId(7),
        name: "Section".into(),
        visible: true,
        consumed_by: None,
        line_style: Default::default(),
        dimensions_shown: true,
        inspection: Ok(SketchInfo::default()),
    };
    let row = |kind: &str, label: &str| {
        let item = ContextMenuItemSpec {
            label: label.into(),
            command_id: format!("run.{label}"),
        };
        (kind.to_owned(), item)
    };
    window.commands.document = Some(1);
    window.commands.authoring = crate::GuiAuthoringContext::Part;
    window.commands.browser = Some(crate::GuiModelBrowser {
        name: "Part".into(),
        sketches: vec![sketch],
        ..Default::default()
    });
    window.commands.addin_menu_rows =
        vec![row("sketch", "Mill"), row("body", "Cut"), row("", "All")];
    for _ in 0..3 {
        window.frame(&[]);
    }
    let section = window
        .widgets()
        .into_iter()
        .find(|one| one.label.starts_with("Section"));
    window.right_click(&section.expect("the row of the sketch").label);
    assert!(window.has("All") && !window.has("Cut"));
    let [left, top, right, bottom] = window.widget("Mill").bounds;
    let middle = [(left + right) / 2., (top + bottom) / 2.];
    window.click_at(middle);
    let ran = crate::GuiShellAction::RunAddInRow("run.Mill".into());
    assert_eq!(window.actions.last(), Some(&ran));
}
