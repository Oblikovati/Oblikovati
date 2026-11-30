// SPDX-License-Identifier: GPL-2.0-only
//! Shared fixture, geometry lookup, and UI interaction helpers for `features/sketch/mirror`.
use super::{ApplicationWorld, diagnostics};
use oblikovati_model::sketch::{Sketch2D, SketchCircle2D, SketchEntityId, SketchSplineKind};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportPhysicalKey};
use std::cell::RefCell;
use std::path::PathBuf;

#[derive(Default)]
pub(super) struct MirrorTestMemory {
    pub saved_path: Option<PathBuf>,
    pub initial_line_count: usize,
    pub source_segment_id: Option<SketchEntityId>,
    pub reflected_segment_id: Option<SketchEntityId>,
    pub source_circle_id: Option<SketchEntityId>,
    pub reflected_circle_id: Option<SketchEntityId>,
    pub source_ellipse_id: Option<SketchEntityId>,
    pub source_lines_pair: Vec<SketchEntityId>,
    pub initial_spline_points: Vec<[f64; 2]>,
    pub initial_source_radius: Option<f64>,
    pub initial_reflected_radius: Option<f64>,
    pub initial_source_center: Option<[f64; 2]>,
    pub initial_reflected_center: Option<[f64; 2]>,
    pub measured_source_rows: Vec<String>,
    pub measured_reflected_rows: Vec<String>,
    pub measured_ref_end1_rows: Vec<String>,
    pub measured_ref_end2_rows: Vec<String>,
    pub measured_midpoint_rows: Vec<String>,
}

thread_local! {
    pub(super) static MIRROR_MEM: RefCell<MirrorTestMemory> =
        RefCell::new(MirrorTestMemory::default());
}

pub(super) fn reset_memory(world: &mut ApplicationWorld, saved_path: PathBuf) {
    let g = current_sketch(world);
    let initial_spline_points = g
        .splines()
        .first()
        .map(|s| {
            s.points()
                .iter()
                .filter_map(|id| g.point(*id).ok().map(|p| p.position))
                .collect()
        })
        .unwrap_or_default();
    MIRROR_MEM.with(|slot| {
        *slot.borrow_mut() = MirrorTestMemory {
            saved_path: Some(saved_path),
            initial_line_count: g.lines().len(),
            initial_spline_points,
            ..MirrorTestMemory::default()
        };
    });
}

pub(super) fn open_mirror_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::scenario_root().join(relative);
    let file_name = source
        .file_name()
        .expect("fixture file name")
        .to_string_lossy()
        .into_owned();
    let dest = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {source:?} -> {dest:?}: {err}"));
    if world.app().owner.active_sketch_edit().is_some() {
        let _ = world.app().owner.finish_sketch_edit();
    }
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&dest, true)
        .unwrap_or_else(|err| panic!("open fixture {dest:?}: {err}"));
    world.pump(Vec::new());
    let sketch_id = {
        let session = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(document)
            .expect("opened fixture session");
        session
            .snapshot()
            .sketches
            .sketches()
            .iter()
            .find(|s| s.name() == "Sketch1")
            .or_else(|| session.snapshot().sketches.sketches().first())
            .unwrap_or_else(|| panic!("expected Sketch1 in {relative}"))
            .id()
    };
    world
        .app()
        .owner
        .begin_sketch_edit(document, sketch_id)
        .unwrap_or_else(|err| panic!("begin edit Sketch1 in {relative}: {err}"));
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    zoom_all(world);
    reset_memory(world, dest);
}

pub(super) fn zoom_all(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Home, false);
    world.pump(Vec::new());
}

pub(super) fn current_sketch(world: &mut ApplicationWorld) -> Sketch2D {
    world.edited_geometry()
}

pub(super) fn start_mirror(world: &mut ApplicationWorld) {
    if world.state().sketch_mirror.is_some() {
        return;
    }
    let has_exact_mirror = world.frame.runs.iter().any(|run| run.text == "Mirror");
    if !has_exact_mirror {
        if world.frame.runs.iter().any(|run| run.text == "Sketch") {
            world.click_text("Sketch");
            world.pump(Vec::new());
        }
        if !world.frame.runs.iter().any(|run| run.text == "Mirror") {
            world.click_text("Pattern");
            world.pump(Vec::new());
        }
    }
    let px = world.exact_run_center("Mirror");
    world.sketch_click(px);
    world.pump(Vec::new());
    assert!(
        world.state().sketch_mirror.is_some(),
        "expected Mirror tool active after clicking Mirror"
    );
}

