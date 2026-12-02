// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for priority Draft scenarios (draft-07..draft-11, #4228).
use super::super::super::*;
use super::priority_fixtures::{
    add_circle_extrude, add_offset_work_plane_z, add_rect_extrude, add_tapered_stadium_extrude,
    add_vertical_fillets, assert_all_features_healthy, click_model_face_for_draft,
    click_model_pull_face_for_draft, face_kinds, measure_volume, open_metric_part,
    pick_browser_origin_plane, pick_browser_work_plane, planar_face_normals,
};
use super::setup::{
    accept_draft_and_wait, click_draft_control, click_draft_ribbon, click_side_face_for_draft,
    click_top_face_for_pull_direction, replace_draft_angle,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiDraftPreview;
use oblikovati_model::feature::draft::DraftMode;

// --- draft-07: Draft a face about a neutral plane by a steep angle ---

#[given("a solid with a vertical face and a plane through its base")]
fn given_solid_with_vertical_face_and_base_plane(world: &mut ApplicationWorld) {
    open_metric_part(world);
    // 40 x 40 x 10 mm block: base sits on XY plane (Z = 0), vertical face at X = 4.0 cm.
    // Height 10 mm so a 70 deg draft tilts X by 10 * tan(70°) ≈ 27.5 mm < 40 mm without self-intersecting!
    add_rect_extrude(world, "XY", [0.0, 0.0], [40.0, 40.0], "10 mm", "new");
    assert_all_features_healthy(world);
}

#[when(
    "the user opens Draft, selects the plane as neutral plane and the face, and enters 70 degrees"
)]
fn when_open_draft_neutral_plane_70_deg(world: &mut ApplicationWorld) {
    click_draft_ribbon(world);
    click_draft_control(world, "FixedPlane");
    pick_browser_origin_plane(world, "XY Plane");
    click_model_face_for_draft(
        world,
        &[[4.0, 2.0, 0.5], [4.0, 1.5, 0.5], [4.0, 2.5, 0.5]],
        1,
    );
    replace_draft_angle(world, "70 deg");
}

#[then("the preview tilts the face by 70 degrees and accepting creates the draft")]
fn then_preview_tilts_70_deg_and_accept_creates_draft(world: &mut ApplicationWorld) {
    let preview = world.state().draft_preview.expect("expected draft preview");
    assert_eq!(preview.request.mode, DraftMode::FixedPlane);
    assert_eq!(preview.request.angle, "70 deg");
    assert_eq!(preview.result, GuiDraftPreview::Ready);
    assert!(
        world.state().extrude_preview_active,
        "expected active replacement preview for 70 deg draft"
    );
    let before = measure_volume(world);
    accept_draft_and_wait(world);
    assert_all_features_healthy(world);
    let after = measure_volume(world);
    // Exact wedge volume: 0.5 * (1.0 * tan(70°)) * 1.0 * 4.0 cm^3.
    let expected_wedge = 0.5 * 1.0 * 70.0_f64.to_radians().tan() * 1.0 * 4.0;
    assert!(
        ((after - before).abs() - expected_wedge).abs() < 1e-3,
        "expected 70° wedge ΔV={expected_wedge:.4}, got |{after:.4} - {before:.4}| = {:.4}",
        (after - before).abs()
    );
    let expected_nz = 70.0_f64.to_radians().sin();
    let normals = planar_face_normals(world);
    assert!(
        normals
            .iter()
            .any(|n| (n[2].abs() - expected_nz).abs() < 1e-2),
        "expected a planar face tilted by 70° (|nz|≈{expected_nz:.4}), normals={normals:?}"
    );
}

// --- draft-08: Propagate a draft across tangent-continuous faces ---

#[given("a solid whose side faces form a tangent-continuous loop")]
fn given_solid_with_tangent_continuous_side_loop(world: &mut ApplicationWorld) {
    open_metric_part(world);
    // 40 x 40 x 20 mm block with all 4 vertical edges filleted (R = 5 mm) -> 8 tangent-continuous side faces.
    add_rect_extrude(world, "XY", [0.0, 0.0], [40.0, 40.0], "20 mm", "new");
    add_vertical_fillets(
        world,
        &[
            [0.0, 0.0, 10.0],
            [40.0, 0.0, 10.0],
            [40.0, 40.0, 10.0],
            [0.0, 40.0, 10.0],
        ],
        "5 mm",
    );
    assert_all_features_healthy(world);
}

