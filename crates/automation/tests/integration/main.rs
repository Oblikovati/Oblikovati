// SPDX-License-Identifier: GPL-2.0-only

#[allow(dead_code)]
#[path = "draft/harness.rs"]
mod draft_harness;

#[allow(dead_code)]
#[path = "support/dispatch_wakeup.rs"]
mod dispatch_wakeup;

#[allow(dead_code)]
#[path = "support/selection_sink.rs"]
mod selection_sink;

mod addin_ui_v0_168;
mod assembly_api;
mod blend_face_selection;
mod body_brep;
mod chamfer_modes;
mod coil_4359_4360;
mod combine_and_thin_feature;
mod cut_split_4365;
mod dispatch;
mod draft;
mod drawing_api_extended;
mod extrude_curved_face_geom;
mod extrude_end_conditions;
mod extrude_face_geom;
mod feature_geom_parity;
mod fillet_tangent_and_diagnostics;
mod pattern_mirror_sources_4367;
mod queries;
mod selection_events;
mod sketch3d_api;
mod sketch_doc_browser_api;
mod sweep_paths_and_helix;
mod themes;
mod thin_revolve_and_sweep;
mod wave3a_apis;
mod wave3b_apis;
mod wave3c_apis;
mod wave3d_apis;
mod work_plane_uniformity;
