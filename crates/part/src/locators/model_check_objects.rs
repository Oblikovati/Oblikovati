// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces and the curves that Check Model examines (#4405).

use super::{
    LocatorOptions, list_field::OBJECTS, model_check::ModelDefect, model_check_breaks::Found,
    model_check_fields::KINDS,
};
use crate::{
    PartDocument,
    eval::EvaluatedPart,
    feature::FeatureId,
    kernel::{
        NamedSolid,
        body_queries::{
            hex_key,
            locator_geometry::{edge_place, face_place},
            mesh_deviation::mesh_vertices::is_mesh,
        },
    },
};
use martensite_tkbrep::topods::Shape;

/// A surface or a free curve of the model.
#[derive(Clone)]
pub(super) struct CheckedObject {
    /// The name of its feature.
    pub(super) name: String,
    /// The text of the selection, such as `face:<key>`.
    pub(super) tag: String,
    /// The index of its body.
    pub(super) body: usize,
    /// The key of its body; empty for a curve of a sketch.
    pub(super) body_key: String,
    pub(super) shape: Shape,
    pub(super) is_curve: bool,
}

impl CheckedObject {
    pub(super) fn new(
        name: &str,
        body: usize,
        ((tag, shape), is_curve): ((String, Shape), bool),
    ) -> Self {
        Self {
            name: name.to_owned(),
            tag,
            body,
            body_key: String::new(),
            shape,
            is_curve,
        }
    }

    pub(super) fn defect(&self, found: Found) -> ModelDefect {
        ModelDefect {
            object: self.name.clone(),
            check: Some(found.check),
            problem: found.problem,
            value: found.value,
            badness: found.badness,
            limit: found.limit,
            at: found.at,
            surface: self.tag.clone(),
            measured: found.measured,
            body: self.body_key.clone(),
        }
    }

    /// The row of an object without a problem in the report "All".
    pub(super) fn without_defect(&self) -> Result<ModelDefect, String> {
        Ok(ModelDefect {
            object: self.name.clone(),
            check: None,
            problem: "OK".into(),
            value: String::new(),
            badness: 0.0,
            limit: String::new(),
            at: self.middle()?,
            surface: self.tag.clone(),
            measured: None,
            body: self.body_key.clone(),
        })
    }

    pub(super) fn middle(&self) -> Result<[f64; 3], String> {
        match self.is_curve {
            true => edge_place(&self.shape, 0.5),
            false => face_place(&self.shape, [0.5; 2]),
        }
    }
}

/// The tag and the geometry of each part of a body.
type Parts = Vec<(String, Shape)>;

impl EvaluatedPart {
    /// "Active" keeps the `picked` surfaces, curves, and all parts of a picked body.
    pub(super) fn checked_objects(
        &self,
        part: &PartDocument,
        options: &LocatorOptions,
        picked: &[String],
    ) -> Result<Vec<CheckedObject>, String> {
        let (mut found, kinds) = (Vec::new(), KINDS.of(options));
        for (index, ((feature, _), body)) in self.evaluation().ordered_body_slots().enumerate() {
            let is_wanted = self.scope_filter((part, body), options, picked);
            let name = name_of(part, feature);
            let objects = self.objects_of_body((index, body), &name, kinds)?;
            found.extend(objects.into_iter().filter(is_wanted));
        }
        if kinds != 0 {
            found.extend(self.checked_sketch_curves(part, options, picked)?);
        }
        Ok(found)
    }

    fn objects_of_body(
        &self,
        (index, body): (usize, &NamedSolid),
        name: &str,
        kinds: usize,
    ) -> Result<Vec<CheckedObject>, String> {
        let (is_curve, parts) = self.checked_parts(body, kinds)?;
        let key = body.body_reference_key(self.scope(), self.document_guid())?;
        let object = |part| CheckedObject {
            body_key: hex_key(key),
            ..CheckedObject::new(name, index, (part, is_curve))
        };
        Ok(parts.into_iter().map(object).collect())
    }

    /// Whether the option "Objects" has a part of `body`.
    fn scope_filter<'a>(
        &self,
        (part, body): (&PartDocument, &NamedSolid),
        options: &LocatorOptions,
        picked: &'a [String],
    ) -> impl Fn(&CheckedObject) -> bool + use<'a> {
        let is_full = match OBJECTS.of(options) {
            0 => self.is_shown(part, body),
            1 => self.is_picked_body(body, picked),
            _ => true,
        };
        let has_picks = OBJECTS.of(options) == 1;
        move |object| is_full || (has_picks && picked.contains(&object.tag))
    }

    fn is_picked_body(&self, body: &NamedSolid, picked: &[String]) -> bool {
        let key = body.body_reference_key(self.scope(), self.document_guid());
        key.is_ok_and(|key| picked.contains(&format!("body:{}", hex_key(key))))
    }

    /// The surfaces of a body, or its curves when it has no surface. `kinds` is the index in the list
    /// of the panel.
    fn checked_parts(&self, body: &NamedSolid, kinds: usize) -> Result<(bool, Parts), String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        // The triangles of a mesh have no spline form.
        if is_mesh(body.native_shape(scope, guid)?)? {
            return Ok((false, Vec::new()));
        }
        let keys = body.face_reference_keys(scope, guid).unwrap_or_default();
        if !keys.is_empty() {
            let keys = keys.iter().filter(|_| kinds != 1);
            let named = keys.map(|key| {
                let face = body.native_face(scope, guid, key)?.clone();
                Ok((format!("face:{}", hex_key(key)), face))
            });
            return Ok((false, named.collect::<Result<_, String>>()?));
        }
        let keys = body.edge_reference_keys(scope, guid)?;
        let keys = keys.iter().filter(|_| kinds != 0).map(|key| hex_key(key));
        let named = keys.map(|key| Ok((format!("edge:{key}"), self.locator_edge(&key)?)));
        Ok((true, named.collect::<Result<_, String>>()?))
    }
}

fn name_of(part: &PartDocument, feature: FeatureId) -> String {
    let mut features = part.features().features().iter();
    let found = features.find(|it| it.id() == feature);
    found.map_or_else(String::new, |it| it.name().to_owned())
}
