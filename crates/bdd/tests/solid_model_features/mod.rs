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

solid_model_feature_test!(sm_bend_part, "bend-part/bend-part.feature");
solid_model_feature_test!(sm_boundary_patch, "boundary-patch/boundary-patch.feature");
solid_model_feature_test!(sm_chamfer, "chamfer/chamfer.feature");
solid_model_feature_test!(
    sm_circular_pattern,
    "circular-pattern/circular-pattern.feature"
);
solid_model_feature_test!(sm_coil, "coil/coil.feature");
solid_model_feature_test!(sm_combine, "combine/combine.feature");
solid_model_feature_test!(
    sm_content_center_feature,
    "content-center-feature/content-center-feature.feature"
);
solid_model_feature_test!(sm_copy_object, "copy-object/copy-object.feature");
solid_model_feature_test!(sm_create_ipart, "create-ipart/create-ipart.feature");
solid_model_feature_test!(sm_decal, "decal/decal.feature");
solid_model_feature_test!(sm_delete_face, "delete-face/delete-face.feature");
solid_model_feature_test!(sm_derive, "derive/derive.feature");
solid_model_feature_test!(sm_direct_edit, "direct-edit/direct-edit.feature");
solid_model_feature_test!(sm_draft, "draft/draft.feature");
solid_model_feature_test!(
    sm_edit_factory_scope,
    "edit-factory-scope/edit-factory-scope.feature"
);
solid_model_feature_test!(sm_emboss, "emboss/emboss.feature");
solid_model_feature_test!(sm_export_objects, "export-objects/export-objects.feature");
solid_model_feature_test!(sm_extend_surface, "extend-surface/extend-surface.feature");
solid_model_feature_test!(
    sm_extract_ifeature,
    "extract-ifeature/extract-ifeature.feature"
);
solid_model_feature_test!(sm_extrusion, "extrusion/extrusion.feature");
solid_model_feature_test!(
    sm_feature_properties,
    "feature-properties/feature-properties.feature"
);
solid_model_feature_test!(sm_fillet, "fillet/fillet.feature");
solid_model_feature_test!(sm_finish, "finish/finish.feature");
solid_model_feature_test!(sm_fit_mesh_face, "fit-mesh-face/fit-mesh-face.feature");
solid_model_feature_test!(
    sm_freeform_add_distance,
    "freeform-add-distance/freeform-add-distance.feature"
);
solid_model_feature_test!(
    sm_freeform_align_form,
    "freeform-align-form/freeform-align-form.feature"
);
solid_model_feature_test!(sm_freeform_box, "freeform-box/freeform-box.feature");
solid_model_feature_test!(
    sm_freeform_bridge,
    "freeform-bridge/freeform-bridge.feature"
);
solid_model_feature_test!(
    sm_freeform_convert,
    "freeform-convert/freeform-convert.feature"
);
solid_model_feature_test!(
    sm_freeform_crease_edges,
    "freeform-crease-edges/freeform-crease-edges.feature"
);
solid_model_feature_test!(
    sm_freeform_cylinder,
    "freeform-cylinder/freeform-cylinder.feature"
);
solid_model_feature_test!(
    sm_freeform_edit_form,
    "freeform-edit-form/freeform-edit-form.feature"
);
solid_model_feature_test!(sm_freeform_face, "freeform-face/freeform-face.feature");
solid_model_feature_test!(
    sm_freeform_flatten,
    "freeform-flatten/freeform-flatten.feature"
);
solid_model_feature_test!(
    sm_freeform_insert_edge,
    "freeform-insert-edge/freeform-insert-edge.feature"
);
solid_model_feature_test!(
    sm_freeform_make_uniform,
    "freeform-make-uniform/freeform-make-uniform.feature"
);
solid_model_feature_test!(
    sm_freeform_match_edge,
    "freeform-match-edge/freeform-match-edge.feature"
);
solid_model_feature_test!(
    sm_freeform_merge_edges,
    "freeform-merge-edges/freeform-merge-edges.feature"
);
solid_model_feature_test!(
    sm_freeform_mirror,
    "freeform-mirror/freeform-mirror.feature"
);
solid_model_feature_test!(sm_freeform_plane, "freeform-plane/freeform-plane.feature");
solid_model_feature_test!(
    sm_freeform_quadball,
    "freeform-quadball/freeform-quadball.feature"
);
solid_model_feature_test!(
    sm_freeform_select_through,
    "freeform-select-through/freeform-select-through.feature"
);
solid_model_feature_test!(
    sm_freeform_sphere,
    "freeform-sphere/freeform-sphere.feature"
);
solid_model_feature_test!(
    sm_freeform_subdivide,
    "freeform-subdivide/freeform-subdivide.feature"
);
solid_model_feature_test!(
    sm_freeform_symmetry,
    "freeform-symmetry/freeform-symmetry.feature"
);
solid_model_feature_test!(
    sm_freeform_thicken,
    "freeform-thicken/freeform-thicken.feature"
);
solid_model_feature_test!(
    sm_freeform_toggle_smooth,
    "freeform-toggle-smooth/freeform-toggle-smooth.feature"
);
solid_model_feature_test!(
    sm_freeform_toggle_translucent,
    "freeform-toggle-translucent/freeform-toggle-translucent.feature"
);
solid_model_feature_test!(sm_freeform_torus, "freeform-torus/freeform-torus.feature");
solid_model_feature_test!(
    sm_freeform_weld_vertices,
    "freeform-weld-vertices/freeform-weld-vertices.feature"
);
solid_model_feature_test!(sm_hole, "hole/hole.feature");
solid_model_feature_test!(
    sm_ifeature_boss_round,
    "ifeature-boss-round/ifeature-boss-round.feature"
);
solid_model_feature_test!(sm_imate, "imate/imate.feature");
solid_model_feature_test!(sm_import, "import/import.feature");
solid_model_feature_test!(
    sm_insert_ifeature,
    "insert-ifeature/insert-ifeature.feature"
);
solid_model_feature_test!(sm_loft, "loft/loft.feature");
solid_model_feature_test!(sm_mark, "mark/mark.feature");
solid_model_feature_test!(sm_mirror, "mirror/mirror.feature");
solid_model_feature_test!(sm_move_bodies, "move-bodies/move-bodies.feature");
solid_model_feature_test!(
    sm_profile_selection,
    "profile-selection/profile-selection.feature"
);
solid_model_feature_test!(
    sm_projection_fixtures,
    "projection-fixtures/projection-fixtures.feature"
);
solid_model_feature_test!(
    sm_rectangular_pattern,
    "rectangular-pattern/rectangular-pattern.feature"
);
solid_model_feature_test!(sm_repair_bodies, "repair-bodies/repair-bodies.feature");
solid_model_feature_test!(sm_replace_face, "replace-face/replace-face.feature");
solid_model_feature_test!(sm_revolve, "revolve/revolve.feature");
solid_model_feature_test!(sm_rib, "rib/rib.feature");
solid_model_feature_test!(sm_ruled_surface, "ruled-surface/ruled-surface.feature");
solid_model_feature_test!(sm_sculpt, "sculpt/sculpt.feature");
solid_model_feature_test!(
    sm_shape_generator,
    "shape-generator/shape-generator.feature"
);
solid_model_feature_test!(sm_shell, "shell/shell.feature");
solid_model_feature_test!(sm_simplify, "simplify/simplify.feature");
solid_model_feature_test!(
    sm_sketch_driven_pattern,
    "sketch-driven-pattern/sketch-driven-pattern.feature"
);
solid_model_feature_test!(sm_slot, "slot/slot.feature");
solid_model_feature_test!(sm_split, "split/split.feature");
solid_model_feature_test!(sm_stitch, "stitch/stitch.feature");
solid_model_feature_test!(sm_surface_trim, "surface-trim/surface-trim.feature");
solid_model_feature_test!(
    sm_sweep_helical_spring,
    "sweep-helical-spring/spring.feature"
);
solid_model_feature_test!(sm_sweep, "sweep/sweep.feature");
solid_model_feature_test!(sm_thicken_offset, "thicken-offset/thicken-offset.feature");
solid_model_feature_test!(sm_thread, "thread/thread.feature");
solid_model_feature_test!(sm_unwrap, "unwrap/unwrap.feature");
solid_model_feature_test!(
    sm_user_coordinate_system,
    "user-coordinate-system/user-coordinate-system.feature"
);
solid_model_feature_test!(
    sm_viewport_feature_interaction,
    "viewport-feature-interaction/viewport-feature-interaction.feature"
);
solid_model_feature_test!(
    sm_viewport_feature_picking,
    "viewport-feature-picking/viewport-feature-picking.feature"
);
solid_model_feature_test!(sm_work_axis, "work-axis/work-axis.feature");
solid_model_feature_test!(sm_work_plane, "work-plane/work-plane.feature");
solid_model_feature_test!(sm_work_point, "work-point/work-point.feature");
