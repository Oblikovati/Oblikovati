// SPDX-License-Identifier: GPL-2.0-only
use super::{SketchPrismCause, SketchPrismDefinition, SketchPrismError};
use crate::{
    feature::{FeatureId, fillet::reference_identity},
    kernel::body_queries::hex_key,
};

/// An extrusion Boolean target identified by exact body name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SketchPrismTarget {
    operation: PrismBoolean,
    key: Vec<u8>,
    source: FeatureId,
}

/// Boolean operations that replace a named extrusion target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PrismBoolean {
    Cut,
    Join,
    Intersect,
}

impl std::fmt::Display for PrismBoolean {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Cut => "Cut",
            Self::Join => "Join",
            Self::Intersect => "Intersect",
        })
    }
}

impl SketchPrismTarget {
    /// Read the authored operation. Example: `target.operation()`.
    pub fn operation(&self) -> PrismBoolean {
        self.operation
    }
    /// Read the authored body name. Example: `target.key()` during exact replay.
    pub fn key(&self) -> &[u8] {
        &self.key
    }
    /// Read the original producing feature. Example: `target.source()` for dependency tracking.
    pub fn source(&self) -> FeatureId {
        self.source
    }
}

impl SketchPrismDefinition {
    /// Store the body selected for Cut. Example: `definition.with_cut_target(body_key)?`.
    pub fn with_cut_target(self, key: Vec<u8>) -> Result<Self, SketchPrismError> {
        self.with_boolean_target(PrismBoolean::Cut, key)
    }

    /// Set the operation and exact body name.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::{PrismBoolean, SketchPrismDefinition};
    /// # fn set(def: SketchPrismDefinition, key: Vec<u8>) { let _ = def.with_boolean_target(PrismBoolean::Join, key); }
    /// ```
    pub fn with_boolean_target(
        mut self,
        operation: PrismBoolean,
        key: Vec<u8>,
    ) -> Result<Self, SketchPrismError> {
        self.validate_boolean_operation(operation)?;
        let target = self.build_prism_target(operation, key)?;
        self.boolean_target = Some(target);
        self.additional_boolean_targets.clear();
        self.auto_boolean = None;
        Ok(self)
    }

    /// Set the operation and one or more distinct target body keys (#4356).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::{PrismBoolean, SketchPrismDefinition};
    /// # fn set(def: SketchPrismDefinition, keys: Vec<Vec<u8>>) { let _ = def.with_boolean_targets(PrismBoolean::Cut, keys); }
    /// ```
    pub fn with_boolean_targets(
        mut self,
        operation: PrismBoolean,
        keys: Vec<Vec<u8>>,
    ) -> Result<Self, SketchPrismError> {
        self.validate_boolean_operation(operation)?;
        let targets = self.build_unique_targets(operation, keys)?;
        let mut iter = targets.into_iter();
        self.boolean_target = iter.next();
        self.additional_boolean_targets = iter.collect();
        self.auto_boolean = None;
        Ok(self)
    }

    /// Set an auto-scoped Boolean that affects every intersected solid body (#4356).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::{PrismBoolean, SketchPrismDefinition};
    /// # fn set(def: SketchPrismDefinition) { let _ = def.with_auto_boolean(PrismBoolean::Cut); }
    /// ```
    pub fn with_auto_boolean(mut self, operation: PrismBoolean) -> Result<Self, SketchPrismError> {
        self.validate_boolean_operation(operation)?;
        self.boolean_target = None;
        self.additional_boolean_targets.clear();
        self.auto_boolean = Some(operation);
        Ok(self)
    }

    /// Read the effective Boolean operation across explicit or auto-scoped targets (#4356).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _op = def.boolean_operation(); }
    /// ```
    pub fn boolean_operation(&self) -> Option<PrismBoolean> {
        self.boolean_target
            .as_ref()
            .map(SketchPrismTarget::operation)
            .or(self.auto_boolean)
    }

    /// Read additional explicit target bodies beyond the primary target (#4356).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _extra = def.additional_boolean_targets(); }
    /// ```
    pub fn additional_boolean_targets(&self) -> &[SketchPrismTarget] {
        &self.additional_boolean_targets
    }

    /// Return whether the extrusion auto-scopes to all intersected solid bodies (#4356).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _auto = def.is_auto_boolean(); }
    /// ```
    pub fn is_auto_boolean(&self) -> bool {
        self.auto_boolean.is_some()
    }

    /// Iterate all explicit Boolean targets in authored order (#4356).
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::SketchPrismDefinition;
    /// # fn inspect(def: &SketchPrismDefinition) { let _count = def.all_boolean_targets().count(); }
    /// ```
    pub fn all_boolean_targets(&self) -> impl Iterator<Item = &SketchPrismTarget> {
        self.boolean_target
            .iter()
            .chain(self.additional_boolean_targets.iter())
    }

