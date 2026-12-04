// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/subdiv-bridge/subdiv-bridge.feature`.

use super::harness::{
    add_feature, assert_healthy, owner_commit_tool, owner_start_tool, owner_surfacing_ops,
};
use super::{ActiveOptionModal, SubdMeshWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::subd::{
    SubdBridgeOptionWindowState, SubdCage, catmull_clark_subdivide, subd_bridge_edge_loops,
    subd_bridge_faces, subd_delete_face, subd_to_nurbs_patches,
};
use serde_json::json;
use std::collections::{BTreeSet, VecDeque};

/// Count connected vertex components in a `SubdCage`.
fn connected_components(cage: &SubdCage) -> usize {
    let n = cage.vertices.len();
    let mut adj = vec![Vec::new(); n];
    for face in &cage.faces {
        let k = face.len();
        for i in 0..k {
            let (u, v) = (face[i], face[(i + 1) % k]);
            adj[u].push(v);
            adj[v].push(u);
        }
    }
    let mut visited = vec![false; n];
    let mut components = 0;
    for start in 0..n {
        if visited[start] {
            continue;
        }
        components += 1;
        let mut queue = VecDeque::from([start]);
        visited[start] = true;
        while let Some(u) = queue.pop_front() {
            for &v in &adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    queue.push_back(v);
                }
            }
        }
    }
    components
}

#[given("two subdivision bodies with open border loops facing each other")]
fn given_two_subd_bodies_with_open_loops(world: &mut SubdMeshWorld) {
    // Body A: box on z in [-10, 0] with its +Z top face (face 1) removed -> open border loop at z = 0.
    let mut box_a = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box A");
    for v in &mut box_a.vertices {
        v[2] -= 5.0;
    }
    let open_a = subd_delete_face(&box_a, 1).expect("delete +Z cap of body A");

    // Body B: box on z in [10, 20] with its -Z bottom face (face 0) removed -> open border loop at z = 10.
    let mut box_b = SubdCage::box_cage(10.0, 10.0, 10.0).expect("box B");
    for v in &mut box_b.vertices {
        v[2] += 15.0;
    }
    let open_b = subd_delete_face(&box_b, 0).expect("delete -Z cap of body B");

    // Combine into one multi-body cage (2 disconnected components).
    let offset = open_a.vertices.len();
    let mut vertices = open_a.vertices.clone();
    vertices.extend_from_slice(&open_b.vertices);
    let mut faces = open_a.faces.clone();
    for f in &open_b.faces {
        faces.push(f.iter().map(|&vi| vi + offset).collect());
    }
    let combined = SubdCage::new(vertices, faces).expect("two open SubD bodies");
    assert_eq!(connected_components(&combined), 2);

    // Open border loop of body A at z = 0 (indices 4, 5, 6, 7) and body B at z = 10 (shifted indices).
    let loop_a: Vec<usize> = vec![4, 5, 6, 7];
    let loop_b: Vec<usize> = vec![offset, offset + 1, offset + 2, offset + 3];

    world.bridge_cage = Some(combined);
    world.bridge_loop_a = loop_a;
    world.bridge_loop_b = loop_b;
    world.bridge_result = None;
    world.bridge_error = None;
}

#[when("I bridge the two loops")]
fn when_bridge_the_two_loops(world: &mut SubdMeshWorld) {
    let cage = world.bridge_cage.as_ref().expect("two-body cage");
    let bridged = subd_bridge_edge_loops(cage, &world.bridge_loop_a, &world.bridge_loop_b, 1)
        .expect("subd_bridge_edge_loops");

    // Also exercise subd_bridge_faces on an equivalent closed two-box pair and verify SubdSurface replay.
    let mut b1 = SubdCage::box_cage(10.0, 10.0, 10.0).expect("b1");
    for v in &mut b1.vertices {
        v[2] -= 5.0;
    }
    let mut b2 = SubdCage::box_cage(10.0, 10.0, 10.0).expect("b2");
    for v in &mut b2.vertices {
        v[2] += 15.0;
    }
    let mut verts = b1.vertices.clone();
    verts.extend_from_slice(&b2.vertices);
    let mut faces = b1.faces.clone();
    for f in &b2.faces {
        faces.push(f.iter().map(|&vi| vi + 8).collect());
    }
    let two_closed = SubdCage::new(verts, faces).expect("two closed boxes");
    let face_bridged = subd_bridge_faces(&two_closed, 1, 6).expect("subd_bridge_faces");
    assert_eq!(connected_components(&face_bridged), 1);

    // Subdivide and convert the bridged cage to NURBS patches and commit a SubdSurface feature.
    let refined = catmull_clark_subdivide(&bridged, 1).expect("subdivide bridged cage");
    assert!(refined.faces.len() > bridged.faces.len());
    let nurbs = subd_to_nurbs_patches(&bridged, 1).expect("bridged subd_to_nurbs");
    assert!(!nurbs.patches.is_empty());

    owner_commit_tool(
        &mut world.owner,
        Some(Act::CreateSubdSurface),
        &[("width", 10.0), ("subdiv_levels", 2.0)],
    )
    .expect("commit SubdSurface bridge via DesktopOwner");
    let host = world.host();
    add_feature(
        &host,
        "subdSurface",
        json!({
            "vertices": bridged.vertices,
            "faces": bridged.faces,
            "subdivLevels": 1,
        }),
    );
    assert_healthy(&host);
    world.bridge_result = Some(bridged);
}

