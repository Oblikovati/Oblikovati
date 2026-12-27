// SPDX-License-Identifier: GPL-2.0-only
//! Ordered assembly presentation, independent of a window, model crate, or persisted cache.

/// The same finite nesting limit used by assembly selection.
pub const MAX_ASSEMBLY_DEPTH: usize = 128;

/// Supplies component scenes and combines them at occurrence boundaries.
/// Example: a desktop adapter evaluates a part and presents its result without changing its recipe.
pub trait AssemblyPresentationSource {
    /// An accumulated result; example: a scene with diagnostics and visible-body counts.
    type Output;
    /// Occurrence descriptor supplied by the assembly host.
    type Occurrence;
    /// Start an empty result; example: `source.empty()` for a new assembly node.
    fn empty(&mut self) -> Self::Output;
    /// Read the current owner and authored occurrences; example: `source.occurrences(id)?`.
    fn occurrences(&self, owner: u64) -> Result<(u64, Vec<Self::Occurrence>), String>;
    /// Tell whether an occurrence is visible (not suppressed, hidden, or virtual).
    fn is_occurrence_visible(&self, occurrence: &Self::Occurrence) -> bool;
    /// Read the display name of an occurrence for diagnostics.
    fn occurrence_name<'a>(&self, occurrence: &'a Self::Occurrence) -> &'a str;
    /// Resolve one component without guessing; example: `source.component(owner, occurrence)?`.
    fn component(&self, owner: u64, occurrence: &Self::Occurrence) -> Result<u64, String>;
    /// Tell whether a resolved component has children; example: `source.is_assembly(id)?`.
    fn is_assembly(&self, component: u64) -> Result<bool, String>;
    /// Evaluate one analytic part for display; example: `source.part(id)?`.
    fn part(&mut self, component: u64) -> Result<Self::Output, String>;
    /// Apply one occurrence placement; example: `source.place(scene, occurrence)?`.
    fn place(&self, scene: &mut Self::Output, occurrence: &Self::Occurrence) -> Result<(), String>;
    /// Apply transient selection styling; example: `source.select(scene)`.
    fn select(&self, scene: &mut Self::Output);
    /// Apply optional per-occurrence highlight styling; example: Copy Components blue/turquoise or hover green.
    fn style_occurrence(&self, _path: &[(u64, u64, usize)], _scene: &mut Self::Output) {}
    /// Append a completed child in occurrence order; example: `source.append(parent, child)`.
    fn append(&self, parent: &mut Self::Output, child: Self::Output);
    /// Retain a local failure; example: `source.fail(parent, message)`.
    fn fail(&self, parent: &mut Self::Output, message: String);
}

/// Present a referenced assembly without taking ownership of its model.
/// Selection paths are session-scoped; `None` disables occurrence tint. The source owns part styling.
/// Example: `present_assembly(&mut source, document, None)?` for a native scene.
pub fn present_assembly<S: AssemblyPresentationSource>(
    source: &mut S,
    document: u64,
    selection: Option<&[(u64, u64, usize)]>,
) -> Result<S::Output, String> {
    present_nested(source, document, &[], selection)
}

fn present_nested<S: AssemblyPresentationSource>(
    source: &mut S,
    document: u64,
    parent: &[(u64, u64, usize)],
    selection: Option<&[(u64, u64, usize)]>,
) -> Result<S::Output, String> {
    if parent.len() > MAX_ASSEMBLY_DEPTH {
        let msg = format!("assembly document {document}: expected at most 128 nested levels");
        return Err(msg);
    }
    let mut result = source.empty();
    let (gen_id, occurrences) = source.occurrences(document)?;
    let owner = (document, gen_id);
    append_visible_occurrences(source, &mut result, owner, &occurrences, parent, selection);
    Ok(result)
}

fn append_visible_occurrences<S: AssemblyPresentationSource>(
    source: &mut S,
    result: &mut S::Output,
    owner: (u64, u64),
    occurrences: &[S::Occurrence],
    parent: &[(u64, u64, usize)],
    selection: Option<&[(u64, u64, usize)]>,
) {
    for (ordinal, occ) in occurrences.iter().enumerate() {
        if source.is_occurrence_visible(occ) {
            append_occurrence(source, result, owner, ordinal, occ, parent, selection);
        }
    }
}

fn append_occurrence<S: AssemblyPresentationSource>(
    source: &mut S,
    result: &mut S::Output,
    owner: (u64, u64),
    ordinal: usize,
    occurrence: &S::Occurrence,
    parent: &[(u64, u64, usize)],
    selection: Option<&[(u64, u64, usize)]>,
) {
    let mut path = parent.to_vec();
    path.push((owner.0, owner.1, ordinal));
    match present_occurrence(source, owner.0, occurrence, &path, selection) {
        Ok(scene) => source.append(result, scene),
        Err(error) => {
            let name = source.occurrence_name(occurrence);
            source.fail(result, format!("occurrence {name:?}: {error}"));
        }
    }
}

fn present_occurrence<S: AssemblyPresentationSource>(
    source: &mut S,
    owner: u64,
    occurrence: &S::Occurrence,
    path: &[(u64, u64, usize)],
    selection: Option<&[(u64, u64, usize)]>,
) -> Result<S::Output, String> {
    let component = source.component(owner, occurrence)?;
    let mut result = if source.is_assembly(component)? {
        present_nested(source, component, path, selection)?
    } else {
        source.part(component)?
    };
    source.place(&mut result, occurrence)?;
    if selection == Some(path) {
        source.select(&mut result);
    }
    source.style_occurrence(path, &mut result);
    Ok(result)
}

#[cfg(test)]
mod tests;
