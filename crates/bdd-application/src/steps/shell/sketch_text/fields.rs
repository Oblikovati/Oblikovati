// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the live values that a text shows: parameters and document properties.

use super::{
    canvas,
    content::{self, D0, MODEL_PARAMETERS},
    editor,
    formatting::expect_rows,
};
use crate::{
    steps::{
        expect,
        shell::{
            live_controls::{click_menu_row, eventually, nodes},
            shared::{press_live_combo, tap_live_key, type_live_text},
            verify,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH_TEXT_FIELD_FILE_NAME;

/// The application names the kind without the name of a product.
const STANDARD: &str = "Standard Properties";
const FILENAME: &str = "FILENAME";
/// Zero to eight digits after the point.
const PRECISIONS: [&str; 9] = [
    "0",
    "1.1",
    "2.12",
    "3.123",
    "4.1234",
    "5.12345",
    "6.123456",
    "7.1234567",
    "8.12345678",
];

#[given("the user has created and accepted bold lowercase ab text and started Text again")]
fn bold_ab_and_start(world: &mut BddWorld) {
    content::create(world, 0, "ab", &["Bold"]);
    editor::start(world);
}

#[when("the user focuses the editor and insert the displayed d0 model parameter")]
fn insert_d0(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::insert(world, MODEL_PARAMETERS, D0);
}

/// The text area has exactly the value of the field.
#[then("a shaded 10.000 field appears without digit entry")]
fn field_shows_value(world: &mut BddWorld) {
    editor::expect_content(world, "10.000");
    canvas::expect_picture_change(world, true);
}

#[then("the displayed value remains at Ready with 38 dimensions needed")]
fn value_at_38(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    content::expect_linked(world, "10.000");
    expect::dimensions_needed(world, 38);
}

#[given("the user has created and accepted text containing the inserted d0 parameter")]
#[given("the user creates separate Text linked to the 10 mm d0 model parameter")]
fn create_linked(world: &mut BddWorld) {
    content::create_linked(world, 1);
}

#[given("Text displays the inserted d0 value 10.000")]
fn linked_shows_10(world: &mut BddWorld) {
    content::expect_linked(world, "10.000");
}

/// The value of d0 in the fixtures, as [`D0`] tells it.
fn stored_d0() -> &'static str {
    let (_, value) = D0.split_once(" = ").expect("a name and a value");
    value
}

/// The annotation of the dimension on the canvas shows its value, and its editor has the same one.
#[when("the user opens the dimension identified as d0")]
fn open_dimension(world: &mut BddWorld) {
    canvas::note_picture(world);
    let annotation = eventually("annotation of d0", || {
        let mut nodes = nodes(world).into_iter();
        let found = nodes.find(|node| node.role == "label" && node.name.ends_with(stored_d0()));
        found
            .and_then(|node| node.center())
            .ok_or_else(|| format!("expected the text {}", stored_d0()))
    });
    world
        .double_click_at(annotation)
        .expect("double-click the annotation of d0");
    expect::field_value(world, "Value", stored_d0());
}

#[when("the user enters 1 then 2 and accept")]
fn type_12(world: &mut BddWorld) {
    press_live_combo(world, "Control", "a");
    type_live_text(world, "1");
    type_live_text(world, "2");
    tap_live_key(world, "Return");
}

#[then("its source annotation is 12 and Text displays 12.000")]
fn linked_shows_12(world: &mut BddWorld) {
    content::expect_linked(world, "12.000");
    canvas::expect_picture_change(world, true);
}

#[when("the user undoes the source edit")]
fn undo_source(world: &mut BddWorld) {
    press_live_combo(world, "Control", "z");
}

#[then("the source and Text return to 10 and 10.000 respectively")]
fn linked_shows_10_again(world: &mut BddWorld) {
    content::expect_linked(world, "10.000");
    canvas::expect_picture_change(world, false);
}

#[when("the user opens Type and select Standard iProperties")]
fn choose_standard(world: &mut BddWorld) {
    editor::choose(world, "Type", STANDARD);
}

fn expect_model_source(world: &BddWorld) {
    let name = verify::active_doc(world).name;
    expect::field_value(world, "Source", &name);
}

#[then("Source shows the primary current model and Precision is unavailable")]
fn source_without_precision(world: &mut BddWorld) {
    expect_model_source(world);
    expect::field_enabled(world, "Precision", false);
}

fn insert_file_name(world: &mut BddWorld) {
    canvas::note_picture(world);
    editor::insert(world, STANDARD, FILENAME);
}

#[when("the user selects FILENAME, focus the editor, and click Insert")]
fn insert_filename(world: &mut BddWorld) {
    insert_file_name(world);
}

/// The file name of the open document, as the editor shows it.
fn file_name(world: &BddWorld) -> String {
    let path = world.shell.active_document_path.as_deref();
    let name = path.and_then(|path| path.file_name()?.to_str());
    name.expect("the file of the open document").to_owned()
}

#[then(
    "the editor shows a shaded FILENAME field and the canvas shows the current document filename"
)]
fn filename_is_shown(world: &mut BddWorld) {
    filename_remains(world);
    canvas::expect_picture_change(world, true);
}

