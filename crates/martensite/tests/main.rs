// SPDX-License-Identifier: GPL-2.0-only

#[allow(dead_code)]
#[path = "../../model/tests/common/document_snapshot.rs"]
mod document_snapshot;

mod circular_pattern_replay;
mod circumcircle;
mod coil;
mod connecting_rod_draft;
mod connecting_rod_fillet;
mod decal;
mod derive;
mod emboss;
mod fillet_history_probe;
mod freeform_box_replay;
mod freeform_cylinder_replay;
mod freeform_plane_replay;
mod freeform_quadball_replay;
mod freeform_sphere_replay;
mod freeform_thicken_replay;
mod freeform_torus_replay;
mod go_spline_recipe;
mod hole_history_probe;
mod imate_replay;
mod import;
mod mirror_cuts_replay;
mod mirror_replay;
mod offset_from_cone_extrude;
mod placement_preview;
mod planar_curve_boundary;
#[path = "planar_intersections.rs"]
mod planar_intersections;
mod planar_pick;
mod planar_spline;
mod primary_surfaces_m49;
mod prism;
mod profile_regions;
mod release_probe;
mod repair_bodies;
mod revolve;
mod rib;
mod sketch_curve_incidences;
mod sketch_display;
mod sketch_driven_pattern_replay;
mod sketch_prism;
mod sketch_projection;
mod surfacing_advanced_ops;
mod surfacing_align_rebuild;
mod surfacing_curve_tools;
mod surfacing_curves;
mod surfacing_cv_transforms_symmetry;
mod surfacing_display_perf;
mod surfacing_fillets_blends;
mod surfacing_mesh_to_nurbs;
mod surfacing_step7b_features;
mod surfacing_subd;
mod surfacing_trim_extend;
mod sweep_helical_spring;
mod symmetric_taper_extrude;
mod taper_apex_extrude;
mod tilted_arc_profile;
mod unwrap;
mod wrapped_cylinder;
