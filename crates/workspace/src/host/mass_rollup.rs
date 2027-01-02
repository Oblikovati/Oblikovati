// SPDX-License-Identifier: GPL-2.0-only
//! Assembly mass rollup for `analysis.massProperties` with `includeAssembly`.
//!
//! The occurrence tree comes from the documents and not from the evaluated assembly, because only
//! the documents hold the excluded, reference, and virtual states.

use super::mass_properties::{material_density, part_density};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_assembly::{AssemblyOccurrenceRecipe, effective_bom_structure};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, MassRollup};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

const MAX_ROLLUP_DEPTH: usize = 128;

/// One position in the occurrence tree, with its two equal spellings of the occurrence key.
#[derive(Clone)]
struct Placement {
    id_path: String,
    name_path: String,
    world: [f64; 16],
    /// Density of the outermost occurrence material override, which wins over inner ones.
    density: Option<f64>,
    depth: usize,
}

struct Rollup<'a> {
    ws: &'a mut WorkspaceState,
    args: &'a MassPropertiesArgs,
    masses: MassRollup,
    /// The parts that the features of an assembly changed, by their path of identities.
    machined: BTreeMap<String, Arc<EvaluatedPart>>,
    used_overrides: BTreeSet<usize>,
}

/// Compose each occurrence of `id` that is not suppressed, excluded, or a reference.
pub(super) fn assembly_mass_properties(
    ws: &mut WorkspaceState,
    id: DocumentId,
    args: &MassPropertiesArgs,
) -> Result<MassPropertiesResult, Error> {
    let overrides = args.overrides.as_deref().unwrap_or_default();
    overrides.iter().try_for_each(validate_override)?;
    let machined = super::assembly_features::machined_parts(ws, id)
        .map_err(|cause| Error(cause.to_string()))?;
    let mut rollup = Rollup {
        machined,
        ws,
        args,
        masses: MassRollup::default(),
        used_overrides: BTreeSet::new(),
    };
    rollup.visit_assembly(id, None)?;
    verify_overrides_used(overrides, &rollup.used_overrides)?;
    rollup.masses.result().map_err(Error)
}

fn verify_overrides_used(overrides: &[MassOverride], used: &BTreeSet<usize>) -> Result<(), Error> {
    if let Some(index) = (0..overrides.len()).find(|index| !used.contains(index)) {
        return Err(Error(format!(
            "mass override {:?}: expected the ID path or name path of one active occurrence, such as \"2\" or \"2/1\"",
            overrides[index].occurrence_key
        )));
    }
    Ok(())
}

fn validate_override(item: &MassOverride) -> Result<(), Error> {
    let numbers = item.centroid_mm.iter().chain(&item.inertia_gmm2);
    let finite = numbers.chain([&item.mass_g]).all(|v| v.is_finite());
    let diagonal = item.inertia_gmm2[..3].iter().all(|v| *v >= 0.0);
    if finite && diagonal && item.mass_g >= 0.0 {
        return Ok(());
    }
    Err(Error(format!(
        "mass override {item:?}: expected finite values with a nonnegative mass and nonnegative Ixx, Iyy, Izz"
    )))
}

