// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for `features/application/view-visibility/view-visibility.feature`.
use super::super::workspace_layout::browser_feature::{colored_pixels, expect_solid_visible};
use super::super::{ApplicationWorld, capture_framebuffer, diagnostics, scenario_root};
use cucumber::{given, then, when};
use oblikovati_gui::GuiCogPromptMode;
use oblikovati_viewport::{ViewportEvent, ViewportInput};

const FIXTURE: &str = "fixtures/cad/docking-visible-solid-current.opd";
const COG_MODAL: &str = "Update Center of Gravity";
const ZEBRA_MODAL: &str = "Zebra Analysis";

fn click_button(world: &mut ApplicationWorld, label: &str) {
    let at = diagnostics::pointer_pixels(world.run(label).center());
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: at,
        modifiers: Default::default(),
    })]);
    world.click(at);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let at = diagnostics::pointer_pixels(world.run_in_window(window, label).center());
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: at,
        modifiers: Default::default(),
    })]);
    world.click(at);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(
    "a disposable copy of `fixtures/cad/docking-visible-solid-current.opd` is open in a fresh MCAD Software session"
)]
fn open_disposable_part(world: &mut ApplicationWorld) {
    let source = scenario_root().join(FIXTURE);
    let copy = world.scratch_folder().join("view-visibility-part.opd");
    std::fs::copy(&source, &copy)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected readable part: {error}"));
    world.open_fixture(&copy);
    world.pump(Vec::new());
}

#[given("the solid body is visible and the user selects the View ribbon")]
fn solid_visible_and_select_view(world: &mut ApplicationWorld) {
    expect_solid_visible(world);
    click_button(world, "View");
    world.expect_text("Object Visibility");
}

#[then(
    "the Visibility panel offers Object Visibility, Center of Gravity, Analysis, mate glyph visibility, Slice Graphics and section view"
)]
fn visibility_panel_commands_grouped(world: &mut ApplicationWorld) {
    for label in [
        "Object Visibility",
        "Center of Gravity",
        "Analysis",
        "Mate Glyphs",
        "Slice Graphics",
        "Section View",
    ] {
        world.expect_text(label);
    }
    let panel_title = world.run("Visibility").clone();
    let leftmost = world.run("Object Visibility").minimum[0];
    let rightmost = world.run("Section View").maximum[0];
    assert!(
        panel_title.center()[0] >= leftmost && panel_title.center()[0] <= rightmost + 160.,
        "expected Visibility panel title under its commands"
    );
}

#[then("Slice Graphics is disabled in the observed non-sketch-editing part context")]
fn slice_graphics_disabled(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_ne!(state.authoring, oblikovati_gui::GuiAuthoringContext::Sketch);
    assert!(
        !oblikovati_gui::GuiShellAction::ViewVisibility(
            oblikovati_gui::GuiViewVisibilityAction::ToggleSliceGraphics,
        )
        .enabled(&state)
    );
    let before = state.view_visibility.slice_graphics_active;
    click_button(world, "Slice Graphics");
    assert_eq!(world.state().view_visibility.slice_graphics_active, before);
}

#[given("no physical-property update has been requested for this document instance")]
fn no_physical_update_requested(world: &mut ApplicationWorld) {
    let state = world.state();
    let browser = state.browser.expect("expected active part browser");
    assert!(
        browser.bodies.iter().all(|body| body.physical.is_none()),
        "expected no body physical properties yet"
    );
    assert!(!state.view_visibility.cog_up_to_date);
}

#[given("the center-of-gravity update prompt is configured to always show")]
fn cog_prompt_always_show(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().view_visibility.cog_prompt_mode,
        GuiCogPromptMode::AlwaysPrompt
    );
}

#[given("the part center of gravity is out of date")]
fn cog_out_of_date(world: &mut ApplicationWorld) {
    assert!(!world.state().view_visibility.cog_up_to_date);
}

#[when("I activate Center of Gravity")]
#[when("I activate Center of Gravity again")]
fn activate_center_of_gravity(world: &mut ApplicationWorld) {
    click_button(world, "Center of Gravity");
}

#[then("a modal asks whether to update the center of gravity")]
fn cog_modal_shown(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(COG_MODAL).is_some(),
        "expected modal {COG_MODAL:?} to be open"
    );
    let text = world.window_text(COG_MODAL);
    assert!(
        text.contains("centerofgravity"),
        "expected modal prompt text, got {text:?}"
    );
}

#[then("it offers OK and Cancel and a message preference selector")]
fn cog_modal_controls(world: &mut ApplicationWorld) {
    world.run_in_window(COG_MODAL, "OK");
    world.run_in_window(COG_MODAL, "Cancel");
    world.run_in_window(COG_MODAL, "Messagepreference");
    world.run_in_window(COG_MODAL, "Alwaysprompt");
}

#[then("a colored center-of-gravity triad is displayed on the model")]
fn cog_triad_displayed(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(state.view_visibility.cog_visible);
    assert!(state.view_visibility.cog_up_to_date);
    assert!(
        state.view_visibility.cog_triad.is_some(),
        "expected active CoG triad"
    );
    let red = colored_pixels(world, [240, 61, 61]);
    let green = colored_pixels(world, [46, 214, 87]);
    let yellow = colored_pixels(world, [250, 214, 36]);
    assert!(
        red > 0 && green > 0 && yellow > 0,
        "expected colored CoG triad pixels (red={red}, green={green}, yellow={yellow})"
    );
}

