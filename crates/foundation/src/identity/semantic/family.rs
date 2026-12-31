// SPDX-License-Identifier: GPL-2.0-only
//! Semantic names that differ only in their last source. The faces of a mesh are one such family, and
//! the parts that they have in common need one check (#4405).
use super::{DocumentGuid, SemanticReferenceName};

/// The families that a check keeps. One body has a family for its faces and one for its edges.
const KEPT: usize = 4;

#[derive(Clone, Copy)]
pub(crate) struct SemanticFamily<'a> {
    prefix: &'a [u8],
    pub(crate) document: DocumentGuid,
    pub(crate) kind: u32,
}

impl<'a> SemanticFamily<'a> {
    /// The family of a name that passed no check yet. It is absent for a name without sources.
    fn of(bytes: &'a [u8]) -> Result<Option<Self>, String> {
        let name = SemanticReferenceName::decode(bytes)?;
        let (prefix, _) = bytes.split_at(bytes.len() - 8);
        Ok((!name.sources.is_empty()).then_some(Self {
            prefix,
            document: name.document,
            kind: name.kind,
        }))
    }

    /// If the full check would give the document and the kind of this family for `name`. Only the
    /// last source is different, and each source except zero is permitted.
    fn contains(&self, name: &[u8]) -> bool {
        name.len() == self.prefix.len() + 8
            && name.starts_with(self.prefix)
            && name[self.prefix.len()..] != [0; 8]
    }
}

/// The last families of a sequence of names.
#[derive(Default)]
pub(crate) struct SemanticFamilies<'a>(Vec<SemanticFamily<'a>>);

impl<'a> SemanticFamilies<'a> {
    pub(crate) fn find(&self, name: &[u8]) -> Option<SemanticFamily<'a>> {
        self.0.iter().find(|family| family.contains(name)).copied()
    }

    /// The document of `name` when it is a face, an edge, a corner, or a body of a family here.
    pub(crate) fn topology_document(&self, name: &[u8]) -> Option<DocumentGuid> {
        let family = self.find(name)?;
        matches!(family.kind, 1..=4).then_some(family.document)
    }

    /// Check a semantic name of a family that is not here, and keep the family.
    pub(crate) fn admit(&mut self, name: &'a [u8]) -> Result<(), String> {
        let family = SemanticFamily::of(name)?;
        if self.0.len() == KEPT {
            self.0.remove(0);
        }
        self.0.extend(family);
        Ok(())
    }
}

#[cfg(test)]
#[path = "family_tests.rs"]
mod tests;
