// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for joint limit clamping in [`super::JointModel`].

use super::*;

fn test_joint(limits: JointLimits, angular_position: f64, linear_position: f64) -> JointModel {
    let anchor = Anchor {
        body: 1,
        primitive: Primitive {
            form: Form::Plane,
            at: [0.0; 3],
            along: [0.0, 0.0, 1.0],
            across: [1.0, 0.0, 0.0],
            radius: 0.0,
        },
    };
    JointModel {
        row: JointInfo {
            id: 1,
            type_: "cylindrical".into(),
            angular_position,
            linear_position,
            limits: Some(Box::new(limits)),
            ..Default::default()
        },
        a: anchor,
        b: anchor,
        locked: None,
        has_new_limits: Vec::new(),
    }
}

#[test]
fn closed_zero_angular_limits_always_clamp_nonzero_angle() {
    let limits = JointLimits {
        has_angular_min: true,
        angular_min: 0.0,
        has_angular_max: true,
        angular_max: 0.0,
        ..Default::default()
    };
    let angle = 45.0_f64.to_radians();
    let joint = test_joint(limits, angle, 0.0);
    assert_eq!(
        joint.violated_bound(JointVariable::Angular, angle),
        Some(0.0)
    );
}

#[test]
fn single_open_ended_limit_retains_rest_position_past_bound() {
    let limits = JointLimits {
        has_linear_max: true,
        linear_max: 0.5,
        ..Default::default()
    };
    let joint = test_joint(limits, 0.0, 1.0);
    assert_eq!(joint.violated_bound(JointVariable::Linear, 1.0), None);
    assert_eq!(joint.violated_bound(JointVariable::Linear, 1.5), Some(1.0));
}
