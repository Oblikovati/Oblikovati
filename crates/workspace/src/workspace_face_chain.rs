// SPDX-License-Identifier: GPL-2.0-only
//! The face selections that a panel extends with the faces beside them (#4432).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_foundation::{DomainError, FaceKey};
use oblikovati_part::EvaluatedPart;

type Keys = Vec<Vec<u8>>;
type ChainRule = fn(&EvaluatedPart, &[Vec<u8>]) -> Result<Keys, DomainError>;

impl<F: DocumentFiles> Workspace<F> {
    /// Expand face selections `items` (`face:<hex>`) to all G1 tangent-continuous faces of the
    /// same curvature class (planar vs curved) on the owning solid body.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.face_chain(&["face:00".into()]).is_err(), "no part is open");
    /// ```
    pub fn face_chain(&mut self, items: &[String]) -> Result<Vec<String>, WorkspaceError> {
        self.expand_faces(items, EvaluatedPart::tangent_face_chain)
    }

    /// Expand Shell face selections: planar seeds stay single; curved seeds expand to G1-tangent
    /// neighbors including tangent planar faces.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.face_chain_shell(&["face:00".into()]).is_err());
    /// ```
    pub fn face_chain_shell(&mut self, items: &[String]) -> Result<Vec<String>, WorkspaceError> {
        self.expand_faces(items, EvaluatedPart::shell_face_chain)
    }

    /// Expand face selections to all edge-connected faces on the owning solid body (Mark, Unwrap).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.face_chain_connected(&["face:00".into()]).is_err());
    /// ```
    pub fn face_chain_connected(
        &mut self,
        items: &[String],
    ) -> Result<Vec<String>, WorkspaceError> {
        self.expand_faces(items, EvaluatedPart::connected_face_chain)
    }

    fn expand_faces(
        &mut self,
        items: &[String],
        chain: ChainRule,
    ) -> Result<Vec<String>, WorkspaceError> {
        let id = self.picked_part()?;
        let keys = items.iter().map(|item| face_key(item));
        let keys = keys.collect::<Result<Keys, _>>()?;
        let (evaluated, _) = self.part_with_result(id)?;
        let faces = chain(&evaluated, &keys)?;
        faces.into_iter().map(face_item).collect()
    }
}

/// The key of a selected face, such as `face:01ab`.
fn face_key(item: &str) -> Result<Vec<u8>, WorkspaceError> {
    let hex = item.split_once(':').map_or(item, |(_, hex)| hex);
    let key = FaceKey::decode_hex(hex)
        .map_err(|cause| WorkspaceError::Invalid(format!("face chain item {item:?}: {cause}")))?;
    Ok(key.as_bytes().to_vec())
}

fn face_item(key: Vec<u8>) -> Result<String, WorkspaceError> {
    Ok(format!("face:{}", FaceKey::new(key)?.encode_hex()))
}

#[cfg(test)]
#[path = "workspace_face_chain_tests.rs"]
mod tests;
