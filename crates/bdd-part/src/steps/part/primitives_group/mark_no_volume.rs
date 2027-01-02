// SPDX-License-Identifier: GPL-2.0-only
//! Mark in a part with an imported and repaired body (mark-05, #4432).

use crate::{
    run_folder::python,
    steps::{
        expect,
        part::{
            panel,
            shared::{execute_part_command, tap_part_key},
        },
        shell::live_shell,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::{path::PathBuf, process::Command};

const SCRIPT: &str = "fixtures/cad/import/stage-single-solid-native.py";
const PART: &str = "single-solid-import-candidate.opd";
const REPAIR: &str = "Repair Bodies";

/// The new directory of the script: the part has a link to the source beside it.
fn staged(world: &mut BddWorld) -> PathBuf {
    let scratch = world.ensure_scratch_dir().expect("scratch directory");
    scratch.join("staged-single-solid")
}

#[given(
    "`fixtures/cad/import/stage-single-solid-native.py` stages a disposable native part and its source in a new directory"
)]
fn stage_part_and_source(world: &mut BddWorld) {
    let script = world.pinned_fixture(SCRIPT).expect("the staging script");
    let target = staged(world);
    let mut run = Command::new(python());
    run.arg("-B").arg(script).arg(&target);
    let done = run.output().expect("run the staging script");
    assert!(done.status.success(), "{SCRIPT}: {done:?}");
    for name in [PART, "single-solid.stp"] {
        assert!(
            target.join(name).is_file(),
            "{name}: expected in {target:?}"
        );
    }
}

#[given("the staged copy of `fixtures/cad/import/single-solid-import-candidate.opd` is open")]
fn open_staged_part(world: &mut BddWorld) {
    let part = staged(world).join(PART);
    world.launch_app(&[]).expect("launch the application");
    live_shell::open_document_wire(world, &part);
    expect::solid_count(world, 1);
}

#[given("the user enters Repair Bodies on the imported solid and finishes the repair")]
fn repair_the_imported_solid(world: &mut BddWorld) {
    panel::open(world, "Part.RepairBodies", REPAIR);
    panel::pick_bodies(world, "Body", &[0]);
    panel::accept(world, REPAIR);
}

#[given("one solid body and the imported and repaired geometry are visible")]
fn repaired_solid_is_visible(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::browser_rows(world, &["RepairBodies1", "Solid Bodies(1)"], true);
    panel::healthy(world, "RepairBodies1");
}

#[when("the user invokes Mark")]
fn invoke_mark(world: &mut BddWorld) {
    execute_part_command(world, "Modify.Mark");
}

#[then("the MCAD Software displays “Mark failed. The selected component has no volume.”")]
fn shows_no_volume(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Mark failed", "The selected component has no volume"],
    );
}

#[when("the user dismisses the tip")]
fn dismiss_the_tip(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    expect::text_absent(world, &["Mark failed"]);
}