    fn validate_boolean_operation(&self, operation: PrismBoolean) -> Result<(), SketchPrismError> {
        if operation != PrismBoolean::Cut
            && matches!(
                self.extent(),
                Some(super::SketchPrismExtent::ThroughAll { .. })
            )
        {
            return Err(self.decline(SketchPrismCause::Definition(format!(
                "through-all extent with {operation}: expected operation Cut"
            ))));
        }
        if self.flip_side_to_cut && operation != PrismBoolean::Cut {
            return Err(self.decline(SketchPrismCause::Definition(format!(
                "extrude flip side to cut with {operation}: expected operation Cut"
            ))));
        }
        Ok(())
    }

    fn build_prism_target(
        &self,
        operation: PrismBoolean,
        key: Vec<u8>,
    ) -> Result<SketchPrismTarget, SketchPrismError> {
        let (_, source) = reference_identity(&key, 4, &format!("extrude {operation} target"))
            .map_err(|cause| self.decline(SketchPrismCause::Definition(cause)))?;
        Ok(SketchPrismTarget {
            operation,
            key,
            source,
        })
    }

    fn build_unique_targets(
        &self,
        operation: PrismBoolean,
        keys: Vec<Vec<u8>>,
    ) -> Result<Vec<SketchPrismTarget>, SketchPrismError> {
        if keys.is_empty() {
            let msg =
                format!("extrude {operation} targets []: expected at least one target body key");
            return Err(self.decline(SketchPrismCause::Definition(msg)));
        }
        let mut seen = std::collections::BTreeSet::new();
        keys.into_iter()
            .map(|key| self.build_unique_target(operation, key, &mut seen))
            .collect()
    }

    fn build_unique_target(
        &self,
        operation: PrismBoolean,
        key: Vec<u8>,
        seen: &mut std::collections::BTreeSet<Vec<u8>>,
    ) -> Result<SketchPrismTarget, SketchPrismError> {
        if !seen.insert(key.clone()) {
            let msg = format!(
                "extrude {operation} target duplicate ({} bytes): expected distinct body keys",
                key.len()
            );
            return Err(self.decline(SketchPrismCause::Definition(msg)));
        }
        self.build_prism_target(operation, key)
    }
    /// Read the target for Cut. Example: `definition.cut_target()` before resolving Through All.
    pub fn cut_target(&self) -> Option<&SketchPrismTarget> {
        self.boolean_target()
            .filter(|target| target.operation() == PrismBoolean::Cut)
    }
    /// Read the target for a Boolean. Example: `definition.boolean_target()` before ordered replay.
    pub fn boolean_target(&self) -> Option<&SketchPrismTarget> {
        self.boolean_target.as_ref()
    }
}

/// Validate a JSON array of target body selectors (`targetBodies`) into trimmed non-empty strings (#4356).
///
/// # Example
/// ```ignore
/// use oblikovati_part::feature::sketch_prism::parse_target_body_selectors;
/// let vals = vec![serde_json::json!("Solid1"), serde_json::json!("Solid2")];
/// assert_eq!(parse_target_body_selectors(&vals).unwrap(), vec!["Solid1", "Solid2"]);
/// ```
pub fn parse_target_body_selectors(values: &[serde_json::Value]) -> Result<Vec<String>, String> {
    if values.is_empty() {
        return Err(
            "extrude targetBodies []: expected a non-empty array of body names or keys".into(),
        );
    }
    values
        .iter()
        .enumerate()
        .map(|(idx, item)| parse_one_target_body_selector(idx, item))
        .collect()
}

fn parse_one_target_body_selector(idx: usize, item: &serde_json::Value) -> Result<String, String> {
    let trimmed = item.as_str().map(str::trim).filter(|s| !s.is_empty());
    trimmed.map(str::to_owned).ok_or_else(|| {
        format!(
            "extrude targetBodies[{idx}] got {item}: expected a non-empty body name or key string"
        )
    })
}

/// Resolve one body selector string against `(name, key_hex)` candidates (#4356).
///
/// # Example
/// ```ignore
/// use oblikovati_part::feature::sketch_prism::resolve_body_selector_index;
/// let cands = vec![("Solid1".to_owned(), "aa".to_owned()), ("Solid2".to_owned(), "bb".to_owned())];
/// assert_eq!(resolve_body_selector_index("Solid2", &cands, "targetBodies").unwrap(), 1);
/// ```
pub fn resolve_body_selector_index(
    selector: &str,
    candidates: &[(String, String)],
    field: &str,
) -> Result<usize, String> {
    if let Some(index) = candidates
        .iter()
        .position(|(_, hex)| hex.eq_ignore_ascii_case(selector))
    {
        return Ok(index);
    }
    resolve_name_selector_index(selector, candidates, field)
}