#[when("the user drafts one of those faces by 12 degrees with tangent propagation on")]
fn when_draft_one_face_12_deg_tangent_on(world: &mut ApplicationWorld) {
    click_draft_ribbon(world);
    click_draft_control(world, "Options>>");
    click_top_face_for_pull_direction(world);
    // Pick ONLY ONE planar side face at X = 4.0 cm; tangent propagation propagates to the entire loop.
    click_model_face_for_draft(
        world,
        &[[4.0, 2.0, 1.0], [4.0, 1.5, 1.0], [4.0, 2.5, 1.0]],
        1,
    );
    replace_draft_angle(world, "12 deg");
    let preview = world.state().draft_preview.expect("expected draft preview");
    assert!(preview.request.tangent_propagation);
    assert_eq!(preview.request.faces.len(), 1);
    assert_eq!(preview.result, GuiDraftPreview::Ready);
    accept_draft_and_wait(world);
}

#[then("every face of the loop is drafted by 12 degrees")]
fn then_every_face_of_loop_drafted_12_deg(world: &mut ApplicationWorld) {
    assert_all_features_healthy(world);
    let expected_nz = 12.0_f64.to_radians().sin();
    let normals = planar_face_normals(world);
    let tilted_planar = normals
        .iter()
        .filter(|n| (n[2].abs() - expected_nz).abs() < 1e-2)
        .count();
    assert_eq!(
        tilted_planar, 4,
        "expected all 4 planar side faces tilted by 12° (|nz|≈{expected_nz:.4}), got {tilted_planar} in {normals:?}"
    );
    let kinds = face_kinds(world);
    let cones = kinds.iter().filter(|k| k.as_str() == "cone").count();
    assert_eq!(
        cones, 4,
        "expected all 4 filleted corner cylinders drafted into cones, got kinds={kinds:?}"
    );
}

// --- draft-09: Draft faces of a part with many earlier features ---

#[given("a part with twenty earlier features")]
fn given_part_with_twenty_earlier_features(world: &mut ApplicationWorld) {
    open_metric_part(world);
    // Feature 1: 120 x 60 x 20 mm base block.
    add_rect_extrude(world, "XY", [0.0, 0.0], [120.0, 60.0], "20 mm", "new");
    // Features 2..=20: 19 small non-overlapping through-cut pockets inside the block interior.
    for idx in 0..19 {
        let col = (idx % 10) as f64;
        let row = (idx / 10) as f64;
        let x0 = 10.0 + col * 10.0;
        let y0 = 12.0 + row * 22.0;
        add_rect_extrude(world, "XY", [x0, y0], [x0 + 5.0, y0 + 10.0], "20 mm", "cut");
    }
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(browser.features.len(), 20, "expected 20 earlier features");
    assert_all_features_healthy(world);
}

#[when("the user applies a 2 degree face draft to one face")]
fn when_apply_2_deg_face_draft(world: &mut ApplicationWorld) {
    click_draft_ribbon(world);
    click_top_face_for_pull_direction(world);
    click_side_face_for_draft(world);
    replace_draft_angle(world, "2 deg");
    accept_draft_and_wait(world);
}

#[then("the draft is accepted and every earlier feature reports healthy")]
fn then_draft_accepted_and_all_earlier_healthy(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert_eq!(browser.features.len(), 21);
    assert!(
        browser.features.iter().any(|f| f.name == "FaceDraft1"),
        "expected FaceDraft1 in browser"
    );
    assert_all_features_healthy(world);
}

// --- draft-10: Draft cylindrical faces about a work plane that is not an origin plane ---

