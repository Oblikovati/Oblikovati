// SPDX-License-Identifier: GPL-2.0-only
//! The Appearance Editor without its window: kinds, fields, limits, textures, previews and saving.

use oblikovati_api::contract::Appearance;
use oblikovati_assets::{AppearanceDraft, AssetCodec, DocumentAssets, SurfaceDefinition};
use oblikovati_command_core::{
    AppearanceEditing, PreviewLight, PreviewScene, SurfaceControl, SurfaceField,
    SurfaceInformation, SurfacePicture, SurfaceSection, SurfaceValue,
};
use oblikovati_foundation::DocumentKind;
use oblikovati_storage::RawDocumentPackage;
use std::sync::Arc;

#[path = "surface_editor/textures.rs"]
mod textures;
use textures::{flat, set, textured};

fn new_draft(kind: &str) -> (DocumentAssets, AppearanceDraft) {
    let mut assets = DocumentAssets::default();
    let id = assets.create_appearance(kind).unwrap();
    let draft = AppearanceDraft::open(&assets, &id).unwrap();
    (assets, draft)
}

fn section(draft: &AppearanceDraft, slot: Option<&str>, title: &str) -> SurfaceSection {
    let mut sections = draft.form(slot).into_iter();
    sections.find(|it| it.title == title).unwrap()
}

fn field(draft: &AppearanceDraft, slot: Option<&str>, id: &str) -> SurfaceField {
    let sections = draft.form(slot);
    let mut fields = sections.into_iter().flat_map(|it| it.fields);
    fields.find(|it| it.id == id).unwrap()
}

fn number(draft: &AppearanceDraft, slot: Option<&str>, id: &str) -> f64 {
    match field(draft, slot, id).control {
        SurfaceControl::Number(it) | SurfaceControl::Preset { number: it, .. } => it.value,
        other => panic!("field {id:?} has {other:?}: expected a number"),
    }
}

fn selected(draft: &AppearanceDraft, id: &str) -> String {
    match field(draft, None, id).control {
        SurfaceControl::Choice { selected, .. } | SurfaceControl::Preset { selected, .. } => {
            selected
        }
        other => panic!("field {id:?} has {other:?}: expected a list"),
    }
}

fn picture(draft: &AppearanceDraft) -> SurfacePicture {
    draft.preview(draft.scene(), PreviewLight::GridLight, 48)
}

fn mean(picture: &SurfacePicture) -> [f64; 3] {
    let count = picture.rgb.len() as f64;
    let part = |index: usize| {
        let parts = picture.rgb.iter().map(|it| f64::from(it[index]));
        parts.sum::<f64>() / count
    };
    [part(0), part(1), part(2)]
}

fn give(draft: &mut AppearanceDraft, id: &str, value: SurfaceValue) -> Option<String> {
    draft.change(None, id, value).unwrap()
}

fn choose(draft: &mut AppearanceDraft, id: &str, option: &str) -> Option<String> {
    give(draft, id, SurfaceValue::Choice(option.into()))
}

#[test]
fn each_kind_opens_without_changes_and_shows_a_body() {
    for kind in SurfaceDefinition::kinds() {
        let (_, draft) = new_draft(kind);
        assert_eq!(draft.information().name, format!("Default {kind}"));
        assert_eq!((draft.family(), draft.is_changed()), (kind, false));
        let first = &draft.form(None)[0];
        assert!(first.is_open && !first.fields.is_empty(), "{kind}");
        let shades: std::collections::BTreeSet<_> = picture(&draft).rgb.iter().copied().collect();
        assert!(shades.len() > 20, "{kind}: {} shades", shades.len());
    }
}

#[test]
fn an_unknown_kind_is_refused_with_its_name() {
    let refused = DocumentAssets::default().create_appearance("Cheese");
    let cause = refused.unwrap_err();
    assert!(
        cause.contains("\"Cheese\"") && cause.contains("Ceramic"),
        "{cause}"
    );
}

