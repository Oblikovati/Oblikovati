// SPDX-License-Identifier: GPL-2.0-only
//! Canonical, bounded identities derived from complete parent names (#4045).
use super::{DocumentGuid, ReferenceEnvelope, ReferenceScheme, SemanticReferenceName};

use sha2::{Digest, Sha256};

const MAX_DEPTH: usize = 8;
const MAX_PARENTS: usize = 16;
const MAX_BYTES: usize = 16384;
const MAX_DERIVED_PARENT_BYTES: usize = 2048;

/// A versioned topology identity with its ordered parent set, or with one digest of a set that has
/// more than 16 parents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DerivedReferenceName {
    document: DocumentGuid,
    feature: u64,
    kind: u32,
    role: String,
    parents: Vec<Vec<u8>>,
}

impl DerivedReferenceName {
    /// Create a canonical parent-derived name; example: `DerivedReferenceName::new(doc, 2, 2, "edge", &[face])?`.
    pub fn new(
        document: DocumentGuid,
        feature: u64,
        kind: u32,
        role: &str,
        parents: &[Vec<u8>],
    ) -> Result<Self, String> {
        let mut ordered = parents.to_vec();
        ordered.sort();
        validate_header(feature, kind, role, 0)?;
        require_distinct(&ordered)?;
        let mut compacted = Vec::with_capacity(ordered.len());
        for parent in &ordered {
            let (parent_doc, parent_depth, is_derived) = inspect_parent(parent, 0)?;
            if parent.len() > u16::MAX as usize || parent_doc != document {
                return Err(format!(
                    "derived parent {parent:?}: expected a bounded name in document {document}"
                ));
            }
            if parent_depth >= MAX_DEPTH - 1
                || (is_derived && parent.len() > MAX_DERIVED_PARENT_BYTES)
            {
                compacted.push(compact_parent(document, parent)?);
            } else {
                compacted.push(parent.clone());
            }
        }
        compacted.sort();
        if compacted.len() > MAX_PARENTS {
            compacted = vec![digest_parent_set(document, feature, &ordered)?];
        }
        validate_parent_list(&compacted)?;
        let result = Self {
            document,
            feature,
            kind,
            role: role.into(),
            parents: compacted,
        };
        require_payload_size(result.payload_size())?;
        Ok(result)
    }

    /// Encode a canonical versioned name; example: `name.encode()?`.
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let mut payload = Vec::with_capacity(self.payload_size());
        payload.extend_from_slice(self.document.as_bytes());
        payload.push(self.role.len() as u8);
        payload.extend_from_slice(self.role.as_bytes());
        payload.push(self.parents.len() as u8);
        for parent in &self.parents {
            payload.extend_from_slice(&(parent.len() as u16).to_le_bytes());
            payload.extend_from_slice(parent);
        }
        require_payload_size(payload.len())?;
        ReferenceEnvelope {
            scheme: ReferenceScheme::Derived,
            context: self.feature,
            kind: self.kind,
            payload: &payload,
        }
        .encode_current()
        .map_err(|cause| cause.to_string())
    }

    /// The GUID, the two counts and the role, then each parent after its 2-byte length.
    fn payload_size(&self) -> usize {
        let parents: usize = self.parents.iter().map(|parent| parent.len() + 2).sum();
        16 + 2 + self.role.len() + parents
    }

    /// Decode and validate a canonical derived name; example: `DerivedReferenceName::decode(&key)?`.
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        decode_at(bytes, 0)
    }
    /// Read the owning document; example: `name.document()`.
    pub fn document(&self) -> DocumentGuid {
        self.document
    }
    /// Read the feature that generated this derived entity; example: `name.feature()`.
    pub fn feature(&self) -> u64 {
        self.feature
    }
    /// Read the canonical parent keys that produced this derived entity; example: `name.parents()`.
    pub fn parents(&self) -> &[Vec<u8>] {
        &self.parents
    }
}

/// Validate a topology name and read its document; example: `topology_reference_document(&key)?`.
pub fn topology_reference_document(bytes: &[u8]) -> Result<DocumentGuid, String> {
    parent_document(bytes, 0)
}

