// SPDX-License-Identifier: GPL-2.0-only
//! What the window draws for one face, and what the Model Browser and the panel show for one feature.
use oblikovati_foundation::FeatureId;

/// Plain tessellated face mesh emitted by [`Workspace::active_display_snapshot`] for viewport upload.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceFaceMesh {
    pub feature_id: FeatureId,
    pub face_key: Vec<u8>,
    pub triangles: Vec<[[f64; 3]; 3]>,
    pub normals: Vec<[[f64; 3]; 3]>,
    /// The linear color, if it is not the color of the part.
    pub color: Option<[f32; 4]>,
    /// Lines on a face, for example of a thread. They are not a face of the model.
    pub is_overlay: bool,
}

/// Plain Model Browser outline entry emitted by [`Workspace::active_display_snapshot`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceBrowserItem {
    pub id: FeatureId,
    pub name: String,
    pub kind: &'static str,
    pub editable: bool,
    pub suppressed: bool,
    pub healthy: bool,
    pub health_summary: String,
    /// What the browser adds to the name while Show Extended Names is on.
    pub extended_name: Option<String>,
}

/// The texts about a previewed feature.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResultNotes {
    /// One text for each line.
    pub lines: Vec<String>,
    /// The demand of the panel that the feature does not obey.
    pub fault: Option<String>,
}