#[test]
fn a_number_stays_inside_its_limits() {
    let (_, mut draft) = new_draft("Generic");
    for (typed, kept) in [(150.0, 100.0), (-20.0, 0.0), (17.0, 17.0)] {
        give(&mut draft, "glossiness", SurfaceValue::Number(typed));
        assert_eq!(number(&draft, None, "glossiness"), kept);
    }
    assert!(
        draft
            .change(None, "glossiness", SurfaceValue::Number(f64::NAN))
            .is_err()
    );
    assert!(
        draft
            .change(None, "glossiness", SurfaceValue::Flag(true))
            .is_err()
    );
    assert!(
        draft
            .change(None, "sheen", SurfaceValue::Number(1.0))
            .is_err()
    );
}

#[test]
fn a_preset_gives_its_number_and_another_number_is_custom() {
    let (_, mut draft) = new_draft("Generic");
    choose(&mut draft, "temperature", "Candle");
    assert_eq!(number(&draft, None, "temperature"), 1850.0);
    give(&mut draft, "temperature", SurfaceValue::Number(1849.97));
    assert_eq!(selected(&draft, "temperature"), "Custom");
    choose(&mut draft, "luminance", "Halogen Lamp Lens");
    assert_eq!(selected(&draft, "luminance"), "Halogen Lamp Lens");
}

#[test]
fn an_effect_that_is_off_shows_gray_fields_and_changes_the_picture_when_it_is_on() {
    let (_, mut draft) = new_draft("Generic");
    let before = picture(&draft);
    let gray = section(&draft, None, "Reflectivity");
    assert_eq!(gray.switch, Some(false));
    assert!(gray.fields.iter().all(|it| !it.enabled));
    give(&mut draft, "reflectivity", SurfaceValue::Flag(true));
    let ready = section(&draft, None, "Reflectivity");
    assert!(ready.fields.iter().all(|it| it.enabled));
    assert_ne!(picture(&draft), before);
    assert!(draft.is_changed());
}

#[test]
fn each_choice_of_each_kind_is_accepted() {
    for kind in SurfaceDefinition::kinds() {
        let (_, draft) = new_draft(kind);
        for field in draft.form(None).into_iter().flat_map(|it| it.fields) {
            let options = match field.control {
                SurfaceControl::Choice { options, .. } | SurfaceControl::Preset { options, .. } => {
                    options
                }
                _ => continue,
            };
            for option in options {
                let mut copy = draft.clone();
                let asks = choose(&mut copy, &field.id, &option);
                let shown = selected(&copy, &field.id);
                assert_eq!(
                    shown == option,
                    asks.is_none(),
                    "{kind} {} {option}",
                    field.id
                );
            }
        }
    }
}

#[test]
fn a_dependent_field_is_in_the_form_only_for_its_choice() {
    let (_, mut draft) = new_draft("Water");
    let has_color = |draft: &AppearanceDraft| {
        section(draft, None, "Water")
            .fields
            .iter()
            .any(|it| it.label == "Color")
    };
    assert!(!has_color(&draft));
    choose(&mut draft, "type", "Generic Sea/Ocean");
    assert!(has_color(&draft));
    assert_eq!(selected(&draft, "water"), "Tropical");
}

#[test]
fn a_custom_bump_waits_for_its_picture() {
    let (_, mut draft) = new_draft("Ceramic");
    assert_eq!(give(&mut draft, "bump", SurfaceValue::Flag(true)), None);
    assert_eq!(
        choose(&mut draft, "bump.type", "Custom").as_deref(),
        Some("bump.image")
    );
    assert_eq!(selected(&draft, "bump.type"), "Wavy");
    let picked = SurfaceValue::Picture("waves.png".into(), blue_and_gold());
    give(&mut draft, "bump.image", picked);
    assert_eq!(selected(&draft, "bump.type"), "Custom");
}

#[test]
fn a_request_for_a_picture_is_an_open_change() {
    let (_, mut draft) = new_draft("Wood");
    let before = picture(&draft);
    choose(&mut draft, "relief.type", "Custom");
    assert_eq!(selected(&draft, "relief.type"), "Based on Wood Grain");
    assert_eq!(picture(&draft), before);
    assert!(draft.is_changed());
}

