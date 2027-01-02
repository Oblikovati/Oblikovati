// SPDX-License-Identifier: GPL-2.0-only
//! A name that is checked one time, and is then a parent of many new names (#4410).
use super::{
    DocumentGuid, SemanticFamilies,
    derived::{MAX_DEPTH, check_topology_name, compact_parent},
};
use std::borrow::Cow;

const MAX_DERIVED_PARENT_BYTES: usize = 2048;

/// A name that passed every check, as the parent of any number of new names.
/// Example: `let face = CheckedParent::new(&face_key)?;`.
pub struct CheckedParent<'a> {
    pub(super) bytes: &'a [u8],
    document: DocumentGuid,
    depth: usize,
}

impl<'a> CheckedParent<'a> {
    /// Check a semantic or derived topology name; example: `CheckedParent::new(&key)?`.
    pub fn new(bytes: &'a [u8]) -> Result<Self, String> {
        let (document, depth) = check_topology_name(bytes, &|_| None)?;
        Ok(Self {
            bytes,
            document,
            depth,
        })
    }

    /// Check many names. The names of one mesh are alike, and the part that they have in common is
    /// checked one time (#4405). Example: `CheckedParent::list([&edge[..], &rim])?`.
    pub fn list(names: impl IntoIterator<Item = &'a [u8]>) -> Result<Vec<Self>, String> {
        let mut families = SemanticFamilies::default();
        let names = names.into_iter();
        names
            .map(|name| Self::with_families(name, &mut families))
            .collect()
    }

    fn with_families(bytes: &'a [u8], families: &mut SemanticFamilies<'a>) -> Result<Self, String> {
        if let Some(document) = families.topology_document(bytes) {
            return Ok(Self {
                bytes,
                document,
                depth: 0,
            });
        }
        let checked = Self::new(bytes)?;
        // Only a semantic name has no parents.
        if checked.depth == 0 {
            families.admit(bytes)?;
        }
        Ok(checked)
    }

    /// The name itself, or its digest when it is too deep or too long to be a parent.
    pub(super) fn bounded(&self, document: DocumentGuid) -> Result<Cow<'a, [u8]>, String> {
        let parent = self.bytes;
        if parent.len() > u16::MAX as usize || self.document != document {
            return Err(format!(
                "derived parent {parent:?}: expected a bounded name in document {document}"
            ));
        }
        let too_long = self.depth > 0 && parent.len() > MAX_DERIVED_PARENT_BYTES;
        if self.depth >= MAX_DEPTH - 1 || too_long {
            return compact_parent(document, parent).map(Cow::Owned);
        }
        Ok(Cow::Borrowed(parent))
    }
}