fn parent_document(bytes: &[u8], depth: usize) -> Result<DocumentGuid, String> {
    inspect_parent(bytes, depth).map(|(document, _, _)| document)
}

fn inspect_parent(bytes: &[u8], depth: usize) -> Result<(DocumentGuid, usize, bool), String> {
    let envelope = ReferenceEnvelope::decode(bytes).map_err(|cause| cause.to_string())?;
    if !matches!(envelope.kind, 1..=4) {
        return Err(format!(
            "topology parent kind {}: expected 1..=4",
            envelope.kind
        ));
    }
    match envelope.scheme {
        ReferenceScheme::Semantic => {
            let document = SemanticReferenceName::decode_document(bytes)?;
            Ok((document, 0, false))
        }
        ReferenceScheme::Derived => {
            let (view, max_depth) = view_at(bytes, depth)?;
            Ok((view.document, max_depth, true))
        }
        other => Err(format!(
            "topology reference scheme {other:?}: expected semantic or derived"
        )),
    }
}

fn compact_parent(document: DocumentGuid, parent: &[u8]) -> Result<Vec<u8>, String> {
    let envelope = ReferenceEnvelope::decode(parent).map_err(|cause| cause.to_string())?;
    let digest = Sha256::digest(parent).into();
    digest_name(
        document,
        (envelope.context, envelope.kind),
        "derived-digest",
        digest,
    )
}

/// One name for a set above the parent limit. A mesh vertex can have any number of edges, and the
/// digest covers each parent with its length, so two different sets do not get one name (#4417).
fn digest_parent_set(
    document: DocumentGuid,
    feature: u64,
    ordered: &[Vec<u8>],
) -> Result<Vec<u8>, String> {
    let mut hasher = Sha256::new();
    for parent in ordered {
        hasher.update((parent.len() as u64).to_le_bytes());
        hasher.update(parent);
    }
    let first = ReferenceEnvelope::decode(&ordered[0]).map_err(|cause| cause.to_string())?;
    digest_name(
        document,
        (feature, first.kind),
        "derived-set-digest",
        hasher.finalize().into(),
    )
}

fn digest_name(
    document: DocumentGuid,
    (context, kind): (u64, u32),
    role: &str,
    digest: [u8; 32],
) -> Result<Vec<u8>, String> {
    let words: [u64; 8] = std::array::from_fn(|index| {
        let offset = index * 4;
        let chunk = [
            digest[offset],
            digest[offset + 1],
            digest[offset + 2],
            digest[offset + 3],
        ];
        u64::from(u32::from_le_bytes(chunk)) + 1
    });
    SemanticReferenceName::new(document, context, kind, role, "sha256", &words)?.encode()
}

fn require_payload_size(size: usize) -> Result<(), String> {
    if size > MAX_BYTES {
        return Err(format!(
            "derived payload {size}: expected at most {MAX_BYTES} bytes"
        ));
    }
    Ok(())
}

fn validate_header(feature: u64, kind: u32, role: &str, depth: usize) -> Result<(), String> {
    if depth >= MAX_DEPTH
        || feature == 0
        || !matches!(kind, 1..=4)
        || role.is_empty()
        || role.len() > 64
        || !role
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(format!(
            "derived feature {feature}, kind {kind}, role {role:?}, depth {depth}: expected valid topology identity below depth {MAX_DEPTH}"
        ));
    }
    Ok(())
}

fn require_distinct<Name: Ord>(parents: &[Name]) -> Result<(), String> {
    if parents.is_empty() || parents.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(format!(
            "derived parents {}: expected one or more distinct parents",
            parents.len()
        ));
    }
    Ok(())
}

fn validate_parent_list<Name: Ord>(parents: &[Name]) -> Result<(), String> {
    require_distinct(parents)?;
    if parents.len() > MAX_PARENTS {
        return Err(format!(
            "derived parents {}: expected 1..={MAX_PARENTS} distinct canonical parents",
            parents.len()
        ));
    }
    Ok(())
}

