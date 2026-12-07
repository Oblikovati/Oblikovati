// SPDX-License-Identifier: GPL-2.0-only
//! Viewport legend, scalar update, and browser node status round-trip tests for v0.168.0 (#4261).

use super::part_workspace;
use oblikovati_api::{
    client::Client,
    types::{
        BROWSER_STATUS_STALE, COLORMAP_PLASMA, COLORMAP_VIRIDIS, LEGEND_LOWER_RIGHT,
        LEGEND_UPPER_LEFT, OVERLAY_ROLE_LOAD,
    },
    wire::*,
};
use oblikovati_automation::FileHost;

#[test]
fn viewport_legends_update_scalars_and_browser_node_status_round_trip() {
    let (mut files, mut guids) = part_workspace("/tmp/v0168-graphics.ipt");
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));

    client
        .graphics()
        .set(&SetClientGraphicsArgs {
            client_id: "fea.stress".into(),
            nodes: Some(vec![GraphicsNode {
                id: "mesh0".into(),
                primitives: Some(vec![GraphicsPrimitive {
                    kind: "triangles".into(),
                    coordinates: Some(vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]),
                    indices: Some(vec![0, 1, 2]),
                    scalars: Some(vec![10.0, 20.0, 30.0]),
                    mapper_name: COLORMAP_VIRIDIS.into(),
                    color_role: OVERLAY_ROLE_LOAD,
                    label_capsule: true,
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
            ..Default::default()
        })
        .expect("set client graphics");

    client
        .graphics()
        .update_scalars(&UpdateClientGraphicsScalarsArgs {
            client_id: "fea.stress".into(),
            node_id: "mesh0".into(),
            primitive_index: 0,
            scalars: Some(vec![15.0, 45.0, 90.0]),
            mapper_name: COLORMAP_PLASMA.into(),
        })
        .expect("update scalars");

    client
        .graphics()
        .set_legend(&SetViewportLegendArgs {
            legend: ViewportLegendSpec {
                id: "leg.stress".into(),
                client_id: "fea.stress".into(),
                title: "Von Mises Stress".into(),
                unit: "MPa".into(),
                mapper_name: COLORMAP_VIRIDIS.into(),
                min: 0.0,
                max: 238.4,
                show_peak: true,
                ..Default::default()
            },
        })
        .expect("set legend 1");
    client
        .graphics()
        .set_legend(&SetViewportLegendArgs {
            legend: ViewportLegendSpec {
                id: "leg.disp".into(),
                title: "Displacement".into(),
                unit: "mm".into(),
                mapper_name: COLORMAP_PLASMA.into(),
                min: 0.0,
                max: 1.2,
                placement: LEGEND_UPPER_LEFT,
                ..Default::default()
            },
        })
        .expect("set legend 2");

    let legends = client
        .graphics()
        .legends()
        .expect("list legends")
        .legends
        .expect("legends");
    assert_eq!(legends.len(), 2);
    assert_eq!(legends[0].placement, LEGEND_LOWER_RIGHT);
    assert_eq!(legends[1].placement, LEGEND_UPPER_LEFT);

    client
        .graphics()
        .delete_legend(&DeleteViewportLegendArgs {
            id: "leg.stress".into(),
        })
        .expect("delete legend");
    let remaining = client
        .graphics()
        .legends()
        .expect("list legends after delete")
        .legends
        .expect("legends");
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, "leg.disp");

    client
        .browser()
        .set_pane(&SetBrowserPaneArgs {
            pane: BrowserPaneSpec {
                id: "fea.tree".into(),
                title: "FEA Study".into(),
                nodes: Some(vec![BrowserNodeSpec {
                    id: "load1".into(),
                    label: "Force 500 N".into(),
                    status: BROWSER_STATUS_STALE,
                    badge_text: "500 N".into(),
                    highlight_refs: Some(vec!["face/1".into()]),
                    ..Default::default()
                }]),
            },
        })
        .expect("set browser pane with v0.168 status");
}
