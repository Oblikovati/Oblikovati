// SPDX-License-Identifier: GPL-2.0-only
//! Spatial sketch pointer picking and transient drag-preview methods on `HeadWindow`.
macro_rules! spatial_window_methods {
    () => {
        /// Revisions of the displayed window projection for an exact spatial edit.
        /// Example: compare `window.spatial_pointer_scope(document, generation)` on pointer moves.
        fn spatial_pointer_scope(&self, _document: u64, _generation: u64) -> Option<[u64; 3]> {
            None
        }
        /// Pick a unique displayed point belonging to the edit. Example: `window.spatial_point_at(document, generation, points, pixel)?`.
        fn spatial_point_at(
            &self,
            _document: u64,
            _generation: u64,
            _points: &[oblikovati_model::spatial_sketch::SpatialSketchPoint],
            _pixel: [i32; 2],
        ) -> Result<Option<oblikovati_model::spatial_sketch::SpatialSketchPoint>, String> {
            Ok(None)
        }
        /// Publish or clear a transient XYZ proposal. Example: `window.set_spatial_drag_preview(None)?`.
        fn set_spatial_drag_preview(
            &mut self,
            _preview: Option<(u64, u64, &oblikovati_viewport::ViewportSpatialPreview)>,
        ) -> Result<bool, String> {
            Ok(false)
        }
        /// Set or clear calibrated diagnostic shading in the viewport.
        fn set_diagnostic_shader(
            &mut self,
            _shader: Option<oblikovati_viewport::ViewportDiagnosticShader>,
        ) -> Result<bool, String> {
            Ok(false)
        }
        /// Read one visited view slot's camera for document persistence; unseen slots return `None`.
        fn saved_camera(
            &self,
            _slot: u64,
        ) -> Result<Option<oblikovati_persistence::package::SavedDocumentCamera>, String> {
            Ok(None)
        }
        /// Restore a persisted document camera into one view slot without overwriting authored wire cameras.
        fn restore_saved_camera(
            &mut self,
            _slot: u64,
            _camera: &oblikovati_persistence::package::SavedDocumentCamera,
        ) -> Result<bool, String> {
            Ok(false)
        }
    };
}
pub(super) use spatial_window_methods;
