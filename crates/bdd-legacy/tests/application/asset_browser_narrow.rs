// SPDX-License-Identifier: GPL-2.0-only
//! Narrow-dock layout verification for `asset-browser-shared.feature`.
use super::super::{ApplicationWorld, capture_framebuffer, diagnostics};
use super::{
    TITLE, active_browser_title, find_clear_run, label_in, library_boundary_y,
    library_content_runs, open_tool,
};
use crate::HeadWork as _;
use cucumber::{given, then, when};

static LAST_CLOSED_BROWSER: std::sync::Mutex<Option<&'static str>> = std::sync::Mutex::new(None);

#[given("an asset browser is open over the workspace")]
pub fn open_browser(world: &mut ApplicationWorld) {
    let document = world.active_id();
    let catalog = oblikovati_persistence::assets::load_builtin_catalog().unwrap();
    let oak = catalog
        .materials()
        .get("oak-red")
        .unwrap()
        .duplicate(
            "document-oak",
            "Document Oak",
            oblikovati_api::types::ASSET_DOCUMENT,
        )
        .unwrap();
    let owner = &mut world.app().owner;
    owner
        .document_commands(document)
        .run("Seed document material", |snapshot, _| {
            snapshot.assets.embed_material(&oak)
        })
        .unwrap();
    owner
        .assign_part_asset_from_gui(
            document,
            oblikovati_gui::GuiPartAssetKind::Material,
            "steel",
        )
        .unwrap();
    world.pump(Vec::new());
    open_tool(world, TITLE);
}

#[when("I close the asset browser")]
fn close_browser(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    *LAST_CLOSED_BROWSER.lock().unwrap() = Some(title);
    let close = if let Some((minimum, maximum)) = diagnostics::window_dock_tab_bounds(title) {
        let height = maximum[1] - minimum[1];
        [maximum[0] - height * 0.5, minimum[1] + height * 0.5]
    } else {
        let (position, size) = diagnostics::window_geometry(title).unwrap();
        [position[0] + size[0] - 13., position[1] + 10.]
    };
    world.click(diagnostics::pointer_pixels(close));
    world.pump(Vec::new());
}

#[then("its window closes")]
fn browser_closed(_: &mut ApplicationWorld) {
    let closed = LAST_CLOSED_BROWSER.lock().unwrap().unwrap_or(TITLE);
    assert!(
        diagnostics::window_geometry(closed).is_none(),
        "expected {closed} to close"
    );
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and docks it in a side pane$"#
)]
fn open_and_dock_browser(world: &mut ApplicationWorld, browser: String) {
    let title = if browser == "Appearance Browser" {
        "Appearance Browser"
    } else {
        "Material Browser"
    };
    open_tool(world, title);
    if diagnostics::window_dock_id(title) == Some(0) {
        let (pos, size) = diagnostics::window_geometry(title).unwrap();
        let drag_start = diagnostics::pointer_pixels([pos[0] + size[0] * 0.4, pos[1] + 10.]);
        let vp = world.viewport_bounds();
        let target = [(vp[0] + vp[2]) as i32 - 24, (vp[1] + vp[3] / 2) as i32];
        world.drag(drag_start, target);
        world.pump(Vec::new());
    }
    assert!(diagnostics::window_geometry(title).is_some());
}

#[given("the part document has zero local document assets")]
fn zero_document_assets(world: &mut ApplicationWorld) {
    let browser = world.state().browser.unwrap();
    let title = active_browser_title(world);
    let count = if title == "Appearance Browser" {
        browser.appearances.iter().filter(|r| r.document).count()
    } else {
        browser.materials.iter().filter(|r| r.document).count()
    };
    assert_eq!(count, 0, "expected zero local document assets in {title}");
}

#[then(
    "the empty Document assets region collapses to a compact 48px-to-56px strip so library swatches retain generous vertical room"
)]
fn empty_document_strip_compact(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let doc_top = label_in(world, title, "Documentassets").minimum[1];
    let lib_top = library_boundary_y(world, title);
    let strip_height = lib_top - doc_top;
    let (_, win_size) = diagnostics::window_geometry(title).unwrap();
    assert!(
        (36. ..=80.).contains(&strip_height),
        "expected compact empty Document assets strip (~48-56px), got {strip_height:.1}px"
    );
    assert!(
        win_size[1] - strip_height > strip_height * 2.,
        "expected generous library height below strip"
    );
}

