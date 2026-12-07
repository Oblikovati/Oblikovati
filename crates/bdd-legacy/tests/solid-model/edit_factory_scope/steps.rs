// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland desktop BDD bindings for solid-model/edit-factory-scope/edit-factory-scope.feature (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_model::ipart_factory::IpartEditScope;

const RIBBON_WINDOW: &str = "##application-ribbon";
const IPART_WINDOW: &str = "iPart Author";

fn compact(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

fn window_runs(window: &str) -> Vec<super::super::diagnostics::RenderedRun> {
    let Some((position, size)) = super::super::diagnostics::window_geometry(window) else {
        return Vec::new();
    };
    super::super::diagnostics::rendered_frame()
        .runs
        .into_iter()
        .filter(|run| {
            let center = run.center();
            (0..2).all(|axis| {
                center[axis] >= position[axis] && center[axis] <= position[axis] + size[axis]
            })
        })
        .collect()
}

fn ribbon_run(label: &str) -> Option<super::super::diagnostics::RenderedRun> {
    let want = compact(label);
    window_runs(RIBBON_WINDOW)
        .into_iter()
        .find(|run| compact(&run.text) == want)
}

fn click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let want = compact(label);
    let runs = window_runs(window);
    let run = runs
        .iter()
        .find(|run| compact(&run.text) == want)
        .cloned()
        .unwrap_or_else(|| {
            let texts: Vec<_> = runs.iter().map(|r| r.text.as_str()).collect();
            panic!("missing {label:?} in window {window:?}, saw {texts:?}")
        });
    world.click(super::super::diagnostics::pointer_pixels(run.center()));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn popup_runs() -> Vec<super::super::diagnostics::RenderedRun> {
    let ribbon_bounds = super::super::diagnostics::window_geometry(RIBBON_WINDOW);
    let all = super::super::diagnostics::rendered_frame().runs;
    let Some(multiple) = all.iter().find(|run| compact(&run.text) == "EditMultiple") else {
        let _ = ribbon_bounds;
        return Vec::new();
    };
    let popup_list = multiple.list;
    all.into_iter()
        .filter(|run| run.list == popup_list)
        .collect()
}

fn open_scope_dropdown_if_closed(world: &mut ApplicationWorld) {
    if !popup_runs().is_empty() {
        return;
    }
    let label = if ribbon_run("Edit Factory Scope").is_some() {
        "Edit Factory Scope"
    } else {
        "Edit Member Scope"
    };
    click_in_window(world, RIBBON_WINDOW, label);
    assert!(
        !popup_runs().is_empty(),
        "expected scope drop-down popup to open after clicking {label:?}, saw {}",
        world.text()
    );
}

fn select_scope_from_popup(world: &mut ApplicationWorld, label: &str) {
    open_scope_dropdown_if_closed(world);
    let want = compact(label);
    let runs = popup_runs();
    let run = runs
        .iter()
        .find(|run| compact(&run.text) == want)
        .cloned()
        .unwrap_or_else(|| {
            let texts: Vec<_> = runs.iter().map(|r| r.text.as_str()).collect();
            panic!("missing {label:?} in scope drop-down popup, saw {texts:?}")
        });
    let pt = super::super::diagnostics::pointer_pixels(run.center());
    world.desktop_click(pt);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(
    "the user creates an iPart factory with the default Member and Part Number columns and one member"
)]
fn create_default_single_member_ipart_factory(world: &mut ApplicationWorld) {
    click_in_window(world, RIBBON_WINDOW, "Manage");
    click_in_window(world, RIBBON_WINDOW, "Create iPart");
    assert!(
        super::super::diagnostics::window_geometry(IPART_WINDOW).is_some(),
        "expected iPart Author dialog to open, saw {}",
        world.text()
    );
    click_in_window(world, IPART_WINDOW, "OK");
    assert!(
        super::super::diagnostics::window_geometry(IPART_WINDOW).is_none(),
        "expected iPart Author dialog to close after OK"
    );
    let browser = world.state().browser.expect("active part browser");
    let factory = browser.ipart_factory.expect("committed iPart factory");
    assert_eq!(factory.members.len(), 1, "expected one default member");
    assert!(factory.columns.is_empty(), "expected default columns only");
    assert_eq!(
        factory.edit_scope,
        IpartEditScope::Factory,
        "expected initial edit scope to be Edit Factory Scope"
    );
}

#[given("the Manage tab is selected")]
fn select_manage_tab(world: &mut ApplicationWorld) {
    click_in_window(world, RIBBON_WINDOW, "Manage");
}

#[given("the Manage tab is selected and Edit Factory Scope is displayed on the ribbon")]
fn select_manage_tab_with_edit_factory_scope(world: &mut ApplicationWorld) {
    click_in_window(world, RIBBON_WINDOW, "Manage");
    assert!(
        ribbon_run("Edit Factory Scope").is_some(),
        "expected Edit Factory Scope on Manage ribbon, saw {:?}",
        window_runs(RIBBON_WINDOW)
            .into_iter()
            .map(|r| r.text)
            .collect::<Vec<_>>()
    );
}

#[when("the scope drop-down is opened")]
fn open_scope_dropdown(world: &mut ApplicationWorld) {
    open_scope_dropdown_if_closed(world);
}

#[then("Edit Factory Scope and Edit Member Scope are shown")]
fn scope_choices_are_shown(world: &mut ApplicationWorld) {
    let runs = popup_runs();
    for expected in ["Edit Factory Scope", "Edit Member Scope"] {
        let want = compact(expected);
        let run = runs
            .iter()
            .find(|run| compact(&run.text) == want)
            .unwrap_or_else(|| {
                let texts: Vec<_> = runs.iter().map(|r| r.text.as_str()).collect();
                panic!("missing {expected:?} in scope drop-down, saw {texts:?}")
            });
        assert_eq!(
            run.alpha,
            u8::MAX,
            "expected {expected:?} to be enabled in scope drop-down"
        );
    }
    let _ = world;
}

#[then("Edit Multiple is greyed out")]
fn edit_multiple_is_greyed_out(world: &mut ApplicationWorld) {
    let runs = popup_runs();
    let run = runs
        .iter()
        .find(|run| compact(&run.text) == "EditMultiple")
        .unwrap_or_else(|| {
            let texts: Vec<_> = runs.iter().map(|r| r.text.as_str()).collect();
            panic!("missing Edit Multiple in scope drop-down, saw {texts:?}")
        });
    assert!(
        run.alpha < u8::MAX,
        "expected Edit Multiple to be greyed out (alpha < 255), got alpha {}",
        run.alpha
    );
    let _ = world;
}

#[when("Edit Member Scope is selected from the drop-down")]
fn select_edit_member_scope(world: &mut ApplicationWorld) {
    select_scope_from_popup(world, "Edit Member Scope");
}

#[then("the ribbon label displays Edit Member Scope")]
fn ribbon_displays_edit_member_scope(world: &mut ApplicationWorld) {
    assert!(
        popup_runs().is_empty(),
        "expected scope drop-down to close after selection"
    );
    assert!(
        ribbon_run("Edit Member Scope").is_some(),
        "expected ribbon label Edit Member Scope, saw {:?}",
        window_runs(RIBBON_WINDOW)
            .into_iter()
            .map(|r| r.text)
            .collect::<Vec<_>>()
    );
    let browser = world.state().browser.expect("active part browser");
    let factory = browser.ipart_factory.expect("committed iPart factory");
    assert_eq!(factory.edit_scope, IpartEditScope::Member);
}

#[when("Edit Factory Scope is selected from the drop-down")]
fn select_edit_factory_scope(world: &mut ApplicationWorld) {
    select_scope_from_popup(world, "Edit Factory Scope");
}

#[then("the ribbon label displays Edit Factory Scope")]
fn ribbon_displays_edit_factory_scope(world: &mut ApplicationWorld) {
    assert!(
        popup_runs().is_empty(),
        "expected scope drop-down to close after selection"
    );
    assert!(
        ribbon_run("Edit Factory Scope").is_some(),
        "expected ribbon label Edit Factory Scope, saw {:?}",
        window_runs(RIBBON_WINDOW)
            .into_iter()
            .map(|r| r.text)
            .collect::<Vec<_>>()
    );
    let browser = world.state().browser.expect("active part browser");
    let factory = browser.ipart_factory.expect("committed iPart factory");
    assert_eq!(factory.edit_scope, IpartEditScope::Factory);
}
