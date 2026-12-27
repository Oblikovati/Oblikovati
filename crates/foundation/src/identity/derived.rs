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
    /// The largest number of parents that a name holds in full; a larger set becomes one digest.
    /// Example: `parents.len() <= DerivedReferenceName::MAX_PARENTS`.
    pub const MAX_PARENTS: usize = MAX_PARENTS;

    /// Create a canonical parent-derived name; example: `DerivedReferenceName::new(doc, 2, 2, "edge", &[face])?`.
    pub fn new(
        document: DocumentGuid,
        feature: u64,
        kind: u32,
        role: &str,
        parents: &[Vec<u8>],
    ) -> Result<Self, String> {
        validate_header(feature, kind, role, 0)?;
        let checked: Vec<_> = parents
            .iter()
            .map(|parent| CheckedParent::new(parent))
            .collect::<Result<_, _>>()?;
        let checked: Vec<_> = checked.iter().collect();
        Self::from_checked(document, feature, kind, role, &checked)
    }

    /// The same name as [`Self::new`], from parents that are checked already. Many entities of a
    /// mesh share a parent, and one check for each use was most of the naming time (#4410).
    /// Example: `DerivedReferenceName::from_checked(doc, 2, 3, "corner", &[&edge])?`.
    pub fn from_checked(
        document: DocumentGuid,
        feature: u64,
        kind: u32,
        role: &str,
        parents: &[&CheckedParent<'_>],
    ) -> Result<Self, String> {
        validate_header(feature, kind, role, 0)?;
        let result = Self {
            document,
            feature,
            kind,
            role: role.into(),
            parents: compact_parents(document, feature, parents)?,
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
    check_topology_name(bytes, &|_| None).map(|(document, _)| document)
}

/// A name that passed every check, as the parent of any number of new names.
/// Example: `let face = CheckedParent::new(&face_key)?;`.
pub struct CheckedParent<'a> {
    bytes: &'a [u8],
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

    /// The name itself, or its digest when it is too deep or too long to be a parent.
    fn bounded(&self, document: DocumentGuid) -> Result<Vec<u8>, String> {
        let parent = self.bytes;
        if parent.len() > u16::MAX as usize || self.document != document {
            return Err(format!(
                "derived parent {parent:?}: expected a bounded name in document {document}"
            ));
        }
        let too_long = self.depth > 0 && parent.len() > MAX_DERIVED_PARENT_BYTES;
        if self.depth >= MAX_DEPTH - 1 || too_long {
            return compact_parent(document, parent);
        }
        Ok(parent.to_vec())
    }
}

/// Gives the document and the depth of a name that is checked already.
pub(crate) type KnownNames<'a> = dyn Fn(&[u8]) -> Option<(DocumentGuid, usize)> + 'a;

/// Check a name and give its document and the depth of its parent chain; a semantic name has the
/// depth 0. A parent that `known` has is not decoded again.
pub(crate) fn check_topology_name(
    bytes: &[u8],
    known: &KnownNames<'_>,
) -> Result<(DocumentGuid, usize), String> {
    inspect_parent(bytes, 0, known)
}

fn inspect_parent(
    bytes: &[u8],
    depth: usize,
    known: &KnownNames<'_>,
) -> Result<(DocumentGuid, usize), String> {
    // A known name can still be too deep for this place in the chain; the full check says so.
    if let Some(found) = known(bytes).filter(|(_, own)| depth + own <= MAX_DEPTH) {
        return Ok(found);
    }
    let envelope = ReferenceEnvelope::decode(bytes).map_err(|cause| cause.to_string())?;
    if !matches!(envelope.kind, 1..=4) {
        return Err(format!(
            "topology parent kind {}: expected 1..=4",
            envelope.kind
        ));
    }
    inspect_scheme(envelope.scheme, bytes, depth, known)
}

fn inspect_scheme(
    scheme: ReferenceScheme,
    bytes: &[u8],
    depth: usize,
    known: &KnownNames<'_>,
) -> Result<(DocumentGuid, usize), String> {
    match scheme {
        ReferenceScheme::Semantic => Ok((SemanticReferenceName::decode_document(bytes)?, 0)),
        ReferenceScheme::Derived => {
            let (view, max_depth) = view_at(bytes, depth, known)?;
            Ok((view.document, max_depth))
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
    ordered: &[&[u8]],
) -> Result<Vec<u8>, String> {
    let mut hasher = Sha256::new();
    for parent in ordered {
        hasher.update((parent.len() as u64).to_le_bytes());
        hasher.update(parent);
    }
    let first = ReferenceEnvelope::decode(ordered[0]).map_err(|cause| cause.to_string())?;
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
    view: &DerivedNameView<'_>,
    depth: usize,
    known: &KnownNames<'_>,
) -> Result<usize, String> {
    validate_header(view.feature, view.kind, view.role, depth)?;
    validate_parent_list(&view.parents)?;
    let mut subtree_depth = 1;
    for parent in &view.parents {
        let parent_depth = validate_parent(parent, view.document, depth, known)?;
        subtree_depth = subtree_depth.max(parent_depth + 1);
    }
    Ok(subtree_depth)
}

fn validate_parent(
    parent: &[u8],
    document: DocumentGuid,
    depth: usize,
    known: &KnownNames<'_>,
) -> Result<usize, String> {
    let invalid =
        || format!("derived parent {parent:?}: expected a bounded name in document {document}");
    if parent.len() > u16::MAX as usize {
        return Err(invalid());
    }
    let (parent_doc, parent_depth) = inspect_parent(parent, depth + 1, known)?;
    if parent_doc != document {
        return Err(invalid());
    }
    Ok(parent_depth)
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

/// The parents that a name stores: sorted, and one digest when there are too many.
fn compact_parents(
    document: DocumentGuid,
    feature: u64,
    parents: &[&CheckedParent<'_>],
) -> Result<Vec<Vec<u8>>, String> {
    let mut ordered = parents.to_vec();
    ordered.sort_by_key(|parent| parent.bytes);
    let names: Vec<_> = ordered.iter().map(|parent| parent.bytes).collect();
    require_distinct(&names)?;
    let compacted = ordered.iter().map(|parent| parent.bounded(document));
    let mut compacted = compacted.collect::<Result<Vec<_>, String>>()?;
    compacted.sort();
    if compacted.len() > MAX_PARENTS {
        compacted = vec![digest_parent_set(document, feature, &names)?];
    }
    validate_parent_list(&compacted)?;
    Ok(compacted)
}

fn decode_at(bytes: &[u8], depth: usize) -> Result<DerivedReferenceName, String> {
    view_at(bytes, depth, &|_| None).map(|(view, _)| view.into())
}

/// Validate a derived name and give it with the depth of its deepest parent chain.
fn view_at<'a>(
    bytes: &'a [u8],
    depth: usize,
    known: &KnownNames<'_>,
) -> Result<(DerivedNameView<'a>, usize), String> {
    let envelope = decode_derived_envelope(bytes, depth)?;
    let view = parse_derived_view(envelope)?;
    let subtree_depth = validate_parts(&view, depth, known)?;
    Ok((view, subtree_depth))
}

fn decode_derived_envelope(bytes: &[u8], depth: usize) -> Result<ReferenceEnvelope<'_>, String> {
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
    Ok(envelope)
}

fn parse_derived_view(envelope: ReferenceEnvelope<'_>) -> Result<DerivedNameView<'_>, String> {
    let mut reader = Reader(envelope.payload);
    let guid: [u8; 16] = reader.take(16)?.try_into().expect("validated GUID length");
    let role_len = reader.byte()? as usize;
    let role = std::str::from_utf8(reader.take(role_len)?).map_err(|cause| cause.to_string())?;
    let parents = reader.parents()?;
    if !reader.0.is_empty() {
        return Err(format!(
            "derived payload trailing bytes {}: expected none",
            reader.0.len()
        ));
    }
    Ok(DerivedNameView {
        document: DocumentGuid::from_bytes(guid),
        feature: envelope.context,
        kind: envelope.kind,
        role,
        parents,
    })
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
