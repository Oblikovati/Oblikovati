// SPDX-License-Identifier: GPL-2.0-only
//! Encapsulated `ParameterSheet` Aggregate Root, dependency graph, and private `.opd` codec.

use crate::{expression::evaluate_expression, fits::ToleranceSpec};
use oblikovati_foundation::{
    Dimension, DomainError, ParameterId, Quantity, RawPackageSections, RecipeIdAllocator,
    UnitRegistry,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Parameter origin category.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ParameterKind {
    Model,
    User,
    Reference,
    Derived,
}

/// Linked external derived parameter table metadata.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DerivedParameterTable {
    pub name: String,
    pub source_path: String,
    pub parameter_names: Vec<String>,
}

/// Authored and evaluated parameter record owned by `ParameterSheet`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    pub id: ParameterId,
    pub name: String,
    pub kind: ParameterKind,
    pub expression: String,
    pub unit_name: String,
    pub quantity: Quantity,
    pub tolerance: ToleranceSpec,
    pub choices: Vec<String>,
    pub group: Option<String>,
    pub comment: String,
    pub export: bool,
    pub key: bool,
    pub references: BTreeSet<String>,
}

/// Encapsulated Aggregate Root managing parameters, expressions, units, groups, and derived tables.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ParameterSheet {
    allocator: RecipeIdAllocator,
    units: UnitRegistry,
    parameters: BTreeMap<String, Parameter>,
    derived_tables: Vec<DerivedParameterTable>,
}

impl Default for ParameterSheet {
    fn default() -> Self {
        Self::new()
    }
}

impl ParameterSheet {
    pub fn new() -> Self {
        Self {
            allocator: RecipeIdAllocator::new(),
            units: UnitRegistry::default(),
            parameters: BTreeMap::new(),
            derived_tables: Vec::new(),
        }
    }

    pub fn units(&self) -> &UnitRegistry {
        &self.units
    }

    pub fn units_mut(&mut self) -> &mut UnitRegistry {
        &mut self.units
    }

    pub fn get(&self, name: &str) -> Option<&Parameter> {
        self.parameters.get(name)
    }

    pub fn list(&self) -> impl Iterator<Item = &Parameter> {
        self.parameters.values()
    }

    pub fn len(&self) -> usize {
        self.parameters.len()
    }

    pub fn is_empty(&self) -> bool {
        self.parameters.is_empty()
    }

    pub fn derived_tables(&self) -> &[DerivedParameterTable] {
        &self.derived_tables
    }

    /// Add a new parameter, evaluate its expression, and validate dependency acyclicity.
    pub fn add(
        &mut self,
        name: impl Into<String>,
        kind: ParameterKind,
        expression: impl Into<String>,
        unit_name: impl Into<String>,
    ) -> Result<Parameter, DomainError> {
        let name = name.into();
        validate_param_name(&name)?;
        if self.parameters.contains_key(&name) {
            return Err(DomainError::Duplicate {
                kind: "Parameter",
                key: name,
            });
        }
        let unit_name = unit_name.into();
        let default_dim = resolve_unit_dimension(&self.units, &unit_name)?;
        let expression = expression.into();
        let env = self.value_map();
        let eval = evaluate_expression(&expression, default_dim, &self.units, &env)?;
        let id = ParameterId::try_new(self.allocator.allocate())?;
        let param = Parameter {
            id,
            name: name.clone(),
            kind,
            expression,
            unit_name,
            quantity: eval.quantity,
            tolerance: ToleranceSpec::default(),
            choices: Vec::new(),
            group: None,
            comment: String::new(),
            export: false,
            key: false,
            references: eval.references,
        };
        self.parameters.insert(name, param.clone());
        Ok(param)
    }

