// SPDX-License-Identifier: GPL-2.0-only
//! Headless wire handlers serving `parameters.*`, `expressions.*`, and `units.*` methods.

mod collection;
mod derived_edit;
mod detail;
mod expressions;
mod groups_edit;
mod parameter_choices;
mod parameter_edit;
mod parameter_exchange;
mod parameter_tolerance;
mod parameter_update;
mod parameter_value;
mod parameters;
mod settings_edit;
mod units;
mod units_edit;

use crate::parameter::{ParameterCollection, ParameterGroup, ParameterState};
use oblikovati_api::{Error, types::ModelValueType, wire::*};
use oblikovati_foundation::UnitsOfMeasure;
use serde::{Serialize, de::DeserializeOwned};

/// Cohesive wire-dispatch service owned by `oblikovati-parameters`.
pub struct ParameterWireService;

impl ParameterWireService {
    pub const QUERY_METHODS: &'static [&'static str] = &[
        METHOD_PARAMETERS_LIST,
        METHOD_PARAMETERS_GET,
        METHOD_PARAMETERS_GET_DETAIL,
        METHOD_PARAMETERS_GET_SETTINGS,
        METHOD_PARAMETERS_GROUPS_LIST,
        METHOD_PARAMETERS_EXPORT,
        METHOD_PARAMETERS_DRIVEN_BY,
        METHOD_PARAMETERS_DEPENDENTS,
        METHOD_DOCUMENTS_GET_UNITS,
        METHOD_UNITS_CONVERT,
        METHOD_UNITS_GET_TYPE_FROM_STRING,
        METHOD_UNITS_GET_STRING_FROM_TYPE,
        METHOD_UNITS_GET_STRING_FROM_VALUE,
        METHOD_UNITS_GET_PRECISE_STRING_FROM_VALUE,
        METHOD_UNITS_GET_VALUE_FROM_EXPRESSION,
        METHOD_UNITS_GET_DATABASE_UNITS_FROM_EXPRESSION,
        METHOD_UNITS_IS_EXPRESSION_VALID,
        METHOD_UNITS_COMPATIBLE_UNITS,
        METHOD_UNITS_GET_DRIVING_PARAMETERS,
        METHOD_UNITS_GET_LOCALE_CORRECTED_EXPRESSION,
    ];

    /// List all parameters in the collection.
    pub fn list(sheet: &ParameterCollection<u64>) -> Result<ListParametersResult, Error> {
        parameters::list(sheet)
    }

    /// Return summary information for one named parameter.
    pub fn get(
        sheet: &ParameterCollection<u64>,
        req: ParameterNameArgs,
    ) -> Result<ParameterInfo, Error> {
        parameters::get(sheet, req)
    }

    /// Return the driving or dependent parameter names for a named parameter.
    pub fn neighbors(
        sheet: &ParameterCollection<u64>,
        req: ParameterNameArgs,
        drivers: bool,
    ) -> Result<ParameterNamesResult, Error> {
        parameters::neighbors(sheet, req, drivers)
    }

    /// Return full detail for a named parameter.
    pub fn detail(
        sheet: &ParameterCollection<u64>,
        req: ParameterNameArgs,
    ) -> Result<ParameterDetail, Error> {
        detail::read(sheet, req)
    }

    /// Return full detail for a parameter identified by its stable ID.
    pub fn parameter_detail(
        sheet: &ParameterCollection<u64>,
        id: u64,
    ) -> Result<ParameterDetail, Error> {
        detail::parameter_detail(sheet, id)
    }

    /// Return collection-wide parameter display and tolerance settings.
    pub fn settings(sheet: &ParameterCollection<u64>) -> Result<ParameterSettingsInfo, Error> {
        collection::settings(sheet)
    }

    /// List all parameter groups and their members.
    pub fn groups(sheet: &ParameterCollection<u64>) -> Result<ListParameterGroupsResult, Error> {
        collection::groups(sheet)
    }

    /// Project one parameter group into its wire representation.
    pub fn group_info(
        sheet: &ParameterCollection<u64>,
        group: &ParameterGroup<u64>,
    ) -> Result<ParameterGroupInfo, Error> {
        collection::group_info(sheet, group)
    }

    /// Export parameters into the wire exchange payload.
    pub fn export(sheet: &ParameterCollection<u64>) -> Result<ParameterExportResult, Error> {
        parameter_exchange::export(sheet)
    }

    /// Write the parameters of each kind as an XML file; example: `export_file(&sheet, false)?`.
    pub(crate) fn export_file(
        sheet: &ParameterCollection<u64>,
        key_only: bool,
    ) -> Result<String, Error> {
        parameter_exchange::export_file(sheet, key_only)
    }

    /// Resolve a parameter name to its stable numeric ID.
    pub fn resolve(sheet: &ParameterCollection<u64>, name: &str) -> Result<u64, Error> {
        parameters::resolve(sheet, name)
    }

    /// Look up the stored state of a parameter by ID.
    pub fn state(sheet: &ParameterCollection<u64>, id: u64) -> Result<&ParameterState<u64>, Error> {
        parameters::state(sheet, id)
    }

    /// Build wire summary info for a parameter by ID.
    pub fn information(sheet: &ParameterCollection<u64>, id: u64) -> Result<ParameterInfo, Error> {
        parameters::information(sheet, id)
    }

    /// Resolve a slice of parameter IDs to their display names.
    pub fn names(sheet: &ParameterCollection<u64>, ids: &[u64]) -> Result<Vec<String>, Error> {
        parameters::names(sheet, ids)
    }

    /// Parse a wire Boolean literal string into a `bool`.
    pub fn boolean_literal(value: &str) -> Result<bool, Error> {
        parameter_value::boolean_literal(value)
    }

    /// Parse a wire model-value selection spelling into `ModelValueType`.
    pub fn parse_selection(value: &str) -> Result<ModelValueType, Error> {
        parameter_update::parse_selection(value)
    }

    /// Evaluate an expression in document units for a requested unit type.
    pub fn expression_value(
        sheet: &ParameterCollection<u64>,
        req: ExpressionWithTypeArgs,
    ) -> Result<ValueResult, Error> {
        expressions::value(sheet, req)
    }

    /// Evaluate an expression and return its database-unit representation.
    pub fn expression_database(
        sheet: &ParameterCollection<u64>,
        req: ExpressionArgs,
    ) -> Result<DatabaseUnitsResult, Error> {
        expressions::database(sheet, req)
    }

    /// Check whether an expression is valid for the requested unit type.
    pub fn expression_valid(
        sheet: &ParameterCollection<u64>,
        req: ExpressionWithTypeArgs,
    ) -> Result<ExpressionValidResult, Error> {
        expressions::valid(sheet, req)
    }

    /// Check whether an expression's units are compatible with the requested type.
    pub fn expression_compatible(
        sheet: &ParameterCollection<u64>,
        req: ExpressionWithTypeArgs,
    ) -> Result<CompatibleUnitsResult, Error> {
        expressions::compatible(sheet, req)
    }

    /// Return the driving parameter names referenced by an expression.
    pub fn expression_references(req: ExpressionArgs) -> Result<DrivingParametersResult, Error> {
        expressions::references(req)
    }

    /// Return the locale-corrected canonical spelling of an expression.
    pub fn expression_canonical(req: ExpressionArgs) -> Result<StringResult, Error> {
        expressions::canonical(req)
    }

    /// Project document unit preferences into their wire representation.
    pub fn document_units(u: &UnitsOfMeasure) -> DocumentUnitsInfo {
        units::document_units(u)
    }

    /// Convert a numeric value between two unit specifications.
    pub fn convert_units(req: ConvertUnitsArgs) -> Result<ConvertUnitsResult, Error> {
        units::convert(req)
    }

    /// Parse a unit string into its canonical unit category.
    pub fn unit_category(req: UnitStringArgs) -> Result<UnitsTypeResult, Error> {
        units::category(req)
    }

    /// Return the document's preferred unit spelling for a unit category.
    pub fn preferred_unit(u: &UnitsOfMeasure, req: UnitsTypeArgs) -> Result<StringResult, Error> {
        units::preferred(u, req)
    }

    /// Format a numeric value in document units, optionally with full precision.
    pub fn formatted_value(
        u: &UnitsOfMeasure,
        req: StringFromValueArgs,
        precise: bool,
    ) -> Result<StringResult, Error> {
        units::formatted(u, req, precise)
    }

    /// Add a new parameter using a caller-supplied ID allocator.
    pub fn add(
        sheet: &mut ParameterCollection<u64>,
        allocate: &mut impl FnMut() -> Result<u64, Error>,
        req: ParameterSetArgs,
    ) -> Result<ParameterInfo, Error> {
        parameter_value::add(sheet, allocate, req)
    }

    /// Update the value or expression of an existing parameter.
    pub fn set(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterSetArgs,
    ) -> Result<ParameterInfo, Error> {
        parameter_value::set(sheet, req)
    }

    /// Rename an existing parameter and rewrite referencing formulas.
    pub fn rename(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterRenameArgs,
    ) -> Result<ParameterInfo, Error> {
        parameter_edit::rename(sheet, req)
    }

    /// Convert an existing parameter to another supported parameter kind.
    pub fn convert(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterConvertArgs,
    ) -> Result<ParameterInfo, Error> {
        parameter_edit::convert(sheet, req)
    }

    /// Delete an unused parameter by name.
    pub fn delete(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterNameArgs,
    ) -> Result<Vec<u8>, Error> {
        parameter_edit::delete(sheet, req)
    }

    /// Apply annotation and property-format updates to a parameter.
    pub fn update(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterUpdateArgs,
    ) -> Result<ParameterDetail, Error> {
        parameter_update::apply(sheet, req)
    }

    /// Apply tolerance settings to a numeric parameter.
    pub fn apply_tolerance(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterToleranceArgs,
    ) -> Result<ParameterDetail, Error> {
        parameter_tolerance::apply(sheet, req)
    }

    /// Replace a parameter's multi-value expression list.
    pub fn replace_choices(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterExpressionListArgs,
    ) -> Result<ParameterDetail, Error> {
        parameter_choices::replace(sheet, req)
    }

    /// Evaluate a multi-value parameter across all of its configured choices.
    pub fn sweep_choices(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterSweepArgs,
    ) -> Result<ParameterSweepResult, Error> {
        parameter_choices::sweep(sheet, req)
    }

    /// Import parameters from a wire exchange payload.
    pub fn import(
        sheet: &mut ParameterCollection<u64>,
        allocate: &mut impl FnMut() -> Result<u64, Error>,
        req: ParameterImportArgs,
    ) -> Result<ParameterImportResult, Error> {
        parameter_exchange::import(sheet, allocate, req)
    }

    /// Apply collection-wide parameter settings updates.
    pub fn apply_settings(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterSettingsUpdateArgs,
    ) -> Result<(), Error> {
        settings_edit::apply(sheet, req)
    }

    /// Apply document unit preference updates.
    pub fn apply_units(
        sheet: &mut ParameterCollection<u64>,
        req: SetDocumentUnitsArgs,
    ) -> Result<DocumentUnitsInfo, Error> {
        units_edit::apply(sheet, req)
    }

    /// Create a new parameter group.
    pub fn group_add(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterGroupAddArgs,
    ) -> Result<ParameterGroupInfo, Error> {
        groups_edit::add(sheet, req)
    }

    /// Delete a parameter group and optionally its member parameters.
    pub fn group_delete(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterGroupDeleteArgs,
    ) -> Result<Vec<u8>, Error> {
        groups_edit::delete(sheet, req)
    }

    /// Update the display name of a parameter group.
    pub fn group_rename(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterGroupDisplayNameArgs,
    ) -> Result<ParameterGroupInfo, Error> {
        groups_edit::rename(sheet, req)
    }

    /// Add or remove a parameter from a parameter group.
    pub fn group_membership(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterGroupMemberArgs,
        add: bool,
    ) -> Result<ParameterGroupInfo, Error> {
        groups_edit::membership(sheet, req, add)
    }

    /// Delete a derived parameter table by ID.
    pub fn derived_delete(
        sheet: &mut ParameterCollection<u64>,
        req: DerivedParameterTableDeleteArgs,
    ) -> Result<Vec<u8>, Error> {
        derived_edit::delete(sheet, req)
    }

    /// Dispatch one read-only parameter/expression/unit wire request directly over `sheet`.
    pub fn dispatch_query(
        sheet: &ParameterCollection<u64>,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        dispatch_param_query(sheet, method, request)
            .or_else(|| dispatch_unit_query(sheet, method, request))
            .or_else(|| dispatch_expr_query(sheet, method, request))
            .unwrap_or_else(|| Err(Error(format!("unknown parameter query method {method:?}"))))
    }
}

