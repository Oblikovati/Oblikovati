// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    a11y::A11yNode,
    nested_weston::{move_to_display, parse_window},
};

const GRAPH: &str = "Weston scene graph at 31462.116165486:

Layer 4 (pos 0x80000000):
\tView 0 (role (null), PID 70, surface ID 17, panel for output screen0, 0x62c777ca4f00):
\t\tposition: (0, 0) -> (1440, 32)
Layer 5 (pos 0x50000000):
\tView 0 (role xdg_toplevel, PID 95, surface ID 5, top-level window 'Oblikovati' of org.oblikovati.Oblikovati, 0x62c777f6d5c0):
\t\tposition: (-8, 32) -> (1432, 932)
\t\t[fully opaque]
";

#[test]
fn the_scene_graph_gives_the_window_of_the_process() {
    let window = parse_window(GRAPH, 95).unwrap().unwrap();
    assert_eq!(window.title, "Oblikovati");
    assert_eq!(window.bounds, [-8, 32, 1440, 900]);
    assert_eq!(parse_window(GRAPH, 9), Ok(None));
    let refusal = parse_window(&GRAPH.replace("(-8, 32)", "unknown"), 95).unwrap_err();
    assert!(refusal.contains("unknown"), "{refusal}");
}

#[test]
fn widgets_move_from_the_window_to_the_display() {
    let window = parse_window(GRAPH, 95).unwrap().unwrap();
    let mut nodes = [A11yNode {
        name: "New Part".into(),
        role: "button".into(),
        bounds: Some([10, 20, 100, 30]),
        enabled: true,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    }];
    move_to_display(&mut nodes, &window);
    assert_eq!(nodes[0].bounds, Some([2, 52, 100, 30]));
}
