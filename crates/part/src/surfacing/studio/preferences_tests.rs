// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn clutch_conflict_sets_red_and_swap_cancel() {
    let mut prefs = StudioPreferencesState::default();
    assert!(!prefs.assign_clutch_key("Track", "Shift+Alt+LMB"));
    assert!(prefs.clutch_conflict_field_red);
    assert_eq!(prefs.clutch_conflict_choices, vec!["Swap", "Cancel"]);
}

#[test]
fn unit_conversion_scales_curve_fit_distance() {
    let mut prefs = StudioPreferencesState {
        curve_fit_dist_value: 0.1,
        main_units: "mm".into(),
        ..Default::default()
    };
    prefs.set_main_units("cm");
    assert!((prefs.curve_fit_dist_value - 0.01).abs() < 1e-12);
}

#[test]
fn builtin_workspace_save_prompts_for_new_name() {
    let mut prefs = StudioPreferencesState::default();
    assert!(!prefs.request_save_workspace());
    assert!(prefs.prompted_for_new_workspace_name);
}
