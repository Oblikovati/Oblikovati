// SPDX-License-Identifier: GPL-2.0-only
//! The last measurement of each locator (#4405).
//!
//! A deviation needs thousands of closest points, thus an edit must not measure a locator again whose
//! geometry is as before. An edit also builds the later features again. Such a feature has new
//! shapes, thus their exact control points decide when the shapes are not the same objects.

use super::{
    Locator, LocatorAnchor, LocatorKind, LocatorOptions,
    measurement::{LocatorReading, Resolved},
    model_check::ModelDefect,
    number_field::{LEAST_SHOWN, MOST_SHOWN},
    table_fields::PRECISION,
};
use crate::{eval::EvaluatedPart, kernel::body_queries::deviation_range::has_same_geometry};
use std::{
    collections::BTreeMap,
    sync::{Arc, MutexGuard, PoisonError},
};

/// The measurements that are correct until their own geometry or their own options change.
#[derive(Default)]
pub(crate) struct LocatorCache {
    /// The view shows a part of the values, and the Deviation Table has all of them. Thus a locator
    /// can have two measurements, and the second one is `true`.
    kept: BTreeMap<(u64, bool), Kept>,
    /// The results of the last Check Model. Another sequence of its table checks nothing again.
    pub(super) last_check: Arc<Vec<ModelDefect>>,
    #[cfg(test)]
    measurements: usize,
}

/// A measurement with all that it depends on. The shapes stay alive here, thus a new shape cannot
/// have the address of an old one.
struct Kept {
    kind: LocatorKind,
    anchors: Vec<LocatorAnchor>,
    options: LocatorOptions,
    geometry: Vec<Result<Resolved, String>>,
    reading: Result<LocatorReading, String>,
}

impl LocatorCache {
    /// How many times a locator was measured. A test uses it and not a time.
    #[cfg(test)]
    pub(super) fn measurements(&self) -> usize {
        self.measurements
    }

    /// The reading of `locator`, which is measured only when something that it depends on changed.
    pub(super) fn read(
        &mut self,
        part: &EvaluatedPart,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        self.read_for((locator.id, false), part, locator)
    }

    /// As [`Self::read`], for the table with all values.
    pub(super) fn read_for_table(
        &mut self,
        part: &EvaluatedPart,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        self.read_for((locator.id, true), part, locator)
    }

    fn read_for(
        &mut self,
        key: (u64, bool),
        part: &EvaluatedPart,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let options = locator.options.measured();
        let geometry = part.locator_geometry(locator);
        let kept = self.kept.get(&key);
        let kept = kept.filter(|kept| kept.is_for(locator, &options, &geometry));
        if let Some(kept) = kept {
            return kept.reading.clone();
        }
        self.count_measurement();
        let reading = part.read_locator(locator);
        let kept = Kept::new(locator, options, geometry, reading.clone());
        self.kept.insert(key, kept);
        reading
    }

    fn count_measurement(&mut self) {
        #[cfg(test)]
        {
            self.measurements += 1;
        }
    }

    /// Forget the measurement of each deleted locator.
    pub(super) fn keep_only(&mut self, is_known: impl Fn(u64) -> bool) {
        self.kept.retain(|(id, _), _| is_known(*id));
    }
}

impl Kept {
    fn new(
        locator: &Locator,
        options: LocatorOptions,
        geometry: Vec<Result<Resolved, String>>,
        reading: Result<LocatorReading, String>,
    ) -> Self {
        Self {
            kind: locator.kind,
            anchors: locator.anchors.clone(),
            options,
            geometry,
            reading,
        }
    }

    fn is_for(
        &self,
        locator: &Locator,
        options: &LocatorOptions,
        geometry: &[Result<Resolved, String>],
    ) -> bool {
        let is_same = |(a, b): (&Result<Resolved, String>, &Result<Resolved, String>)| match (a, b)
        {
            (Ok(a), Ok(b)) => a.is_same(b),
            (Err(a), Err(b)) => a == b,
            _ => false,
        };
        self.kind == locator.kind
            && self.anchors == locator.anchors
            && self.options == *options
            && self.geometry.len() == geometry.len()
            && self.geometry.iter().zip(geometry).all(is_same)
    }
}

impl LocatorOptions {
    /// The options that a measurement depends on. The other ones change only the text of a label.
    fn measured(&self) -> Self {
        let mut measured = Self {
            show_prefix: false,
            text: String::new(),
            ..self.clone()
        };
        for limit in [&LEAST_SHOWN, &MOST_SHOWN, &PRECISION] {
            measured.numbers.remove(limit.id);
        }
        measured
    }
}

impl Resolved {
    /// The same place, or a shape with the same geometry.
    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Point(a), Self::Point(b)) => a == b,
            (Self::Plane(a), Self::Plane(b)) => a == b,
            (Self::Edge(a), Self::Edge(b)) | (Self::Face(a), Self::Face(b)) => {
                a.is_equal(b) || has_same_geometry(a, b)
            }
            // An edit of a mesh gives it a new shape.
            (Self::Body(a), Self::Body(b)) => a.is_equal(b),
            _ => false,
        }
    }
}

impl EvaluatedPart {
    /// The last measurements. A thread that stopped with a panic left complete ones.
    pub(super) fn locator_cache(&self) -> MutexGuard<'_, LocatorCache> {
        self.locators.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The full geometry of each anchor, and of the surfaces in the chain of a gap check. A place on
    /// an edge depends on the full edge.
    fn locator_geometry(&self, locator: &Locator) -> Vec<Result<Resolved, String>> {
        let anchors = locator.anchors.iter().cloned().map(LocatorAnchor::whole);
        let chained = self.chained_sides(locator).into_iter();
        let chained = chained.map(|face| Ok(Resolved::Face(face)));
        let own = anchors.map(|anchor| self.resolve(&anchor));
        own.chain(chained).collect()
    }
}
