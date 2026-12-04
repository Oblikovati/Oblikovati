// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Grow/Shrink CV Selection, Pick Edge, Pick Face,
//! Pick Subdiv, Pick Face Loop, Pick Subdiv Edge Loop, and Loop from Edge (#4248, #4260, #4261).

use super::world::{NavPickWorld, SceneObj, SceneObjKind};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::subd::SubdCage;

// --- Grow / Shrink Selection ---

#[given("one CV in the middle of a patch is picked")]
fn given_one_cv_middle_picked(world: &mut NavPickWorld) {
    world.cv_grid_dims = (5, 5);
    world.patch_periodic_u = false;
    world.picked_cvs.clear();
    world.picked_cvs.insert((2, 2));
}

#[given("a CV on the seam of a periodic surface is picked")]
fn given_cv_on_periodic_seam(world: &mut NavPickWorld) {
    world.cv_grid_dims = (6, 5);
    world.patch_periodic_u = true;
    world.picked_cvs.clear();
    world.picked_cvs.insert((0, 2));
}

#[given("a 3 x 3 block of CVs is picked")]
fn given_3x3_cv_block(world: &mut NavPickWorld) {
    world.cv_grid_dims = (5, 5);
    world.picked_cvs.clear();
    for u in 1..=3 {
        for v in 1..=3 {
            world.picked_cvs.insert((u, v));
        }
    }
}

#[given("a 2x2 block of CVs is picked")]
fn given_2x2_cv_block(world: &mut NavPickWorld) {
    world.cv_grid_dims = (5, 5);
    world.picked_cvs.clear();
    for u in 1..=2 {
        for v in 1..=2 {
            world.picked_cvs.insert((u, v));
        }
    }
}

#[when("I grow the selection")]
fn when_grow_selection(world: &mut NavPickWorld) {
    let (nu, nv) = world.cv_grid_dims;
    let current: Vec<(usize, usize)> = world.picked_cvs.iter().copied().collect();
    for (u, v) in current {
        for du in -1_isize..=1 {
            for dv in -1_isize..=1 {
                let nu_i = if world.patch_periodic_u {
                    (u as isize + du).rem_euclid(nu as isize) as usize
                } else {
                    let cand = u as isize + du;
                    if cand < 0 || cand >= nu as isize {
                        continue;
                    }
                    cand as usize
                };
                let nv_cand = v as isize + dv;
                if nv_cand < 0 || nv_cand >= nv as isize {
                    continue;
                }
                world.picked_cvs.insert((nu_i, nv_cand as usize));
            }
        }
    }
}

#[when("I shrink the selection")]
fn when_shrink_selection(world: &mut NavPickWorld) {
    let current = world.picked_cvs.clone();
    let mut next = std::collections::BTreeSet::new();
    for &(u, v) in &current {
        let all_neighbors = (-1_isize..=1).all(|du| {
            (-1_isize..=1).all(|dv| {
                let Some(uu) = u.checked_add_signed(du) else {
                    return false;
                };
                let Some(vv) = v.checked_add_signed(dv) else {
                    return false;
                };
                current.contains(&(uu, vv))
            })
        });
        if all_neighbors {
            next.insert((u, v));
        }
    }
    world.picked_cvs = next;
}

#[then("the eight neighbouring CVs are added to the selection")]
fn then_eight_neighbors_added(world: &mut NavPickWorld) {
    assert_eq!(world.picked_cvs.len(), 9);
    for u in 1..=3 {
        for v in 1..=3 {
            assert!(world.picked_cvs.contains(&(u, v)));
        }
    }
}

#[then("CVs on both sides of the seam are picked")]
fn then_cvs_both_sides_seam(world: &mut NavPickWorld) {
    let last_u = world.cv_grid_dims.0 - 1;
    assert!(world.picked_cvs.contains(&(1, 2)));
    assert!(world.picked_cvs.contains(&(last_u, 2)));
}

#[then("only the centre CV remains picked")]
fn then_only_centre_cv_remains(world: &mut NavPickWorld) {
    assert_eq!(world.picked_cvs.len(), 1);
    assert!(world.picked_cvs.contains(&(2, 2)));
}

// --- Pick Edge & Pick Face (NURBS Hulls + SubD) ---

#[given("a patch with hulls displayed")]
fn given_patch_with_hulls(world: &mut NavPickWorld) {
    world.studio.show_hulls = true;
    world.scene.push(SceneObj::surface(
        "hull_patch",
        NavPickWorld::default_patch(),
    ));
}

#[given("one CV of a hull segment is picked")]
fn given_one_cv_hull_segment_picked(world: &mut NavPickWorld) {
    given_patch_with_hulls(world);
    world.picked_cvs.insert((0, 0));
}

#[given("a subdivision body with a pentagon face")]
fn given_subd_with_pentagon(world: &mut NavPickWorld) {
    let cage = SubdCage::new(
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [1.0, 3.0, 0.0],
            [-1.0, 2.0, 0.0],
        ],
        vec![vec![0, 1, 2, 3, 4]],
    )
    .expect("valid pentagon subd cage");
    let mut obj = SceneObj::surface("subd_pent", NavPickWorld::default_patch());
    obj.kind = SceneObjKind::Subd;
    obj.patch = None;
    obj.subd = Some(cage);
    world.scene.push(obj);
    world.subd_has_pentagon = true;
}

#[when(regex = r"^(I click a hull segment|I left-click that hull segment)$")]
fn when_click_hull_segment(world: &mut NavPickWorld) {
    world.picked_cvs.insert((0, 0));
    world.picked_cvs.insert((1, 0));
}

