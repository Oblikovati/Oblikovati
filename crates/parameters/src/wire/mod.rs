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

    pub fn list(sheet: &ParameterCollection<u64>) -> Result<ListParametersResult, Error> {
        parameters::list(sheet)
    }

    pub fn get(
        sheet: &ParameterCollection<u64>,
        req: ParameterNameArgs,
    ) -> Result<ParameterInfo, Error> {
        parameters::get(sheet, req)
    }

    pub fn neighbors(
        sheet: &ParameterCollection<u64>,
        req: ParameterNameArgs,
        drivers: bool,
    ) -> Result<ParameterNamesResult, Error> {
        parameters::neighbors(sheet, req, drivers)
    }

    pub fn detail(
        sheet: &ParameterCollection<u64>,
        req: ParameterNameArgs,
    ) -> Result<ParameterDetail, Error> {
        detail::read(sheet, req)
    }

    pub fn parameter_detail(
        sheet: &ParameterCollection<u64>,
        id: u64,
    ) -> Result<ParameterDetail, Error> {
        detail::parameter_detail(sheet, id)
    }

    pub fn settings(sheet: &ParameterCollection<u64>) -> Result<ParameterSettingsInfo, Error> {
        collection::settings(sheet)
    }

    pub fn groups(sheet: &ParameterCollection<u64>) -> Result<ListParameterGroupsResult, Error> {
        collection::groups(sheet)
    }

    pub fn group_info(
        sheet: &ParameterCollection<u64>,
        group: &ParameterGroup<u64>,
    ) -> Result<ParameterGroupInfo, Error> {
        collection::group_info(sheet, group)
    }

    pub fn export(sheet: &ParameterCollection<u64>) -> Result<ParameterExportResult, Error> {
        parameter_exchange::export(sheet)
    }

    pub fn resolve(sheet: &ParameterCollection<u64>, name: &str) -> Result<u64, Error> {
        parameters::resolve(sheet, name)
    }

    pub fn state(sheet: &ParameterCollection<u64>, id: u64) -> Result<&ParameterState<u64>, Error> {
        parameters::state(sheet, id)
    }

    pub fn information(sheet: &ParameterCollection<u64>, id: u64) -> Result<ParameterInfo, Error> {
        parameters::information(sheet, id)
    }

    pub fn names(sheet: &ParameterCollection<u64>, ids: &[u64]) -> Result<Vec<String>, Error> {
        parameters::names(sheet, ids)
    }

    pub fn boolean_literal(value: &str) -> Result<bool, Error> {
        parameter_value::boolean_literal(value)
    }

    pub fn parse_selection(value: &str) -> Result<ModelValueType, Error> {
        parameter_update::parse_selection(value)
    }

    pub fn expression_value(
        sheet: &ParameterCollection<u64>,
        req: ExpressionWithTypeArgs,
    ) -> Result<ValueResult, Error> {
        expressions::value(sheet, req)
    }

    pub fn expression_database(
        sheet: &ParameterCollection<u64>,
        req: ExpressionArgs,
    ) -> Result<DatabaseUnitsResult, Error> {
        expressions::database(sheet, req)
    }

    pub fn expression_valid(
        sheet: &ParameterCollection<u64>,
        req: ExpressionWithTypeArgs,
    ) -> Result<ExpressionValidResult, Error> {
        expressions::valid(sheet, req)
    }

    pub fn expression_compatible(
        sheet: &ParameterCollection<u64>,
        req: ExpressionWithTypeArgs,
    ) -> Result<CompatibleUnitsResult, Error> {
        expressions::compatible(sheet, req)
    }

    pub fn expression_references(req: ExpressionArgs) -> Result<DrivingParametersResult, Error> {
        expressions::references(req)
    }

    pub fn expression_canonical(req: ExpressionArgs) -> Result<StringResult, Error> {
        expressions::canonical(req)
    }

    pub fn document_units(u: &UnitsOfMeasure) -> DocumentUnitsInfo {
        units::document_units(u)
    }

    pub fn convert_units(req: ConvertUnitsArgs) -> Result<ConvertUnitsResult, Error> {
        units::convert(req)
    }

    pub fn unit_category(req: UnitStringArgs) -> Result<UnitsTypeResult, Error> {
        units::category(req)
    }

    pub fn preferred_unit(u: &UnitsOfMeasure, req: UnitsTypeArgs) -> Result<StringResult, Error> {
        units::preferred(u, req)
    }

    pub fn formatted_value(
        u: &UnitsOfMeasure,
        req: StringFromValueArgs,
        precise: bool,
    ) -> Result<StringResult, Error> {
        units::formatted(u, req, precise)
    }

    pub fn add(
        sheet: &mut ParameterCollection<u64>,
        allocate: &mut impl FnMut() -> Result<u64, Error>,
        req: ParameterSetArgs,
    ) -> Result<ParameterInfo, Error> {
        parameter_value::add(sheet, allocate, req)
    }

    pub fn set(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterSetArgs,
    ) -> Result<ParameterInfo, Error> {
        parameter_value::set(sheet, req)
    }

    pub fn rename(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterRenameArgs,
    ) -> Result<ParameterInfo, Error> {
        parameter_edit::rename(sheet, req)
    }

    pub fn convert(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterConvertArgs,
    ) -> Result<ParameterInfo, Error> {
        parameter_edit::convert(sheet, req)
    }

    pub fn delete(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterNameArgs,
    ) -> Result<Vec<u8>, Error> {
        parameter_edit::delete(sheet, req)
    }

    pub fn update(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterUpdateArgs,
    ) -> Result<ParameterDetail, Error> {
        parameter_update::apply(sheet, req)
    }

    pub fn apply_tolerance(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterToleranceArgs,
    ) -> Result<ParameterDetail, Error> {
        parameter_tolerance::apply(sheet, req)
    }

    pub fn replace_choices(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterExpressionListArgs,
    ) -> Result<ParameterDetail, Error> {
        parameter_choices::replace(sheet, req)
    }

    pub fn sweep_choices(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterSweepArgs,
    ) -> Result<ParameterSweepResult, Error> {
        parameter_choices::sweep(sheet, req)
    }

    pub fn import(
        sheet: &mut ParameterCollection<u64>,
        allocate: &mut impl FnMut() -> Result<u64, Error>,
        req: ParameterImportArgs,
    ) -> Result<ParameterImportResult, Error> {
        parameter_exchange::import(sheet, allocate, req)
    }

    pub fn apply_settings(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterSettingsUpdateArgs,
    ) -> Result<(), Error> {
        settings_edit::apply(sheet, req)
    }

    pub fn apply_units(
        sheet: &mut ParameterCollection<u64>,
        req: SetDocumentUnitsArgs,
    ) -> Result<DocumentUnitsInfo, Error> {
        units_edit::apply(sheet, req)
    }

    pub fn group_add(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterGroupAddArgs,
    ) -> Result<ParameterGroupInfo, Error> {
        groups_edit::add(sheet, req)
    }

    pub fn group_delete(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterGroupDeleteArgs,
    ) -> Result<Vec<u8>, Error> {
        groups_edit::delete(sheet, req)
    }

    pub fn group_rename(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterGroupDisplayNameArgs,
    ) -> Result<ParameterGroupInfo, Error> {
        groups_edit::rename(sheet, req)
    }

    pub fn group_membership(
        sheet: &mut ParameterCollection<u64>,
        req: ParameterGroupMemberArgs,
        add: bool,
    ) -> Result<ParameterGroupInfo, Error> {
        groups_edit::membership(sheet, req, add)
    }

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
