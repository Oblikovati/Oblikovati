// SPDX-License-Identifier: GPL-2.0-only
//! The placed parts that a feature of an assembly machines.

use crate::eval::EvaluatedOccurrence;
use oblikovati_api::wire::AssemblyFeatureInfo;

/// A participant is a component of the assembly with all parts in it. A list of paths limits the
/// feature to the parts that it names, from the component of the assembly down to the part.
pub(super) fn participates(feature: &AssemblyFeatureInfo, placed: &EvaluatedOccurrence) -> bool {
    let mut participants = feature.participants.iter().flatten();
    if !participants.any(|id| placed.occurrence_path.first() == Some(id)) {
        return false;
    }
    let paths = feature.participant_paths.as_deref().unwrap_or_default();
    let mut names = paths.iter().map(|path| path.as_deref().unwrap_or_default());
    paths.is_empty() || names.any(|path| path == placed.name_path)
}
