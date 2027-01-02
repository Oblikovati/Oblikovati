// SPDX-License-Identifier: GPL-2.0-only
//! Open the rectangular patterns of the sketch recipe versions 16 to 26 (#4430). A pattern that the
//! present record cannot have becomes normal geometry, and the document tells it to the user.

use super::{StoredSketchCollection, sketch_codec_error};
use crate::sketch::{
    EARLIER_PATTERN_VERSIONS, EarlierRectangularPattern, SKETCH_RECIPE_VERSION, Sketch2D,
    SketchRecipe, SketchRectangularPattern, length_of,
};
use oblikovati_foundation::{Defect, Diagnostic, Severity};
use oblikovati_parameters::{ParameterCodec, ParameterCollection};
use oblikovati_storage::{PackageCodecError, RawDocumentPackage};
use serde_yaml_ng::Value;

/// The records of one sketch, with the position of the sketch in the document.
type EarlierRecords = (usize, Vec<Value>);

/// The sketches of the document in the present recipe version, and a message for each pattern that
/// is normal geometry now.
/// Example: `let (stored, notes) = read_stored_sketches(package, section)?;`.
pub(super) fn read_stored_sketches(
    package: &RawDocumentPackage,
    section: &Value,
) -> Result<(StoredSketchCollection, Vec<Diagnostic>), PackageCodecError> {
    let mut section = section.clone();
    let earlier = take_earlier_records(&mut section);
    let mut stored = serde_yaml_ng::from_value(section).map_err(sketch_codec_error)?;
    let notes = match earlier.is_empty() {
        true => Vec::new(),
        false => put_upgraded_records(package, &mut stored, earlier)?,
    };
    Ok((stored, notes))
}

/// Give each sketch its records in the present version. The result is the messages.
fn put_upgraded_records(
    package: &RawDocumentPackage,
    stored: &mut StoredSketchCollection,
    earlier: Vec<EarlierRecords>,
) -> Result<Vec<Diagnostic>, PackageCodecError> {
    let parameters = ParameterCodec::restore_document_parameters(package)?.parameters;
    let mut notes = Vec::new();
    for (position, records) in earlier {
        let sketch = &mut stored.recipe.sketches[position];
        let (kept, refused) = upgrade_records(&mut sketch.geometry, records, &parameters)?;
        let name = &sketch.name;
        notes.extend(refused.into_iter().map(|refused| refused.note(name)));
        write_records(&mut sketch.geometry, kept);
    }
    Ok(notes)
}

/// Take the old records out of the section, because the present recipe cannot read them.
fn take_earlier_records(section: &mut Value) -> Vec<EarlierRecords> {
    let sketches = section
        .get_mut("recipe")
        .and_then(|it| it.get_mut("sketches"));
    let sketches = sketches.and_then(Value::as_sequence_mut);
    let sketches = sketches.into_iter().flatten().enumerate();
    let records = sketches.filter_map(|(position, sketch)| {
        let records = take_records(sketch.get_mut("geometry")?)?;
        Some((position, records))
    });
    records.collect()
}

fn take_records(geometry: &mut Value) -> Option<Vec<Value>> {
    let version = u32::try_from(geometry.get("version")?.as_u64()?).ok()?;
    if !EARLIER_PATTERN_VERSIONS.contains(&version) {
        return None;
    }
    let geometry = geometry.as_mapping_mut()?;
    // A value that is no list stays, and the recipe refuses it as each other wrong value.
    geometry.get("rectangular_patterns")?.as_sequence()?;
    let records = geometry.remove("rectangular_patterns")?;
    records.as_sequence().cloned()
}

/// A pattern that is normal geometry now.
struct RefusedPattern {
    /// The number of the pattern in the browser.
    number: usize,
    cause: String,
}

impl RefusedPattern {
    fn note(self, sketch: &str) -> Diagnostic {
        let name = format!("Rectangular Pattern{} of {sketch}", self.number);
        let message = format!(
            "{name} is normal geometry now, because this version cannot have its settings: {}",
            self.cause
        );
        let expected = "settings that make the same copies";
        let defect = Defect::new("sketch.pattern.converted", name, self.cause, expected);
        Diagnostic::new(Severity::Warning, "sketch.pattern.converted", message).with_defect(defect)
    }
}

fn upgrade_records(
    geometry: &mut SketchRecipe,
    records: Vec<Value>,
    parameters: &ParameterCollection<u64>,
) -> Result<(Vec<SketchRectangularPattern>, Vec<RefusedPattern>), PackageCodecError> {
    let mut sketch = Sketch2D::from_recipe(geometry).map_err(sketch_codec_error)?;
    let (mut kept, mut refused) = (Vec::new(), Vec::new());
    for (number, record) in (1..).zip(records) {
        match upgrade_record(&mut sketch, record, parameters) {
            Ok(pattern) => kept.push(pattern),
            Err(cause) => refused.push(RefusedPattern { number, cause }),
        }
    }
    Ok((kept, refused))
}

/// The sketch adopts the pattern, thus the document also accepts it.
fn upgrade_record(
    sketch: &mut Sketch2D,
    record: Value,
    parameters: &ParameterCollection<u64>,
) -> Result<SketchRectangularPattern, String> {
    let earlier: EarlierRectangularPattern =
        serde_yaml_ng::from_value(record).map_err(|cause| cause.to_string())?;
    let pattern = earlier.upgraded(sketch, |id| length_of(parameters, id))?;
    sketch
        .adopt_patterns(std::slice::from_ref(&pattern))
        .map_err(|cause| cause.to_string())?;
    Ok(pattern)
}

fn write_records(geometry: &mut SketchRecipe, kept: Vec<SketchRectangularPattern>) {
    if kept.is_empty() {
        return;
    }
    geometry.version = SKETCH_RECIPE_VERSION;
    geometry.rectangular_patterns = Some(kept);
}

#[cfg(test)]
#[path = "earlier_patterns_tests.rs"]
mod tests;
