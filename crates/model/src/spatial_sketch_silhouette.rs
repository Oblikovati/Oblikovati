// SPDX-License-Identifier: GPL-2.0-only
//! Associative 3D Silhouette Curve geometry, face-edge silhouette extraction, and validation.
use std::collections::{BTreeMap, BTreeSet};

use super::SpatialSketch;
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// An associative 3D silhouette curve computed along a solid body's outer boundary for a pull direction.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchSilhouetteCurve {
    pub id: SketchEntityId,
    pub ordinal: u64,
    pub body_name: String,
    pub direction_label: String,
    pub direction: [f64; 3],
    #[serde(default, skip_serializing_if = "is_false")]
    pub exclude_straight_faces: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub exclude_internal_faces: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excluded_faces: Vec<Vec<u8>>,
    pub segments: Vec<[[f64; 3]; 2]>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchSilhouetteCurve {
    /// Validate identity, ordinal, direction vector, and finite silhouette segments.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial silhouette curve {:?}: expected a nonzero identity",
                self.id
            ));
        }
        if self.ordinal == 0 {
            return Err(format!(
                "spatial silhouette curve {:?}: expected a nonzero ordinal",
                self.id
            ));
        }
        if self.body_name.trim().is_empty() {
            return Err(format!(
                "spatial silhouette curve {:?}: expected a body name",
                self.id
            ));
        }
        if !self.direction.iter().all(|v| v.is_finite()) || norm3(self.direction) <= 1e-9 {
            return Err(format!(
                "spatial silhouette curve {:?}: expected a finite nonzero direction vector",
                self.id
            ));
        }
        if self.segments.is_empty() {
            return Err(format!(
                "spatial silhouette curve {:?}: expected at least one silhouette segment",
                self.id
            ));
        }
        for seg in &self.segments {
            if !seg.iter().flatten().all(|v| v.is_finite()) {
                return Err(format!(
                    "spatial silhouette curve {:?}: expected finite segment coordinates",
                    self.id
                ));
            }
        }
        Ok(())
    }

    /// Browser display label such as `"Silhouette Curve1"`.
    pub fn display_name(&self) -> String {
        format!("Silhouette Curve{}", self.ordinal)
    }
}

/// One planar or tessellated face's normal and boundary segments for silhouette extraction.
#[derive(Clone, Debug)]
pub struct SilhouetteFaceInput {
    pub key: Vec<u8>,
    pub normal: [f64; 3],
    pub segments: Vec<[[f64; 3]; 2]>,
}

#[derive(Clone, Copy, Default)]
struct EdgeClassification {
    has_front: bool,
    has_back: bool,
    has_straight: bool,
    segment: [[f64; 3]; 2],
}

/// Extract outer silhouette boundary segments for `faces` along `direction`.
pub fn compute_silhouette_segments(
    faces: &[SilhouetteFaceInput],
    direction: [f64; 3],
    exclude_straight_faces: bool,
    _exclude_internal_faces: bool,
    excluded_faces: &[Vec<u8>],
) -> Result<Vec<[[f64; 3]; 2]>, String> {
    let dir_len = norm3(direction);
    if !direction.iter().all(|v| v.is_finite()) || dir_len <= 1e-9 {
        return Err("silhouette curve: direction vector must be finite and nonzero".into());
    }
    let dir = [
        direction[0] / dir_len,
        direction[1] / dir_len,
        direction[2] / dir_len,
    ];
    let mut edges: BTreeMap<([i64; 3], [i64; 3]), EdgeClassification> = BTreeMap::new();
    for face in faces {
        if excluded_faces.iter().any(|ex| ex == &face.key) {
            continue;
        }
        let nlen = norm3(face.normal);
        if nlen <= 1e-9 {
            continue;
        }
        let normal = [
            face.normal[0] / nlen,
            face.normal[1] / nlen,
            face.normal[2] / nlen,
        ];
        let dot = normal[0] * dir[0] + normal[1] * dir[1] + normal[2] * dir[2];
        let is_front = dot > 1e-5;
        let is_back = dot < -1e-5;
        let is_straight = !is_front && !is_back;
        if exclude_straight_faces && is_straight {
            continue;
        }
        for &seg in &face.segments {
            let key = canonical_edge_key(seg);
            if key.0 == key.1 {
                continue;
            }
            let entry = edges.entry(key).or_insert_with(|| EdgeClassification {
                segment: seg,
                ..EdgeClassification::default()
            });
            entry.has_front |= is_front;
            entry.has_back |= is_back;
            entry.has_straight |= is_straight;
        }
    }
    let result: Vec<[[f64; 3]; 2]> = edges
        .into_values()
        .filter(|e| e.has_front && (e.has_back || e.has_straight))
        .map(|e| e.segment)
        .collect();
    if result.is_empty() {
        return Err(
            "silhouette curve: no silhouette edges found for the current definition".into(),
        );
    }
    Ok(result)
}

fn canonical_edge_key(seg: [[f64; 3]; 2]) -> ([i64; 3], [i64; 3]) {
    let a = quantize(seg[0]);
    let b = quantize(seg[1]);
    if a <= b { (a, b) } else { (b, a) }
}

fn quantize(p: [f64; 3]) -> [i64; 3] {
    [
        (p[0] * 10_000.0).round() as i64,
        (p[1] * 10_000.0).round() as i64,
        (p[2] * 10_000.0).round() as i64,
    ]
}

