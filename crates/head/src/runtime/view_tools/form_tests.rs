// SPDX-License-Identifier: GPL-2.0-only
use super::super::TOOLS;
use super::*;

fn set(panel: &mut PropertyPanelSpec, name: &str, text: &str) {
    for control in &mut panel.sections[0].controls {
        if let PanelControlSpec::TextInput { id, value, .. } = control
            && id == name
        {
            *value = text.into();
        }
    }
}

#[test]
fn the_form_gives_the_camera_back() {
    let camera = CameraState::default();
    let mut form = camera_form(&TOOLS[3], &camera);
    assert_eq!(form.title, "Twist Options");
    assert_eq!(camera_of(&form, &camera), Ok(camera.clone()));
    set(&mut form, "Eye X", "250");
    assert_eq!(camera_of(&form, &camera).unwrap().eye, [25.0, 10.0, 10.0]);
}

#[test]
fn a_camera_without_a_direction_is_refused() {
    let camera = CameraState::default();
    let mut form = camera_form(&TOOLS[3], &camera);
    for axis in AXES {
        set(&mut form, &format!("Eye {axis}"), "0");
    }
    assert!(camera_of(&form, &camera).is_err());
    set(&mut form, "Zoom", "wide");
    assert!(camera_of(&form, &camera).unwrap_err().contains("wide"));
}
