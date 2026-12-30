// SPDX-License-Identifier: GPL-2.0-only
//! The regions of the main window touch, and the ribbon has its rows in the right order.

use super::layout::{
    self, assert_near, browser, home_tab, place, ribbon_end, status, view_place, window,
};
use crate::{
    a11y::A11yNode,
    steps::{
        drawing::frame_probe::colors_at,
        expect,
        shell::{
            live_controls::{await_control, click, eventually, nodes, still_control},
            workspace_viewport_group::common as shell,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The bar of the application is the first row of the window.
const BAR: i16 = 48;
/// The panel with the most commands on each of the tabs has at least this many neighbors.
const PANELS: usize = 3;
/// Two colors are different for a user from this distance.
const VISIBLE: u32 = 60;

/// The titles of the panels of the tab in front.
fn titles(world: &BddWorld) -> Vec<A11yNode> {
    let mut all = nodes(world);
    all.retain(|it| it.name.ends_with(" panel") && it.bounds.is_some());
    all
}

/// Home and a part have different tabs, but both have Tools.
fn tab_row(world: &BddWorld) -> i16 {
    let [_, y, _, height] = place(&await_control(world, "tab", "Tools"));
    y + height
}

#[given("the ribbon and model browser are visible")]
#[given("the ribbon, model browser, viewport, document tabs and status area are visible")]
#[then("the model browser and viewport occupy the workspace below the ribbon")]
fn regions_are_shown(world: &mut BddWorld) {
    let [ribbon, tree] = [ribbon_end(world), browser(world)[1]];
    assert!(tree >= ribbon, "expected rows below {ribbon}, got {tree}");
    let [tabs, state] = [home_tab(world)[1], status(world)[1]];
    assert!(
        state > tabs,
        "expected the status below {tabs}, got {state}"
    );
}

#[given("the model browser is docked at the left with its default width")]
fn browser_starts_left(world: &mut BddWorld) {
    assert_near("left side", browser(world)[0], window(world)[0]);
}

/// The checks read the places, thus the regions must not move after this.
#[when("the user inspects the workspace layout")]
#[when("the user inspects the workspace proportions")]
#[when("the user inspects the workspace boundaries")]
#[when("the user inspects the bottom workspace rows")]
#[when("the user inspects the ribbon navigation row")]
#[when("the user inspects the spacing between workspace regions and their controls")]
fn wait_for_rest(world: &mut BddWorld) {
    let _ = still_control(world, "tab", "Home");
}

#[then("the application controls occupy the top row")]
#[then("quick access remains in the top application bar alongside document context")]
fn bar_is_first(world: &mut BddWorld) {
    let top = window(world)[1];
    // Home has a second New, below the bar.
    for name in ["New", "Undo"] {
        let _ = await_control(world, "button", name);
        let named = nodes(world).into_iter().filter(|it| it.name == name);
        let rows: Vec<_> = named.filter_map(|it| it.bounds).map(|it| it[1]).collect();
        let is_in_bar = rows.iter().any(|y| (top..top + BAR).contains(y));
        assert!(is_in_bar, "{name}: expected it in the bar, got {rows:?}");
    }
    assert!(
        tab_row(world) > top + BAR / 2,
        "expected the tabs below the bar"
    );
}

#[given("the quick access toolbar is configured to appear above the ribbon")]
fn quick_access_is_above(world: &mut BddWorld) {
    bar_is_first(world);
}

#[given("the 3D Model ribbon is expanded at the top")]
#[given("the ribbon is docked at the top in its expanded Normal appearance")]
fn ribbon_is_open(world: &mut BddWorld) {
    click(world, "tab", "3D Model");
    panels_are_below_tabs(world);
}

#[then("the active ribbon tab displays grouped commands below the tab row")]
#[then("the View command panels occupy a separate row beneath the tabs")]
#[then("the ribbon shows tabs and grouped commands above the workspace")]
fn panels_are_below_tabs(world: &mut BddWorld) {
    eventually("panels of the tab", || {
        let row = tab_row(world);
        let panels = titles(world);
        let is_right = panels.len() >= PANELS && panels.iter().all(|it| place(it)[1] >= row);
        let message = || format!("expected panels below {row}, got {panels:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

#[then("the ribbon displays Visibility, Appearance and Windows panels")]
fn view_tab_has_panels(world: &mut BddWorld) {
    for name in ["Visibility panel", "Appearance panel", "Windows panel"] {
        let shown = || nodes(world).into_iter().find(|it| it.name == name);
        let _ = eventually("panel of the View tab", || {
            shown().ok_or_else(|| format!("expected {name:?}, got {:?}", titles(world)))
        });
    }
}

#[then("the ribbon displays view, appearance, window and navigation controls")]
fn view_tab_has_controls(world: &mut BddWorld) {
    for name in ["Appearance panel", "Windows panel", "Navigate panel"] {
        let all = titles(world);
        let is_there = all.iter().any(|it| it.name == name);
        assert!(is_there, "expected {name:?}, got {all:?}");
    }
}

#[then("each visible panel title sits below its commands")]
fn titles_are_last(world: &mut BddWorld) {
    let all = nodes(world);
    for title in titles(world) {
        let [x, y, width, _] = place(&title);
        let is_below = |it: &&A11yNode| {
            it.role.contains("button")
                && it.bounds.is_some_and(|[left, top, ..]| {
                    (x..x + width).contains(&left) && top > y && top < ribbon_end(world)
                })
        };
        let below = all.iter().find(is_below);
        assert!(
            below.is_none(),
            "{title:?}: expected no command below, got {below:?}"
        );
    }
}

#[then("File appears at the leading edge of the ribbon tab row beneath that bar")]
#[then("the ribbon tabs share that row with File")]
fn file_is_first(world: &mut BddWorld) {
    let all = nodes(world);
    let file = place(
        all.iter()
            .find(|it| it.name == "File")
            .expect("the File button"),
    );
    let tab = place(&await_control(world, "tab", "3D Model"));
    assert_near("left side of File", file[0], window(world)[0]);
    assert!(
        file[0] < tab[0],
        "expected File before {tab:?}, got {file:?}"
    );
    assert_near("row of File", file[1] + file[3] / 2, tab[1] + tab[3] / 2);
}

#[then("the selected View tab is visually distinct from the other tabs")]
fn chosen_tab_differs(world: &mut BddWorld) {
    let [view, other] = ["View", "Inspect"].map(|it| place(&await_control(world, "tab", it)));
    let plain = colors_at(world, other);
    let chosen = colors_at(world, view);
    let is_new = |color: &&[u8; 3]| plain.iter().all(|it| distance(it, color) > VISIBLE);
    assert!(
        chosen.iter().any(|it| is_new(&it)),
        "expected a color that the other tabs do not have, got {chosen:?}"
    );
}

fn distance(left: &[u8; 3], right: &[u8; 3]) -> u32 {
    let steps = left
        .iter()
        .zip(right)
        .map(|(a, b)| u32::from(a.abs_diff(*b)));
    steps.sum()
}

#[then("the active part remains displayed")]
fn part_is_shown(world: &mut BddWorld) {
    expect::active_document(world, "part");
    expect::solid_visible(world);
}

#[then("the viewport displays the part to the right of the browser")]
fn view_is_right_of_browser(world: &mut BddWorld) {
    let [x, _, width, _] = browser(world);
    assert!(
        view_place(world)[0] >= x + width,
        "expected the view after the browser"
    );
    part_is_shown(world);
}

#[then("the document tab strip appears below the model browser and viewport")]
fn tabs_are_below_view(world: &mut BddWorld) {
    let [_, y, _, height] = view_place(world);
    assert!(height > 0, "expected a view above the tabs");
    assert_near("row of the tabs", home_tab(world)[1], y + height);
}

#[then("the model browser begins at the left content edge directly below the ribbon")]
fn browser_is_at_corner(world: &mut BddWorld) {
    // The tab stands after the menu of the dock, but the row of the document starts at the side.
    let [x, ..] = browser(world);
    let [_, y, ..] = place(&await_control(world, "tab", "Model"));
    assert_near("left side of the browser", x, window(world)[0]);
    assert_near("top of the browser", y, ribbon_end(world));
}

#[then("the viewport fills the remaining content width")]
fn view_reaches_edge(world: &mut BddWorld) {
    let [x, _, width, _] = view_place(world);
    let [left, _, full, _] = window(world);
    assert_near("right side of the view", x + width, left + full);
}

#[then("the ribbon, browser, viewport and status area use aligned outer edges")]
#[then("the browser, viewport, document tabs and status area align to their shared edges")]
fn edges_are_aligned(world: &mut BddWorld) {
    let [left, _, full, _] = window(world);
    let ribbon = place(&await_control(world, "tool bar", "Ribbon"));
    for (what, [x, _, width, _]) in [("ribbon", ribbon), ("status area", status(world))] {
        assert_near(what, x, left);
        assert_near(what, width, full);
    }
    assert_near("browser", browser(world)[0], left);
    view_reaches_edge(world);
}

/// The tree has no row there, thus only the color of the panel tells where it ends.
#[then("the browser extends to the status area above the bottom row")]
fn browser_reaches_status(world: &mut BddWorld) {
    let [x, y, width, height] = browser(world);
    let end = status(world)[1];
    let beside = [x + width - 40, y, 20, height];
    let last = [x + width - 40, end - height - 6, 20, height];
    let (above, below) = (colors_at(world, beside), colors_at(world, last));
    assert!(
        below.iter().any(|it| above.contains(it)),
        "expected the browser down to {end}, got {below:?} and not {above:?}"
    );
}

#[then("adjacent workspace regions share their intended borders without stray gutters")]
fn regions_touch(world: &mut BddWorld) {
    shell::assert_regions_share_vertical_borders(world);
}

#[then("controls within each region use a consistent inset from that region's border")]
fn controls_are_inside(world: &mut BddWorld) {
    shell::assert_controls_contained_within_regions(world);
}

/// A group that does not have its commands open is one button, thus its sides are known.
#[then("the ribbon command groups use even spacing between neighboring groups")]
fn groups_have_even_gaps(world: &mut BddWorld) {
    let mut groups = titles(world);
    groups.retain(|it| it.role.contains("button"));
    let mut places: Vec<_> = groups.iter().map(place).collect();
    places.sort_by_key(|it| it[0]);
    let gap = |it: &[layout::Place]| it[1][0] - it[0][0] - it[0][2];
    let gaps: Vec<i16> = places.windows(2).map(gap).collect();
    let widest = gaps.iter().max().expect("two groups or more");
    let is_even = gaps.iter().all(|it| *it > 0 && widest - it <= 2);
    assert!(is_even, "groups: expected even spaces, got {gaps:?}");
}

#[then("no region has an unexplained extra margin or padding")]
fn window_has_no_margin(world: &mut BddWorld) {
    shell::assert_no_extra_shell_outer_margin(world);
}