#[test]
fn cutouts_open_the_body_and_forget_their_texture_when_they_are_off() {
    let (_, mut draft) = new_draft("Generic");
    let solid = picture(&draft);
    let wanted = give(&mut draft, "cutouts", SurfaceValue::Flag(true));
    assert_eq!(wanted.as_deref(), Some("cutouts.image"));
    assert_eq!(picture(&draft), solid);
    give(
        &mut draft,
        "cutouts.image",
        SurfaceValue::Texture("Checker".into()),
    );
    let open = picture(&draft);
    let changed = open
        .rgb
        .iter()
        .zip(solid.rgb.iter())
        .filter(|(a, b)| a != b);
    assert!(changed.count() > 100);
    give(&mut draft, "cutouts", SurfaceValue::Flag(false));
    assert_eq!(picture(&draft), solid);
    let slot = field(&draft, None, "cutouts.image");
    assert!(!slot.enabled && matches!(slot.control, SurfaceControl::Image { shown: None, .. }));
}

#[test]
fn image_fade_zero_shows_only_the_base_color() {
    let plain = picture(&new_draft("Generic").1);
    let mut draft = textured("Checker");
    give(&mut draft, "fade", SurfaceValue::Number(0.0));
    assert_eq!(picture(&draft), plain);
}

fn blue_and_gold() -> SurfacePicture {
    let color = |index: usize| {
        let is_blue = (index % 128 / 16 + index / 128 / 16).is_multiple_of(2);
        if is_blue {
            [20, 60, 200]
        } else {
            [220, 170, 40]
        }
    };
    SurfacePicture {
        extent: [128, 128],
        rgb: Arc::new((0..128 * 128).map(color).collect()),
    }
}

#[test]
fn a_picture_file_is_checked_and_shown() {
    let (_, mut draft) = new_draft("Generic");
    let bad = SurfaceValue::Picture("a/b.png".into(), blue_and_gold());
    assert!(
        draft
            .change(None, "image", bad)
            .unwrap_err()
            .contains("a/b.png")
    );
    let short = SurfacePicture {
        extent: [9, 9],
        ..blue_and_gold()
    };
    assert!(
        draft
            .change(None, "image", SurfaceValue::Picture("c.png".into(), short))
            .is_err()
    );
    let good = SurfaceValue::Picture("checker.png".into(), blue_and_gold());
    give(&mut draft, "image", good);
    let colors: std::collections::BTreeSet<_> = flat(&draft).rgb.iter().copied().collect();
    assert_eq!(colors, [[20, 60, 200], [220, 170, 40]].into());
    set(&mut draft, "invert", SurfaceValue::Flag(true));
    assert!(flat(&draft).rgb.contains(&[235, 195, 55]));
}

#[test]
fn colors_reach_the_preview() {
    let red_minus_blue = |draft: &AppearanceDraft| {
        let [red, _, blue] = mean(&picture(draft));
        red - blue
    };
    let (_, mut generic) = new_draft("Generic");
    give(&mut generic, "color", SurfaceValue::Color([0, 128, 192]));
    assert!(red_minus_blue(&generic) < -20.0);
    let (_, mut metal) = new_draft("Metal");
    choose(&mut metal, "type", "Brass");
    assert!(red_minus_blue(&metal) > 20.0);
    let (_, mut glass) = new_draft("Glazing");
    let clear = red_minus_blue(&glass);
    choose(&mut glass, "glass", "Blue");
    assert!(red_minus_blue(&glass) < clear - 20.0);
}

#[test]
fn self_illumination_gets_lighter_and_then_orange() {
    let (_, mut draft) = new_draft("Generic");
    give(&mut draft, "illumination", SurfaceValue::Flag(true));
    let dim = mean(&picture(&draft));
    choose(&mut draft, "luminance", "LED Panel");
    let light = mean(&picture(&draft));
    assert!(light[1] > dim[1] + 5.0, "{dim:?} {light:?}");
    choose(&mut draft, "temperature", "Candle");
    let warm = mean(&picture(&draft));
    assert!(warm[0] > warm[2] + 20.0, "{warm:?}");
}