#[then("the inserted filename field remains")]
fn filename_remains(world: &mut BddWorld) {
    let name = file_name(world);
    editor::expect_content(world, &name);
}

#[when("the user selects Parameters - Finish")]
fn choose_finish(world: &mut BddWorld) {
    editor::choose(world, "Type", "Parameters - Finish");
}

#[when("the user selects Parameters - User")]
fn choose_user(world: &mut BddWorld) {
    editor::choose(world, "Type", "Parameters - User");
}

#[then("Source is empty and no parameter is available in this fixture")]
fn no_finish_parameter(world: &mut BddWorld) {
    expect::field_enabled(world, "Source", false);
    expect::field_enabled(world, "Parameter", false);
}

#[then("Source is the current model and no user parameter is available in this fixture")]
fn no_user_parameter(world: &mut BddWorld) {
    expect_model_source(world);
    expect::field_enabled(world, "Parameter", false);
}

#[given(
    "Sketch2 contains Text linked to the 10 mm d0 model parameter and has 45 dimensions needed"
)]
fn linked_at_45(world: &mut BddWorld) {
    content::expect_linked(world, "10.000");
    expect::dimensions_needed(world, 45);
}

#[given(
    "the user starts a fresh Text placement and inserts the current document filename property in its editor"
)]
fn open_with_filename(world: &mut BddWorld) {
    editor::open_new(world, 0);
    insert_file_name(world);
    filename_remains(world);
}

#[when("the user selects Parameters - Model and inspect Precision")]
fn open_precision(world: &mut BddWorld) {
    editor::choose(world, "Type", MODEL_PARAMETERS);
    editor::open_list(world, "Precision");
}

#[then("zero through eight decimal examples are offered")]
fn nine_precisions(world: &mut BddWorld) {
    expect_rows(world, &PRECISIONS);
}

#[when("the user chooses the two-decimal example")]
fn choose_two_digits(world: &mut BddWorld) {
    click_menu_row(world, PRECISIONS[2]);
}

#[when("the user focuses the editor, move to its end, press Return, and insert d0")]
fn append_d0(world: &mut BddWorld) {
    content::caret_to_end(world);
    tap_live_key(world, "Return");
    editor::choose(world, "Parameter", D0);
    editor::press(world, "Insert");
}

#[then("the added model field displays 10.00")]
fn two_digits_are_shown(world: &mut BddWorld) {
    let wanted = format!("{}\n10.00", file_name(world));
    editor::expect_content(world, &wanted);
}

/// One text has the file name in its first paragraph, and d0 with two digits in its second one.
fn expect_mixed(world: &BddWorld) {
    canvas::expect_texts(world, "the file name above d0", |texts| {
        texts.iter().any(|text| {
            let fields = text.linked_fields.as_deref().unwrap_or_default();
            let has_name = fields
                .iter()
                .any(|it| it.kind == SKETCH_TEXT_FIELD_FILE_NAME);
            has_name && fields.len() == 2 && text.content.lines().count() == 2
        })
    });
    content::expect_linked(world, "10.00");
}

#[then("the current document filename and 10.00 remain in separate paragraphs at Ready")]
fn mixed_at_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect_mixed(world);
}

#[then("the mixed field resolves to the current document filename and 10.00")]
fn mixed_after_reopen(world: &mut BddWorld) {
    expect_mixed(world);
    let at = canvas::pixel_of_text(world, "with the file name", |text| {
        let mut fields = text.linked_fields.iter().flatten();
        fields.any(|it| it.kind == SKETCH_TEXT_FIELD_FILE_NAME)
    });
    editor::open_at(world, at);
    two_digits_are_shown(world);
    editor::close(world, false);
}

#[then("the status shows 47 dimensions needed")]
fn freedom_is_47(world: &mut BddWorld) {
    expect::dimensions_needed(world, 47);
}