#[given(
    "a solid with two cylindrical side faces and a work plane 27 mm from the origin that crosses them"
)]
fn given_solid_two_cylindrical_faces_and_wp_27mm(world: &mut ApplicationWorld) {
    open_metric_part(world);
    // 80 x 40 x 5 mm base plate with two full cylindrical bosses (R = 10 mm, Z = 5..50 mm)
    // centered at (20, 20) and (60, 20) mm, crossed by Work Plane2 at Z = 27 mm.
    add_rect_extrude(world, "XY", [0.0, 0.0], [80.0, 40.0], "5 mm", "new");
    let base_top_wp = add_offset_work_plane_z(world, 5.0);
    add_circle_extrude(
        world,
        Some(base_top_wp),
        [20.0, 20.0],
        "10 mm",
        "45 mm",
        "join",
    );
    add_circle_extrude(
        world,
        Some(base_top_wp),
        [60.0, 20.0],
        "10 mm",
        "45 mm",
        "join",
    );
    add_offset_work_plane_z(world, 27.0);
    assert_all_features_healthy(world);
}

#[when(
    "the user opens Draft, selects the work plane as neutral plane, selects both cylindrical faces, and enters 15 degrees"
)]
fn when_draft_two_cylindrical_faces_wp_15_deg(world: &mut ApplicationWorld) {
    click_draft_ribbon(world);
    click_draft_control(world, "FixedPlane");
    pick_browser_work_plane(world, "Work Plane2");
    // Cylinder 1 centered at (2.0, 2.0) cm, R = 1.0 cm, Z in [0.5, 5.0] cm.
    click_model_face_for_draft(
        world,
        &[[3.0, 2.0, 2.5], [2.0, 3.0, 2.5], [2.707, 2.707, 2.5]],
        1,
    );
    // Cylinder 2 centered at (6.0, 2.0) cm, R = 1.0 cm, Z in [0.5, 5.0] cm.
    click_model_face_for_draft(
        world,
        &[[7.0, 2.0, 2.5], [6.0, 3.0, 2.5], [6.707, 2.707, 2.5]],
        2,
    );
    replace_draft_angle(world, "15 deg");
}

#[then("the preview tilts both faces about their intersection with the work plane")]
fn then_preview_tilts_both_cylindrical_faces(world: &mut ApplicationWorld) {
    let preview = world.state().draft_preview.expect("expected draft preview");
    assert_eq!(preview.request.mode, DraftMode::FixedPlane);
    assert_eq!(preview.request.faces.len(), 2);
    assert_eq!(preview.request.angle, "15 deg");
    assert_eq!(preview.result, GuiDraftPreview::Ready);
    assert!(world.state().extrude_preview_active);
}

#[then(
    "accepting creates the draft and the part volume changes by the tilted wedge volume on both faces"
)]
fn then_accept_draft_volume_matches_cylindrical_wedge(world: &mut ApplicationWorld) {
    let before = measure_volume(world);
    accept_draft_and_wait(world);
    assert_all_features_healthy(world);
    let after = measure_volume(world);
    // Two full cylinders: R = 1.0 cm, Z in [0.5, 5.0] (H = 4.5 cm), neutral plane Z0 = 2.7 cm.
    let r = 1.0_f64;
    let h = 4.5_f64;
    let z_below = 2.7 - 0.5;
    let z_above = 5.0 - 2.7;
    let t = 15.0_f64.to_radians().tan();
    let v_cyl = 2.0 * std::f64::consts::PI * r * r * h;
    let frustum_vol = |r_bot: f64, r_top: f64| {
        2.0 * (std::f64::consts::PI / 3.0) * h * (r_bot * r_bot + r_bot * r_top + r_top * r_top)
    };
    let dv_pos = (frustum_vol(r - z_below * t, r + z_above * t) - v_cyl).abs();
    let dv_neg = (frustum_vol(r + z_below * t, r - z_above * t) - v_cyl).abs();
    let actual_dv = (after - before).abs();
    assert!(
        (actual_dv - dv_pos).abs() < 0.05 || (actual_dv - dv_neg).abs() < 0.05,
        "expected cylindrical draft ΔV ≈ {dv_pos:.4} or {dv_neg:.4} cm³, got {actual_dv:.4} ({before:.4} -> {after:.4})"
    );
    let kinds = face_kinds(world);
    assert!(
        kinds.iter().filter(|k| k.as_str() == "cone").count() >= 2,
        "expected 2 conical drafted faces, got kinds={kinds:?}"
    );
}

