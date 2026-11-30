// SPDX-License-Identifier: GPL-2.0-only
//! Datum operations on the owner-thread work contract.
macro_rules! datum_work_methods {
    () => {
        /// Create a datum; example: `work.create_offset_plane_from_gui(document, base, "50 mm")?`.
        fn create_offset_plane_from_gui(
            &mut self,
            document: u64,
            base: oblikovati_gui::GuiOffsetPlaneBase,
            offset: &str,
        ) -> Result<bool, String> {
            Err(format!("offset plane in document {document}, base {base:?}, offset {offset:?}: expected a datum owner"))
        }
        /// Validate an offset; example: `work.validate_offset_plane_from_gui(document, "50 mm")?`.
        fn validate_offset_plane_from_gui(&mut self, document: u64, offset: &str) -> Result<bool, String> {
            Err(format!("offset {offset:?} in document {document}: expected a datum owner"))
        }
        /// Read current reference overlays; example: `work.datum_planes()?` before presentation.
        fn datum_planes(&mut self) -> Result<crate::HeadDatumPlaneUpdate, String> {
            Ok(crate::HeadDatumPlaneUpdate::default())
        }
        /// Dispatch an interactive Work Axis action; example: `work.work_axis_from_gui(action)?`.
        fn work_axis_from_gui(
            &mut self,
            action: oblikovati_gui::GuiWorkAxisAction,
        ) -> Result<bool, String> {
            Err(format!("work axis {action:?}: expected a datum owner"))
        }
        /// Read visible user work axes for viewport projection; example: `work.work_axis_displays(bounds)`.
        fn work_axis_displays(
            &self,
            _bounds: Option<[[f64; 3]; 2]>,
        ) -> Vec<crate::HeadWorkAxisSegment> {
            Vec::new()
        }
        /// Defer heavy scene evaluation for one frame so the loading modal paints first.
        fn defer_scene_for_loading(&mut self) -> bool {
            false
        }
        /// Dismiss the document-loading modal once scene evaluation finishes.
        fn clear_document_loading(&mut self) {}
        /// Toggle the display and picking of user work planes for this desktop session.
        fn set_work_plane_overlays(&mut self, _visible: bool) -> bool {
            false
        }
        /// Dispatch a Work Point command action; example: `work.work_point_from_gui(action)?`.
        fn work_point_from_gui(
            &mut self,
            action: oblikovati_gui::GuiWorkPointAction,
        ) -> Result<bool, String> {
            Err(format!("work point {action:?}: expected a datum owner"))
        }
        /// Dispatch a Section View command action; example: `work.section_view_from_gui(action)?`.
        fn section_view_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSectionViewAction,
        ) -> Result<bool, String> {
            Err(format!("section view {action:?}: expected a datum owner"))
        }
        /// Dispatch an Assembly Copy Components action; example: `work.copy_components_from_gui(action)?`.
        fn copy_components_from_gui(
            &mut self,
            action: oblikovati_gui::GuiCopyComponentsAction,
        ) -> Result<bool, String> {
            Err(format!("copy components {action:?}: expected a copy components owner"))
        }
        /// Dispatch an Assembly Component Placement action; example: `work.assembly_placement_from_gui(action)?`.
        fn assembly_placement_from_gui(
            &mut self,
            action: oblikovati_gui::GuiAssemblyPlacementAction,
        ) -> Result<bool, String> {
            Err(format!("assembly placement {action:?}: expected an assembly placement owner"))
        }
        /// Read 3D anchor and rotate manipulator points for the active section edit.
        fn active_section_guide_geometry(&self) -> Option<([f64; 3], Vec<[f64; 3]>)> {
            None
        }
    };
}