pub(super) fn click_mirror_line_button(world: &mut ApplicationWorld) {
    let run = world
        .frame
        .runs
        .iter()
        .rfind(|r| r.text == "MirrorLine" || r.text == "MirrorLine(1)")
        .unwrap_or_else(|| {
            panic!(
                "Mirror Line button in Mirror panel; runs={:?}",
                world
                    .frame
                    .runs
                    .iter()
                    .map(|r| r.text.as_str())
                    .collect::<Vec<_>>()
            )
        })
        .center();
    world.click(diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
}

pub(super) fn click_self_symmetric_checkbox(world: &mut ApplicationWorld) {
    let run = world
        .frame
        .runs
        .iter()
        .rfind(|r| r.text == "SelfSymmetric")
        .expect("Self Symmetric checkbox in Mirror panel")
        .center();
    world.click(diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
}

pub(super) fn click_mirror_apply(world: &mut ApplicationWorld) {
    let run = world
        .frame
        .runs
        .iter()
        .rfind(|r| r.text == "Apply")
        .expect("Apply button in Mirror panel")
        .center();
    world.click(diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
}

pub(super) fn click_mirror_done(world: &mut ApplicationWorld) {
    let run = world
        .frame
        .runs
        .iter()
        .rfind(|r| r.text == "Done")
        .expect("Done button in Mirror panel")
        .center();
    world.click(diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
}

pub(super) fn click_sketch_point(world: &mut ApplicationWorld, pt: [f64; 2]) {
    let px = world.sketch_pixel_of(pt);
    world.sketch_click(px);
    world.pump(Vec::new());
}

pub(super) fn line_endpoints(g: &Sketch2D, id: SketchEntityId) -> [[f64; 2]; 2] {
    let line = g.line(id).expect("line");
    [
        g.point(line.endpoints[0]).expect("p0").position,
        g.point(line.endpoints[1]).expect("p1").position,
    ]
}

pub(super) fn line_midpoint(g: &Sketch2D, id: SketchEntityId) -> [f64; 2] {
    let [a, b] = line_endpoints(g, id);
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

pub(super) fn click_line(world: &mut ApplicationWorld, id: SketchEntityId) {
    let g = current_sketch(world);
    let [a, b] = line_endpoints(&g, id);
    let pt = [a[0] + (b[0] - a[0]) * 0.35, a[1] + (b[1] - a[1]) * 0.35];
    click_sketch_point(world, pt);
}

pub(super) fn click_circle_rim(world: &mut ApplicationWorld, id: SketchEntityId, angle_rad: f64) {
    let g = current_sketch(world);
    let circle = g.circle(id).expect("circle");
    let center = g.point(circle.center).expect("center").position;
    let pt = [
        center[0] + circle.radius * angle_rad.cos(),
        center[1] + circle.radius * angle_rad.sin(),
    ];
    click_sketch_point(world, pt);
}

pub(super) fn click_ellipse_rim(world: &mut ApplicationWorld, id: SketchEntityId) {
    let g = current_sketch(world);
    let ellipse = g.ellipse(id).expect("ellipse");
    let center = g.point(ellipse.center()).expect("center").position;
    let axis = ellipse.major_axis();
    let r = ellipse.radii()[0];
    let pt = [center[0] + axis[0] * r, center[1] + axis[1] * r];
    click_sketch_point(world, pt);
}

pub(super) fn click_spline(world: &mut ApplicationWorld, id: SketchEntityId) {
    let g = current_sketch(world);
    let spline = g.spline(id).expect("spline");
    let first = g.point(spline.points()[0]).expect("p0").position;
    let second = g.point(spline.points()[1]).expect("p1").position;
    let pt = [
        first[0] + (second[0] - first[0]) * 0.5,
        first[1] + (second[1] - first[1]) * 0.5,
    ];
    click_sketch_point(world, pt);
}

/// Independent source segment in `independent-sources.opd`: endpoints around (0.8005,-6.5301)..(1.8005,-6.9301).
pub(super) fn find_independent_source_segment(g: &Sketch2D) -> SketchEntityId {
    g.lines()
        .iter()
        .find(|line| {
            let [a, b] = line_endpoints(g, line.id);
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            (mid[0] - 1.3005).abs() < 0.05 && (mid[1] + 6.7301).abs() < 0.05
        })
        .expect("independent source segment")
        .id
}

/// Rectangle vertical edge at Z = -25.973 mm (`v = -2.5973` cm) in `independent-sources.opd`.
pub(super) fn find_independent_mirror_edge(g: &Sketch2D) -> SketchEntityId {
    g.lines()
        .iter()
        .find(|line| {
            let [a, b] = line_endpoints(g, line.id);
            (a[1] + 2.5973).abs() < 0.02 && (b[1] + 2.5973).abs() < 0.02
        })
        .expect("vertical rectangle edge at Z = -25.973 mm")
        .id
}

/// Reflected segment opposite the rectangle edge (midpoint around Y=13.005, Z=15.355 mm).
pub(super) fn find_reflected_independent_segment(g: &Sketch2D) -> Option<SketchEntityId> {
    g.lines().iter().find_map(|line| {
        let mid = line_midpoint(g, line.id);
        if (mid[0] - 1.3005).abs() < 0.05 && (mid[1] - 1.5355).abs() < 0.05 {
            Some(line.id)
        } else {
            None
        }
    })
}

/// Two standalone source lines in `rounded-reference-two-lines-right.opd`.
pub(super) fn find_two_source_lines(g: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    let mut standalone: Vec<SketchEntityId> = g
        .lines()
        .iter()
        .filter(|line| {
            let [p0, p1] = line.endpoints;
            let touches_other = g.lines().iter().any(|o| {
                o.id != line.id && (o.endpoints.contains(&p0) || o.endpoints.contains(&p1))
            }) || g
                .arcs()
                .iter()
                .any(|a| a.start == p0 || a.end == p0 || a.start == p1 || a.end == p1);
            !touches_other
        })
        .map(|l| l.id)
        .collect();
    standalone.sort_by_key(|id| {
        let mid = line_midpoint(g, *id);
        (mid[1] * 1000.0) as i64
    });
    assert!(
        standalone.len() >= 2,
        "expected at least 2 standalone source lines, got {}",
        standalone.len()
    );
    (standalone[0], standalone[1])
}

/// Vertical edge of the rounded rectangle in `rounded-reference-two-lines-right.opd` (in YZ RIGHT view, vertical screen edge has constant v = Z).
pub(super) fn find_rounded_rect_mirror_edge(g: &Sketch2D) -> SketchEntityId {
    let (s1, s2) = find_two_source_lines(g);
    g.lines()
        .iter()
        .filter(|l| l.id != s1 && l.id != s2)
        .filter(|l| {
            let [a, b] = line_endpoints(g, l.id);
            (a[1] - b[1]).abs() < 0.05 && (a[0] - b[0]).abs() > 0.5
        })
        .min_by(|a, b| {
            let ma = line_midpoint(g, a.id)[1];
            let mb = line_midpoint(g, b.id)[1];
            ma.total_cmp(&mb)
        })
        .expect("rounded rectangle vertical edge")
        .id
}

/// Source and reflected circles in the measured circle fixtures (`fixed-axis-symmetry-*`, `measured-circle-linked.opd`).
pub(super) fn find_measured_circles(g: &Sketch2D) -> (SketchCircle2D, SketchCircle2D) {
    let mut circles: Vec<SketchCircle2D> = g.circles().to_vec();
    assert_eq!(circles.len(), 2, "expected source and reflected circles");
    // Source center has Z ≈ -13.092 cm, reflected has Z ≈ -33.823 cm (more negative v).
    circles.sort_by(|a, b| {
        let va = g.point(a.center).expect("ca").position[1];
        let vb = g.point(b.center).expect("cb").position[1];
        vb.total_cmp(&va)
    });
    (circles[0], circles[1])
}

/// Non-construction mirror reference line in the measured circle fixtures (Z ≈ -23.4575 cm).
pub(super) fn find_measured_reference_line(g: &Sketch2D) -> SketchEntityId {
    g.lines()
        .iter()
        .find(|l| !g.is_construction(l.id).unwrap_or(false))
        .expect("mirror reference line")
        .id
}

pub(super) fn find_crossing_spline_and_axis(g: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    let spline = g
        .splines()
        .iter()
        .find(|s| matches!(s.kind(), SketchSplineKind::Fit { .. }))
        .expect("interpolation spline")
        .id();
    let axis = g.lines().first().expect("crossing vertical line").id;
    (spline, axis)
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    if world.state().measure.is_some() {
        return;
    }
    world.click_text("Inspect");
    world.pump(Vec::new());
    world.click_text("Measure");
    world.pump(Vec::new());
    assert!(world.state().measure.is_some(), "expected Measure open");
}

pub(super) fn close_measure(world: &mut ApplicationWorld) {
    if world.state().measure.is_none() {
        return;
    }
    let done = world.run_in_window("Measure", "Done").center();
    world.click(diagnostics::pointer_pixels(done));
    world.pump(Vec::new());
    if world.frame.runs.iter().any(|r| r.text == "Sketch") {
        world.click_text("Sketch");
        world.pump(Vec::new());
    }
    assert!(world.state().measure.is_none(), "expected Measure closed");
}

pub(super) fn invoke_undo(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
}

pub(super) fn invoke_redo(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Y, true);
    world.pump(Vec::new());
}

pub(super) fn drag_pixels(world: &mut ApplicationWorld, from: [i32; 2], to: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position: from,
        modifiers: Default::default(),
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: to,
        modifiers: Default::default(),
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: to,
        modifiers: Default::default(),
    })]);
    world.pump(Vec::new());
}