// --- draft-11: Draft planar and conical faces of one part with different angles ---

#[given("a part with a planar face and a cylindrical face that need 12 degree and 2 degree drafts")]
fn given_part_planar_and_cylindrical_face(world: &mut ApplicationWorld) {
    open_metric_part(world);
    // Base block 40 x 40 x 20 mm + cylindrical boss R = 10 mm, H = 20 mm on top (Z = 20..40 mm).
    add_rect_extrude(world, "XY", [0.0, 0.0], [40.0, 40.0], "20 mm", "new");
    let wp_index = add_offset_work_plane_z(world, 20.0);
    add_circle_extrude(
        world,
        Some(wp_index),
        [20.0, 20.0],
        "10 mm",
        "20 mm",
        "join",
    );
    assert_all_features_healthy(world);
}

#[when("the user creates the 12 degree draft and then the 2 degree draft in two separate features")]
fn when_create_12_deg_and_2_deg_drafts(world: &mut ApplicationWorld) {
    // Feature 1: 12 degree draft on the planar +X side face of the base block.
    click_draft_ribbon(world);
    click_draft_control(world, "FixedPlane");
    pick_browser_origin_plane(world, "XY Plane");
    click_model_face_for_draft(
        world,
        &[[4.0, 2.0, 1.0], [4.0, 1.0, 1.0], [4.0, 3.0, 1.0]],
        1,
    );
    replace_draft_angle(world, "12 deg");
    accept_draft_and_wait(world);

    // Feature 2: 2 degree draft on the cylindrical boss face (Z = 2.0..4.0 cm, center (2.0, 2.0), R = 1.0 cm).
    click_draft_ribbon(world);
    click_model_pull_face_for_draft(world, &[[2.0, 2.0, 4.0], [2.3, 2.0, 4.0]]);
    click_model_face_for_draft(
        world,
        &[[3.0, 2.0, 3.0], [2.0, 3.0, 3.0], [2.707, 2.707, 3.0]],
        1,
    );
    replace_draft_angle(world, "2 deg");
    accept_draft_and_wait(world);
}

#[then("both features report healthy and each face keeps its own angle")]
fn then_both_drafts_healthy_and_keep_angles(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(browser.features.iter().any(|f| f.name == "FaceDraft1"));
    assert!(browser.features.iter().any(|f| f.name == "FaceDraft2"));
    assert_all_features_healthy(world);

    let expected_nz_12 = 12.0_f64.to_radians().sin();
    let normals = planar_face_normals(world);
    assert!(
        normals
            .iter()
            .any(|n| (n[2].abs() - expected_nz_12).abs() < 1e-2),
        "expected planar face to keep 12° angle (|nz|≈{expected_nz_12:.4}), normals={normals:?}"
    );
    let kinds = face_kinds(world);
    assert!(
        kinds.iter().any(|k| k == "cone"),
        "expected cylindrical boss face to become a 2° cone, kinds={kinds:?}"
    );
}

// --- draft-12: Draft a tilted planar face and its tangent conical face by 60 degrees ---

#[given("a solid with a 4 degree tapered planar flank face tangent to a conical face")]
fn given_solid_4_deg_tilted_plane_tangent_cone(world: &mut ApplicationWorld) {
    open_metric_part(world);
    add_tapered_stadium_extrude(world);
    assert_all_features_healthy(world);
}

