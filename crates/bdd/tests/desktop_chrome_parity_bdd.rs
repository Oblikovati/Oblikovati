// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Tier-3 desktop chrome & workspace parity test (`#4326`).
//!
//! Launches the real `oblikovati` binary over `--automation-listen` and verifies that the
//! single canonical `NativeHeadWindow` + `GuiFrameEngine` shell renders populated chrome and
//! real Vulkan viewports across Zero-Doc Home, 2D Sketch, 3D Part, Assembly, Drawing, and
//! embedded M51 Software Update dialog.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    json::{EmptyObject, JsonValue},
    types::UPDATE_CHANNEL_STABLE,
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, BodyPhysicalPropertiesArgs,
        CaptureWindowArgs, CreateDocumentArgs, CreateSketchArgs, ExecuteCommandArgs,
        SearchCommandsArgs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::json;
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

struct DecodedPng {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

fn capture_window_png(proc: &AppProcess, out_dir: &Path, name: &str) -> (PathBuf, DecodedPng) {
    let path = out_dir.join(format!("{name}.png"));
    let reply = proc
        .client()
        .view()
        .capture_window(&CaptureWindowArgs {
            path: path.to_string_lossy().into_owned(),
        })
        .unwrap_or_else(|e| panic!("viewport.captureWindow({name}) failed: {e}"));
    assert!(
        reply.width >= 640 && reply.height >= 400,
        "{name}: unexpected capture extent {}x{}",
        reply.width,
        reply.height
    );
    let file = fs::File::open(&path).expect("open captured PNG");
    let mut reader = png::Decoder::new(file).read_info().expect("decode PNG");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("read PNG pixels");
    buf.truncate(info.buffer_size());
    (
        path,
        DecodedPng {
            width: info.width,
            height: info.height,
            rgba: buf,
        },
    )
}

fn sample_rgba(img: &DecodedPng, x: u32, y: u32) -> [u8; 4] {
    let cx = x.min(img.width.saturating_sub(1));
    let cy = y.min(img.height.saturating_sub(1));
    let idx = ((cy * img.width + cx) * 4) as usize;
    img.rgba
        .get(idx..idx + 4)
        .map_or([0; 4], |s| [s[0], s[1], s[2], s[3]])
}

fn unique_colors_in_rect(img: &DecodedPng, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
    let mut colors = HashSet::new();
    let max_x = x1.min(img.width);
    let max_y = y1.min(img.height);
    for y in (y0..max_y).step_by(2) {
        for x in (x0..max_x).step_by(2) {
            let idx = ((y * img.width + x) * 4) as usize;
            if idx + 2 < img.rgba.len() {
                colors.insert([img.rgba[idx], img.rgba[idx + 1], img.rgba[idx + 2]]);
            }
        }
    }
    colors.len()
}

fn diff_pixel_count(a: &DecodedPng, b: &DecodedPng) -> usize {
    assert_eq!((a.width, a.height), (b.width, b.height));
    a.rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.rgba.as_chunks::<4>().0)
        .filter(|(pa, pb)| pa[..3] != pb[..3])
        .count()
}

fn draw_closed_rectangle(proc: &AppProcess, sketch_index: i64) {
    let segs = [
        ([0.0, 0.0], [20.0, 0.0]),
        ([20.0, 0.0], [20.0, 12.0]),
        ([20.0, 12.0], [0.0, 12.0]),
        ([0.0, 12.0], [0.0, 0.0]),
    ];
    let mut pts = Vec::with_capacity(4);
    for (p0, p1) in segs {
        let reply = proc
            .client()
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(vec![p0[0], p0[1]]), Some(vec![p1[0], p1[1]])]),
                ..Default::default()
            })
            .expect("sketch.addEntity(line)");
        let ids = reply.point_i_ds.as_deref().unwrap_or(&[]);
        pts.push([
            ids.first().copied().unwrap_or(0),
            ids.get(1).copied().unwrap_or(0),
        ]);
    }
    for i in 0..4 {
        let next = (i + 1) % 4;
        proc.client()
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index,
                kind: "coincident".into(),
                entities: Some(vec![pts[i][1], pts[next][0]]),
                ..Default::default()
            })
            .expect("coincident rectangle corner");
    }
}

fn diagnose_blank_chrome(out_dir: &Path) -> String {
    let env = [
        ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
        ("MVK_CONFIG_USE_METAL_ARGUMENT_BUFFERS", "0"),
        ("MVK_CONFIG_LOG_LEVEL", "2"),
    ];
    let Ok(probe) = AppProcess::spawn_with_env(LaunchMode::from_env(), &[], &env) else {
        return ", no_argbuf_probe=spawn_failed".into();
    };
    let (_, img) = capture_window_png(&probe, out_dir, "01_home_no_argbuf");
    let full = unique_colors_in_rect(&img, 0, 0, img.width, img.height);
    let top = sample_rgba(&img, img.width / 2, 60);
    let center = sample_rgba(&img, img.width / 2, img.height / 2);
    format!(
        ", no_argbuf_full_colors={full}, no_argbuf_top_px={top:?}, no_argbuf_center_px={center:?}"
    )
}

fn parity_output_dir() -> (Option<TempDir>, PathBuf) {
    if let Ok(explicit) = std::env::var("OBK_CAPTURE_PARITY_DIR")
        && !explicit.trim().is_empty()
    {
        let dir = PathBuf::from(explicit);
        fs::create_dir_all(&dir).expect("create OBK_CAPTURE_PARITY_DIR");
        return (None, dir);
    }
    let tmp = TempDir::new().expect("parity capture tempdir");
    let path = tmp.path().to_path_buf();
    (Some(tmp), path)
}