fn norm3(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

impl SpatialSketch {
    /// Return all 3D Silhouette Curves in this sketch.
    pub fn silhouette_curves(&self) -> &[SpatialSketchSilhouetteCurve] {
        &self.silhouette_curves
    }

    /// Look up a 3D Silhouette Curve by entity identity.
    pub fn silhouette_curve(&self, id: SketchEntityId) -> Option<&SpatialSketchSilhouetteCurve> {
        self.silhouette_curves.iter().find(|curve| curve.id == id)
    }

    /// Replace Silhouette Curves while preserving all other sketch geometry.
    pub fn with_silhouette_curves(
        mut self,
        silhouette_curves: Vec<SpatialSketchSilhouetteCurve>,
    ) -> Result<Self, String> {
        self.set_validated_silhouette_curves(silhouette_curves)?;
        Ok(self)
    }

    pub(super) fn set_validated_silhouette_curves(
        &mut self,
        silhouette_curves: Vec<SpatialSketchSilhouetteCurve>,
    ) -> Result<(), String> {
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for curve in &silhouette_curves {
            if !ids.insert(curve.id) {
                return Err(format!(
                    "spatial silhouette curve {:?}: expected a unique identity",
                    curve.id
                ));
            }
            curve.validate()?;
        }
        self.silhouette_curves = silhouette_curves;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_sketch::DocumentSketchId;

    fn unit_box_faces() -> Vec<SilhouetteFaceInput> {
        let p000 = [-3.0, -2.0, 0.0];
        let p100 = [3.0, -2.0, 0.0];
        let p110 = [3.0, 2.0, 0.0];
        let p010 = [-3.0, 2.0, 0.0];
        let p001 = [-3.0, -2.0, 1.0];
        let p101 = [3.0, -2.0, 1.0];
        let p111 = [3.0, 2.0, 1.0];
        let p011 = [-3.0, 2.0, 1.0];
        vec![
            SilhouetteFaceInput {
                key: vec![1],
                normal: [0.0, 0.0, 1.0],
                segments: vec![[p001, p101], [p101, p111], [p111, p011], [p011, p001]],
            },
            SilhouetteFaceInput {
                key: vec![2],
                normal: [0.0, 0.0, -1.0],
                segments: vec![[p000, p100], [p100, p110], [p110, p010], [p010, p000]],
            },
            SilhouetteFaceInput {
                key: vec![3],
                normal: [1.0, 0.0, 0.0],
                segments: vec![[p100, p110], [p110, p111], [p111, p101], [p101, p100]],
            },
            SilhouetteFaceInput {
                key: vec![4],
                normal: [-1.0, 0.0, 0.0],
                segments: vec![[p000, p010], [p010, p011], [p011, p001], [p001, p000]],
            },
            SilhouetteFaceInput {
                key: vec![5],
                normal: [0.0, 1.0, 0.0],
                segments: vec![[p010, p110], [p110, p111], [p111, p011], [p011, p010]],
            },
            SilhouetteFaceInput {
                key: vec![6],
                normal: [0.0, -1.0, 0.0],
                segments: vec![[p000, p100], [p100, p101], [p101, p001], [p001, p000]],
            },
        ]
    }

    #[test]
    fn computes_box_silhouette_along_z_and_x_axes() {
        let faces = unit_box_faces();
        let z_segs = compute_silhouette_segments(&faces, [0.0, 0.0, 1.0], false, false, &[])
            .expect("z silhouette");
        assert_eq!(z_segs.len(), 4);
        assert!(z_segs.iter().flatten().all(|p| (p[2] - 1.0).abs() < 1e-6));

        let x_segs = compute_silhouette_segments(&faces, [1.0, 0.0, 0.0], false, false, &[])
            .expect("x silhouette");
        assert_eq!(x_segs.len(), 4);
        assert!(x_segs.iter().flatten().all(|p| (p[0] - 3.0).abs() < 1e-6));
    }

    #[test]
    fn exclude_straight_faces_on_box_reports_error() {
        let faces = unit_box_faces();
        let err = compute_silhouette_segments(&faces, [1.0, 0.0, 0.0], true, false, &[])
            .expect_err("expected empty silhouette when straight faces excluded on box");
        assert!(err.contains("no silhouette edges"));
    }

    #[test]
    fn persists_silhouette_curve_in_recipe_round_trip() {
        let sketch = SpatialSketch::new(
            DocumentSketchId(1),
            Some("3D Sketch3".into()),
            Vec::new(),
            Vec::new(),
        )
        .expect("valid sketch");
        let curve = SpatialSketchSilhouetteCurve {
            id: SketchEntityId(10),
            ordinal: 1,
            body_name: "Solid1".into(),
            direction_label: "Z Axis".into(),
            direction: [0.0, 0.0, 1.0],
            exclude_straight_faces: false,
            exclude_internal_faces: false,
            excluded_faces: Vec::new(),
            segments: vec![[[-3.0, -2.0, 1.0], [3.0, -2.0, 1.0]]],
            construction: false,
        };
        let updated = sketch
            .with_silhouette_curves(vec![curve.clone()])
            .expect("updated");
        assert_eq!(updated.silhouette_curves().len(), 1);
        assert_eq!(
            updated.silhouette_curves()[0].display_name(),
            "Silhouette Curve1"
        );
        let restored = SpatialSketch::from_recipe(&updated.recipe()).expect("restored");
        assert_eq!(restored.silhouette_curves(), &[curve]);
    }
}
