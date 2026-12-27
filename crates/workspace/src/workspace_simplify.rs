// SPDX-License-Identifier: GPL-2.0-only
//! What Simplify needs from an assembly: the files of its parts, and a view without some of them
//! (#4433).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_assembly::EvaluatedOccurrence;
use oblikovati_foundation::DocumentId;
use oblikovati_part::EvaluatedPart;
use oblikovati_storage::DocumentFiles;
use std::{collections::BTreeSet, path::PathBuf};

/// The edges, the volume, and the lines of an envelope.
type Envelope = ([f64; 3], f64, Vec<[[f64; 3]; 2]>);

/// The components of one assembly that the view and the picks leave out. The document does not
/// change, thus this is not a visibility that the user can save or undo.
#[derive(Debug, Default)]
pub(crate) struct VeiledComponents {
    assembly: Option<DocumentId>,
    paths: BTreeSet<Vec<u64>>,
}

impl VeiledComponents {
    pub(crate) fn has(&self, assembly: DocumentId, path: &[u64]) -> bool {
        self.assembly == Some(assembly) && self.paths.contains(path)
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// Leave parts of an assembly out of its view, each one by its path of identities. An empty
    /// set shows all of them again. The answer tells if the view changes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let assembly = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// assert!(ws.veil_components(assembly, [vec![2]].into()));
    /// assert!(!ws.veil_components(assembly, [vec![2]].into()));
    /// ```
    pub fn veil_components(&mut self, assembly: DocumentId, paths: BTreeSet<Vec<u64>>) -> bool {
        let veiled = &mut self.state.aux.veiled;
        let is_same =
            veiled.paths == paths && (paths.is_empty() || veiled.assembly == Some(assembly));
        *veiled = VeiledComponents {
            assembly: Some(assembly),
            paths,
        };
        !is_same
    }

    /// The envelope around the parts of an assembly that `paths` name, in centimeters of the
    /// assembly: its edges, its volume, and the lines that show it. The shape has a word of the
    /// Simplify feature, such as "orthogonalBox".
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let assembly = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// assert!(ws.envelope_around(assembly, &[&[1]], "orthogonalBox").is_err());
    /// ```
    pub fn envelope_around(
        &mut self,
        assembly: DocumentId,
        paths: &[&[u64]],
        shape: &str,
    ) -> Result<Envelope, WorkspaceError> {
        let evaluated = self.evaluate_assembly(assembly)?;
        let placed = evaluated.occurrences().iter();
        let is_meant = |it: &&EvaluatedOccurrence| paths.contains(&it.occurrence_path.as_slice());
        let parts: Vec<_> = placed
            .filter(is_meant)
            .map(|it| (it.part.as_ref(), it.world_transform))
            .collect();
        Ok(EvaluatedPart::envelope_of(&parts, shape)?)
    }

    /// The file of the part at the end of a path of components; `None` for a part without a file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// let assembly = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// assert!(ws.component_file(assembly, &[1]).is_none());
    /// ```
    pub fn component_file(&self, assembly: DocumentId, path: &[u64]) -> Option<PathBuf> {
        let mut steps = path.iter();
        let part = steps.try_fold(assembly, |id, step| self.component_document(id, *step))?;
        self.document(part)?.path().map(PathBuf::from)
    }
}
