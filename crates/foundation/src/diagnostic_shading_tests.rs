// SPDX-License-Identifier: GPL-2.0-only
use crate::{
    ClayAoConfig, CurvatureColorConfig, DiagnosticShaderMode, DraftAngleConfig,
    DraftClassification, IsophoteConfig, LightTunnelConfig, OrientationConfig, ZebraColorScheme,
    ZebraDirection, ZebraShaderConfig,
};

#[test]
fn diagnostic_shader_mode_parses_aliases_case_insensitively() {
    assert_eq!(
        DiagnosticShaderMode::from_name(" Zebra "),
        Some(DiagnosticShaderMode::Zebra)
    );
    assert_eq!(
        DiagnosticShaderMode::from_name("ltunne"),
        Some(DiagnosticShaderMode::LightTunnel)
    );
    assert_eq!(
        DiagnosticShaderMode::from_name("surevl"),
        Some(DiagnosticShaderMode::DraftAngle)
    );
    assert_eq!(DiagnosticShaderMode::from_name("unknown"), None);
}

#[test]
fn diagnostic_evaluators_produce_calibrated_colors_and_decline_zero_normals() {
    let zebra = ZebraShaderConfig {
        direction: ZebraDirection::Vertical,
        ..ZebraShaderConfig::default()
    };
    assert!(
        zebra
            .eval_screen_rgba([0.5, 0.0, 0.866], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0])
            .is_some()
    );
    assert!(
        zebra
            .eval_intensity([0.0, 0.0, 0.0], [0.0, 0.0, 1.0])
            .is_none()
    );
    assert_eq!(
        ZebraColorScheme::BlackWhite.band_rgba(false),
        [1.0, 1.0, 1.0, 1.0]
    );
    assert!(
        LightTunnelConfig::default()
            .eval_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0])
            .is_some()
    );
    assert!(
        IsophoteConfig::default()
            .eval_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0])
            .is_some()
    );
    let draft = DraftAngleConfig::default()
        .eval_angle([0.0, 0.0, 1.0])
        .unwrap();
    assert_eq!(draft.classification, DraftClassification::Positive);
    assert_eq!(
        OrientationConfig::default().eval_rgba([0.0, 0.0, -1.0], [0.0, 0.0, 1.0]),
        Some(OrientationConfig::default().back_color)
    );
    assert!(
        ClayAoConfig::default()
            .eval_rgba([0.0, 0.0, 1.0], [0.0, 0.0, 1.0], None)
            .is_some()
    );
    assert_eq!(CurvatureColorConfig::hue_deg(0.0, 1.0), 150.0);
    assert_eq!(CurvatureColorConfig::gaussian_hue_deg(0.0, 1.0), 150.0);
    let rgba = CurvatureColorConfig::default().eval_rgba(0.0, false);
    assert_eq!(rgba[3], 1.0);
}
