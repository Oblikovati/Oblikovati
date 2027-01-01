// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn press(id: &str, values: &mut InitialPanelValues) {
    let button = STEP_BUTTONS.iter().find_map(|field| match field {
        FieldBlueprint::Button { id: own, press, .. } if *own == id => Some(press),
        _ => None,
    });
    button.expect("a button")(values);
}

#[test]
fn the_buttons_add_their_steps_and_a_new_selection_removes_them() {
    let mut values = InitialPanelValues::new();
    for id in ["growOnce", "invert", "growAll"] {
        press(id, &mut values);
    }
    let steps = [RegionStep::Grow, RegionStep::Invert, RegionStep::GrowAll];
    assert_eq!(steps_of(&values), steps);
    press("select", &mut values);
    assert!(values.is_empty());
}

#[test]
fn a_region_keeps_its_places_its_reach_and_its_steps() {
    for reach in [
        RegionReach::Angle(3.0),
        RegionReach::Radius(1.0),
        RegionReach::Triangle,
    ] {
        let region = MeshRegion {
            seeds: vec![[1.0, 2.0, 3.0]],
            reach,
            steps: vec![RegionStep::Grow],
        };
        let args = json!({ (REGION): region });
        let source = SourceArgs {
            args: &args,
            kind: "editMesh",
        };
        assert_eq!(region_of(source).unwrap(), Some(region.clone()));
        let values = shown(&region);
        assert_eq!(steps_of(&values), region.steps);
        assert_eq!(
            is_shown(ANGLE, &values),
            matches!(reach, RegionReach::Angle(_))
        );
        assert_eq!(
            is_shown(BRUSH, &values),
            matches!(reach, RegionReach::Radius(_))
        );
    }
}

#[test]
fn a_region_without_a_reach_is_refused() {
    let args = json!({ (REGION): { "seeds": [[0.0, 0.0, 0.0]] } });
    let source = SourceArgs {
        args: &args,
        kind: "editMesh",
    };
    let cause = region_of(source).unwrap_err().to_string();
    assert!(cause.contains("reach"), "{cause}");
}
