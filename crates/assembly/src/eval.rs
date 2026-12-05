// SPDX-License-Identifier: GPL-2.0-only
//! Immutable snapshot evaluation for `AssemblyDocument` over `Arc<EvaluatedPart>` / `Arc<EvaluatedAssembly>`.

use crate::document::{AssemblyDocument, LoadMode, OccurrenceTransform, PatternArrangement};
use oblikovati_assets::Appearance;
use oblikovati_foundation::{Defect, DocumentId, OccurrenceId, Vec3};
use oblikovati_part::EvaluatedPart;
use std::{collections::BTreeMap, sync::Arc};

/// Immutable upstream evaluated snapshot consumed by `AssemblyEvaluationService`.
#[derive(Clone, Debug)]
pub enum ComponentSnapshot {
    Part(Arc<EvaluatedPart>),
    SubAssembly(Arc<EvaluatedAssembly>),
}

impl ComponentSnapshot {
    pub fn total_volume_cm3(&self) -> f64 {
        match self {
            Self::Part(p) => p.total_volume_cm3(),
            Self::SubAssembly(a) => a.total_volume_cm3,
        }
    }

    pub fn body_count(&self) -> usize {
        match self {
            Self::Part(p) => p.bodies.len(),
            Self::SubAssembly(a) => a.total_body_count,
        }
    }

    pub fn generation(&self) -> u64 {
        match self {
            Self::Part(p) => p.generation,
            Self::SubAssembly(a) => a.generation,
        }
    }
}

/// Evaluated placement of a single occurrence carrying its immutable upstream snapshot.
#[derive(Clone, Debug)]
pub struct EvaluatedOccurrence {
    pub id: OccurrenceId,
    pub name: String,
    pub transform: OccurrenceTransform,
    pub load_mode: LoadMode,
    pub appearance_override: Option<Appearance>,
    pub snapshot: Option<ComponentSnapshot>,
}

/// Immutable generation-stamped evaluation snapshot of an `AssemblyDocument`.
#[derive(Clone, Debug)]
pub struct EvaluatedAssembly {
    pub generation: u64,
    pub occurrences: Vec<EvaluatedOccurrence>,
    pub total_volume_cm3: f64,
    pub total_body_count: usize,
    pub express_occurrence_count: usize,
    pub defects: Vec<Defect>,
}

impl EvaluatedAssembly {
    pub fn is_healthy(&self) -> bool {
        self.defects.is_empty()
    }
}

/// Evaluates an `AssemblyDocument` strictly from immutable component snapshots.
#[derive(Default)]
pub struct AssemblyEvaluationService {
    generation: u64,
}

impl AssemblyEvaluationService {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn evaluate(
        &mut self,
        doc: &AssemblyDocument,
        snapshots: &BTreeMap<DocumentId, ComponentSnapshot>,
    ) -> Arc<EvaluatedAssembly> {
        self.generation = self.generation.saturating_add(1);
        let mut evaluated = Vec::new();
        let mut total_volume_cm3 = 0.0;
        let mut total_body_count = 0usize;
        let mut express_occurrence_count = 0usize;
        let mut defects = Vec::new();

        for occ in doc.occurrences() {
            if occ.suppressed {
                continue;
            }
            let appearance_override = occ.appearance_override.as_deref().and_then(|name| {
                doc.assets()
                    .appearances()
                    .find(|a| a.display_name == name || a.id == name)
                    .cloned()
            });
            match occ.load_mode {
                LoadMode::Express => {
                    express_occurrence_count += 1;
                    if occ.express_triangle_count == 0 {
                        defects.push(Defect::new(
                            "ASM_EXPRESS_MESH_MISSING",
                            "AssemblyEvaluationService",
                            format!(
                                "Express occurrence `{}` has 0 cached triangles; Load Full required",
                                occ.name
                            ),
                        ));
                    }
                    evaluated.push(EvaluatedOccurrence {
                        id: occ.id,
                        name: occ.name.clone(),
                        transform: occ.transform,
                        load_mode: LoadMode::Express,
                        appearance_override,
                        snapshot: None,
                    });
                }
                LoadMode::Full => {
                    let snap = snapshots.get(&occ.component_doc_id).cloned();
                    if let Some(ref s) = snap {
                        total_volume_cm3 += s.total_volume_cm3();
                        total_body_count += s.body_count();
                    } else {
                        defects.push(Defect::new(
                            "ASM_UNRESOLVED_COMPONENT",
                            "AssemblyEvaluationService",
                            format!(
                                "Component `{}` ({}) snapshot not resolved",
                                occ.component_path, occ.component_doc_id
                            ),
                        ));
                    }
                    evaluated.push(EvaluatedOccurrence {
                        id: occ.id,
                        name: occ.name.clone(),
                        transform: occ.transform,
                        load_mode: LoadMode::Full,
                        appearance_override,
                        snapshot: snap,
                    });
                }
            }
        }

        for pat in doc.patterns() {
            for idx in 1..pat.count {
                for src_id in &pat.source_occurrences {
                    let Some(src) = doc.occurrence(*src_id) else {
                        continue;
                    };
                    if src.suppressed {
                        continue;
                    }
                    let offset = match pat.arrangement {
                        PatternArrangement::Rectangular => {
                            Vec3::new(pat.spacing_cm * f64::from(idx), 0.0, 0.0)
                        }
                        PatternArrangement::Circular => {
                            let theta = (pat.angle_deg.to_radians() / f64::from(pat.count))
                                * f64::from(idx);
                            Vec3::new(
                                theta.cos() * pat.spacing_cm,
                                theta.sin() * pat.spacing_cm,
                                0.0,
                            )
                        }
                    };
                    let snap = snapshots.get(&src.component_doc_id).cloned();
                    if let Some(ref s) = snap {
                        total_volume_cm3 += s.total_volume_cm3();
                        total_body_count += s.body_count();
                    }
                    evaluated.push(EvaluatedOccurrence {
                        id: src.id,
                        name: format!("{}_pat{}_{idx}", src.name, pat.id),
                        transform: OccurrenceTransform {
                            translation_cm: src.transform.translation_cm + offset,
                            rotation_deg: src.transform.rotation_deg,
                        },
                        load_mode: src.load_mode,
                        appearance_override: None,
                        snapshot: snap,
                    });
                }
            }
        }

        Arc::new(EvaluatedAssembly {
            generation: self.generation,
            occurrences: evaluated,
            total_volume_cm3,
            total_body_count,
            express_occurrence_count,
            defects,
        })
    }
}
