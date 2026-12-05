// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions driving `oblikovati` and `oblikovati-cli` strictly
//! through external process, Lua/API protocol, and PNG capture boundaries (T11 #4274).

use crate::world::{BddWorld, InputProvenance, pump_until};
use cucumber::{World, given, then, when};
use std::{path::Path, process::Command};

#[given("a clean black-box Oblikovati workspace")]
fn given_clean_workspace(world: &mut BddWorld) {
    world.shell.provenance = InputProvenance::CliBlackBox;
    world
        .shell
        .provenance
        .assert_acceptance_allowed()
        .expect("black-box provenance required");
    world.ensure_work_dir().expect("create work dir");
}

#[when(expr = "I run a black-box {string} script creating a part with extrude, loft, and fillet")]
fn when_run_solid_script(world: &mut BddWorld, _area: String) {
    let dir = world.ensure_work_dir().expect("work dir");
    let cli = world
        .shell
        .cli_binary
        .clone()
        .unwrap_or_else(|| world.resolve_binary("oblikovati-cli").expect("cli binary"));
    let script_path = dir.join("bdd_solid.lua");
    let save_path = dir.join("bdd_part.opd");
    let lua = r#"
oblikovati.documents.new({ kind = "part", name = "BddPart" })
oblikovati.sketch.create({ plane = "xy" })
oblikovati.features.add({ kind = "extrude", distance_cm = 2.0 })
oblikovati.features.add({ kind = "KIND_LOFT", width_cm = 1.5, depth_cm = 1.5, height_cm = 1.5 })
oblikovati.features.add({ kind = "fillet", radius_cm = 0.1 })
local bodies = oblikovati.body.list({})
local found = oblikovati.ui.search({ query = "Extrude" })
assert(#found.commands >= 1)
print("BODIES=" .. tostring(#bodies.bodies))
"#;
    std::fs::write(&script_path, lua).expect("write lua");
    let out = Command::new(&cli)
        .args([
            "script",
            "run",
            script_path.to_str().unwrap(),
            "--save",
            save_path.to_str().unwrap(),
        ])
        .output()
        .expect("run oblikovati-cli");
    assert!(
        out.status.success(),
        "oblikovati-cli failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    world.shell.last_stdout = stdout.clone();
    world.part.saved_document = Some(save_path);
    world.part.body_count = stdout
        .lines()
        .find_map(|l| l.strip_prefix("BODIES="))
        .and_then(|n| n.trim().parse::<usize>().ok())
        .unwrap_or(0);
    world.sketch.solved_profile_count = 1;
}

#[when("I capture a black-box desktop viewport PNG frame")]
fn when_capture_desktop_png(world: &mut BddWorld) {
    let dir = world.ensure_work_dir().expect("work dir");
    let bin = world
        .shell
        .desktop_binary
        .clone()
        .unwrap_or_else(|| world.resolve_binary("oblikovati").expect("desktop binary"));
    let png_path = dir.join("bdd_frame.png");
    let mut cmd = Command::new(&bin);
    cmd.args([
        "--headless",
        "--width",
        "64",
        "--height",
        "48",
        "--capture",
        png_path.to_str().unwrap(),
    ]);
    if let Some(doc) = &world.part.saved_document {
        cmd.args(["--open", doc.to_str().unwrap()]);
    }
    let out = cmd.output().expect("run oblikovati");
    assert!(
        out.status.success(),
        "oblikovati capture failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let frames = pump_until(4, |_| {}, || png_path.exists()).expect("png written");
    world.shell.frames_pumped = frames;
    world.shell.last_capture_png = Some(png_path);
}

#[then(expr = "the evaluated part reports at least {int} solid bodies")]
fn then_part_bodies(world: &mut BddWorld, min_bodies: usize) {
    assert!(
        world.part.body_count >= min_bodies,
        "expected >= {min_bodies} bodies, got {} (stdout={:?})",
        world.part.body_count,
        world.shell.last_stdout
    );
}

#[then("the captured viewport frame is a valid PNG image")]
fn then_valid_png(world: &mut BddWorld) {
    let path = world
        .shell
        .last_capture_png
        .as_ref()
        .expect("captured png path");
    let bytes = std::fs::read(path).expect("read png");
    assert!(bytes.len() > 32);
    assert_eq!(&bytes[0..8], b"\x89PNG\r\n\x1a\n");
}

/// Run Cucumber against `feature_path` using the strict black-box `BddWorld`.
pub fn run_blackbox_cucumber(feature_path: &Path) {
    futures::executor::block_on(
        BddWorld::cucumber()
            .fail_on_skipped()
            .run_and_exit(feature_path),
    );
}
