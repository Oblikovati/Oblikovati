// SPDX-License-Identifier: GPL-2.0-only
//! The display mode, the lights, and the highlight sets of the API reach the picture (#4423).

use super::*;
use oblikovati_api::{
    types::{
        POINT_LIGHT, SHADED_RENDERING, WIREFRAME_RENDERING, WIREFRAME_WITH_HIDDEN_EDGES_RENDERING,
    },
    wire::{
        METHOD_BODY_LIST, METHOD_LIGHTING_ADD_LIGHT, METHOD_LIGHTING_LIST_LIGHTS,
        METHOD_LIGHTING_SET_LIGHT, METHOD_LIGHTING_SET_STYLE, METHOD_MODEL_HIGHLIGHT_SET_ADD_ITEMS,
        METHOD_MODEL_HIGHLIGHT_SET_CREATE, METHOD_VIEW_SET_DISPLAY_MODE, METHOD_VIEW_SET_SHADOWS,
    },
};
use oblikovati_viewport::{ViewportEdges, ViewportFaces, ViewportLightKind, ViewportLightRig};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime() -> Runtime {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap()
}

#[test]
fn the_display_mode_selects_the_faces_and_the_edges() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let first = rt.view_look();
    assert_eq!(
        (first.faces, first.edges),
        (ViewportFaces::Lit, ViewportEdges::Visible)
    );
    for (mode, faces, edges) in [
        (SHADED_RENDERING, ViewportFaces::Lit, ViewportEdges::Hidden),
        (
            WIREFRAME_RENDERING,
            ViewportFaces::Hidden,
            ViewportEdges::Visible,
        ),
        (
            WIREFRAME_WITH_HIDDEN_EDGES_RENDERING,
            ViewportFaces::Masked,
            ViewportEdges::VisibleAndDashed,
        ),
    ] {
        call_wire(&mut rt, METHOD_VIEW_SET_DISPLAY_MODE, json!({"mode": mode}));
        let look = rt.view_look();
        assert_eq!((look.faces, look.edges), (faces, edges));
    }
}

#[test]
fn a_command_of_the_view_selects_the_display_mode() {
    use {ViewportEdges as Edges, ViewportFaces as Faces};
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    for (command, faces, edges) in [
        ("View.Wireframe", Faces::Hidden, Edges::Visible),
        ("View.Shaded", Faces::Lit, Edges::Hidden),
        ("View.Monochrome", Faces::Gray, Edges::Visible),
        ("View.ShadedWithEdges", Faces::Lit, Edges::Visible),
    ] {
        rt.start_command(command).unwrap();
        let look = rt.view_look();
        assert_eq!((look.faces, look.edges), (faces, edges), "{command}");
    }
    let refused = rt.start_command("View.Watercolor").unwrap_err();
    assert!(refused.contains("View.Watercolor"), "{refused}");
}

/// The first light of the API must be the light that the view had before it knew the API.
#[test]
fn the_default_style_is_the_light_of_a_new_view() {
    let _guard = lock_gui_runtime();
    assert_eq!(runtime().view_look().lights, ViewportLightRig::default());
}

#[test]
fn lights_and_shadows_of_the_api_reach_the_view() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    call_wire(&mut rt, METHOD_LIGHTING_SET_STYLE, json!({"name": "Sun"}));
    let sun = rt.view_look().lights;
    assert_eq!((sun.ambient, sun.lights.len()), (0.08, 1));
    assert_eq!(sun.lights[0].shadow, 0.7);
    assert!(!sun.lights[0].follows_camera);
    call_wire(
        &mut rt,
        METHOD_VIEW_SET_SHADOWS,
        json!({"objectShadows": false}),
    );
    assert_eq!(rt.view_look().lights.lights[0].shadow, 0.0);

    let kind = json!({"definitionType": POINT_LIGHT});
    let mut light = call_wire(&mut rt, METHOD_LIGHTING_ADD_LIGHT, kind);
    light["position"] = json!([1.0, 2.0, 3.0]);
    let index = light["index"].clone();
    call_wire(
        &mut rt,
        METHOD_LIGHTING_SET_LIGHT,
        json!({"index": index, "light": light}),
    );
    let ViewportLightKind::Point { position, .. } = rt.view_look().lights.lights[1].kind else {
        panic!("expected a point light");
    };
    assert_eq!(position, [1.0, 2.0, 3.0]);
    light["on"] = json!(false);
    call_wire(
        &mut rt,
        METHOD_LIGHTING_SET_LIGHT,
        json!({"index": index, "light": light}),
    );
    assert_eq!(rt.view_look().lights.lights.len(), 1);
    let listed = call_wire(&mut rt, METHOD_LIGHTING_LIST_LIGHTS, json!({}));
    assert_eq!(listed["lights"].as_array().unwrap().len(), 2);
}

#[test]
fn a_highlight_set_draws_its_items_in_its_color() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    author_extruded_part(&mut rt, "Plate", "10 mm");
    let bodies = call_wire(&mut rt, METHOD_BODY_LIST, json!({}));
    let body = bodies["bodies"][0]["key"].clone();
    let set = json!({"name": "check", "color": "#ff0000"});
    call_wire(&mut rt, METHOD_MODEL_HIGHLIGHT_SET_CREATE, set);
    rt.step_frame([1280, 800], [1.0, 1.0], 0.016).unwrap();
    rt.take_work_overlay();
    let items = json!({"name": "check", "refs": [body]});
    call_wire(&mut rt, METHOD_MODEL_HIGHLIGHT_SET_ADD_ITEMS, items);
    let overlay = rt.take_work_overlay().expect("a new overlay");
    let red = overlay.lines.iter().filter(|line| {
        let color = &line.color;
        (color.r, color.g, color.b) == (1.0, 0.0, 0.0)
    });
    assert!(red.count() >= 12, "{:?}", rt.status_message());
}