#[then("new faces connect the loops into one body")]
fn then_new_faces_connect_into_one_body(world: &mut SubdMeshWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::SubdSurface { .. })),
        "DesktopOwner must contain committed SubdSurface feature"
    );
    let orig = world.bridge_cage.as_ref().expect("original two bodies");
    let bridged = world.bridge_result.as_ref().expect("bridged cage");

    assert_eq!(connected_components(orig), 2);
    assert_eq!(connected_components(bridged), 1);
    assert_eq!(bridged.faces.len(), orig.faces.len() + 4);

    // Every edge of the bridged closed body must now be manifold (shared by 2 faces).
    let mut edge_counts = std::collections::BTreeMap::new();
    for face in &bridged.faces {
        let k = face.len();
        for i in 0..k {
            let (u, v) = (face[i], face[(i + 1) % k]);
            let key = if u <= v { (u, v) } else { (v, u) };
            *edge_counts.entry(key).or_insert(0usize) += 1;
        }
    }
    let open_edges: BTreeSet<_> = edge_counts
        .into_iter()
        .filter(|&(_, c)| c != 2)
        .map(|(e, _)| e)
        .collect();
    assert!(
        open_edges.is_empty(),
        "bridged body should have zero open boundary edges, found {open_edges:?}"
    );
}

#[when("I open the Subdiv Bridge option window")]
fn when_open_subdiv_bridge_options(world: &mut SubdMeshWorld) {
    owner_start_tool(
        &mut world.owner,
        Act::CreateSubdSurface,
        GuiSurfacingToolKind::SubdSurface,
    );
    world.bridge_options = Some(SubdBridgeOptionWindowState::default());
    world.active_modal = Some(ActiveOptionModal::SubdBridge);
}

#[given("I pick interior edges")]
fn given_pick_interior_edges(world: &mut SubdMeshWorld) {
    // Closed SubD box: every edge is an interior manifold edge (incident to 2 faces).
    let closed_box = SubdCage::box_cage(10.0, 10.0, 10.0).expect("closed SubD box");
    world.bridge_cage = Some(closed_box);
    // Bottom face perimeter [0, 1, 2, 3] and top face perimeter [4, 5, 6, 7] are all interior edges.
    world.bridge_loop_a = vec![0, 1, 2, 3];
    world.bridge_loop_b = vec![4, 5, 6, 7];
    world.bridge_result = None;
    world.bridge_error = None;
}

#[when("I bridge them")]
fn when_bridge_them(world: &mut SubdMeshWorld) {
    owner_start_tool(
        &mut world.owner,
        Act::CreateSubdSurface,
        GuiSurfacingToolKind::SubdSurface,
    );
    let cage = world.bridge_cage.as_ref().expect("SubD cage");
    match subd_bridge_edge_loops(cage, &world.bridge_loop_a, &world.bridge_loop_b, 1) {
        Ok(res) => {
            world.bridge_result = Some(res);
            world.bridge_error = None;
        }
        Err(err) => {
            let _ = world
                .owner
                .advanced_surfacing_action_from_gui(Act::CancelSurfacingTool);
            world.bridge_result = None;
            world.bridge_error = Some(err.to_string());
        }
    }
}

#[then("the bridge is refused")]
fn then_bridge_is_refused(world: &mut SubdMeshWorld) {
    assert!(
        owner_surfacing_ops(&world.owner).is_empty(),
        "DesktopOwner must not commit SubdSurface when bridge is refused"
    );
    assert!(
        world.bridge_result.is_none(),
        "bridge on interior edges must be refused"
    );
    let err = world
        .bridge_error
        .as_deref()
        .expect("expected refusal error");
    assert!(
        err.to_ascii_lowercase().contains("interior"),
        "expected interior-edge refusal message, got: {err}"
    );
}