#[when(
    "the user drafts both the tilted planar face and the tangent conical face by 60 degrees about the top neutral plane"
)]
fn when_draft_tilted_plane_and_tangent_cone_60_deg(world: &mut ApplicationWorld) {
    click_draft_ribbon(world);
    click_draft_control(world, "FixedPlane");
    // Top face at Z = 0.8 cm (neutral plane & +Z pull direction).
    click_model_pull_face_for_draft(world, &[[2.0, 1.0, 0.8], [3.0, 1.0, 0.8]]);
    // 4°-tilted planar flank at Y ≈ 0.028 cm, Z = 0.4 cm.
    click_model_face_for_draft(
        world,
        &[[2.0, 0.028, 0.4], [1.5, 0.028, 0.4], [2.5, 0.028, 0.4]],
        1,
    );
    // Tangent conical end face at X ≈ 4.972 cm, Y = 1.0 cm, Z = 0.4 cm.
    click_model_face_for_draft(
        world,
        &[[4.972, 1.0, 0.4], [4.687, 0.313, 0.4], [4.687, 1.687, 0.4]],
        2,
    );
    replace_draft_angle(world, "60 deg");
    let preview = world.state().draft_preview.expect("expected draft preview");
    assert_eq!(preview.request.faces.len(), 2);
    assert_eq!(preview.result, GuiDraftPreview::Ready);
    accept_draft_and_wait(world);
}

#[then("the draft succeeds and both faces tilt to 60 degrees")]
fn then_draft_60_deg_plane_and_cone_succeed(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "FaceDraft1"),
        "expected FaceDraft1 in browser"
    );
    assert_all_features_healthy(world);
    let expected_nz = 60.0_f64.to_radians().sin();
    let normals = planar_face_normals(world);
    assert!(
        normals
            .iter()
            .any(|n| (n[2].abs() - expected_nz).abs() < 1e-2),
        "expected planar flank tilted to 60° (|nz|≈{expected_nz:.4}), normals={normals:?}"
    );
    let kinds = face_kinds(world);
    assert!(
        kinds.iter().any(|k| k.as_str() == "cone"),
        "expected tangent conical face preserved as cone, got kinds={kinds:?}"
    );
    let vol = measure_volume(world);
    assert!(
        vol > 10.0,
        "expected outward 60° draft to enlarge tapered stadium volume, got {vol:.4}"
    );
}

// --- draft-13: Draft both connecting rod flanks by 60 degrees through the automation bridge ---

#[given("a 3-feature connecting rod solid with 4 degree tapered flanks")]
fn given_connecting_rod_3_features(world: &mut ApplicationWorld) {
    open_metric_part(world);
    super::rod_fixture::build_connecting_rod_3_features(world);
    assert_all_features_healthy(world);
    let vol_before = measure_volume(world);
    assert!(
        (vol_before - 95.7762).abs() < 0.01,
        "expected 3-feature connecting rod volume 95.7762 cm3, got {vol_before:.4}"
    );
}

#[when(
    "the automation bridge drafts both positive-side flanks by 60 degrees about the outer planar face"
)]
fn when_bridge_drafts_connecting_rod_flanks_60_deg(world: &mut ApplicationWorld) {
    use oblikovati_api::{client::Client, json::JsonValue, wire::AddFeatureArgs};
    use serde_json::json;

    let reply = Client::new(world.app().owner.document_host())
        .features()
        .add(&AddFeatureArgs {
            kind: "draft".into(),
            args: JsonValue(Some(json!({
                "mode": "fixed-plane",
                "angle": "60 deg",
                "facesGeom": [
                    { "point": [5.7, 14.93, -14.37] },
                    { "point": [5.7, -14.93, -14.37] }
                ],
                "pullFaceGeom": { "point": [9.7, 0.0, 10.0] },
                "flipDirection": false,
                "tangentPropagation": true
            }))),
        })
        .expect("bridge draft of connecting rod flanks must succeed");
    assert_eq!(reply.0.as_ref().expect("draft json")["healthy"], true);
    world.pump(Vec::new());
}

#[then("the draft succeeds and the part volume increases by 2.929 cm3")]
fn then_connecting_rod_draft_increases_volume_by_2_929_cm3(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "FaceDraft1"),
        "expected FaceDraft1 in browser"
    );
    assert_all_features_healthy(world);
    let vol_after = measure_volume(world);
    let delta = vol_after - 95.776206;
    assert!(
        (delta - 2.9292).abs() < 0.01,
        "expected connecting rod 60° flank draft ΔV = +2.9292 cm3 (±0.01), got {delta:+.4} (vol_after={vol_after:.4})"
    );
}
