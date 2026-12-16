// SPDX-License-Identifier: GPL-2.0-only
//! Per-feature black-box `BddArea::SolidModel` test targets for all 87 pinned `solid-model` suites (#4305).

use oblikovati_bdd::{BddArea, run_area_feature_scenarios};

macro_rules! solid_model_feature_test {
    ($fn_name:ident, $feature:literal) => {
        #[test]
        fn $fn_name() {
            run_area_feature_scenarios(BddArea::SolidModel, $feature)
                .expect(concat!("solid-model black-box BDD: ", $feature));
        }
    };
}

solid_model_feature_test!(
    solid_model_scenarios_bend_part,
    "bend-part/bend-part.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_boundary_patch,
    "boundary-patch/boundary-patch.feature"
);
solid_model_feature_test!(solid_model_scenarios_chamfer, "chamfer/chamfer.feature");
solid_model_feature_test!(
    solid_model_scenarios_circular_pattern,
    "circular-pattern/circular-pattern.feature"
);
solid_model_feature_test!(solid_model_scenarios_coil, "coil/coil.feature");
solid_model_feature_test!(solid_model_scenarios_combine, "combine/combine.feature");
solid_model_feature_test!(
    solid_model_scenarios_content_center_feature,
    "content-center-feature/content-center-feature.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_copy_object,
    "copy-object/copy-object.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_create_ipart,
    "create-ipart/create-ipart.feature"
);
solid_model_feature_test!(solid_model_scenarios_decal, "decal/decal.feature");
solid_model_feature_test!(
    solid_model_scenarios_delete_face,
    "delete-face/delete-face.feature"
);
solid_model_feature_test!(solid_model_scenarios_derive, "derive/derive.feature");
solid_model_feature_test!(
    solid_model_scenarios_direct_edit,
    "direct-edit/direct-edit.feature"
);
solid_model_feature_test!(solid_model_scenarios_draft, "draft/draft.feature");
solid_model_feature_test!(
    solid_model_scenarios_edit_factory_scope,
    "edit-factory-scope/edit-factory-scope.feature"
);
solid_model_feature_test!(solid_model_scenarios_emboss, "emboss/emboss.feature");
solid_model_feature_test!(
    solid_model_scenarios_export_objects,
    "export-objects/export-objects.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_extend_surface,
    "extend-surface/extend-surface.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_extract_ifeature,
    "extract-ifeature/extract-ifeature.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_extrusion,
    "extrusion/extrusion.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_feature_properties,
    "feature-properties/feature-properties.feature"
);
solid_model_feature_test!(solid_model_scenarios_fillet, "fillet/fillet.feature");
solid_model_feature_test!(solid_model_scenarios_finish, "finish/finish.feature");
solid_model_feature_test!(
    solid_model_scenarios_fit_mesh_face,
    "fit-mesh-face/fit-mesh-face.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_add_distance,
    "freeform-add-distance/freeform-add-distance.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_align_form,
    "freeform-align-form/freeform-align-form.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_box,
    "freeform-box/freeform-box.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_bridge,
    "freeform-bridge/freeform-bridge.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_convert,
    "freeform-convert/freeform-convert.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_crease_edges,
    "freeform-crease-edges/freeform-crease-edges.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_cylinder,
    "freeform-cylinder/freeform-cylinder.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_edit_form,
    "freeform-edit-form/freeform-edit-form.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_face,
    "freeform-face/freeform-face.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_flatten,
    "freeform-flatten/freeform-flatten.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_insert_edge,
    "freeform-insert-edge/freeform-insert-edge.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_make_uniform,
    "freeform-make-uniform/freeform-make-uniform.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_match_edge,
    "freeform-match-edge/freeform-match-edge.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_merge_edges,
    "freeform-merge-edges/freeform-merge-edges.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_mirror,
    "freeform-mirror/freeform-mirror.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_plane,
    "freeform-plane/freeform-plane.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_quadball,
    "freeform-quadball/freeform-quadball.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_select_through,
    "freeform-select-through/freeform-select-through.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_sphere,
    "freeform-sphere/freeform-sphere.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_subdivide,
    "freeform-subdivide/freeform-subdivide.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_symmetry,
    "freeform-symmetry/freeform-symmetry.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_thicken,
    "freeform-thicken/freeform-thicken.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_toggle_smooth,
    "freeform-toggle-smooth/freeform-toggle-smooth.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_toggle_translucent,
    "freeform-toggle-translucent/freeform-toggle-translucent.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_torus,
    "freeform-torus/freeform-torus.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_freeform_weld_vertices,
    "freeform-weld-vertices/freeform-weld-vertices.feature"
);
solid_model_feature_test!(solid_model_scenarios_hole, "hole/hole.feature");
solid_model_feature_test!(
    solid_model_scenarios_ifeature_boss_round,
    "ifeature-boss-round/ifeature-boss-round.feature"
);
solid_model_feature_test!(solid_model_scenarios_imate, "imate/imate.feature");
solid_model_feature_test!(solid_model_scenarios_import, "import/import.feature");
solid_model_feature_test!(
    solid_model_scenarios_insert_ifeature,
    "insert-ifeature/insert-ifeature.feature"
);
solid_model_feature_test!(solid_model_scenarios_loft, "loft/loft.feature");
solid_model_feature_test!(solid_model_scenarios_mark, "mark/mark.feature");
solid_model_feature_test!(solid_model_scenarios_mirror, "mirror/mirror.feature");
solid_model_feature_test!(
    solid_model_scenarios_move_bodies,
    "move-bodies/move-bodies.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_profile_selection,
    "profile-selection/profile-selection.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_projection_fixtures,
    "projection-fixtures/projection-fixtures.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_rectangular_pattern,
    "rectangular-pattern/rectangular-pattern.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_repair_bodies,
    "repair-bodies/repair-bodies.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_replace_face,
    "replace-face/replace-face.feature"
);
solid_model_feature_test!(solid_model_scenarios_revolve, "revolve/revolve.feature");
solid_model_feature_test!(solid_model_scenarios_rib, "rib/rib.feature");
solid_model_feature_test!(
    solid_model_scenarios_ruled_surface,
    "ruled-surface/ruled-surface.feature"
);
solid_model_feature_test!(solid_model_scenarios_sculpt, "sculpt/sculpt.feature");
solid_model_feature_test!(
    solid_model_scenarios_shape_generator,
    "shape-generator/shape-generator.feature"
);
solid_model_feature_test!(solid_model_scenarios_shell, "shell/shell.feature");
solid_model_feature_test!(solid_model_scenarios_simplify, "simplify/simplify.feature");
solid_model_feature_test!(
    solid_model_scenarios_sketch_driven_pattern,
    "sketch-driven-pattern/sketch-driven-pattern.feature"
);
solid_model_feature_test!(solid_model_scenarios_slot, "slot/slot.feature");
solid_model_feature_test!(solid_model_scenarios_split, "split/split.feature");
solid_model_feature_test!(solid_model_scenarios_stitch, "stitch/stitch.feature");
solid_model_feature_test!(
    solid_model_scenarios_surface_trim,
    "surface-trim/surface-trim.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_sweep_helical_spring,
    "sweep-helical-spring/spring.feature"
);
solid_model_feature_test!(solid_model_scenarios_sweep, "sweep/sweep.feature");
solid_model_feature_test!(
    solid_model_scenarios_thicken_offset,
    "thicken-offset/thicken-offset.feature"
);
solid_model_feature_test!(solid_model_scenarios_thread, "thread/thread.feature");
solid_model_feature_test!(solid_model_scenarios_unwrap, "unwrap/unwrap.feature");
solid_model_feature_test!(
    solid_model_scenarios_user_coordinate_system,
    "user-coordinate-system/user-coordinate-system.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_viewport_feature_interaction,
    "viewport-feature-interaction/viewport-feature-interaction.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_viewport_feature_picking,
    "viewport-feature-picking/viewport-feature-picking.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_work_axis,
    "work-axis/work-axis.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_work_plane,
    "work-plane/work-plane.feature"
);
solid_model_feature_test!(
    solid_model_scenarios_work_point,
    "work-point/work-point.feature"
);
