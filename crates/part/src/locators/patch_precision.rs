// SPDX-License-Identifier: GPL-2.0-only
//! Patch Precision: the isoparametric curves that the view draws on a surface (#4405).
//!
//! It is a display of the surface, thus the geometry does not change. The document keeps one locator
//! for each surface, and a new value changes that locator.

use super::{
    Locator, LocatorAnchor, LocatorKind, LocatorOptions,
    document::refused,
    measurement::{LocatorReading, LocatorValue, ValueUnit},
    number_field::{ISOPARMS_U, ISOPARMS_V},
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    kernel::body_queries::{
        collect_unique_shapes, face_region::FaceRegion, mesh_deviation::mesh_vertices::is_mesh,
    },
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use oblikovati_foundation::DomainError;

/// The most curves on a span. A larger number becomes this one.
pub(super) const MOST: i64 = 64;
/// The places on a span that the drawing of a curve joins.
const STEPS: usize = 16;

/// The `typed` numbers of curves along U and along V, which a relative entry adds to the `present` ones.
fn next_numbers(
    present: [i64; 2],
    typed: [i64; 2],
    is_relative: bool,
) -> Result<[i64; 2], DomainError> {
    if !is_relative && typed.iter().any(|number| *number <= 0) {
        let subject = format!("Patch Precision with {typed:?} curves per span");
        return Err(refused(subject, "1 or more"));
    }
    let start = if is_relative { present } else { [0; 2] };
    let sum = |axis: usize| start[axis].saturating_add(typed[axis]);
    Ok([0, 1].map(|axis| sum(axis).clamp(1, MOST)))
}

fn numbers_of(options: &LocatorOptions) -> [i64; 2] {
    [ISOPARMS_U, ISOPARMS_V].map(|field| field.of(options) as i64)
}

/// The label of the surface, such as "4 isoparms per span".
pub(super) fn precision_text(options: &LocatorOptions) -> String {
    match numbers_of(options) {
        [u, v] if u == v => format!("{u} isoparms per span"),
        [u, v] => format!("{u} x {v} isoparms per span"),
    }
}

impl PartDocument {
    /// Set how many curves each span of the `bodies`, such as `body:<key>`, shows along U and V. A
    /// span has its first curve at its knot, thus one curve shows the knots only. A relative entry adds
    /// the numbers to the present ones.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let surface = ["body:0a".to_owned()];
    /// doc.set_patch_precision(&surface, [2, 2], false).unwrap();
    /// doc.set_patch_precision(&surface, [3, 3], true).unwrap();
    /// assert_eq!(doc.patch_precision("body:0a"), Some([5, 5]));
    /// ```
    pub fn set_patch_precision(
        &mut self,
        bodies: &[String],
        typed: [i64; 2],
        is_relative: bool,
    ) -> Result<(), DomainError> {
        for body in bodies {
            let present = self.patch_precision(body).unwrap_or([1; 2]);
            let numbers = next_numbers(present, typed, is_relative)?;
            self.keep_precision(body, numbers)?;
        }
        self.bump_generation();
        Ok(())
    }

    /// The numbers of curves that each span of a body shows; `None` when it shows no curves.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.patch_precision("body:0a"), None);
    /// ```
    pub fn patch_precision(&self, body: &str) -> Option<[i64; 2]> {
        let anchor: LocatorAnchor = body.parse().ok()?;
        let mut locators = self.extras.locators.iter();
        let found = locators.find(|locator| shows_curves_of(locator, &anchor));
        found.map(|locator| numbers_of(&locator.options))
    }

    fn keep_precision(&mut self, body: &str, numbers: [i64; 2]) -> Result<(), DomainError> {
        let anchor: LocatorAnchor = body.parse()?;
        let mut locators = self.extras.locators.iter_mut();
        if let Some(found) = locators.find(|locator| shows_curves_of(locator, &anchor)) {
            keep_numbers(&mut found.options, numbers);
            return Ok(());
        }
        let command = LocatorKind::PatchPrecision.tool().command;
        let view = [0.0, 0.0, -1.0];
        let mut new = self.draft_locator(command, &[body.to_owned()], &[], view)?;
        keep_numbers(&mut new.options, numbers);
        self.extras.locators.push(new);
        Ok(())
    }
}

fn keep_numbers(options: &mut LocatorOptions, numbers: [i64; 2]) {
    for (field, number) in [ISOPARMS_U, ISOPARMS_V].iter().zip(numbers) {
        options.numbers.insert(field.id.into(), number as f64);
    }
}

fn shows_curves_of(locator: &Locator, body: &LocatorAnchor) -> bool {
    locator.kind == LocatorKind::PatchPrecision && locator.anchors.first() == Some(body)
}

impl EvaluatedPart {
    pub(super) fn patch_precision_reading(
        &self,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let [LocatorAnchor::Body(key)] = &locator.anchors[..] else {
            return Err(format!("{:?}: expected a surface", locator.anchors));
        };
        let faces = surfaces_of(&self.locator_body(key)?)?;
        let first = faces.first().ok_or("expected a surface, got curves")?;
        let region = FaceRegion::new(first)?;
        let numbers = numbers_of(&locator.options);
        let lines: Result<Vec<_>, _> = faces.iter().map(|it| isoparms(it, numbers)).collect();
        Ok(LocatorReading {
            values: vec![label_at(region.place(region.at_parts([0.5; 2]))?)],
            lines: lines?.concat(),
            ..LocatorReading::default()
        })
    }
}

fn surfaces_of(body: &Shape) -> Result<Vec<Shape>, String> {
    if is_mesh(body)? {
        return Err("A mesh has no isoparms: expected a surface".into());
    }
    collect_unique_shapes(body, ShapeEnum::Face, ShapeEnum::Shape)
}

/// The label has its own words, thus the value has no amount.
fn label_at(at: [f64; 3]) -> LocatorValue {
    LocatorValue {
        name: "Isoparms",
        amount: None,
        unit: ValueUnit::Percent,
        at,
        is_tie: false,
    }
}

/// The curves of constant U and then the ones of constant V, inside the borders of the face.
fn isoparms(face: &Shape, numbers: [i64; 2]) -> Result<Vec<Vec<[f64; 3]>>, String> {
    let region = FaceRegion::new(face)?;
    let knots = region.knots()?;
    let mut drawn = Vec::new();
    for (constant, number) in numbers.into_iter().enumerate() {
        let along = divided(&knots[1 - constant], STEPS);
        for value in divided(&knots[constant], number as usize) {
            let place = |other: &f64| match constant {
                0 => [value, *other],
                _ => [*other, value],
            };
            let path: Vec<_> = along.iter().map(place).collect();
            drawn.extend(region.inside(&path)?);
        }
    }
    Ok(drawn)
}

/// `count` values in each span, where the first one is its knot, and then the last knot.
fn divided(knots: &[f64], count: usize) -> Vec<f64> {
    let spans = knots.array_windows().flat_map(|[from, to]| {
        (0..count).map(move |index| from + (to - from) * index as f64 / count as f64)
    });
    spans.chain(knots.last().copied()).collect()
}
