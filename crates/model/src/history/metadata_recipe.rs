// SPDX-License-Identifier: GPL-2.0-only
use super::DocumentSnapshot;
impl DocumentSnapshot {
    /// Compare non-geometric recipe state for history, refresh and save guards.
    /// Example: `before.same_metadata_recipe(&after)` cannot omit a newly authored asset assignment.
    pub fn same_metadata_recipe(&self, other: &Self) -> bool {
        self.assembly == other.assembly
            && self.drawing == other.drawing
            && self.model_states == other.model_states
            && self.ipart_factory == other.ipart_factory
            && self.properties.same_recipe(&other.properties)
            && self.assets == other.assets
            && self.body_names == other.body_names
            && self.origin_visibility == other.origin_visibility
            && self.export_objects == other.export_objects
            && self.design_views == other.design_views
            && self.part_design_views == other.part_design_views
            && self.attachments == other.attachments
            && self.sketch_settings == other.sketch_settings
            && self.resources == other.resources
            && self.interests == other.interests
            && self.attributes.same_recipe(&other.attributes)
    }
}