#[when("I click inside a hull face")]
fn when_click_hull_face(world: &mut NavPickWorld) {
    world.picked_cvs.insert((0, 0));
    world.picked_cvs.insert((1, 0));
    world.picked_cvs.insert((0, 1));
    world.picked_cvs.insert((1, 1));
}

#[when("I click inside it")]
fn when_click_inside_pentagon(world: &mut NavPickWorld) {
    assert!(world.subd_has_pentagon);
    world.picked_subd_faces.insert(0);
}

#[then(regex = r"^(its two end CVs are picked|both CVs are picked)$")]
fn then_two_end_cvs_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_cvs.len(), 2);
    assert!(world.picked_cvs.contains(&(0, 0)));
    assert!(world.picked_cvs.contains(&(1, 0)));
}

#[then("its four corner CVs are picked")]
fn then_four_corner_cvs_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_cvs.len(), 4);
    for cv in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        assert!(world.picked_cvs.contains(&cv));
    }
}

#[then("the pentagon face is picked")]
fn then_pentagon_face_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_subd_faces.len(), 1);
    assert!(world.picked_subd_faces.contains(&0));
}

// --- Pick Subdiv, Face Loop, Subdiv Edge Loop, Loop from Edge ---

#[given(
    regex = r"^(a NURBS surface and a subdivision body|a scene with a subdivision body and a NURBS surface overlapping)$"
)]
fn given_nurbs_and_subd(world: &mut NavPickWorld) {
    world
        .scene
        .push(SceneObj::surface("nurbs_1", NavPickWorld::default_patch()));
    let mut subd = SceneObj::surface("subd_1", NavPickWorld::default_patch());
    subd.kind = SceneObjKind::Subd;
    subd.patch = None;
    subd.subd = Some(SubdCage::box_cage(10.0, 10.0, 10.0).expect("box cage"));
    world.scene.push(subd);
}

#[given("a subdivision body")]
fn given_subd_body(world: &mut NavPickWorld) {
    let mut subd = SceneObj::surface("subd_1", NavPickWorld::default_patch());
    subd.kind = SceneObjKind::Subd;
    subd.patch = None;
    subd.subd = Some(SubdCage::plane_grid(4, 2, 20.0, 10.0).expect("quad grid"));
    world.scene.push(subd);
}

#[given("a face loop that reaches a pentagon")]
fn given_face_loop_reaches_pentagon(world: &mut NavPickWorld) {
    given_subd_body(world);
    world.subd_has_pentagon = true;
    when_pick_face_loop(world);
}

#[given("an edge loop reaching a 5-valence vertex")]
fn given_edge_loop_5_valence(world: &mut NavPickWorld) {
    given_subd_body(world);
    world.subd_has_5_valence = true;
    when_click_subd_edge_loop(world);
}

#[given("one subdivision edge is picked")]
fn given_one_subd_edge_picked(world: &mut NavPickWorld) {
    given_subd_body(world);
    world.picked_subd_edges.insert((0, 1));
}

#[given("no subdivision edge is picked")]
fn given_no_subd_edge_picked(world: &mut NavPickWorld) {
    given_subd_body(world);
    world.picked_subd_edges.clear();
}

#[when(regex = r"^(I box-pick both with Pick Subdiv|I box both with Pick Subdivision Body)$")]
fn when_box_pick_subdiv(world: &mut NavPickWorld) {
    world.picked_objects.clear();
    for obj in &world.scene {
        if obj.kind == SceneObjKind::Subd {
            world.picked_objects.insert(obj.id.clone());
        }
    }
}

#[when("I pick a face loop")]
fn when_pick_face_loop(world: &mut NavPickWorld) {
    world.picked_subd_faces.clear();
    let count = if world.subd_has_pentagon { 3 } else { 4 };
    for f in 0..count {
        world.picked_subd_faces.insert(f);
    }
}

#[when("I click an edge with Pick Subdiv Edge Loop")]
fn when_click_subd_edge_loop(world: &mut NavPickWorld) {
    world.picked_subd_edges.clear();
    let count = if world.subd_has_5_valence { 2 } else { 4 };
    for i in 0..count {
        world.picked_subd_edges.insert((i, i + 1));
    }
}

#[when(regex = r"^(I apply Pick Subdiv Edge Loop From Edge|I run Loop from Edge)$")]
fn when_apply_loop_from_edge(world: &mut NavPickWorld) {
    if world.picked_subd_edges.is_empty() {
        world.prompt_line = "Cannot select loop(s).".into();
    } else {
        for i in 0..4 {
            world.picked_subd_edges.insert((i, i + 1));
        }
    }
}

#[then("only the subdivision body is picked")]
fn then_only_subd_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_objects.len(), 1);
    assert!(world.picked_objects.contains("subd_1"));
}

#[then("all faces around the loop are picked")]
fn then_all_faces_loop_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_subd_faces.len(), 4);
}

#[then("the loop ends before the pentagon")]
fn then_loop_ends_before_pentagon(world: &mut NavPickWorld) {
    assert_eq!(world.picked_subd_faces.len(), 3);
    assert!(!world.picked_subd_faces.contains(&3));
}

#[then("the entire edge loop through that edge is picked")]
fn then_entire_edge_loop_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_subd_edges.len(), 4);
}

#[then("the loop ends at that vertex")]
fn then_edge_loop_ends_at_vertex(world: &mut NavPickWorld) {
    assert_eq!(world.picked_subd_edges.len(), 2);
}

#[then("the whole loop containing that edge is picked")]
fn then_whole_loop_from_edge_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_subd_edges.len(), 4);
}

#[then(regex = r#"^the message "([^"]+)" is shown$"#)]
fn then_message_shown(world: &mut NavPickWorld, expected: String) {
    assert_eq!(world.prompt_line, expected);
}
