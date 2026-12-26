// SPDX-License-Identifier: GPL-2.0-only
//! Client graphics of a document: what the store takes, what the view gets, and what a pick finds.

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{
    client::Caller,
    types::{COLORMAP_VIRIDIS, OverlayColorRole, ThemeToken},
    wire::*,
};
use oblikovati_workspace::{
    DrawnGraphic, DrawnShape, GraphicsColors, MemoryDocumentFiles, Workspace, WorkspaceHost,
};
use serde_json::{Value, json};

mod makers;

type Files = Workspace<MemoryDocumentFiles>;
const DOWN: [[f64; 3]; 2] = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
const ALL: [([f64; 2], bool); 1] = [([0.0, 100.0], false)];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// A theme with one token, one role, and a gray color map.
struct TestTheme;
impl GraphicsColors for TestTheme {
    fn token(&self, token: &ThemeToken) -> Option<[f32; 4]> {
        (token.0 == "accent").then_some(BLUE)
    }
    fn role(&self, role: &OverlayColorRole) -> Option<[f32; 4]> {
        (role.0 == "overlay.load").then_some([1.0, 0.0, 0.0, 1.0])
    }
    fn colormap(&self, _: &str, at: f32) -> Option<[f32; 4]> {
        Some([at, at, at, 1.0])
    }
}

fn on_host<T>(ws: &mut Files, run: impl FnOnce(&dyn Caller) -> T) -> T {
    let mut guids = SeqGuids::default();
    run(&WorkspaceHost::new(ws, &mut guids, "0.171.0"))
}

fn part() -> Files {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    on_host(&mut ws, |host| {
        call(
            host,
            METHOD_DOCUMENTS_CREATE,
            json!({"type": "part", "name": "Seen"}),
        )
    });
    ws
}

fn send(ws: &mut Files, method: &str, args: Value) -> Value {
    on_host(ws, |host| call(host, method, args))
}

fn refusal(ws: &mut Files, method: &str, args: Value) -> String {
    on_host(ws, |host| call_err(host, method, args))
}

/// A group with one node and one primitive.
fn group(primitive: &Value) -> Value {
    json!({"clientId": "fea", "nodes": [{"id": "mesh", "primitives": [primitive]}]})
}

fn triangle() -> Value {
    json!({"kind": "triangles", "coordinates": [-1, -1, 0, 1, -1, 0, 0, 1, 0]})
}

fn drawn(ws: &mut Files) -> Vec<DrawnGraphic> {
    ws.drawn_client_graphics(&TestTheme).unwrap().graphics
}

/// The color of each corner of the only triangle.
fn corner_colors(ws: &mut Files, primitive: &Value) -> Vec<[f32; 4]> {
    send(ws, METHOD_CLIENT_GRAPHICS_SET, group(primitive));
    let shown = drawn(ws);
    let [graphic] = shown.as_slice() else {
        panic!("expected one graphic, got {shown:?}")
    };
    let DrawnShape::Triangles(triangles) = &graphic.shape else {
        panic!("expected triangles, got {graphic:?}")
    };
    triangles
        .iter()
        .flatten()
        .map(|corner| corner.color)
        .collect()
}

fn with(mut base: Value, more: Value) -> Value {
    let more = more.as_object().unwrap().clone();
    base.as_object_mut().unwrap().extend(more);
    base
}

#[test]
fn a_group_stays_with_its_document_until_the_client_deletes_it() {
    let mut ws = part();
    let first = ws.active_document_id().unwrap().raw();
    send(&mut ws, METHOD_CLIENT_GRAPHICS_SET, group(&triangle()));
    let listed = send(&mut ws, METHOD_CLIENT_GRAPHICS_LIST, json!({}));
    assert_eq!(listed["groups"][0]["clientId"], "fea");
    assert_eq!(listed["groups"][0]["lane"], "persistent");
    assert_eq!(drawn(&mut ws).len(), 1);

    send(
        &mut ws,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Other"}),
    );
    assert!(
        drawn(&mut ws).is_empty(),
        "the other document has no graphics"
    );
    send(&mut ws, METHOD_DOCUMENTS_ACTIVATE, json!({"id": first}));
    assert_eq!(drawn(&mut ws).len(), 1);

    let before = ws.client_graphics_revision();
    send(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_DELETE,
        json!({"clientId": "fea"}),
    );
    assert!(drawn(&mut ws).is_empty());
    assert!(ws.client_graphics_revision() > before);
}

