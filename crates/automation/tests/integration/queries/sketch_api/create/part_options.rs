// SPDX-License-Identifier: GPL-2.0-only
//! Part option requests share the owner used by new-part creation.
use super::*;
use oblikovati_api::types::{
    STARTUP_SKETCH_NONE, STARTUP_SKETCH_XY, STARTUP_SKETCH_XZ, STARTUP_SKETCH_YZ,
};
use oblikovati_model::application_options::{PartApplicationOptions, PartPreferenceAccess};
use oblikovati_model::feature::work_plane::WorkPlaneOrigin;

#[derive(Default)]
struct FakePartOptions {
    current: PartApplicationOptions,
    writes: usize,
    refuse: bool,
}
impl PartPreferenceAccess for FakePartOptions {
    fn part_options(&self) -> PartApplicationOptions {
        self.current
    }
    fn set_part_options(&mut self, options: PartApplicationOptions) -> Result<(), String> {
        self.writes += 1;
        if self.refuse {
            return Err("part write refused".into());
        }
        self.current = options;
        Ok(())
    }
}

#[test]
fn part_options_round_trip_preserves_omitted_fields_and_accepts_false() {
    let (mut files, _, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let mut options = FakePartOptions::default();
    let client = Client::new(
        FileHost::new(&mut files, &mut source, "test").with_part_preferences(&mut options),
    );
    assert_eq!(
        client.options().groups().unwrap().groups.unwrap(),
        [OPTION_GROUP_PART]
    );
    let mut view = client
        .options()
        .get_group(&GetOptionGroupArgs {
            group: OPTION_GROUP_PART.into(),
        })
        .unwrap();
    let part = view.part.as_mut().unwrap();
    assert_eq!(part.look_at_sketch_plane.as_deref(), Some(&true));
    assert_eq!(
        part.startup_sketch_plane.as_deref(),
        Some(&STARTUP_SKETCH_NONE)
    );
    part.look_at_sketch_plane = Some(StdBox::new(false));
    part.startup_sketch_plane = Some(StdBox::new(STARTUP_SKETCH_YZ));
    client.options().set_part(&view).unwrap();
    let part = view.part.as_mut().unwrap();
    part.look_at_sketch_plane = None;
    part.startup_sketch_plane = None;
    client.options().set_part(&view).unwrap();
    let read = client
        .options()
        .get_group(&GetOptionGroupArgs {
            group: OPTION_GROUP_PART.into(),
        })
        .unwrap();
    assert_eq!(
        read.part.as_ref().unwrap().look_at_sketch_plane.as_deref(),
        Some(&false)
    );
    assert_eq!(
        read.part.as_ref().unwrap().startup_sketch_plane.as_deref(),
        Some(&STARTUP_SKETCH_YZ)
    );
    drop(client);
    assert_eq!(
        options.current.startup_sketch_plane,
        Some(WorkPlaneOrigin::YZ)
    );
    assert_eq!(
        options.writes, 1,
        "unchanged writes must not reach persistence"
    );
}

#[test]
fn each_startup_choice_maps_to_the_owned_part_setting() {
    let (mut files, _, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let mut options = FakePartOptions::default();
    let client = Client::new(
        FileHost::new(&mut files, &mut source, "test").with_part_preferences(&mut options),
    );
    for choice in [
        STARTUP_SKETCH_XY,
        STARTUP_SKETCH_XZ,
        STARTUP_SKETCH_YZ,
        STARTUP_SKETCH_NONE,
    ] {
        let view = OptionGroupView {
            group: OPTION_GROUP_PART.into(),
            part: Some(StdBox::new(PartOptionsView {
                chamfer_flat_corners: true,
                startup_sketch_plane: Some(StdBox::new(choice.clone())),
                ..Default::default()
            })),
            ..Default::default()
        };
        client.options().set_part(&view).unwrap();
        let read = client
            .options()
            .get_group(&GetOptionGroupArgs {
                group: OPTION_GROUP_PART.into(),
            })
            .unwrap();
        assert_eq!(
            read.part.unwrap().startup_sketch_plane.as_deref(),
            Some(&choice)
        );
    }
}

#[test]
fn raw_invalid_plane_and_failed_save_leave_current_values_intact() {
    let (mut files, _, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let mut options = FakePartOptions {
        refuse: true,
        ..Default::default()
    };
    let before = options.current;
    {
        let host =
            FileHost::new(&mut files, &mut source, "test").with_part_preferences(&mut options);
        expect_api_decline(
            host.call(
                METHOD_OPTIONS_SET_GROUP,
                br#"{"group":"part","part":{"chamferFlatCorners":true,"lookAtSketchPlane":false,"startupSketchPlane":"invalid"}}"#,
            ),
            "startup sketch plane",
        );
        expect_api_decline(
            host.call(
                METHOD_OPTIONS_SET_GROUP,
                br#"{"group":"part","part":{"chamferFlatCorners":true,"lookAtSketchPlane":false,"startupSketchPlane":"xy"}}"#,
            ),
            "part write refused",
        );
    }
    assert_eq!(options.current, before);
    assert_eq!(
        options.writes, 1,
        "invalid input must be rejected before persistence"
    );
}

#[test]
fn mismatched_part_payload_is_refused_without_writing() {
    let (mut files, _, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let mut options = FakePartOptions::default();
    let before = options.current;
    let client = Client::new(
        FileHost::new(&mut files, &mut source, "test").with_part_preferences(&mut options),
    );
    let view = OptionGroupView {
        group: OPTION_GROUP_PART.into(),
        part: Some(StdBox::default()),
        sketch: Some(StdBox::default()),
        ..Default::default()
    };
    expect_api_decline(client.options().set_part(&view), "only the part payload");
    drop(client);
    assert_eq!(options.current, before);
    assert_eq!(options.writes, 0);
}

#[test]
fn api_writes_survive_preference_reload_and_keep_other_groups() {
    let path = Path::new("/preferences/options.yaml");
    let disk = DiscoveryFiles::default();
    disk.packages.borrow_mut().insert(
        path.into(),
        b"sketch: {gridVisible: false}\ngeneral: {startupAction: 9}\n".to_vec(),
    );
    let shared = disk.packages.clone();
    let mut options = SketchPreferenceFile::load(path, disk).unwrap();
    let (mut files, _, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let client = Client::new(
        FileHost::new(&mut files, &mut source, "test").with_part_preferences(&mut options),
    );
    let view = OptionGroupView {
        group: OPTION_GROUP_PART.into(),
        part: Some(StdBox::new(PartOptionsView {
            chamfer_flat_corners: false,
            look_at_sketch_plane: Some(StdBox::new(false)),
            startup_sketch_plane: Some(StdBox::new(STARTUP_SKETCH_XY)),
        })),
        ..Default::default()
    };
    client.options().set_part(&view).unwrap();
    drop(client);
    drop(options);
    let reloaded = SketchPreferenceFile::load(
        path,
        DiscoveryFiles {
            packages: shared.clone(),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!reloaded.part_options().look_at_sketch_plane);
    assert!(!reloaded.part_options().chamfer_flat_corners);
    assert_eq!(
        reloaded.part_options().startup_sketch_plane,
        Some(WorkPlaneOrigin::XY)
    );
    let bytes = shared.borrow().get(path).unwrap().clone();
    assert!(
        String::from_utf8(bytes)
            .unwrap()
            .contains("startupAction: 9")
    );
    assert!(!reloaded.sketch_options().grid_visible);
}