#[test]
fn scene_and_light_change_only_the_preview() {
    let (_, draft) = new_draft("Generic");
    let mut seen = Vec::new();
    for scene in PreviewScene::ALL {
        let view = draft.preview(scene, PreviewLight::Plaza, 32);
        assert!(!seen.contains(&view), "{}", scene.label());
        seen.push(view);
    }
    for light in PreviewLight::ALL {
        let view = draft.preview(PreviewScene::Sphere, light, 32);
        assert!(
            light == PreviewLight::Plaza || !seen.contains(&view),
            "{}",
            light.label()
        );
        seen.push(view);
    }
    assert!(!draft.is_changed());
}

#[test]
fn a_copy_keeps_the_settings_and_a_generic_copy_looks_the_same() {
    let (mut assets, mut draft) = new_draft("Ceramic");
    choose(&mut draft, "type", "Ceramic");
    choose(&mut draft, "finish", "Matte");
    give(&mut draft, "color", SurfaceValue::Color([200, 90, 60]));
    draft.apply(&mut assets).unwrap();
    let copy = assets.duplicate_appearance(draft.id(), false).unwrap();
    let copy = AppearanceDraft::open(&assets, &copy).unwrap();
    assert_eq!(copy.information().name, "Default Ceramic(1)");
    assert_eq!(copy.form(None), draft.form(None));
    let generic = assets.duplicate_appearance(copy.id(), true).unwrap();
    let generic = AppearanceDraft::open(&assets, &generic).unwrap();
    assert_eq!(generic.information().name, "Default Ceramic(2)");
    assert_eq!(generic.family(), "Generic");
    let (from, to) = (mean(&picture(&draft)), mean(&picture(&generic)));
    assert!(
        (0..3).all(|part| (from[part] - to[part]).abs() < 12.0),
        "{from:?} {to:?}"
    );
}

#[test]
fn apply_writes_the_record_and_a_saved_document_opens_with_the_same_settings() {
    let (mut assets, mut draft) = new_draft("Generic");
    give(&mut draft, "color", SurfaceValue::Color([0, 128, 192]));
    give(&mut draft, "transparency", SurfaceValue::Flag(true));
    let picked = SurfaceValue::Picture("checker.png".into(), blue_and_gold());
    give(&mut draft, "image", picked);
    draft.set_information(SurfaceInformation {
        name: "Custom Ocean Blue".into(),
        description: "For the hull".into(),
        keywords: "blue, paint".into(),
    });
    draft.apply(&mut assets).unwrap();
    assert!(!draft.is_changed());
    let record = assets.appearances().get(draft.id()).unwrap();
    assert_eq!(record.display_name(), "Custom Ocean Blue");
    assert!((record.geometry().opacity - 0.7).abs() < 0.001);
    let package = RawDocumentPackage::empty(DocumentKind::Part, "Hull");
    let package = AssetCodec::with_assets(&package, &assets).unwrap();
    let package = RawDocumentPackage::decode(&package.encode().unwrap()).unwrap();
    let restored = AssetCodec::restore_assets(&package).unwrap();
    let opened = AppearanceDraft::open(&restored, draft.id()).unwrap();
    assert_eq!(opened.information(), draft.information());
    assert_eq!(opened.form(None), draft.form(None));
    assert_eq!(opened.form(Some("image")), draft.form(Some("image")));
}

#[test]
fn an_empty_name_is_refused() {
    let (mut assets, mut draft) = new_draft("Generic");
    draft.set_information(SurfaceInformation::default());
    assert!(draft.apply(&mut assets).unwrap_err().contains("name \"\""));
    assert!(draft.is_changed());
}

#[test]
fn a_preview_is_fast_enough_for_each_frame_of_an_edit() {
    let draft = textured("Wood");
    let start = std::time::Instant::now();
    let _ = draft.preview(PreviewScene::Cube, PreviewLight::GridLight, 64);
    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
}