#[test]
fn a_node_moves_hides_and_becomes_selectable() {
    let mut ws = part();
    let node = |more: Value| with(json!({"clientId": "fea", "nodeId": "mesh"}), more);
    send(&mut ws, METHOD_CLIENT_GRAPHICS_SET, group(&triangle()));
    assert!(
        ws.pick_client_graphics(DOWN, &ALL, [0.1, 0.0])
            .unwrap()
            .is_none()
    );
    send(
        &mut ws,
        METHOD_GRAPHICS_NODE_SET_SELECTABLE,
        node(json!({"selectable": true})),
    );
    let up = json!({"transform": [2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1, 3, 0, 0, 0, 1]});
    send(&mut ws, METHOD_GRAPHICS_NODE_SET_TRANSFORM, node(up));

    let pick = ws
        .pick_client_graphics(DOWN, &ALL, [0.1, 0.0])
        .unwrap()
        .unwrap();
    assert_eq!((pick.client.as_str(), pick.node.as_str()), ("fea", "mesh"));
    assert_eq!(
        (pick.point, pick.normal),
        ([0.0, 0.0, 3.0], [0.0, 0.0, 1.0])
    );
    assert_eq!(pick.distance, 7.0);
    let hidden = ws.pick_client_graphics(DOWN, &[([8.0, 100.0], false)], [0.1, 0.0]);
    assert!(
        hidden.unwrap().is_none(),
        "a clipping plane hides the triangle"
    );

    send(&mut ws, METHOD_GRAPHICS_NODE_SET_TRANSFORM, node(json!({})));
    let back = ws
        .pick_client_graphics(DOWN, &ALL, [0.1, 0.0])
        .unwrap()
        .unwrap();
    assert_eq!(back.point, [0.0; 3], "no matrix puts the node back");
    send(
        &mut ws,
        METHOD_GRAPHICS_NODE_SET_VISIBLE,
        node(json!({"visible": false})),
    );
    assert!(drawn(&mut ws).is_empty());
}

#[test]
fn a_pick_takes_lines_and_points_in_its_aperture_and_the_top_layer_first() {
    let mut ws = part();
    let line = json!({"kind": "lines", "coordinates": [-1, 0.05, 2, 1, 0.05, 2]});
    let point = json!({"kind": "points", "coordinates": [0.05, 0, -4], "onTop": true});
    for (id, primitive) in [("line", &line), ("point", &point)] {
        let node = json!({"id": id, "selectable": true, "primitives": [primitive]});
        send(
            &mut ws,
            METHOD_CLIENT_GRAPHICS_SET,
            json!({"clientId": id, "nodes": [node]}),
        );
    }
    let node_at = |ws: &mut Files, radius: f64| {
        let pick = ws.pick_client_graphics(DOWN, &ALL, [radius, 0.0]).unwrap();
        pick.map(|pick| (pick.node, pick.point))
    };
    assert_eq!(node_at(&mut ws, 0.01), None);
    assert_eq!(
        node_at(&mut ws, 0.1),
        Some(("point".into(), [0.05, 0.0, -4.0]))
    );
    send(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_DELETE,
        json!({"clientId": "point"}),
    );
    assert_eq!(
        node_at(&mut ws, 0.1),
        Some(("line".into(), [0.0, 0.05, 2.0]))
    );
}

#[test]
fn colors_come_from_vertices_then_scalars_then_the_theme() {
    let mut ws = part();
    let red_to_blue = json!({"values": [0, 10], "colors": [1, 0, 0, 1, 0, 0, 1, 1]});
    let scalars = json!({"scalars": [-5, 5, 20], "colorMapper": red_to_blue});
    let mapped = corner_colors(&mut ws, &with(triangle(), scalars.clone()));
    assert_eq!(mapped, [[1.0, 0.0, 0.0, 1.0], [0.5, 0.0, 0.5, 1.0], BLUE]);

    let named = json!({"name": "thermal", "mapper": red_to_blue});
    send(&mut ws, METHOD_CLIENT_GRAPHICS_REGISTER_MAPPER, named);
    let by_name = json!({"scalars": [-5, 5, 20], "mapperName": "thermal"});
    assert_eq!(corner_colors(&mut ws, &with(triangle(), by_name)), mapped);

    let green = [0.0, 1.0, 0.0, 1.0];
    let each = [green; 3].concat();
    let own = json!({"colors": each});
    let own = with(with(triangle(), scalars), own);
    assert_eq!(corner_colors(&mut ws, &own), [green; 3]);

    let token = json!({"color": green, "colorToken": "accent", "opacity": 0.5});
    let half_blue = [0.0, 0.0, 1.0, 0.5];
    assert_eq!(
        corner_colors(&mut ws, &with(triangle(), token)),
        [half_blue; 3]
    );
    let role = json!({"color": green, "colorRole": "overlay.load"});
    assert_eq!(
        corner_colors(&mut ws, &with(triangle(), role))[0],
        [1.0, 0.0, 0.0, 1.0]
    );
}

