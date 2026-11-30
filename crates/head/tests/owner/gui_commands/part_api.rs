// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_model::application_options::{PartApplicationOptions, PartPreferenceAccess};

#[derive(Default)]
struct FakePartPreference {
    current: PartApplicationOptions,
}
impl PartPreferenceAccess for FakePartPreference {
    fn part_options(&self) -> PartApplicationOptions {
        self.current
    }
    fn set_part_options(&mut self, options: PartApplicationOptions) -> Result<(), String> {
        self.current = options;
        Ok(())
    }
}
#[test]
fn queued_part_option_write_updates_the_desktop_owner() {
    let (owner, awake) = owner();
    let mut owner = owner.with_part_preferences(Box::<FakePartPreference>::default());
    let request = OptionGroupView {
        group: OPTION_GROUP_PART.into(),
        part: Some(Box::new(PartOptionsView {
            chamfer_flat_corners: false,
            look_at_sketch_plane: Some(Box::new(false)),
            startup_sketch_plane: Some(Box::new(oblikovati_api::types::STARTUP_SKETCH_XZ)),
        })),
        ..Default::default()
    };
    invoke(&mut owner, &awake, move |client| {
        client.options().set_part(&request).unwrap()
    });
    let current = owner.gui_command_state().unwrap().part_options.unwrap();
    assert!(!current.look_at_sketch_plane && !current.chamfer_flat_corners);
    assert_eq!(
        current.startup_sketch_plane,
        Some(oblikovati_model::feature::work_plane::WorkPlaneOrigin::XZ)
    );
    let read = invoke(&mut owner, &awake, |client| {
        client
            .options()
            .get_group(&GetOptionGroupArgs {
                group: OPTION_GROUP_PART.into(),
            })
            .unwrap()
    });
    assert_eq!(
        read.part.unwrap().look_at_sketch_plane.as_deref(),
        Some(&false)
    );
}
