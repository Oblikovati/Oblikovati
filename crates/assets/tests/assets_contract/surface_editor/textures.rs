// SPDX-License-Identifier: GPL-2.0-only
//! The computed textures of an image slot: their pictures, their fields and their transforms.

use super::*;

const COMPUTED: [&str; 8] = [
    "Checker", "Gradient", "Marble", "Noise", "Speckle", "Tiles", "Waves", "Wood",
];

pub(super) fn textured(kind: &str) -> AppearanceDraft {
    let (_, mut draft) = new_draft("Generic");
    give(&mut draft, "image", SurfaceValue::Texture(kind.into()));
    draft
}

pub(super) fn flat(draft: &AppearanceDraft) -> SurfacePicture {
    draft.texture("image", 48).unwrap().0
}

#[test]
fn each_computed_texture_has_its_own_picture() {
    let plain = picture(&new_draft("Generic").1);
    let mut seen = Vec::new();
    for kind in COMPUTED {
        let draft = textured(kind);
        let view = flat(&draft);
        let shades: std::collections::BTreeSet<_> = view.rgb.iter().copied().collect();
        assert!(shades.len() >= 2, "{kind}: {shades:?}");
        assert!(!seen.contains(&view), "{kind}");
        assert_ne!(picture(&draft), plain, "{kind}");
        seen.push(view);
    }
}

#[test]
fn each_choice_of_a_texture_changes_its_picture() {
    let lists = [
        ("Gradient", "type", "Linear"),
        ("Tiles", "type", "Stack Bond"),
        ("Waves", "distribution", "3D"),
        ("Noise", "noise.type", "Regular"),
    ];
    for (kind, list, first) in lists {
        let draft = textured(kind);
        let before = flat(&draft);
        let SurfaceControl::Choice { options, .. } = field(&draft, Some("image"), list).control
        else {
            panic!("{kind} {list}: expected a list");
        };
        for option in options.into_iter().filter(|it| it != first) {
            let mut copy = draft.clone();
            let value = SurfaceValue::Choice(option.clone());
            copy.change(Some("image"), list, value).unwrap();
            assert_ne!(flat(&copy), before, "{kind} {option}");
        }
    }
}

pub(super) fn set(draft: &mut AppearanceDraft, id: &str, value: SurfaceValue) {
    draft.change(Some("image"), id, value).unwrap();
}

#[test]
fn linked_sizes_and_offsets_have_one_value() {
    let mut draft = textured("Checker");
    set(&mut draft, "width", SurfaceValue::Number(508.0));
    assert_eq!(number(&draft, Some("image"), "height"), 508.0);
    set(&mut draft, "size-linked", SurfaceValue::Flag(false));
    set(&mut draft, "width", SurfaceValue::Number(152.4));
    assert_eq!(number(&draft, Some("image"), "height"), 508.0);
    let view = flat(&draft);
    assert!(view.extent[0] < view.extent[1], "{:?}", view.extent);
    set(&mut draft, "x", SurfaceValue::Number(50.8));
    assert_eq!(number(&draft, Some("image"), "y"), 0.0);
    set(&mut draft, "offsets-linked", SurfaceValue::Flag(true));
    assert_eq!(number(&draft, Some("image"), "y"), 50.8);
    set(&mut draft, "y", SurfaceValue::Number(76.2));
    assert_eq!(number(&draft, Some("image"), "x"), 76.2);
}

#[test]
fn a_softened_checker_has_gray_between_its_colors() {
    let mut draft = textured("Checker");
    let gray = |draft: &AppearanceDraft| {
        let view = flat(draft);
        view.rgb
            .iter()
            .filter(|it| (30..225).contains(&it[0]))
            .count()
    };
    assert_eq!(gray(&draft), 0);
    set(&mut draft, "soften", SurfaceValue::Number(0.5));
    assert!(gray(&draft) > 200, "{}", gray(&draft));
}

#[test]
fn transforms_of_linked_textures_follow_each_other() {
    let mut draft = textured("Checker");
    give(&mut draft, "bump", SurfaceValue::Flag(true));
    give(
        &mut draft,
        "bump.image",
        SurfaceValue::Texture("Tiles".into()),
    );
    for slot in ["image", "bump.image"] {
        draft
            .change(Some(slot), "linked", SurfaceValue::Flag(true))
            .unwrap();
    }
    set(&mut draft, "rotation", SurfaceValue::Number(45.0));
    assert_eq!(number(&draft, Some("bump.image"), "rotation"), 45.0);
    set(&mut draft, "soften", SurfaceValue::Number(0.5));
    assert_eq!(number(&draft, Some("bump.image"), "rotation"), 45.0);
}

#[test]
fn noise_of_a_gradient_needs_its_switch_and_levels_need_a_type() {
    let mut draft = textured("Gradient");
    let before = flat(&draft);
    set(&mut draft, "noise", SurfaceValue::Flag(true));
    assert_ne!(flat(&draft), before);
    assert!(!field(&draft, Some("image"), "levels").enabled);
    set(
        &mut draft,
        "noise.type",
        SurfaceValue::Choice("Fractal".into()),
    );
    assert!(field(&draft, Some("image"), "levels").enabled);
}

#[test]
fn an_inverted_gradient_has_a_reversed_ramp() {
    let mut draft = textured("Gradient");
    let ends = |draft: &AppearanceDraft| match field(draft, Some("image"), "ramp").control {
        SurfaceControl::Strip(it) => (it.rgb[0][0], it.rgb[it.extent[0] as usize - 1][0]),
        other => panic!("{other:?}: expected a ramp"),
    };
    let (start, end) = ends(&draft);
    assert!(start < 10 && end > 245);
    set(&mut draft, "invert", SurfaceValue::Flag(true));
    assert_eq!(ends(&draft), (end, start));
}

/// One sample in the middle of a pixel lost the joints of the small picture (#4429).
#[test]
fn a_thumbnail_of_tiles_has_joints_in_its_middle() {
    let draft = textured("Tiles");
    let SurfaceControl::Image { shown, .. } = field(&draft, None, "image").control else {
        panic!("image: expected an image slot");
    };
    let (_, picture) = shown.expect("the texture of the slot");
    let [width, height] = picture.extent.map(|it| it as usize);
    let middle = &picture.rgb[(height / 2) * width..][width / 3..2 * width / 3];
    let reds: Vec<u8> = middle.iter().map(|it| it[0]).collect();
    let (low, high) = (reds.iter().min().unwrap(), reds.iter().max().unwrap());
    assert!(high - low > 20, "{reds:?}");
}
