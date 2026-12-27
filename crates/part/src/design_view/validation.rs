// SPDX-License-Identifier: GPL-2.0-only
//! Validate restored part-view recipes before they are adopted (#4118).
use super::PartDesignViews;
use oblikovati_api::types::{
    PART_ANNOTATION_SCALE_AUTO, PART_ANNOTATION_SCALE_CUSTOM, PART_ANNOTATION_SCALE_FIXED,
    PartAnnotationScale, PartDesignViewCamera,
};
use std::collections::BTreeSet;

pub(super) fn validate_scale(scale: &PartAnnotationScale) -> Result<(), String> {
    let valid = (scale.mode == PART_ANNOTATION_SCALE_AUTO
        && scale.numerator == 0
        && scale.denominator == 0)
        || ((scale.mode == PART_ANNOTATION_SCALE_FIXED
            || scale.mode == PART_ANNOTATION_SCALE_CUSTOM)
            && scale.numerator > 0
            && scale.denominator > 0);
    if !valid {
        return Err(format!(
            "annotation scale {scale:?}: expected Auto or a positive ratio"
        ));
    }
    Ok(())
}

/// Check that a part camera can be displayed; example: `validate_camera(&camera)?`.
pub fn validate_camera(camera: &PartDesignViewCamera) -> Result<(), String> {
    if !valid_camera_scalars(camera) || !valid_camera_vectors(camera) {
        return Err(format!(
            "part view camera {camera:?}: expected a finite usable viewport frame and supported projection"
        ));
    }
    Ok(())
}

fn valid_camera_scalars(camera: &PartDesignViewCamera) -> bool {
    use oblikovati_api::types::{ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION};
    [camera.scale, camera.near, camera.far]
        .iter()
        .all(|value| value.is_finite())
        && camera.scale > 0.
        && camera.near > 0.
        && camera.far > camera.near
        && (camera.projection == ORTHOGRAPHIC_PROJECTION
            || camera.projection == PERSPECTIVE_PROJECTION)
}

fn valid_camera_vectors(camera: &PartDesignViewCamera) -> bool {
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    let target = [camera.target.x, camera.target.y, camera.target.z];
    let up = [camera.up.x, camera.up.y, camera.up.z];
    if ![eye, target, up].iter().flatten().all(|v| v.is_finite()) {
        return false;
    }
    let direction = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
    let nonzero = |vector: &[f64; 3]| {
        let mag: f64 = vector.iter().map(|v| v * v).sum();
        mag.is_finite() && mag != 0.
    };
    nonzero(&direction) && nonzero(&up) && camera_directions_independent(direction, up)
}

fn camera_directions_independent(direction: [f64; 3], up: [f64; 3]) -> bool {
    let direction_length = direction
        .iter()
        .map(|value| value * value)
        .sum::<f64>()
        .sqrt();
    let up_length = up.iter().map(|value| value * value).sum::<f64>().sqrt();
    let direction = direction.map(|value| value / direction_length);
    let up = up.map(|value| value / up_length);
    let cross = [
        direction[1] * up[2] - direction[2] * up[1],
        direction[2] * up[0] - direction[0] * up[2],
        direction[0] * up[1] - direction[1] * up[0],
    ];
    let magnitude: f64 = cross.iter().map(|value| value * value).sum();
    magnitude.is_finite() && magnitude != 0.
}

impl PartDesignViews {
    /// Reject corrupt recipes; example: `views.validate()?` before document adoption.
    pub fn validate(&self) -> Result<(), String> {
        self.validate_primary_view()?;
        if self.views.iter().filter(|view| view.active).count() != 1 {
            return Err(format!(
                "part views {:?}: expected exactly one active view",
                self.views
            ));
        }
        self.validate_built_in_presence()?;
        self.validate_entries()
    }

    fn validate_primary_view(&self) -> Result<(), String> {
        let primary = self
            .views
            .first()
            .ok_or("part views []: expected Primary first")?;
        if primary.id != 1 || primary.name != "Primary" || !primary.built_in {
            return Err(format!(
                "primary view {primary:?}: expected built-in Primary ID 1"
            ));
        }
        Ok(())
    }

    fn validate_built_in_presence(&self) -> Result<(), String> {
        for id in 1..=5 {
            if !self.views.iter().any(|view| view.id == id && view.built_in) {
                return Err(format!(
                    "part views {:?}: expected built-in view ID {id}",
                    self.views
                ));
            }
        }
        Ok(())
    }

    fn validate_entries(&self) -> Result<(), String> {
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        for view in &self.views {
            validate_entry_identity(view, &mut ids, &mut names)?;
            if view.built_in {
                validate_built_in_entry(view)?;
            }
            validate_entry_details(view)?;
        }
        Ok(())
    }
}

fn validate_entry_identity<'a>(
    view: &'a super::PartDesignView,
    ids: &mut BTreeSet<u64>,
    names: &mut BTreeSet<&'a String>,
) -> Result<(), String> {
    let invalid = view.id == 0
        || !ids.insert(view.id)
        || view.name.trim().is_empty()
        || view.name.contains('\0')
        || !names.insert(&view.name)
        || (view.id <= 5) != view.built_in;
    if invalid {
        return Err(format!(
            "part view {view:?}: expected unique identity and name with consistent built-in status"
        ));
    }
    Ok(())
}

fn validate_built_in_entry(view: &super::PartDesignView) -> Result<(), String> {
    let expected = ["Primary", "Isometric", "Front", "Top", "Right"];
    let index = usize::try_from(view.id - 1).map_err(|cause| cause.to_string())?;
    if expected.get(index) != Some(&view.name.as_str())
        || view.standard_orientation != super::standard_orientation(view.id)
    {
        return Err(format!(
            "built-in part view {view:?}: expected its standard name and orientation"
        ));
    }
    Ok(())
}

fn validate_entry_details(view: &super::PartDesignView) -> Result<(), String> {
    validate_scale(&view.annotation_scale)?;
    let standard = view.standard_orientation;
    if standard.0 != 0 && !(2..=5).any(|id| super::standard_orientation(id) == standard) {
        return Err(format!(
            "part view orientation {standard:?}: expected a supported standard orientation or none"
        ));
    }
    if let Some(camera) = &view.camera {
        validate_camera(camera)?;
    }
    if let Some(section) = &view.section_view {
        section.validate()?;
    }
    Ok(())
}
