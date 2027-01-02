// SPDX-License-Identifier: GPL-2.0-only
//! A flange tool makes more than one surface, and one undo removes all of them (#4405).

use crate::{host_caller::call, mass_rollup_host::create_document, seq_guids::SeqGuids};
use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{KIND_FILLET_FLANGE, KIND_PANEL_GAP, KIND_TUBE_FLANGE},
        *,
    },
};
use oblikovati_storage::NativeDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// Two flat plates that meet at x = 6 cm.
fn add_plates(host: &dyn Caller) {
    for x in [0, 6] {
        let rows =
            [0, 2, 4, 6].map(|y| json!([[x, y, 0], [x + 2, y, 0], [x + 4, y, 0], [x + 6, y, 0]]));
        let feature = json!({"kind": "networkSurface", "args": {"uCurves": rows}});
        call(host, METHOD_FEATURES_ADD, feature);
    }
}

fn body_count(host: &dyn Caller) -> usize {
    let bodies = call(host, METHOD_BODY_LIST, json!({}));
    bodies["bodies"].as_array().unwrap().len()
}

/// The edge of a plate on the line x = 6 cm, as an argument.
fn common_edge(host: &dyn Caller, body: usize) -> Value {
    let bodies = call(host, METHOD_BODY_LIST, json!({}));
    let keys = bodies["bodies"][body]["edgeKeys"].as_array().unwrap();
    let is_common = |key: &&Value| {
        let args =
            json!({"bodyIndex": body, "edgeKey": key, "mode": EDGE_EVAL_POINT, "inputs": [0.5]});
        let read = call(host, METHOD_BODY_EDGE_EVALUATE, args);
        let middle: Vec<f64> = serde_json::from_value(read["points"].clone()).unwrap();
        (middle[0] - 6.0).abs() < 1e-9
    };
    let key = keys.iter().find(is_common).expect("an edge at x = 6 cm");
    json!([{ "referenceKey": key }])
}

#[test]
fn one_undo_removes_each_surface_of_a_flange_tool() {
    let mut ws = Workspace::new(NativeDocumentFiles);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
    create_document(&host, "part", "Flanges");
    add_plates(&host);
    let [left, right] = [0, 1].map(|body| common_edge(&host, body));
    let side = json!({"contactCurves": left});
    let gap = json!({"primaryCurves": left, "secondaryCurves": right});
    let tools = [
        (KIND_FILLET_FLANGE, &side, 4),
        (KIND_TUBE_FLANGE, &side, 4),
        (KIND_PANEL_GAP, &gap, 6),
    ];
    for (kind, args, with_tool) in tools {
        call(
            &host,
            METHOD_FEATURES_ADD,
            json!({"kind": kind, "args": args}),
        );
        assert_eq!(body_count(&host), with_tool, "{kind}");
        call(&host, METHOD_TRANSACTION_UNDO, json!({}));
        assert_eq!(body_count(&host), 2, "{kind} after one undo");
    }
}
