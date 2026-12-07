// SPDX-License-Identifier: GPL-2.0-only
//! Disposable `.opd` fixture opening and precondition bindings for `features/sketch/text`.
use super::*;
use cucumber::given;

fn open_disposable_text_fixture(
    world: &mut ApplicationWorld,
    relative: &str,
    sketch_name: Option<&str>,
) {
    let source = crate::native::gui_loop_tests::application_bdd::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open fixture {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("opened text fixture session");
        let sketches = session.snapshot().sketches.sketches().to_vec();
        let chosen = match sketch_name {
            Some(name) => sketches
                .iter()
                .find(|s| s.name() == name)
                .unwrap_or_else(|| panic!("expected {name} in {relative}")),
            None => sketches
                .last()
                .unwrap_or_else(|| panic!("expected a sketch in {relative}")),
        };
        chosen.id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin sketch edit in {relative}: {err}"));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
    world.remember_sketch_baseline();
}

#[given(
    regex = r#"^a disposable copy of "(fixtures/cad/[^"]+\.opd)" is open with (its sketch|Sketch1|Sketch2) being edited(?: in (?:RIGHT|FRONT) view)?(?: and Arial available)?$"#
)]
fn open_text_fixture_step(world: &mut ApplicationWorld, relative: String, sketch: String) {
    let target = match sketch.as_str() {
        "its sketch" => None,
        name => Some(name),
    };
    open_disposable_text_fixture(world, &relative, target);
}

#[given("the MCAD Software is started in a fresh isolated session")]
#[given(
    "a fresh isolated MCAD Software session has No Preset as the new Text default and no preset named f"
)]
#[given(
    "the MCAD Software is started in a fresh isolated session with Tahoma available and set as the initial Text font"
)]
#[given(
    "the MCAD Software is started in a fresh isolated session with No Preset as the new Text default"
)]
fn fresh_isolated_text_session(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[given(
    "the user creates and accepts blue underlined lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
fn text27_seed_two_text_dof(world: &mut ApplicationWorld) {
    world.seed_dimensions_needed(38);
}

// Narrative setup lines whose combined end-state is built by the scenario's
// subsequent `Given` step in the corresponding `text_*.rs` module.
#[given("Arial and Tahoma fonts are available")]
#[given(
    "the user creates and accepts bold italic lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
#[given(
    "the user reopens the ab Text, selects its content, chooses Arial and 6.10 mm, enables underline, selects a blue swatch and sets width to 50"
)]
#[given(
    "the user creates and accepts bold italic underlined blue lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
#[given(
    "the user reopens the ab Text, selects its content and previews centered horizontal and middle vertical alignment, double spacing, numeric numbering and a diameter symbol"
)]
#[given(
    "the user creates and accepts lowercase ab Text near the sketch origin, then reopens its Format Text editor"
)]
#[given(
    "the user reopens the lowercase Text, chooses the diameter symbol from the symbol palette and cancels that edit"
)]
#[given(
    "the user reopens the lowercase Text, selects its content and previews uppercase and strike-through"
)]
#[given("the user creates separate Text linked to the 10 mm d0 model parameter")]
#[given("the user creates blue uppercase AB Text with a diameter symbol and accepts it")]
#[given("the user creates and accepts blue uppercase AB Text with a diameter symbol")]
#[given(
    "the user creates and accepts blue stacked 1/2 Text with Arial, height 6.10 mm and width 50"
)]
#[given("the user creates preset f from lowercase ab in Format Text and uses it to create Text")]
#[given(
    "the user edits the accepted preset-derived Text content to c, accepts it, and reopens its editor"
)]
#[given("the user creates preset g from a blue stacked fraction with width 100")]
#[given("the user creates preset-derived Text, edits its width to 50 and accepts the edit")]
#[given(
    "Sketch2 contains Text linked to the 10 mm d0 model parameter and has 45 dimensions needed"
)]
#[given("the user opens the blue stacked fraction in Format Text")]
#[given(
    "Sketch2 contains two stacked fractions, a and b paragraphs with literal numeric prefixes, Text linked to d0, and Text with filename and two-decimal d0 fields"
)]
fn text_narrative_precondition(_world: &mut ApplicationWorld) {}