fn resolve_name_selector_index(
    selector: &str,
    candidates: &[(String, String)],
    field: &str,
) -> Result<usize, String> {
    let same_name = candidates.iter().filter(|(n, _)| n == selector).count();
    if same_name > 1 {
        // The bodies of one STEP file can have the same name (#4377).
        return Err(ambiguous_selector_err(
            field, selector, same_name, candidates,
        ));
    }
    candidates
        .iter()
        .position(|(name, _)| name == selector)
        .or_else(|| find_unique_ci_name(selector, candidates))
        .ok_or_else(|| missing_selector_err(field, selector, candidates))
}

fn ambiguous_selector_err(
    field: &str,
    selector: &str,
    count: usize,
    candidates: &[(String, String)],
) -> String {
    let available = format_candidate_list(candidates);
    format!(
        "extrude {field} {selector:?}: expected the name of one body, got {count} bodies \
         with this name; use the key of the body: {available}"
    )
}

fn missing_selector_err(field: &str, selector: &str, candidates: &[(String, String)]) -> String {
    let available = format_candidate_list(candidates);
    format!(
        "extrude {field} {selector:?}: no matching solid body found; available bodies: {available}"
    )
}

fn find_unique_ci_name(selector: &str, candidates: &[(String, String)]) -> Option<usize> {
    let ci: Vec<usize> = candidates
        .iter()
        .enumerate()
        .filter(|(_, (name, _))| name.eq_ignore_ascii_case(selector))
        .map(|(i, _)| i)
        .collect();
    match ci.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

fn format_candidate_list(candidates: &[(String, String)]) -> String {
    if candidates.is_empty() {
        return "none".into();
    }
    candidates
        .iter()
        .map(|(name, hex)| format!("{name} (key={hex})"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Named solid body reference collected from an evaluated part (#4356, #4362).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedSolidBodyRef {
    pub display_name: String,
    pub hex_key: String,
    pub raw_key: Vec<u8>,
}

/// Collect named non-surface solid body references from an evaluated part (#4356, #4362).
///
/// # Example
/// ```ignore
/// let refs = collect_named_solid_body_refs(eval, None, scope, guid)?;
/// ```ignore
pub fn collect_named_solid_body_refs<E>(
    evaluation: &crate::feature::part::PartFeatureEvaluation<crate::kernel::NamedSolid, E>,
    body_names: Option<&std::collections::BTreeMap<String, String>>,
    scope: &(dyn oblikovati_foundation::HasEvaluationScope + 'static),
    guid: oblikovati_foundation::DocumentGuid,
) -> Result<Vec<NamedSolidBodyRef>, String> {
    evaluation
        .ordered_bodies()
        .filter(|body| !body.is_surface())
        .enumerate()
        .map(|(index, body)| {
            let mut found = build_named_solid_ref(index, body, body_names, scope, guid)?;
            let is_named = body_names.is_some_and(|names| names.contains_key(&found.hex_key));
            if let (false, Some(name)) = (is_named, evaluation.file_body_name(&found.hex_key)) {
                name.clone_into(&mut found.display_name);
            }
            Ok(found)
        })
        .collect()
}

fn build_named_solid_ref(
    index: usize,
    body: &crate::kernel::NamedSolid,
    body_names: Option<&std::collections::BTreeMap<String, String>>,
    scope: &(dyn oblikovati_foundation::HasEvaluationScope + 'static),
    guid: oblikovati_foundation::DocumentGuid,
) -> Result<NamedSolidBodyRef, String> {
    let raw_key = body.body_reference_key(scope, guid)?.to_vec();
    let hex_key = hex_key(&raw_key);
    let display_name = body_names
        .and_then(|names| names.get(&hex_key).cloned())
        .unwrap_or_else(|| format!("Solid{}", index + 1));
    Ok(NamedSolidBodyRef {
        display_name,
        hex_key,
        raw_key,
    })
}

/// Resolve one body selector string against collected `NamedSolidBodyRef` entries (#4356, #4362).
///
/// # Example
/// ```ignore
/// use oblikovati_part::feature::sketch_prism::{
///     NamedSolidBodyRef, resolve_named_solid_ref_index,
/// };
/// let refs = vec![NamedSolidBodyRef {
///     display_name: "Solid1".into(),
///     hex_key: "aa".into(),
///     raw_key: vec![0xaa],
/// }];
/// assert_eq!(resolve_named_solid_ref_index("Solid1", &refs, "targetBodies").unwrap(), 0);
/// ```
pub fn resolve_named_solid_ref_index(
    selector: &str,
    bodies: &[NamedSolidBodyRef],
    field: &str,
) -> Result<usize, String> {
    let pairs: Vec<(String, String)> = bodies
        .iter()
        .map(|body| (body.display_name.clone(), body.hex_key.clone()))
        .collect();
    resolve_body_selector_index(selector, &pairs, field)
}
