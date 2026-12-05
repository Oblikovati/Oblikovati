// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `AssemblyDocument` Aggregate Root, occurrence tree, and `.opd` codec (T08 #4271).

use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentId, DocumentKind, DomainError, OccurrenceId, ParameterId,
    RawPackageSections, RecipeIdAllocator, Vec3,
};
use oblikovati_parameters::ParameterSheet;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Assembly loading strategy controlling Express cached mesh vs. Full B-Rep resolution.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum LoadMode {
    Express,
    #[default]
    Full,
}

/// Rigid occurrence placement transform in assembly coordinates (cm and degrees).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct OccurrenceTransform {
    pub translation_cm: Vec3,
    pub rotation_deg: Vec3,
}

impl Default for OccurrenceTransform {
    fn default() -> Self {
        Self {
            translation_cm: Vec3::ZERO,
            rotation_deg: Vec3::ZERO,
        }
    }
}

/// One placed component occurrence inside an `AssemblyDocument`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Occurrence {
    pub id: OccurrenceId,
    pub name: String,
    pub component_doc_id: DocumentId,
    pub component_path: String,
    pub transform: OccurrenceTransform,
    pub grounded: bool,
    pub suppressed: bool,
    pub load_mode: LoadMode,
    pub express_triangle_count: usize,
    pub appearance_override: Option<String>,
}

/// Pattern arrangement strategy for assembly occurrence patterns.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PatternArrangement {
    Rectangular,
    Circular,
}

/// Parametric pattern replicating one or more source occurrences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OccurrencePattern {
    pub id: u64,
    pub name: String,
    pub arrangement: PatternArrangement,
    pub source_occurrences: Vec<OccurrenceId>,
    pub count: u32,
    pub spacing_cm: f64,
    pub angle_deg: f64,
}

/// Encapsulated `AssemblyDocument` Aggregate Root with ZERO `pub` mutable fields (T08 #4271).
#[derive(Clone, Debug, PartialEq)]
pub struct AssemblyDocument {
    base: DocumentBase,
    parameters: ParameterSheet,
    assets: DocumentAssets,
    allocator: RecipeIdAllocator,
    occurrences: BTreeMap<OccurrenceId, Occurrence>,
    order: Vec<OccurrenceId>,
    patterns: Vec<OccurrencePattern>,
    next_pattern_id: u64,
    default_load_mode: LoadMode,
}

