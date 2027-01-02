// SPDX-License-Identifier: GPL-2.0-only
//! Retain exact named face hits until selection priority is applied (#4045).
use super::*;

impl NamedSolid {
    /// Return all named forward-ray face hits in deterministic depth order.
    /// Example: `body.face_hits_on_line(&history, document, [point, direction])?`.
    pub fn face_hits_on_line(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        line: [[f64; 3]; 2],
    ) -> Result<Vec<(Vec<u8>, f64)>, String> {
        let keys = self.face_reference_keys(history, document)?;
        let faces = keys
            .iter()
            .map(|key| {
                self.native_face(history, document, key)
                    .map(|shape| (key.clone(), shape))
            })
            .collect::<Result<Vec<_>, _>>()?;
        face_hits(faces, line)
    }

    /// Resolve an unambiguous nearest face; example: `body.face_key_on_line(&history, document, ray)?`.
    pub fn face_key_on_line(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        line: [[f64; 3]; 2],
    ) -> Result<Option<(Vec<u8>, f64)>, String> {
        nearest_face(self.face_hits_on_line(history, document, line)?, line)
    }
}

impl BlendNamedTopology {
    /// Resolve an unambiguous nearest face; example: `body.face_key_on_line(&history, document, ray)?`.
    pub fn face_key_on_line(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        line: [[f64; 3]; 2],
    ) -> Result<Option<(Vec<u8>, f64)>, String> {
        let keys = self.keys_of_kinds(history, document, &[1])?;
        let faces = keys
            .iter()
            .map(|key| {
                self.native_face(history, document, key)
                    .map(|shape| (key.clone(), shape))
            })
            .collect::<Result<Vec<_>, _>>()?;
        nearest_face(face_hits(faces, line)?, line)
    }
}

fn face_hits(
    faces: Vec<(Vec<u8>, &Shape)>,
    [pt, dir]: [[f64; 3]; 2],
) -> Result<Vec<(Vec<u8>, f64)>, String> {
    let line = super::snapshot::sight_line(pt, dir)?;
    let mut hits = Vec::new();
    for (key, face) in faces {
        if let Some(d) = checked_face_distance(face, &line)? {
            hits.push((key, d));
        }
    }
    hits.sort_by(|l, r| l.1.total_cmp(&r.1).then(l.0.cmp(&r.0)));
    Ok(hits)
}

fn checked_face_distance(
    face: &Shape,
    line: &martensite_tkmath::gp::Line3,
) -> Result<Option<f64>, String> {
    let Some(d) = super::snapshot::nearest_face_distance(face, line).map_err(|c| c.to_string())?
    else {
        return Ok(None);
    };
    if !d.is_finite() || d < 0. {
        return Err(format!(
            "face ray distance {d}: expected finite nonnegative distance"
        ));
    }
    Ok(Some(d))
}

fn nearest_face(
    mut hits: Vec<(Vec<u8>, f64)>,
    line: [[f64; 3]; 2],
) -> Result<Option<(Vec<u8>, f64)>, String> {
    if hits.len() > 1 && hits[0].1 == hits[1].1 {
        return Err(format!(
            "face ray {line:?}, distance {}: expected one nearest face",
            hits[0].1
        ));
    }
    Ok(if hits.is_empty() {
        None
    } else {
        Some(hits.remove(0))
    })
}
