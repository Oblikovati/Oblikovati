// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn focal_length_50mm_gives_expected_horizontal_aov() {
    let mut vis = StudioVisualizationState::default();
    vis.set_camera_focal_length_mm(50.0).unwrap();
    assert!((vis.camera_horizontal_aov_deg - 39.6).abs() < 0.1);
}

#[test]
fn mixed_lights_hide_spot_fields_and_show_dash() {
    let mut vis = StudioVisualizationState {
        lights: vec![
            StudioSceneLight {
                kind: StudioLightKind::Point,
                intensity: 1.0,
                selected: true,
            },
            StudioSceneLight {
                kind: StudioLightKind::Spot,
                intensity: 2.0,
                selected: true,
            },
        ],
        ..Default::default()
    };
    vis.open_light_editor();
    assert!(
        !vis.light_editor_visible_fields
            .iter()
            .any(|f| f == "Cone Angle")
    );
    assert_eq!(
        vis.light_editor_mixed_fields
            .get("Intensity")
            .map(String::as_str),
        Some("—")
    );
}

#[test]
fn merge_shaders_transfers_assignments() {
    let mut vis = StudioVisualizationState::default();
    let mut a = StudioSceneShader::from_preset("A", StudioMaterialPreset::Clay);
    a.assigned_surfaces.insert("s1".into());
    let mut b = StudioSceneShader::from_preset("B", StudioMaterialPreset::Chrome);
    b.assigned_surfaces.insert("s2".into());
    vis.shaders.insert("A".into(), a);
    vis.shaders.insert("B".into(), b);
    vis.merge_shaders("A", "B").unwrap();
    assert!(!vis.shaders.contains_key("B"));
    assert_eq!(vis.shaders["A"].assigned_surfaces.len(), 2);
}