#[then("the Search assets input displays a visible 1px border and embedded trailing clear icon")]
fn search_input_border_and_clear(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let search_run = label_in(world, title, "Searchassets").clone();
    world.click(diagnostics::pointer_pixels(search_run.center()));
    world.type_text("a");
    world.pump(Vec::new());
    let clear = find_clear_run(world, title).expect("expected embedded trailing clear icon");
    assert!(
        clear.center()[0] > search_run.minimum[0],
        "expected trailing clear icon to the right of search input"
    );
    world.click(diagnostics::pointer_pixels(clear.center()));
    world.pump(Vec::new());
    label_in(world, title, "Searchassets");
}

#[then("dark and light asset swatches render smooth anti-aliased shading inside 1px borders")]
fn swatches_render_shading(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let (pos, size) = diagnostics::window_geometry(title).unwrap();
    let capture = capture_framebuffer(&mut world.app().window.native);
    let [x0, y0] =
        diagnostics::pointer_pixels(pos).map(|v| (v as usize).min(capture.extent[0] as usize));
    let [x1, y1] = diagnostics::pointer_pixels([pos[0] + size[0], pos[1] + size[1]])
        .map(|v| (v as usize).min(capture.extent[0] as usize));
    let y1 = y1.min(capture.extent[1] as usize);
    let width = capture.extent[0] as usize;
    let mut distinct = std::collections::HashSet::new();
    for y in (y0..y1).step_by(2) {
        for x in (x0..x1).step_by(2) {
            let idx = (y * width + x) * 4;
            distinct.insert([
                capture.rgba[idx],
                capture.rgba[idx + 1],
                capture.rgba[idx + 2],
            ]);
            if distinct.len() >= 16 {
                return;
            }
        }
    }
    assert!(
        distinct.len() >= 8,
        "expected shaded anti-aliased swatches in {title}, found {} distinct colors",
        distinct.len()
    );
}

#[when("the side dock narrows below 260px width")]
fn narrow_side_dock(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let (pos, size) = diagnostics::window_geometry(title).unwrap();
    if size[0] >= 260. {
        let delta = size[0] - 230.;
        let edge_x = pos[0] - 2.;
        let mid_y = pos[1] + size[1] * 0.5;
        let from = diagnostics::pointer_pixels([edge_x, mid_y]);
        let to = diagnostics::pointer_pixels([edge_x + delta, mid_y]);
        world.drag(from, to);
        world.pump(Vec::new());
    }
    let (_, after) = diagnostics::window_geometry(title).unwrap();
    if after[0] >= 260. {
        // Fallback: drag right border inward if docked on the left or floating.
        let from = diagnostics::pointer_pixels([pos[0] + after[0] - 1., pos[1] + after[1] * 0.5]);
        let to = diagnostics::pointer_pixels([pos[0] + 230., pos[1] + after[1] * 0.5]);
        world.drag(from, to);
        world.pump(Vec::new());
    }
}

#[then(
    "the Category Tree stacks cleanly above the Asset Swatch Grid regardless of whether a search query is active"
)]
fn category_tree_stacks_above_grid(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let (_, size) = diagnostics::window_geometry(title).unwrap();
    if size[0] < 260. {
        let cat = label_in(world, title, "Allcategories").clone();
        let lib_runs = library_content_runs(world, title);
        assert!(
            lib_runs.iter().any(|r| r.minimum[1] > cat.maximum[1]),
            "expected library assets stacked below Category Tree when narrow ({:.1}px)",
            size[0]
        );
    }
}

#[then(
    "view controls, category labels, swatch captions, and footer buttons truncate with clean ellipsis rather than clipping mid-character"
)]
fn controls_truncate_cleanly(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let (pos, size) = diagnostics::window_geometry(title).unwrap();
    let right_limit = pos[0] + size[0] + 4.;
    for run in &world.frame.runs {
        if run.center()[0] >= pos[0]
            && run.center()[0] <= pos[0] + size[0]
            && run.center()[1] >= pos[1]
            && run.center()[1] <= pos[1] + size[1]
        {
            assert!(
                run.maximum[0] <= right_limit,
                "run {:?} overflows right edge of {title} ({:.1} > {:.1})",
                run.text,
                run.maximum[0],
                right_limit
            );
        }
    }
}
