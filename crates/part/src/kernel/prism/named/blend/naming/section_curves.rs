// SPDX-License-Identifier: GPL-2.0-only
//! Name the section curves and the projections from their parents, never from their order (#4405).
use super::{
    derived::new_derived_spec, result_names::require_unique,
    section_body::disambiguate_incident_names, *,
};
use crate::{
    feature::surfacing_feature::CurveParents, identity::SemanticReferenceName,
    kernel::body_queries::decode_hex_key,
};

/// The body keeps the key that it had before its curves had parents.
const BODY_TAG: &str = "base-wire";
const EDGE: u32 = 2;

impl BlendNamedTopology {
    /// Name a body with one edge for each of `parents`, in the same order. A curve keeps its key
    /// when another curve of the feature comes or goes.
    pub(crate) fn from_section_curves(
        history: &DocumentEditHistory,
        (document, feature): (DocumentGuid, FeatureId),
        parents: &[&CurveParents],
        shape: Shape,
        resolution: Option<PrismResolution>,
    ) -> Result<Self, String> {
        let edges = named_curves((document, feature), parents, &shape)?;
        let producer = (document, feature, BODY_TAG, 1);
        let spec = new_derived_spec(history, producer, shape, resolution)?;
        Self::finalize_derived_with_edges(spec, Vec::new(), edges)
    }
}

fn named_curves(
    producer: (DocumentGuid, FeatureId),
    parents: &[&CurveParents],
    shape: &Shape,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let edges = shapes(shape, ShapeEnum::Edge)?;
    if edges.len() != parents.len() {
        let (found, expected) = (edges.len(), parents.len());
        return Err(format!(
            "section curves: {found} edges, expected {expected}, one for each curve"
        ));
    }
    let name = |(edge, parents)| Ok((curve_name(producer, parents)?, edge));
    let named = edges.into_iter().zip(parents.iter().copied()).map(name);
    let mut named = named.collect::<Result<Vec<_>, String>>()?;
    disambiguate_incident_names((producer.0, producer.1, EDGE), &mut named)?;
    require_unique(&named)?;
    Ok(named)
}

fn curve_name(
    (document, feature): (DocumentGuid, FeatureId),
    parents: &CurveParents,
) -> Result<Vec<u8>, String> {
    let surface = match &parents.surface {
        Some(key) => decode_hex_key(key)?,
        None => derived::derived_body_key(document, FeatureId(parents.feature), "surface", 1)?,
    };
    let place = [place_number(parents.place)];
    let place = SemanticReferenceName::new(document, feature.0, EDGE, "section", "place", &place)?;
    let parents = [surface, place.encode()?];
    DerivedReferenceName::new(document, feature.0, EDGE, "section-curve", &parents)?.encode()
}

/// A name has only positive numbers: 0, -1, 1, -2 become 1, 2, 3, 4.
fn place_number(place: i64) -> u64 {
    (((place << 1) ^ (place >> 63)) as u64).saturating_add(1)
}

#[cfg(test)]
#[path = "section_curves_tests.rs"]
mod tests;