impl AssemblyDocument {
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self {
            base: DocumentBase::new(id, display_name),
            parameters: ParameterSheet::new(),
            assets: DocumentAssets::default(),
            allocator: RecipeIdAllocator::new(),
            occurrences: BTreeMap::new(),
            order: Vec::new(),
            patterns: Vec::new(),
            next_pattern_id: 1,
            default_load_mode: LoadMode::Full,
        }
    }

    pub fn parameters(&self) -> &ParameterSheet {
        &self.parameters
    }

    pub fn parameters_mut(&mut self) -> &mut ParameterSheet {
        self.base.mark_dirty();
        &mut self.parameters
    }

    pub fn assets(&self) -> &DocumentAssets {
        &self.assets
    }

    pub fn assets_mut(&mut self) -> &mut DocumentAssets {
        self.base.mark_dirty();
        &mut self.assets
    }

    pub fn default_load_mode(&self) -> LoadMode {
        self.default_load_mode
    }

    pub fn set_default_load_mode(&mut self, mode: LoadMode) {
        self.default_load_mode = mode;
        self.base.mark_dirty();
    }

    pub fn place_occurrence(
        &mut self,
        name: Option<String>,
        component_doc_id: DocumentId,
        component_path: impl Into<String>,
        transform: OccurrenceTransform,
        load_mode: Option<LoadMode>,
    ) -> Result<OccurrenceId, DomainError> {
        let raw = self.allocator.allocate();
        let id = OccurrenceId::try_new(raw)?;
        let grounded = self.order.is_empty();
        let occ = Occurrence {
            id,
            name: name.unwrap_or_else(|| format!("Component:{raw}")),
            component_doc_id,
            component_path: component_path.into(),
            transform,
            grounded,
            suppressed: false,
            load_mode: load_mode.unwrap_or(self.default_load_mode),
            express_triangle_count: 0,
            appearance_override: None,
        };
        self.occurrences.insert(id, occ);
        self.order.push(id);
        self.base.mark_dirty();
        Ok(id)
    }

    pub fn occurrence(&self, id: OccurrenceId) -> Option<&Occurrence> {
        self.occurrences.get(&id)
    }

    pub fn occurrences(&self) -> Vec<&Occurrence> {
        self.order
            .iter()
            .filter_map(|id| self.occurrences.get(id))
            .collect()
    }

    pub fn move_occurrence(
        &mut self,
        id: OccurrenceId,
        transform: OccurrenceTransform,
    ) -> Result<(), DomainError> {
        let occ = self.occ_mut(id)?;
        if occ.grounded {
            return Err(DomainError::invariant(
                "AssemblyDocument::move_occurrence",
                format!(
                    "occurrence `{}` is grounded; unground before moving",
                    occ.name
                ),
            ));
        }
        occ.transform = transform;
        self.base.mark_dirty();
        Ok(())
    }

    pub fn set_grounded(&mut self, id: OccurrenceId, grounded: bool) -> Result<(), DomainError> {
        self.occ_mut(id)?.grounded = grounded;
        self.base.mark_dirty();
        Ok(())
    }

    pub fn set_suppressed(
        &mut self,
        id: OccurrenceId,
        suppressed: bool,
    ) -> Result<(), DomainError> {
        self.occ_mut(id)?.suppressed = suppressed;
        self.base.mark_dirty();
        Ok(())
    }

    pub fn set_express_mesh_triangles(
        &mut self,
        id: OccurrenceId,
        triangles: usize,
    ) -> Result<(), DomainError> {
        self.occ_mut(id)?.express_triangle_count = triangles;
        self.base.mark_dirty();
        Ok(())
    }

    pub fn load_full(&mut self) -> usize {
        let mut promoted = 0usize;
        for occ in self.occurrences.values_mut() {
            if occ.load_mode == LoadMode::Express {
                occ.load_mode = LoadMode::Full;
                promoted += 1;
            }
        }
        self.default_load_mode = LoadMode::Full;
        if promoted > 0 {
            self.base.mark_dirty();
        }
        promoted
    }

    pub fn set_appearance_override(
        &mut self,
        id: OccurrenceId,
        appearance_name: Option<String>,
    ) -> Result<(), DomainError> {
        self.occ_mut(id)?.appearance_override = appearance_name;
        self.base.mark_dirty();
        Ok(())
    }

    pub fn delete_occurrence(&mut self, id: OccurrenceId) -> Result<Occurrence, DomainError> {
        let removed = self
            .occurrences
            .remove(&id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Occurrence",
                key: id.to_string(),
            })?;
        self.order.retain(|item| *item != id);
        self.allocator.retire(id.raw());
        self.base.mark_dirty();
        Ok(removed)
    }

    pub fn add_pattern(
        &mut self,
        name: impl Into<String>,
        arrangement: PatternArrangement,
        source_occurrences: Vec<OccurrenceId>,
        count: u32,
        spacing_cm: f64,
        angle_deg: f64,
    ) -> Result<u64, DomainError> {
        if count == 0 || !spacing_cm.is_finite() || !angle_deg.is_finite() {
            return Err(DomainError::InvalidQuantity {
                operation: "OccurrencePattern",
                detail: "count must be >= 1 and spacing/angle must be finite".into(),
            });
        }
        for id in &source_occurrences {
            if !self.occurrences.contains_key(id) {
                return Err(DomainError::NotFound {
                    kind: "Occurrence",
                    key: id.to_string(),
                });
            }
        }
        let id = self.next_pattern_id;
        self.next_pattern_id = self.next_pattern_id.saturating_add(1);
        self.patterns.push(OccurrencePattern {
            id,
            name: name.into(),
            arrangement,
            source_occurrences,
            count,
            spacing_cm,
            angle_deg,
        });
        self.base.mark_dirty();
        Ok(id)
    }

    pub fn patterns(&self) -> &[OccurrencePattern] {
        &self.patterns
    }

    fn occ_mut(&mut self, id: OccurrenceId) -> Result<&mut Occurrence, DomainError> {
        self.occurrences
            .get_mut(&id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Occurrence",
                key: id.to_string(),
            })
    }
}

#[derive(Serialize, Deserialize)]
struct AssemblySectionYaml {
    default_load_mode: LoadMode,
    occurrences: Vec<Occurrence>,
    patterns: Vec<OccurrencePattern>,
}

impl Document for AssemblyDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Assembly
    }

    fn base(&self) -> &DocumentBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }

    fn on_parameters_changed(&mut self, _changed: &[ParameterId]) -> Result<(), DomainError> {
        self.base.mark_dirty();
        Ok(())
    }

    fn encode_package(&self) -> Result<RawPackageSections, DomainError> {
        let mut raw = RawPackageSections::new(3, DocumentKind::Assembly, self.base.display_name());
        self.parameters.encode_section(&mut raw)?;
        self.assets.encode_section(&mut raw)?;
        let asm_yaml = serde_yaml_ng::to_string(&AssemblySectionYaml {
            default_load_mode: self.default_load_mode,
            occurrences: self.occurrences().into_iter().cloned().collect(),
            patterns: self.patterns.clone(),
        })
        .map_err(|e| DomainError::codec("assembly", format!("YAML encode failed: {e}")))?;
        raw.sections.insert("assembly".into(), asm_yaml);
        Ok(raw)
    }

    fn decode_package(id: DocumentId, raw: &RawPackageSections) -> Result<Self, DomainError> {
        let parameters = ParameterSheet::decode_section(raw)?;
        let assets = DocumentAssets::decode_section(raw)?;
        let mut doc = Self::new(id, raw.display_name.clone());
        doc.parameters = parameters;
        doc.assets = assets;
        if let Some(asm_yaml) = raw.sections.get("assembly") {
            let parsed: AssemblySectionYaml = serde_yaml_ng::from_str(asm_yaml)
                .map_err(|e| DomainError::codec("assembly", format!("YAML decode failed: {e}")))?;
            doc.default_load_mode = parsed.default_load_mode;
            for occ in parsed.occurrences {
                doc.allocator.reserve(occ.id.raw())?;
                doc.order.push(occ.id);
                doc.occurrences.insert(occ.id, occ);
            }
            doc.next_pattern_id = parsed
                .patterns
                .iter()
                .map(|p| p.id.saturating_add(1))
                .max()
                .unwrap_or(1);
            doc.patterns = parsed.patterns;
        }
        Ok(doc)
    }
}
