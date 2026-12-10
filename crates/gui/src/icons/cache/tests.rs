// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::icons::catalog;
use crate::{GuiCommandState, GuiFrameRequest};
use oblikovati_model::ui_scale::UiScaleOptions;
fn request(font: f32, icon: f32, backing: f32) -> GuiFrameRequest {
    GuiFrameRequest {
        extent: [1440, 900],
        events: Vec::new(),
        commands: GuiCommandState {
            ui_scale: Some(UiScaleOptions::new(font, icon).unwrap()),
            ..Default::default()
        },
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [backing; 2],
    }
}
fn font() -> GuiAtlas {
    GuiAtlas {
        extent: [1; 2],
        rgba: Arc::new(vec![[255; 4]]),
    }
}
#[test]
fn independent_factors_preserve_physical_icon_size_when_only_text_changes() {
    let mut cache = GuiIconCache::new(font()).unwrap();
    for (text, icon, expected) in [(1., 1., 40.), (2., 1., 40.), (1., 2., 80.), (2., 2., 80.)] {
        let request = request(text, icon, 1.);
        cache.prepare(&request, &font()).unwrap();
        assert_eq!(
            cache.presentation.logical[1][0] * request.layout_scale()[0],
            expected
        );
        assert_eq!(
            cache
                .resources
                .source(
                    cache
                        .presentation
                        .key(IconGlyph::Rectangle, IconSize::Large)
                )
                .unwrap()
                .pixels()
                .extent,
            [expected as u32; 2]
        );
    }
}
#[test]
fn stable_preparation_reuses_masks_and_font_changes_preserve_icon_pixels() {
    let mut cache = GuiIconCache::new(font()).unwrap();
    let request = request(1., 1., 1.);
    assert!(cache.prepare(&request, &font()).unwrap());
    let first = cache.resources.clone();
    let key = cache
        .presentation
        .key(IconGlyph::Rectangle, IconSize::Large);
    assert!(!cache.prepare(&request, &font()).unwrap());
    let replaced = GuiAtlas {
        extent: [1; 2],
        rgba: Arc::new(vec![[255, 255, 255, 0]]),
    };
    cache.prepare(&request, &replaced).unwrap();
    assert!(Arc::ptr_eq(
        &first.source(key).unwrap().pixels().rgba,
        &cache.resources.source(key).unwrap().pixels().rgba
    ));
    assert_eq!(cache.masks.len(), legacy_mask_count());
}
#[test]
fn theme_changes_recompose_without_rasterizing_the_svg_again() {
    let mut cache = GuiIconCache::new(font()).unwrap();
    let mut request = request(1., 1., 1.);
    cache.prepare(&request, &font()).unwrap();
    let first = cache.resources.clone();
    let library = oblikovati_model::theme::ThemeLibrary::new(Vec::new(), "Light").unwrap();
    request.commands.theme = Some(crate::GuiThemeState::from_library(&library));
    assert!(!cache.prepare(&request, &font()).unwrap());
    assert_eq!(cache.masks.len(), legacy_mask_count());
    assert!(cache.resources != first);
}
fn legacy_mask_count() -> usize {
    catalog::GLYPHS
        .iter()
        .filter(|glyph| crate::icons::identity_sources::source(**glyph, false).is_none())
        .count()
        * 2
}

#[test]
fn design_assets_draw_visible_vectors_at_native_and_double_density() {
    for glyph in catalog::GLYPHS {
        for edge in [18, 27, 36, 40, 60, 80] {
            for mode in 0..3 {
                let Some(svg) = crate::icons::identity_sources::source(*glyph, mode == 1) else {
                    continue;
                };
                let image = crate::icons::raster::rasterize_identity(svg, edge, mode).unwrap();
                assert_eq!(image.extent, [edge; 2]);
                assert!(
                    image.rgba.iter().any(|pixel| pixel[3] > 192),
                    "{} at {edge}px in palette {mode}",
                    glyph.name()
                );
            }
        }
    }
}
#[test]
fn feature_icon_classes_apply_light_and_high_contrast_palettes() {
    use crate::icons::{identity_sources::source, raster::rasterize_identity};
    for glyph in [
        catalog::IconGlyph::Extrude,
        catalog::IconGlyph::Revolve,
        catalog::IconGlyph::Sweep,
        catalog::IconGlyph::Derive,
        catalog::IconGlyph::Import,
    ] {
        let svg = source(glyph, false).unwrap();
        let images = [0, 1, 2].map(|mode| rasterize_identity(svg, 64, mode).unwrap());
        assert_ne!(images[0].rgba, images[1].rgba, "{}", glyph.name());
        assert_ne!(images[0].rgba, images[2].rgba, "{}", glyph.name());
    }
}
#[test]
fn invalid_edges_leave_the_published_bank_unchanged() {
    let mut cache = GuiIconCache::new(font()).unwrap();
    let initial = cache.resources.clone();
    let request = request(1., 2.5, 100.);
    assert!(
        cache
            .prepare(&request, &font())
            .unwrap_err()
            .contains("expected finite pixel sizes")
    );
    assert_eq!(cache.resources, initial);
}