fn run_json<Req: DeserializeOwned, Res: Serialize>(
    method: &str,
    req: &[u8],
    f: impl FnOnce(Req) -> Result<Res, Error>,
) -> Result<Vec<u8>, Error> {
    encode(&f(decode(method, req)?)?)
}

fn dispatch_param_query(
    s: &ParameterCollection<u64>,
    m: &str,
    r: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match m {
        METHOD_PARAMETERS_LIST => parameters::list(s).and_then(|v| encode(&v)),
        METHOD_PARAMETERS_GET => run_json(m, r, |a| parameters::get(s, a)),
        METHOD_PARAMETERS_GET_DETAIL => run_json(m, r, |a| detail::read(s, a)),
        METHOD_PARAMETERS_GET_SETTINGS => collection::settings(s).and_then(|v| encode(&v)),
        METHOD_PARAMETERS_GROUPS_LIST => collection::groups(s).and_then(|v| encode(&v)),
        METHOD_PARAMETERS_EXPORT => parameter_exchange::export(s).and_then(|v| encode(&v)),
        METHOD_PARAMETERS_DRIVEN_BY => run_json(m, r, |a| parameters::neighbors(s, a, true)),
        METHOD_PARAMETERS_DEPENDENTS => run_json(m, r, |a| parameters::neighbors(s, a, false)),
        _ => return None,
    })
}