#[then("the triad is hidden")]
fn cog_triad_hidden(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(!state.view_visibility.cog_visible);
    assert!(state.view_visibility.cog_triad.is_none());
    let yellow = colored_pixels(world, [250, 214, 36]);
    assert_eq!(yellow, 0, "expected CoG marker pixels to be gone");
}

#[given(
    "the user chooses Zebra on the Inspect ribbon, leaves All selected and accepts the Zebra Analysis dialog"
)]
fn create_zebra_analysis_via_inspect(world: &mut ApplicationWorld) {
    click_button(world, "Inspect");
    world.expect_text("Shading");
    click_button(world, "Shading");
    world.expect_text("Zebra Analysis...");
    click_button(world, "Zebra Analysis...");
    assert!(
        diagnostics::window_geometry(ZEBRA_MODAL).is_some(),
        "expected {ZEBRA_MODAL:?} dialog to open"
    );
    world.run_in_window(ZEBRA_MODAL, "All");
    click_in_window(world, ZEBRA_MODAL, "OK");
    assert!(world.state().view_visibility.analysis_available);
    assert!(world.state().view_visibility.analysis_visible);
}

#[given(
    "the user selects the View ribbon and activates Analysis to turn the new analysis display off"
)]
fn select_view_and_turn_analysis_off(world: &mut ApplicationWorld) {
    click_button(world, "View");
    world.expect_text("Analysis");
    click_button(world, "Analysis");
}

#[given("a zebra analysis is available and its display is off")]
fn zebra_available_and_off(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(state.view_visibility.analysis_available);
    assert!(!state.view_visibility.analysis_visible);
    world.expect_text("Zebra1 (Off)");
    let (black, white) = zebra_band_counts(world);
    world.observed_view = Some([black as i32, white as i32]);
}

#[when("I activate Analysis")]
#[when("I activate Analysis again")]
fn activate_analysis(world: &mut ApplicationWorld) {
    click_button(world, "Analysis");
}

fn is_neutral(px: [u8; 4], max_spread: u8) -> bool {
    let lo = px[0].min(px[1]).min(px[2]);
    let hi = px[0].max(px[1]).max(px[2]);
    hi - lo <= max_spread
}

fn zebra_band_counts(world: &mut ApplicationWorld) -> (usize, usize) {
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    let width = capture.extent[0] as usize;
    let mut black = 0usize;
    let mut white = 0usize;
    for (index, pixel) in capture.rgba.as_chunks::<4>().0.iter().enumerate() {
        let x = (index % width) as f32;
        let y = (index / width) as f32;
        if windows
            .iter()
            .any(|[l, t, r, b]| x >= *l && x < *r && y >= *t && y < *b)
        {
            continue;
        }
        let px = *pixel;
        if px[0] < 24 && px[1] < 24 && px[2] < 24 && is_neutral(px, 6) {
            black += 1;
        } else if px[0] > 165 && px[1] > 165 && px[2] > 165 && is_neutral(px, 12) {
            white += 1;
        }
    }
    (black, white)
}

#[then("the solid displays black and white analysis bands")]
fn solid_displays_zebra_bands(world: &mut ApplicationWorld) {
    assert!(world.state().view_visibility.analysis_visible);
    let [base_black, _] = world.observed_view.unwrap_or([0, 0]);
    let (black, white) = zebra_band_counts(world);
    let added_black = black.saturating_sub(base_black as usize);
    assert!(
        added_black > 500 && white > 500,
        "expected black and white zebra bands on solid (added_black={added_black}, black={black}, white={white})"
    );
}

#[then("the browser marks that analysis On")]
fn browser_marks_analysis_on(world: &mut ApplicationWorld) {
    world.expect_text("Zebra1 (On)");
}

#[then("the bands disappear")]
fn zebra_bands_disappear(world: &mut ApplicationWorld) {
    assert!(!world.state().view_visibility.analysis_visible);
    let [base_black, _] = world.observed_view.unwrap_or([0, 0]);
    let (black, _) = zebra_band_counts(world);
    assert!(
        black.abs_diff(base_black as usize) < 100,
        "expected black zebra bands to disappear (black={black} vs {base_black})"
    );
    expect_solid_visible(world);
}

#[then("the browser marks that analysis Off")]
fn browser_marks_analysis_off(world: &mut ApplicationWorld) {
    world.expect_text("Zebra1 (Off)");
}

#[given("the part has no visible mate glyphs")]
fn no_visible_mate_glyphs(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(state.view_visibility.visible_mate_glyph_count, 0);
}

#[when("I activate mate glyph visibility")]
fn activate_mate_glyph_visibility(world: &mut ApplicationWorld) {
    click_button(world, "Mate Glyphs");
}

#[then("no mate glyph appears in the viewport")]
fn no_mate_glyph_appears(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(state.view_visibility.mate_glyphs_visible);
    assert_eq!(state.view_visibility.visible_mate_glyph_count, 0);
    expect_solid_visible(world);
}