#[test]
fn a_built_in_color_map_has_the_range_of_the_legend_and_new_scalars_change_the_colors() {
    let mut ws = part();
    let scalars = json!({"scalars": [0, 5, 10], "mapperName": COLORMAP_VIRIDIS});
    let gray = |ws: &mut Files| {
        let shown = drawn(ws);
        let DrawnShape::Triangles(all) = &shown[0].shape else {
            panic!("expected triangles")
        };
        all[0].map(|corner| corner.color[0])
    };
    let colors = corner_colors(&mut ws, &with(triangle(), scalars));
    assert_eq!(colors[1], [0.5, 0.5, 0.5, 1.0]);
    let legend =
        json!({"id": "a", "title": "Stress", "mapperName": COLORMAP_VIRIDIS, "min": 0, "max": 20});
    send(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_SET_LEGEND,
        json!({"legend": legend}),
    );
    assert_eq!(gray(&mut ws), [0.0, 0.25, 0.5]);

    let next = |count: usize| json!({"clientId": "fea", "nodeId": "mesh", "primitiveIndex": 0, "scalars": (vec![20; count])});
    send(&mut ws, METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS, next(3));
    assert_eq!(gray(&mut ws), [1.0; 3]);
    let error = refusal(&mut ws, METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS, next(2));
    assert!(error.contains("2 scalars"), "{error}");
}

#[test]
fn strips_and_fans_have_one_front_side_and_items_have_their_colors() {
    let mut ws = part();
    let square = json!([0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0]);
    let strip = json!({"kind": "triangleStrip", "coordinates": square});
    let fan = json!({"kind": "triangleFan", "coordinates": square, "indices": [0, 1, 3, 2]});
    for primitive in [strip, fan] {
        let two = json!({"colorBinding": "perItem", "colors": [1, 0, 0, 1, 0, 0, 1, 1]});
        let colors = corner_colors(&mut ws, &with(primitive, two));
        assert_eq!(colors[..3], [[1.0, 0.0, 0.0, 1.0]; 3]);
        assert_eq!(colors[3..], [BLUE; 3]);
        let shown = drawn(&mut ws);
        let DrawnShape::Triangles(all) = &shown[0].shape else {
            panic!("expected triangles")
        };
        for [a, b, c] in all.iter().map(|corners| corners.map(|corner| corner.at)) {
            let turn = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            assert_eq!(turn, 1.0, "the front side is up: {a:?} {b:?} {c:?}");
        }
    }
}

#[test]
fn a_surface_of_the_model_follows_its_key_and_an_unknown_key_is_refused() {
    let mut ws = part();
    let cube = json!({"kind": "block", "min": [-1, -1, -1], "max": [1, 1, 1]});
    let handle = send(&mut ws, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    send(&mut ws, METHOD_FEATURES_ADD, base);
    let body = send(&mut ws, METHOD_BODY_LIST, json!({}))["bodies"][0]["key"].clone();
    let surface = json!({"kind": "surface", "bodyKey": body});
    let moved = json!({"id": "ghost", "selectable": true, "primitives": [surface],
        "transform": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 5, 0, 0, 0, 1]});
    send(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_SET,
        json!({"clientId": "ghost", "nodes": [moved]}),
    );
    let line = [[0.25, 0.5, 10.0], [0.0, 0.0, -1.0]];
    let pick = ws
        .pick_client_graphics(line, &ALL, [0.0; 2])
        .unwrap()
        .unwrap();
    assert_eq!(pick.point, [0.25, 0.5, 6.0]);

    let unknown = group(&json!({"kind": "surface", "bodyKey": "beef"}));
    let error = refusal(&mut ws, METHOD_CLIENT_GRAPHICS_SET, unknown);
    assert!(error.contains("beef"), "{error}");
}

#[test]
fn interaction_graphics_are_not_in_the_list_and_go_away_on_clear() {
    let mut ws = part();
    let nodes = json!([{"id": "band", "selectable": true, "primitives": [triangle()]}]);
    let update = |lane: &str| json!({"lane": lane, "nodes": nodes});
    send(
        &mut ws,
        METHOD_INTERACTION_GRAPHICS_UPDATE,
        update("overlay"),
    );
    send(
        &mut ws,
        METHOD_INTERACTION_GRAPHICS_UPDATE,
        update("overlay"),
    );
    let shown = drawn(&mut ws);
    assert_eq!(shown.len(), 1, "an update replaces its lane");
    assert!(shown[0].on_top);
    let listed = send(&mut ws, METHOD_CLIENT_GRAPHICS_LIST, json!({}));
    assert_eq!(listed["groups"], json!([]));
    assert!(
        ws.pick_client_graphics(DOWN, &ALL, [0.1, 0.0])
            .unwrap()
            .is_none()
    );
    let error = refusal(
        &mut ws,
        METHOD_INTERACTION_GRAPHICS_UPDATE,
        update("persistent"),
    );
    assert!(error.contains("persistent"), "{error}");
    send(&mut ws, METHOD_INTERACTION_GRAPHICS_CLEAR, json!({}));
    assert!(drawn(&mut ws).is_empty());
}