impl Rollup<'_> {
    fn visit_assembly(&mut self, id: DocumentId, at: Option<&Placement>) -> Result<(), Error> {
        let session = self.ws.require_assembly(id);
        let session = session.map_err(|e| Error(e.to_string()))?;
        let rows = session.document().occurrences().to_vec();
        for row in rows.iter().filter(|row| contributes_mass(row)) {
            let place = self.place(id, row, at)?;
            self.visit_occurrence(id, row, &place)?;
        }
        Ok(())
    }

    fn place(
        &self,
        assembly: DocumentId,
        row: &AssemblyOccurrenceRecipe,
        at: Option<&Placement>,
    ) -> Result<Placement, Error> {
        let local = row.placement().map_err(Error)?.cells;
        let own = self.occurrence_density(assembly, row.session_id)?;
        let id = row.session_id.to_string();
        match at {
            None => Ok(Placement {
                id_path: id,
                name_path: row.name.clone(),
                world: local,
                density: own,
                depth: 1,
            }),
            Some(parent) => child_placement(parent, (&row.name, &id), local, own),
        }
    }

    fn occurrence_density(&self, assembly: DocumentId, row: u64) -> Result<Option<f64>, Error> {
        let session = self.ws.require_assembly(assembly);
        let document = session.map_err(|e| Error(e.to_string()))?.document();
        let material = document
            .occurrence_asset_override(row)
            .and_then(|found| found.material_id.as_deref());
        material
            .map(|id| material_density(self.ws, document.assets(), id))
            .transpose()
    }

    fn visit_occurrence(
        &mut self,
        assembly: DocumentId,
        row: &AssemblyOccurrenceRecipe,
        place: &Placement,
    ) -> Result<(), Error> {
        if let Some(lump) = self.take_override(place)? {
            let added = self.masses.add_override(&lump, &place.world);
            return added.map_err(|e| occurrence_error(place, &e));
        }
        let Some(reference) = row.component_reference() else {
            return Ok(());
        };
        let source = resolve_source(self.ws, assembly, reference, place)?;
        if is_open_assembly(self.ws, source) {
            self.visit_assembly(source, Some(place))
        } else {
            self.push_part(source, place)
        }
    }

    fn push_part(&mut self, part: DocumentId, place: &Placement) -> Result<(), Error> {
        let density = resolve_part_density(self.ws, part, place, self.args.density_g_cm3)?;
        let evaluated = self.evaluated_part_for(part, place)?;
        let integrals = evaluated
            .combined_mass_integrals(self.args.shell_thickness_cm)
            .map_err(|e| Error(e.to_string()))?;
        match integrals {
            Some(props) => self
                .masses
                .add_body(&props, density, &place.world)
                .map_err(|e| occurrence_error(place, &e)),
            None => Ok(()),
        }
    }

    fn evaluated_part_for(
        &mut self,
        part: DocumentId,
        place: &Placement,
    ) -> Result<Arc<EvaluatedPart>, Error> {
        if let Some(machined) = self.machined.get(&place.id_path) {
            return Ok(Arc::clone(machined));
        }
        self.ws
            .evaluate_part(part)
            .map_err(|e| Error(e.to_string()))
    }

    /// Return the override of this occurrence, in the frame of its component.
    fn take_override(&mut self, place: &Placement) -> Result<Option<MassOverride>, Error> {
        let overrides = self.args.overrides.as_deref().unwrap_or_default();
        let mut found = overrides.iter().enumerate().filter(|(_, item)| {
            item.occurrence_key == place.id_path || item.occurrence_key == place.name_path
        });
        let Some((index, item)) = found.next() else {
            return Ok(None);
        };
        if found.next().is_some() || !self.used_overrides.insert(index) {
            return Err(Error(format!(
                "mass override {:?}: expected exactly one override for exactly one occurrence",
                item.occurrence_key
            )));
        }
        Ok(Some(item.clone()))
    }
}

fn is_open_assembly(ws: &WorkspaceState, id: DocumentId) -> bool {
    ws.document(id).is_some_and(|d| d.as_assembly().is_some())
}

fn child_placement(
    parent: &Placement,
    (name, id): (&str, &str),
    local: [f64; 16],
    own: Option<f64>,
) -> Result<Placement, Error> {
    if parent.depth >= MAX_ROLLUP_DEPTH {
        let (path, depth) = (&parent.name_path, parent.depth);
        return Err(Error(format!(
            "occurrence {path:?} depth {depth}: expected at most {MAX_ROLLUP_DEPTH} levels without a cycle"
        )));
    }
    Ok(Placement {
        id_path: format!("{}/{id}", parent.id_path),
        name_path: format!("{}/{name}", parent.name_path),
        world: oblikovati_assembly::compose_placements(&parent.world, &local),
        density: parent.density.or(own),
        depth: parent.depth + 1,
    })
}

fn resolve_source(
    ws: &WorkspaceState,
    assembly: DocumentId,
    reference: &str,
    place: &Placement,
) -> Result<DocumentId, Error> {
    ws.dependencies
        .source_of(assembly, reference)
        .ok_or_else(|| {
            Error(format!(
                "occurrence {:?} component {reference:?}: expected a fully loaded component",
                place.name_path
            ))
        })
}

fn resolve_part_density(
    ws: &WorkspaceState,
    part: DocumentId,
    place: &Placement,
    requested: f64,
) -> Result<f64, Error> {
    match place.density.filter(|_| requested == 0.0) {
        Some(density) => Ok(density),
        None => part_density(ws, part, requested),
    }
}

fn contributes_mass(row: &AssemblyOccurrenceRecipe) -> bool {
    let reference = row.reference || effective_bom_structure(row).eq_ignore_ascii_case("Reference");
    !(row.suppressed || row.excluded || reference)
}

fn occurrence_error(place: &Placement, cause: &str) -> Error {
    Error(format!("occurrence {:?}: {cause}", place.name_path))
}
