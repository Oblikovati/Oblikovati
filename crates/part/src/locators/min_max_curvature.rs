// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the places of the smallest and the largest curvature, and its panel (#4405).

use super::{
    Locator, LocatorAnchor, LocatorKind, LocatorOptions,
    deviation::{MAX, MIN},
    list_field::{CURVATURE, SCOPE},
    measurement::{LocatorReading, LocatorValue, ValueUnit},
    panel::{reset_button, section},
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    kernel::body_queries::{
        curvature_range::{CurvatureRange, CurvatureType, constant_place, curvature_range},
        hex_key,
        mesh_deviation::mesh_vertices::is_mesh,
    },
};
use martensite_tkbrep::topods::Shape;
use oblikovati_command_core::PanelSection;

const CONSTANT: &str = "constant";

impl LocatorOptions {
    /// The locator measures each visible surface, thus the user selects none.
    pub(super) fn is_for_all(&self) -> bool {
        SCOPE.of(self) == 1
    }

    fn curvature_type(&self) -> CurvatureType {
        match CURVATURE.of(self) {
            0 => CurvatureType::Mean,
            1 => CurvatureType::Gaussian,
            2 => CurvatureType::PrincipalMin,
            _ => CurvatureType::PrincipalMax,
        }
    }

    fn curvature_unit(&self) -> ValueUnit {
        match self.curvature_type() {
            CurvatureType::Gaussian => ValueUnit::GaussianCurvature,
            _ => ValueUnit::Curvature,
        }
    }
}

pub(super) fn curvature_sections(options: &LocatorOptions) -> Vec<PanelSection> {
    let controls = vec![
        SCOPE.control(options),
        CURVATURE.control(options),
        reset_button(),
    ];
    vec![section("options", "Options", controls)]
}

/// What the browser tells about the options.
pub(super) fn curvature_rows(options: &LocatorOptions) -> Vec<String> {
    vec![SCOPE.row(options), CURVATURE.row(options)]
}

impl EvaluatedPart {
    /// A locator for all surfaces, with the surfaces that the user sees now. Each other locator does not
    /// change.
    pub(super) fn with_visible_surfaces(
        &self,
        part: &PartDocument,
        locator: &Locator,
    ) -> Result<Locator, String> {
        let mut found = locator.clone();
        if locator.kind == LocatorKind::MinMaxCurvature && locator.options.is_for_all() {
            found.anchors = self.visible_surfaces(part)?;
        }
        Ok(found)
    }

    /// The triangles of a mesh are flat, thus a mesh has no curvature.
    fn visible_surfaces(&self, part: &PartDocument) -> Result<Vec<LocatorAnchor>, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let mut anchors = Vec::new();
        for body in self.evaluation().ordered_bodies() {
            if self.is_shown(part, body) && !is_mesh(body.native_shape(scope, guid)?)? {
                let keys = body.face_reference_keys(scope, guid)?;
                anchors.extend(keys.iter().map(|key| LocatorAnchor::Face(hex_key(key))));
            }
        }
        Ok(anchors)
    }

    pub(super) fn min_max_curvature_reading(
        &self,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let faces = self.selected_faces(&locator.anchors)?;
        let found = curvature_range(&faces, locator.options.curvature_type())?;
        let unit = locator.options.curvature_unit();
        let values = match constant_place(&faces, &found)? {
            Some(at) => vec![value(CONSTANT, unit, (found.most.value, at))],
            None => [(MIN, found.least), (MAX, found.most)]
                .map(|(name, it)| value(name, unit, (it.value, it.at)))
                .to_vec(),
        };
        Ok(reading(values, &found, unit))
    }

    pub(super) fn selected_faces(&self, anchors: &[LocatorAnchor]) -> Result<Vec<Shape>, String> {
        if anchors.is_empty() {
            return Err("No visible surface: expected one or more surfaces".into());
        }
        let face = |anchor: &LocatorAnchor| match anchor {
            LocatorAnchor::Face(key) => self.locator_face(key),
            other => Err(format!("{other}: expected a surface")),
        };
        anchors.iter().map(face).collect()
    }
}

fn value(name: &'static str, unit: ValueUnit, (amount, at): (f64, [f64; 3])) -> LocatorValue {
    LocatorValue {
        name,
        amount: Some(amount),
        unit,
        at,
        is_tie: false,
    }
}

fn reading(values: Vec<LocatorValue>, found: &CurvatureRange, unit: ValueUnit) -> LocatorReading {
    let singular = "A place without a tangent plane has no curvature";
    LocatorReading {
        marks: values.iter().map(|value| value.at).collect(),
        places: values.iter().map(|value| (value.name, value.at)).collect(),
        value_error: Some((found.tolerance, unit)),
        notes: found
            .has_singular_place
            .then(|| singular.to_owned())
            .into_iter()
            .collect(),
        values,
        ..LocatorReading::default()
    }
}