#[test]
fn graphics_that_cannot_be_drawn_are_refused_by_name() {
    let mut ws = part();
    let cases = [
        (json!({"kind": "image", "imagePath": "a.png"}), "image"),
        (json!({"kind": "blob"}), "blob"),
        (
            json!({"kind": "triangles", "coordinates": [0, 0]}),
            "2 coordinates",
        ),
        (
            json!({"kind": "lines", "coordinates": [0, 0, 0]}),
            "1 corners",
        ),
        (with(triangle(), json!({"indices": [0, 1, 3]})), "index 3"),
        (
            with(triangle(), json!({"colors": [1, 0, 0, 1]})),
            "4 color cells",
        ),
        (
            with(triangle(), json!({"color": [2, 0, 0, 1]})),
            "color cell 2",
        ),
        (with(triangle(), json!({"mapperName": "none"})), "none"),
        (with(triangle(), json!({"lineType": "wavy"})), "wavy"),
        (json!({"kind": "text", "text": "A"}), "anchor"),
        (
            json!({"kind": "surface", "transientKey": 7}),
            "transientKey 7",
        ),
    ];
    for (primitive, needle) in cases {
        let error = refusal(&mut ws, METHOD_CLIENT_GRAPHICS_SET, group(&primitive));
        assert!(error.contains(needle), "{primitive}: {error}");
    }
    let groups = [
        (
            with(group(&triangle()), json!({"lane": "document"})),
            "document",
        ),
        (
            with(group(&triangle()), json!({"clientId": " "})),
            "clientId",
        ),
        (
            json!({"clientId": "a", "nodes": [{"transform": [1, 2]}]}),
            "2 cells",
        ),
        (
            json!({"clientId": "a", "nodes": [{"componentKey": "x"}]}),
            "componentKey",
        ),
    ];
    for (args, needle) in groups {
        let error = refusal(&mut ws, METHOD_CLIENT_GRAPHICS_SET, args);
        assert!(error.contains(needle), "{needle}: {error}");
    }
    let mut empty = Workspace::new(MemoryDocumentFiles::default());
    let error = refusal(&mut empty, METHOD_CLIENT_GRAPHICS_SET, group(&triangle()));
    assert!(error.contains("no document is active"), "{error}");
}

#[test]
fn a_shown_legend_has_the_colors_of_its_registered_mapper() {
    let mut ws = part();
    let mapper = json!({"values": [0, 10], "colors": [1, 0, 0, 1, 0, 0, 1, 1]});
    send(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_REGISTER_MAPPER,
        json!({"name": "t", "mapper": mapper}),
    );
    let legend = |more: Value| {
        let base = json!({"id": "a", "title": "Heat", "mapperName": "t", "min": 0, "max": 10});
        json!({"legend": with(base, more)})
    };
    send(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_SET_LEGEND,
        legend(json!({})),
    );
    let shown = ws.shown_viewport_legends(&TestTheme);
    let (_, bar) = &shown[0];
    assert_eq!((bar[0], bar[bar.len() - 1]), ([1.0, 0.0, 0.0, 1.0], BLUE));
    send(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_SET_LEGEND,
        legend(json!({"discreteBands": 3})),
    );
    let bands = ws.shown_viewport_legends(&TestTheme)[0].1.clone();
    assert_eq!((bands.len(), bands[1]), (3, [0.5, 0.0, 0.5, 1.0]));
    send(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_SET_LEGEND,
        legend(json!({"visible": false})),
    );
    assert!(ws.shown_viewport_legends(&TestTheme).is_empty());
    for (more, needle) in [
        (json!({"logScale": true}), "logScale"),
        (json!({"tickCount": 1000}), "tickCount 1000"),
        (json!({"min": 20}), "min 20"),
        (json!({"mapperName": "x"}), "mapperName"),
    ] {
        let error = refusal(&mut ws, METHOD_CLIENT_GRAPHICS_SET_LEGEND, legend(more));
        assert!(error.contains(needle), "{error}");
    }
    send(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_DELETE_LEGEND,
        json!({"id": "a"}),
    );
    let gone = refusal(
        &mut ws,
        METHOD_CLIENT_GRAPHICS_DELETE_LEGEND,
        json!({"id": "a"}),
    );
    assert!(gone.contains("expected a legend"), "{gone}");
}