#[test]
fn canonical_gui_frame_engine_renders_home_part_sketch_assembly_drawing_and_updater() {
    let (_tmp, out_dir) = parity_output_dir();
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn live oblikovati");
    let client = proc.client();

    // 1. Zero-doc startup renders populated HomeWorkspace + Ribbon + QAT icons + window frame.
    let initial_docs = client.documents().list().expect("documents.list");
    assert!(
        initial_docs.documents.unwrap_or_default().is_empty(),
        "clean startup must begin in Zero-Doc Home"
    );
    let (_, home_img) = capture_window_png(&proc, &out_dir, "01_home");
    let top_chrome_colors = unique_colors_in_rect(&home_img, 0, 0, home_img.width, 130);
    let center_home_colors = unique_colors_in_rect(
        &home_img,
        home_img.width / 8,
        150,
        home_img.width * 7 / 8,
        home_img.height.saturating_sub(40),
    );
    let full_home_colors = unique_colors_in_rect(&home_img, 0, 0, home_img.width, home_img.height);
    let top_sample = sample_rgba(&home_img, home_img.width / 2, 60);
    let center_sample = sample_rgba(&home_img, home_img.width / 2, home_img.height / 2);
    if top_chrome_colors < 16 {
        let probe_detail = diagnose_blank_chrome(&out_dir);
        panic!(
            "expected populated GuiFrameEngine ribbon + QAT icon chrome, got only {top_chrome_colors} unique colors (extent={}x{}, center_colors={center_home_colors}, full_colors={full_home_colors}, top_px={top_sample:?}, center_px={center_sample:?}{probe_detail})",
            home_img.width, home_img.height,
        );
    }
    assert!(
        center_home_colors >= 12,
        "expected populated HomeWorkspace cards/content, got only {center_home_colors} unique colors (extent={}x{}, full_colors={full_home_colors}, center_px={center_sample:?})",
        home_img.width,
        home_img.height,
    );

    // Unified command search exposes M50 catalog commands alongside native commands.
    let hits = client
        .ui()
        .search(&SearchCommandsArgs {
            query: "Extrude".into(),
        })
        .expect("ui.search(Extrude)")
        .commands
        .unwrap_or_default();
    assert!(!hits.is_empty(), "expected ui.search to return Extrude");

    // 2. Active Part + 2D Sketch + 3D Extruded Solid renders real shaded geometry & chrome.
    let part = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "ParityBracket".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    assert!(part.id > 0);
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)");
    draw_closed_rectangle(&proc, sk.sketch_index);
    let (_, sketch_img) = capture_window_png(&proc, &out_dir, "02_sketch2d");
    assert!(
        diff_pixel_count(&home_img, &sketch_img) > 10_000,
        "2D Sketch workspace must visibly differ from Zero-Doc Home"
    );

    let ext_args =
        JsonValue::parse(&json!({"sketchIndex": sk.sketch_index, "distance": "15 mm"}).to_string())
            .expect("extrude args");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: ext_args,
        })
        .expect("features.add(extrude)");
    let props = client
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProps");
    assert!(
        props.volume_mm3 > 3000.0,
        "expected ~3600 mm^3 prism volume, got {}",
        props.volume_mm3
    );
    let _ = client.commands().execute(&ExecuteCommandArgs {
        id: "View.Home".into(),
    });
    let (_, part_img) = capture_window_png(&proc, &out_dir, "03_part_solid");
    assert!(
        diff_pixel_count(&home_img, &part_img) > 10_000,
        "3D Part workspace with extruded solid must visibly differ from Home"
    );

    // 3. Assembly workspace tab & live capture.
    let _asm = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "assembly".into(),
            name: "ParityAssembly".into(),
            ..Default::default()
        })
        .expect("documents.create(assembly)");
    let (_, asm_img) = capture_window_png(&proc, &out_dir, "04_assembly");
    assert!(
        unique_colors_in_rect(&asm_img, 0, 0, asm_img.width, 130) >= 16,
        "Assembly ribbon chrome must remain populated"
    );

    // 4. Drawing workspace tab & sheet verification.
    let _drw = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "drawing".into(),
            name: "ParityDrawing".into(),
            ..Default::default()
        })
        .expect("documents.create(drawing)");
    let sheets = client
        .drawing()
        .list_sheets(&EmptyObject::default())
        .expect("drawing.listSheets");
    assert!(
        !sheets.sheets.unwrap_or_default().is_empty(),
        "Drawing must open with at least one sheet"
    );
    let (_, drw_img) = capture_window_png(&proc, &out_dir, "05_drawing");
    assert!(
        diff_pixel_count(&part_img, &drw_img) > 10_000,
        "Drawing workspace must visibly differ from 3D Part workspace"
    );

    // 5. Multi-document tabs remain open & M51 updater wire + Ctrl+Shift+U modal work live.
    let docs = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert_eq!(docs.len(), 3, "expected Part, Assembly, and Drawing tabs");

    let status = client
        .application()
        .update_status()
        .expect("application.updateStatus");
    assert_eq!(status.status.channel, UPDATE_CHANNEL_STABLE);

    client
        .commands()
        .execute(&ExecuteCommandArgs {
            id: "Help.CheckForUpdates".into(),
        })
        .expect("commands.execute(Help.CheckForUpdates)");
    let (_, updater_img) = capture_window_png(&proc, &out_dir, "06_software_update");
    assert!(
        diff_pixel_count(&drw_img, &updater_img) > 5_000,
        "Software Update modal must visibly render over the canonical GuiFrameEngine window"
    );
}