#[test]
fn text_only_scale_changes_invalidate_layout_without_recomposing_icons() {
    let mut cache = GuiIconCache::new(font()).unwrap();
    cache.prepare(&request(1., 1., 1.), &font()).unwrap();
    let previous = cache.resources.clone();
    assert!(cache.prepare(&request(2., 1., 1.), &font()).unwrap());
    assert_eq!(cache.presentation.logical[1], [20.; 2]);
    assert_eq!(cache.resources, previous);
    assert!(!cache.prepare(&request(2., 1., 1.), &font()).unwrap());
}

#[test]
fn separate_caches_share_rasterized_icon_atlases() {
    let mut first = GuiIconCache::new(font()).unwrap();
    let mut second = GuiIconCache::new(font()).unwrap();
    let frame = request(1., 1., 1.);
    assert!(first.prepare(&frame, &font()).unwrap());
    assert!(second.prepare(&frame, &font()).unwrap());
    let key = first
        .presentation
        .key(IconGlyph::Rectangle, IconSize::Large);
    assert!(Arc::ptr_eq(
        &first.resources.source(key).unwrap().pixels().rgba,
        &second.resources.source(key).unwrap().pixels().rgba
    ));
    assert_eq!(second.masks.len(), legacy_mask_count());
}

#[test]
fn disk_cache_round_trips_composed_atlases_and_rejects_corrupt_files() {
    use crate::icons::disk_cache::{CachedBank, cache_filename, load_from_dir, save_to_dir};

    let mut cache = GuiIconCache::new(font()).unwrap();
    let frame = request(1., 1., 1.);
    assert!(cache.prepare(&frame, &font()).unwrap());

    let prepared = cache.prepared.as_ref().unwrap();
    let key = PreparationKey::from(prepared);
    let filename = cache_filename(key.edges, key.colors, key.identity_mode);
    let mut expected_images = Vec::new();
    for glyph in catalog::GLYPHS {
        for size in [IconSize::Small, IconSize::Large] {
            let tex_key = cache.presentation.key(*glyph, size);
            expected_images.push(cache.resources.source(tex_key).unwrap().pixels().clone());
        }
    }
    let bank = CachedBank {
        images: expected_images.clone(),
        masks: cache.collect_masks_for_edges(prepared.edges),
    };

    let dir =
        std::env::temp_dir().join(format!("oblikovati-icon-cache-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(load_from_dir(&dir, &filename).is_none());

    save_to_dir(&dir, &filename, &bank);
    let loaded = load_from_dir(&dir, &filename).expect("round-trip disk cache load");
    assert_eq!(loaded.images.len(), expected_images.len());
    assert_eq!(loaded.masks.len(), legacy_mask_count());
    assert_eq!(loaded.images[0], expected_images[0]);

    // Corruption resilience: flip a byte in the payload -> checksum mismatch -> None.
    let path = dir.join(&filename);
    let mut corrupt = std::fs::read(&path).unwrap();
    corrupt[16] ^= 0xff;
    std::fs::write(&path, &corrupt).unwrap();
    assert!(load_from_dir(&dir, &filename).is_none());

    // Truncated / garbage file -> None.
    std::fs::write(&path, b"OBKICO01short").unwrap();
    assert!(load_from_dir(&dir, &filename).is_none());
    std::fs::write(&path, b"not-a-cache").unwrap();
    assert!(load_from_dir(&dir, &filename).is_none());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn portable_icon_bank_round_trips_and_rejects_corrupt_or_stale_payloads() {
    use crate::{
        declarative::icon_bank_cache::{
            encode_portable_bank, install_portable_icon_bank, prewarm_parallel,
            record_portable_bank, take_newly_composed_icon_bank,
        },
        icons::disk_cache::CachedBank,
    };

    let mut cache = GuiIconCache::new(font()).unwrap();
    let frame = request(1., 1.25, 1.);
    assert!(cache.prepare(&frame, &font()).unwrap());

    let prepared = cache.prepared.as_ref().unwrap();
    let mut key = PreparationKey::from(prepared);
    key.identity_mode = 7;
    let mut images = Vec::new();
    for glyph in catalog::GLYPHS {
        for size in [IconSize::Small, IconSize::Large] {
            let tex_key = cache.presentation.key(*glyph, size);
            images.push(cache.resources.source(tex_key).unwrap().pixels().clone());
        }
    }
    let bank = CachedBank {
        images,
        masks: cache.collect_masks_for_edges(prepared.edges),
    };
    let portable = encode_portable_bank(key, &bank);
    assert!(install_portable_icon_bank(&portable));
    assert!(shared_composed().lock().unwrap().contains_key(&key));

    let mut bad_catalog = portable.clone();
    bad_catalog[9] ^= 0xff;
    assert!(!install_portable_icon_bank(&bad_catalog));

    let mut bad_checksum = portable.clone();
    let last = bad_checksum.len() - 1;
    bad_checksum[last] ^= 0xff;
    assert!(!install_portable_icon_bank(&bad_checksum));
    assert!(!install_portable_icon_bank(b"short"));

    record_portable_bank(key, "test-bank.bin", &bank);
    let drained = take_newly_composed_icon_bank().expect("recorded portable bank");
    assert_eq!(drained.0, "test-bank.bin");
    assert_eq!(drained.1, portable);
    assert!(take_newly_composed_icon_bank().is_none());

    let fresh_prep = IconPreparation {
        edges: [17, 17],
        colors: prepared.colors,
        identity_mode: 0,
    };
    prewarm_parallel(&fresh_prep).expect("parallel icon prewarm");
}