macro_rules! datum_view_owner_methods {
    () => {
        fn datum_planes(&mut self) -> Result<crate::HeadDatumPlaneUpdate, String> {
            self.datum_planes_for_view()
        }
        fn work_axis_from_gui(
            &mut self,
            action: oblikovati_gui::GuiWorkAxisAction,
        ) -> Result<bool, String> {
            self.work_axis_command(action)
        }
        fn work_axis_displays(
            &self,
            bounds: Option<[[f64; 3]; 2]>,
        ) -> Vec<crate::HeadWorkAxisSegment> {
            self.work_axis_displays_for_view(bounds)
        }
        fn set_work_plane_overlays(&mut self, visible: bool) -> bool {
            let hidden = !visible;
            std::mem::replace(&mut self.work_plane_overlays_hidden, hidden) != hidden
        }
        fn work_point_from_gui(
            &mut self,
            action: oblikovati_gui::GuiWorkPointAction,
        ) -> Result<bool, String> {
            self.work_point_command(action)
        }
        fn section_view_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSectionViewAction,
        ) -> Result<bool, String> {
            self.section_view_action_from_gui(action)
        }
        fn copy_components_from_gui(
            &mut self,
            action: oblikovati_gui::GuiCopyComponentsAction,
        ) -> Result<bool, String> {
            self.copy_components_action_from_gui(action)
        }
        fn assembly_placement_from_gui(
            &mut self,
            action: oblikovati_gui::GuiAssemblyPlacementAction,
        ) -> Result<bool, String> {
            self.assembly_placement_action_from_gui(action)
        }
        fn active_section_guide_geometry(&self) -> Option<([f64; 3], Vec<[f64; 3]>)> {
            DesktopOwner::active_section_guide_geometry(self)
        }
        fn defer_scene_for_loading(&mut self) -> bool {
            self.defer_scene_for_loading_frame()
        }
        fn clear_document_loading(&mut self) {
            self.clear_document_loading_overlay()
        }
    };
}

macro_rules! forward_datum_work_methods {
    ($owner:ident) => {
        fn datum_planes(&mut self) -> Result<$crate::HeadDatumPlaneUpdate, String> {
            self.$owner.datum_planes()
        }
        fn work_axis_from_gui(
            &mut self,
            action: oblikovati_gui::GuiWorkAxisAction,
        ) -> Result<bool, String> {
            self.$owner.work_axis_from_gui(action)
        }
        fn work_axis_displays(
            &self,
            bounds: Option<[[f64; 3]; 2]>,
        ) -> Vec<$crate::HeadWorkAxisSegment> {
            self.$owner.work_axis_displays(bounds)
        }
        fn set_work_plane_overlays(&mut self, visible: bool) -> bool {
            self.$owner.set_work_plane_overlays(visible)
        }
        fn work_point_from_gui(
            &mut self,
            action: oblikovati_gui::GuiWorkPointAction,
        ) -> Result<bool, String> {
            self.$owner.work_point_from_gui(action)
        }
        fn section_view_from_gui(
            &mut self,
            action: oblikovati_gui::GuiSectionViewAction,
        ) -> Result<bool, String> {
            self.$owner.section_view_from_gui(action)
        }
        fn copy_components_from_gui(
            &mut self,
            action: oblikovati_gui::GuiCopyComponentsAction,
        ) -> Result<bool, String> {
            self.$owner.copy_components_from_gui(action)
        }
        fn assembly_placement_from_gui(
            &mut self,
            action: oblikovati_gui::GuiAssemblyPlacementAction,
        ) -> Result<bool, String> {
            self.$owner.assembly_placement_from_gui(action)
        }
        fn active_section_guide_geometry(&self) -> Option<([f64; 3], Vec<[f64; 3]>)> {
            self.$owner.active_section_guide_geometry()
        }
        fn defer_scene_for_loading(&mut self) -> bool {
            self.$owner.defer_scene_for_loading()
        }
        fn clear_document_loading(&mut self) {
            self.$owner.clear_document_loading()
        }
    };
}
pub(crate) use datum_view_owner_methods;
pub(crate) use forward_datum_work_methods;
