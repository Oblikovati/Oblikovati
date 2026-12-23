// SPDX-License-Identifier: GPL-2.0-only
use super::source::NamedInputSources;
use super::*;

impl BlendNamedTopology {
    /// An imported body has no resolution of its own; a Boolean operation needs one.
    pub(crate) fn set_resolution(&mut self, resolution: PrismResolution) {
        std::sync::Arc::make_mut(&mut self.data).resolution = Some(resolution);
    }
    pub(crate) fn thread_overlay_triangles(&self) -> &[crate::kernel::DisplayTriangle] {
        &self.thread_overlays
    }
    pub(crate) fn set_thread_overlays(&mut self, overlays: Vec<crate::kernel::DisplayTriangle>) {
        std::sync::Arc::make_mut(&mut self.data).thread_overlays = overlays;
    }
    pub(crate) fn mark_overlay_triangles(&self) -> &[crate::kernel::DisplayTriangle] {
        &self.mark_overlays
    }
    pub(crate) fn set_mark_overlays(&mut self, overlays: Vec<crate::kernel::DisplayTriangle>) {
        std::sync::Arc::make_mut(&mut self.data).mark_overlays = overlays;
    }
    pub(crate) fn finish_face_colors(&self) -> &BTreeMap<Vec<u8>, [f32; 4]> {
        &self.finish_face_colors
    }
    pub(crate) fn set_finish_face_colors(&mut self, colors: BTreeMap<Vec<u8>, [f32; 4]>) {
        std::sync::Arc::make_mut(&mut self.data).finish_face_colors = colors;
    }
    pub(in crate::kernel::prism::named) fn cached_properties(
        &self,
    ) -> Option<&crate::kernel::ReleaseProbeProperties> {
        self.cached_properties.as_ref()
    }
    pub(in crate::kernel::prism::named) fn set_cached_properties(
        &mut self,
        properties: crate::kernel::ReleaseProbeProperties,
    ) {
        std::sync::Arc::make_mut(&mut self.data).cached_properties = Some(properties);
    }
    pub(in crate::kernel::prism::named::blend) fn cached_face_volumes(
        &self,
    ) -> Option<&super::super::incremental_check::FaceVolumeCache> {
        self.cached_face_volumes.as_deref()
    }
    pub(in crate::kernel::prism::named::blend) fn boolean_input_topology<'a>(
        &self,
        source: &'a mut NamedInputSources,
    ) -> BlendInputTopology<'a> {
        BlendInputTopology {
            body: &source.body,
            source: std::mem::take(&mut source.entities),
            source_bodies: std::mem::take(&mut source.body_keys),
            body_parent: self.active_body.clone(),
            primary_body: self.primary_body.clone(),
            inherited_deleted: self.deleted.clone(),
            inherited_splits: self.splits.clone(),
            resolution: self.resolution,
        }
    }
}