fn dispatch_unit_query(
    s: &ParameterCollection<u64>,
    m: &str,
    r: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let u = s.units();
    Some(match m {
        METHOD_DOCUMENTS_GET_UNITS => encode(&units::document_units(u)),
        METHOD_UNITS_CONVERT => run_json(m, r, units::convert),
        METHOD_UNITS_GET_TYPE_FROM_STRING => run_json(m, r, units::category),
        METHOD_UNITS_GET_STRING_FROM_TYPE => run_json(m, r, |a| units::preferred(u, a)),
        METHOD_UNITS_GET_STRING_FROM_VALUE => run_json(m, r, |a| units::formatted(u, a, false)),
        METHOD_UNITS_GET_PRECISE_STRING_FROM_VALUE => {
            run_json(m, r, |a| units::formatted(u, a, true))
        }
        _ => return None,
    })
}

fn dispatch_expr_query(
    s: &ParameterCollection<u64>,
    m: &str,
    r: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match m {
        METHOD_UNITS_GET_VALUE_FROM_EXPRESSION => run_json(m, r, |a| expressions::value(s, a)),
        METHOD_UNITS_GET_DATABASE_UNITS_FROM_EXPRESSION => {
            run_json(m, r, |a| expressions::database(s, a))
        }
        METHOD_UNITS_IS_EXPRESSION_VALID => run_json(m, r, |a| expressions::valid(s, a)),
        METHOD_UNITS_COMPATIBLE_UNITS => run_json(m, r, |a| expressions::compatible(s, a)),
        METHOD_UNITS_GET_DRIVING_PARAMETERS => run_json(m, r, expressions::references),
        METHOD_UNITS_GET_LOCALE_CORRECTED_EXPRESSION => run_json(m, r, expressions::canonical),
        _ => return None,
    })
}

pub(super) fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, Error> {
    serde_json::to_vec(value).map_err(|error| Error(format!("encode response: {error}")))
}

fn decode<T: DeserializeOwned>(method: &str, bytes: &[u8]) -> Result<T, Error> {
    let payload = if bytes.is_empty() { b"{}" } else { bytes };
    serde_json::from_slice(payload).map_err(|error| Error(format!("{method}: {error}")))
}