    /// Update an existing parameter's expression, recompute all transitive dependents in
    /// topological order, and return every affected `ParameterId`.
    pub fn set_expression(
        &mut self,
        name: &str,
        expression: impl Into<String>,
    ) -> Result<Vec<ParameterId>, DomainError> {
        let mut candidate = self.clone();
        let expr = expression.into();
        let target = candidate
            .parameters
            .get_mut(name)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Parameter",
                key: name.to_owned(),
            })?;
        target.expression = expr;
        let changed = candidate.recompute_all(Some(name))?;
        *self = candidate;
        Ok(changed)
    }

    /// Delete a parameter unless another parameter still depends on it.
    pub fn delete(&mut self, name: &str) -> Result<Parameter, DomainError> {
        if !self.parameters.contains_key(name) {
            return Err(DomainError::NotFound {
                kind: "Parameter",
                key: name.to_owned(),
            });
        }
        if let Some(dep) = self
            .parameters
            .values()
            .find(|p| p.references.contains(name))
        {
            return Err(DomainError::invariant(
                "ParameterSheet::delete",
                format!("parameter {name:?} is still referenced by {:?}", dep.name),
            ));
        }
        let removed = self
            .parameters
            .remove(name)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Parameter",
                key: name.to_owned(),
            })?;
        self.allocator.retire(removed.id.raw());
        Ok(removed)
    }

    pub fn set_group(&mut self, name: &str, group: Option<String>) -> Result<(), DomainError> {
        let param = self
            .parameters
            .get_mut(name)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Parameter",
                key: name.to_owned(),
            })?;
        param.group = group;
        Ok(())
    }

    pub fn set_tolerance(
        &mut self,
        name: &str,
        tolerance: ToleranceSpec,
    ) -> Result<(), DomainError> {
        let param = self
            .parameters
            .get_mut(name)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Parameter",
                key: name.to_owned(),
            })?;
        param.tolerance = tolerance;
        Ok(())
    }

    pub fn link_derived_table(&mut self, table: DerivedParameterTable) -> Result<(), DomainError> {
        if self.derived_tables.iter().any(|t| t.name == table.name) {
            return Err(DomainError::Duplicate {
                kind: "DerivedParameterTable",
                key: table.name,
            });
        }
        self.derived_tables.push(table);
        Ok(())
    }

    /// Private `.opd` section encoder owned by `oblikovati-parameters`.
    pub fn encode_section(&self, raw: &mut RawPackageSections) -> Result<(), DomainError> {
        let yaml = serde_yaml_ng::to_string(self)
            .map_err(|e| DomainError::codec("parameters", format!("YAML encode failed: {e}")))?;
        raw.sections.insert("parameters".into(), yaml);
        Ok(())
    }

    /// Private `.opd` section decoder owned by `oblikovati-parameters`.
    pub fn decode_section(raw: &RawPackageSections) -> Result<Self, DomainError> {
        let Some(yaml) = raw.sections.get("parameters") else {
            return Ok(Self::new());
        };
        let mut sheet: Self = serde_yaml_ng::from_str(yaml)
            .map_err(|e| DomainError::codec("parameters", format!("YAML decode failed: {e}")))?;
        let _ = sheet.recompute_all(None)?;
        Ok(sheet)
    }

    fn value_map(&self) -> BTreeMap<String, Quantity> {
        self.parameters
            .iter()
            .map(|(k, p)| (k.clone(), p.quantity))
            .collect()
    }

    fn recompute_all(&mut self, seed_name: Option<&str>) -> Result<Vec<ParameterId>, DomainError> {
        let order = self.topological_order()?;
        let mut env = BTreeMap::new();
        let mut dirty_names = BTreeSet::new();
        if let Some(seed) = seed_name {
            dirty_names.insert(seed.to_owned());
        }
        let mut changed_ids = Vec::new();
        for name in order {
            let param = self
                .parameters
                .get(&name)
                .ok_or_else(|| DomainError::NotFound {
                    kind: "Parameter",
                    key: name.clone(),
                })?;
            let default_dim = resolve_unit_dimension(&self.units, &param.unit_name)?;
            let eval = evaluate_expression(&param.expression, default_dim, &self.units, &env)?;
            let is_dirty = seed_name.is_none()
                || dirty_names.contains(&name)
                || eval.references.iter().any(|r| dirty_names.contains(r));
            if let Some(slot) = self.parameters.get_mut(&name) {
                if (slot.quantity.value - eval.quantity.value).abs() > 1e-12 || is_dirty {
                    dirty_names.insert(name.clone());
                    changed_ids.push(slot.id);
                }
                slot.quantity = eval.quantity;
                slot.references = eval.references;
                env.insert(name, slot.quantity);
            }
        }
        Ok(changed_ids)
    }

    fn topological_order(&self) -> Result<Vec<String>, DomainError> {
        let mut state: BTreeMap<&str, u8> = BTreeMap::new();
        let mut order = Vec::with_capacity(self.parameters.len());
        let env = self.value_map();
        let mut deps_map: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        for (name, param) in &self.parameters {
            let default_dim = resolve_unit_dimension(&self.units, &param.unit_name)?;
            let refs = evaluate_expression(&param.expression, default_dim, &self.units, &env)
                .map(|e| e.references)
                .unwrap_or_else(|_| param.references.clone());
            deps_map.insert(name.as_str(), refs);
        }
        for name in self.parameters.keys() {
            visit_param(name.as_str(), &deps_map, &mut state, &mut order)?;
        }
        Ok(order)
    }
}

fn visit_param<'a>(
    name: &'a str,
    deps_map: &BTreeMap<&'a str, BTreeSet<String>>,
    state: &mut BTreeMap<&'a str, u8>,
    order: &mut Vec<String>,
) -> Result<(), DomainError> {
    match state.get(name).copied().unwrap_or(0) {
        2 => return Ok(()),
        1 => {
            return Err(DomainError::invariant(
                "ParameterSheet",
                format!("cyclic parameter dependency involving {name:?}"),
            ));
        }
        _ => {}
    }
    state.insert(name, 1);
    if let Some(deps) = deps_map.get(name) {
        for dep in deps {
            if let Some((dep_key, _)) = deps_map.get_key_value(dep.as_str()) {
                visit_param(dep_key, deps_map, state, order)?;
            }
        }
    }
    state.insert(name, 2);
    order.push(name.to_owned());
    Ok(())
}

fn validate_param_name(name: &str) -> Result<(), DomainError> {
    let valid = !name.is_empty()
        && name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !valid {
        return Err(DomainError::invalid_id(
            "ParameterName",
            name,
            "an ASCII identifier matching [A-Za-z_][A-Za-z0-9_]*",
        ));
    }
    Ok(())
}

fn resolve_unit_dimension(units: &UnitRegistry, unit_name: &str) -> Result<Dimension, DomainError> {
    if unit_name.trim().is_empty() || unit_name.eq_ignore_ascii_case("ul") {
        return Ok(Dimension::Unitless);
    }
    Ok(units.to_working(1.0, unit_name)?.dimension)
}
