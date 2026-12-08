// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn aa_clamping_deduplicates_warning() {
    let mut disp = StudioDisplayState {
        gpu_max_aa_samples: 4,
        ..Default::default()
    };
    disp.request_aa_samples(8);
    disp.request_aa_samples(8);
    assert_eq!(disp.active_aa_samples, 4);
    assert_eq!(disp.warnings.len(), 1);
}

#[test]
fn transparency_and_xray_pick_through_surface() {
    let mut disp = StudioDisplayState::default();
    disp.click_overlapping("front", "back");
    assert_eq!(disp.last_pick_result.as_deref(), Some("front"));
    disp.set_surface_transparency_pct(100.0);
    disp.click_overlapping("front", "back");
    assert_eq!(disp.last_pick_result.as_deref(), Some("back"));
}