fn validate_parts(
    document: DocumentGuid,
    feature: u64,
    kind: u32,
    role: &str,
    parents: &[&[u8]],
    depth: usize,
) -> Result<usize, String> {
    validate_header(feature, kind, role, depth)?;
    validate_parent_list(parents)?;
    let mut subtree_depth = 1;
    for parent in parents {
        if parent.len() > u16::MAX as usize {
            return Err(format!(
                "derived parent {parent:?}: expected a bounded name in document {document}"
            ));
        }
        let (parent_doc, parent_depth, _) = inspect_parent(parent, depth + 1)?;
        if parent_doc != document {
            return Err(format!(
                "derived parent {parent:?}: expected a bounded name in document {document}"
            ));
        }
        subtree_depth = subtree_depth.max(parent_depth + 1);
    }
    Ok(subtree_depth)
}

/// A validated name that borrows its bytes. A nested name is checked at each level, and a copy of
/// all parents at each level was most of the time to name a dense mesh (#4410).
struct DerivedNameView<'a> {
    document: DocumentGuid,
    feature: u64,
    kind: u32,
    role: &'a str,
    parents: Vec<&'a [u8]>,
}

impl From<DerivedNameView<'_>> for DerivedReferenceName {
    fn from(view: DerivedNameView<'_>) -> Self {
        Self {
            document: view.document,
            feature: view.feature,
            kind: view.kind,
            role: view.role.into(),
            parents: view.parents.into_iter().map(<[u8]>::to_vec).collect(),
        }
    }
}

fn decode_at(bytes: &[u8], depth: usize) -> Result<DerivedReferenceName, String> {
    view_at(bytes, depth).map(|(view, _)| view.into())
}

/// Validate a derived name and give it with the depth of its deepest parent chain.
fn view_at(bytes: &[u8], depth: usize) -> Result<(DerivedNameView<'_>, usize), String> {
    if depth >= MAX_DEPTH || bytes.len() > MAX_BYTES + 21 {
        return Err(format!(
            "derived reference depth {depth}, bytes {}: expected depth below {MAX_DEPTH} and bounded bytes",
            bytes.len()
        ));
    }
    let envelope = ReferenceEnvelope::decode(bytes).map_err(|cause| cause.to_string())?;
    if envelope.scheme != ReferenceScheme::Derived {
        return Err(format!(
            "reference scheme {:?}: expected derived",
            envelope.scheme
        ));
    }
    let mut reader = Reader(envelope.payload);
    let guid: [u8; 16] = reader.take(16)?.try_into().expect("validated GUID length");
    let document = DocumentGuid::from_bytes(guid);
    let role_len = reader.byte()? as usize;
    let role = std::str::from_utf8(reader.take(role_len)?).map_err(|cause| cause.to_string())?;
    let parents = reader.parents()?;
    if !reader.0.is_empty() {
        return Err(format!(
            "derived payload trailing bytes {}: expected none",
            reader.0.len()
        ));
    }
    let subtree_depth = validate_parts(
        document,
        envelope.context,
        envelope.kind,
        role,
        &parents,
        depth,
    )?;
    Ok((
        DerivedNameView {
            document,
            feature: envelope.context,
            kind: envelope.kind,
            role,
            parents,
        },
        subtree_depth,
    ))
}

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8], String> {
        if count > self.0.len() {
            return Err(format!(
                "derived payload remaining {}: expected {count} bytes",
                self.0.len()
            ));
        }
        let (value, rest) = self.0.split_at(count);
        self.0 = rest;
        Ok(value)
    }
    fn byte(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn parents(&mut self) -> Result<Vec<&'a [u8]>, String> {
        let count = self.byte()? as usize;
        if count == 0 || count > MAX_PARENTS {
            return Err(format!(
                "derived parent count {count}: expected 1..={MAX_PARENTS}"
            ));
        }
        let mut parents = Vec::with_capacity(count);
        for _ in 0..count {
            let len =
                u16::from_le_bytes(self.take(2)?.try_into().expect("validated length")) as usize;
            parents.push(self.take(len)?);
        }
        Ok(parents)
    }
}
