// SPDX-License-Identifier: GPL-2.0-only
//! Desktop boundary for Part Modify/Surface/Pattern/Freeform/Author GUI action dispatch.

macro_rules! for_each_part_gui_work_method {
    ($callback:path $(, $arg:tt)*) => {
        $callback! {
            $($arg,)*
            (hole_from_gui, GuiHoleAction, "hole"),
            (slot_from_gui, GuiSlotAction, "slot"),
            (combine_from_gui, GuiCombineAction, "combine"),
            (draft_from_gui, GuiDraftAction, "draft"),
            (thread_from_gui, GuiThreadAction, "thread"),
            (delete_face_from_gui, GuiDeleteFaceAction, "delete face"),
            (replace_face_from_gui, GuiReplaceFaceAction, "replace face"),
            (thicken_offset_from_gui, GuiThickenOffsetAction, "thicken/offset"),
            (stitch_from_gui, GuiStitchAction, "stitch"),
            (direct_edit_from_gui, GuiDirectEditAction, "direct edit"),
            (split_from_gui, GuiSplitAction, "split"),
            (surface_trim_from_gui, GuiSurfaceTrimAction, "surface trim"),
            (sculpt_from_gui, GuiSculptAction, "sculpt"),
            (mark_from_gui, GuiMarkAction, "mark"),
            (finish_from_gui, GuiFinishAction, "finish"),
            (imate_from_gui, GuiIMateAction, "iMate"),
            (export_objects_from_gui, GuiExportObjectsAction, "Export Objects"),
            (extract_ifeature_from_gui, GuiExtractIFeatureAction, "Extract iFeature"),
            (content_center_feature_from_gui, GuiContentCenterAction, "content center feature"),
            (insert_ifeature_from_gui, GuiInsertIFeatureAction, "Insert iFeature"),
            (ruled_surface_from_gui, GuiRuledSurfaceAction, "ruled surface"),
            (ucs_from_gui, GuiUcsAction, "ucs"),
            (sketch_coord_from_gui, GuiSketchCoordAction, "sketch coordinate system"),
            (work_plane_from_gui, GuiWorkPlaneAction, "work plane"),
            (spatial_sketch_from_gui, GuiSpatialSketchAction, "spatial sketch"),
            (extend_surface_from_gui, GuiExtendSurfaceAction, "extend surface"),
            (boundary_patch_from_gui, GuiBoundaryPatchAction, "boundary patch"),
            (mirror_from_gui, GuiMirrorAction, "mirror"),
            (assembly_constraint_from_gui, GuiAssemblyConstraintAction, "assembly constraint"),
            (assembly_joint_from_gui, GuiAssemblyJointAction, "assembly joint"),
            (assembly_in_place_from_gui, GuiAssemblyInPlaceAction, "assembly in-place"),
            (assembly_mirror_from_gui, GuiAssemblyMirrorAction, "assembly mirror"),
            (assembly_pattern_from_gui, GuiAssemblyPatternAction, "assembly pattern"),
            (fit_mesh_face_from_gui, GuiFitMeshFaceAction, "fit mesh face"),
            (simplify_from_gui, GuiSimplifyAction, "simplify"),
            (rectangular_pattern_from_gui, GuiRectangularPatternAction, "rectangular pattern"),
            (circular_pattern_from_gui, GuiCircularPatternAction, "circular pattern"),
            (sketch_driven_pattern_from_gui, GuiSketchDrivenPatternAction, "sketch driven pattern"),
            (copy_object_from_gui, GuiCopyObjectAction, "copy object"),
            (bend_part_from_gui, GuiBendPartAction, "bend part"),
            (freeform_box_from_gui, GuiFreeformBoxAction, "freeform box"),
            (freeform_sphere_from_gui, GuiFreeformSphereAction, "freeform sphere"),
            (freeform_cylinder_from_gui, GuiFreeformCylinderAction, "freeform cylinder"),
            (freeform_torus_from_gui, GuiFreeformTorusAction, "freeform torus"),
            (freeform_quadball_from_gui, GuiFreeformQuadballAction, "freeform quadball"),
            (freeform_plane_from_gui, GuiFreeformPlaneAction, "freeform plane"),
            (freeform_thicken_from_gui, GuiFreeformThickenAction, "freeform thicken"),
            (freeform_flatten_from_gui, GuiFreeformFlattenAction, "freeform flatten"),
            (freeform_from_gui, GuiFreeformAction, "freeform"),
            (repair_bodies_from_gui, GuiRepairBodiesAction, "repair bodies"),
            (ipart_from_gui, GuiIpartAction, "ipart"),
            (shape_generator_from_gui, GuiShapeGeneratorAction, "shape generator"),
            (fillet_v2_from_gui, GuiFilletV2Action, "fillet"),
            (chamfer_v2_from_gui, GuiChamferV2Action, "chamfer"),
            (shell_v2_from_gui, GuiShellV2Action, "shell"),
            (view_visibility_from_gui, GuiViewVisibilityAction, "view visibility"),
        }
    };
}

macro_rules! emit_hole_work_methods {
    ($(($method:ident, $action:ident, $label:literal)),* $(,)?) => {
        $(
            #[doc = concat!("Dispatch a ", $label, " GUI action.")]
            fn $method(&mut self, action: oblikovati_gui::$action) -> Result<bool, String> {
                Err(format!("{} {action:?}: expected a certified part owner", $label))
            }
        )*
    };
}

macro_rules! emit_forward_hole_work_methods {
    ($owner:ident, $(($method:ident, $action:ident, $label:literal)),* $(,)?) => {
        $(
            fn $method(&mut self, action: oblikovati_gui::$action) -> Result<bool, String> {
                self.$owner.$method(action)
            }
        )*
    };
}

macro_rules! hole_work_methods {
    () => {
        crate::work_hole::for_each_part_gui_work_method!(crate::work_hole::emit_hole_work_methods);
    };
}

macro_rules! forward_hole_work_methods {
    ($owner:ident) => {
        crate::work_hole::for_each_part_gui_work_method!(
            crate::work_hole::emit_forward_hole_work_methods,
            $owner
        );
    };
}

pub(crate) use emit_forward_hole_work_methods;
pub(crate) use emit_hole_work_methods;
pub(crate) use for_each_part_gui_work_method;
pub(crate) use forward_hole_work_methods;
pub(crate) use hole_work_methods;
