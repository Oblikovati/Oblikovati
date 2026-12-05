// SPDX-License-Identifier: GPL-2.0-only

use crate::{decode, encode, properties};
use oblikovati_api::{Error, wire::*};
use oblikovati_model::history::{DocumentSnapshot, RecipeReservations};
use oblikovati_parameters::ParameterWireService;

/// Implemented edits; queries are enumerated by `QUERY_METHODS`.
pub const EDIT_METHODS: [&str; 34] = [
    METHOD_PART_DESIGN_VIEWS_CAPTURE_CAMERA,
    METHOD_PART_DESIGN_VIEWS_COPY,
    METHOD_PART_DESIGN_VIEWS_RENAME,
    METHOD_PART_DESIGN_VIEWS_SET_OPTIONS,
    METHOD_MODEL_STATES_SET_TABLE,
    METHOD_MODEL_STATES_CREATE,
    METHOD_MODEL_STATES_RENAME,
    METHOD_MODEL_STATES_COPY,
    METHOD_MODEL_STATES_ACTIVATE,
    METHOD_MODEL_STATES_DELETE,
    METHOD_DOCUMENTS_REMOVE_ATTACHMENT,
    METHOD_DOCUMENTS_ADD_INTEREST,
    METHOD_DOCUMENTS_REMOVE_INTEREST,
    METHOD_ATTRIBUTES_SET,
    METHOD_ATTRIBUTES_DELETE,
    METHOD_PARAMETERS_SET_SETTINGS,
    METHOD_PARAMETERS_IMPORT,
    METHOD_PARAMETERS_DERIVED_TABLES_DELETE,
    METHOD_DOCUMENTS_SET_UNITS,
    METHOD_DOCUMENTS_SET_PROPERTY,
    METHOD_PARAMETERS_SET_TOLERANCE,
    METHOD_PARAMETERS_UPDATE,
    METHOD_PARAMETERS_SET_EXPRESSION_LIST,
    METHOD_PARAMETERS_SET_ALL_MODEL_VALUE_TYPE,
    METHOD_PARAMETERS_ADD,
    METHOD_PARAMETERS_SET,
    METHOD_PARAMETERS_RENAME,
    METHOD_PARAMETERS_CONVERT,
    METHOD_PARAMETERS_DELETE,
    METHOD_PARAMETERS_GROUPS_ADD,
    METHOD_PARAMETERS_GROUPS_DELETE,
    METHOD_PARAMETERS_GROUPS_SET_DISPLAY_NAME,
    METHOD_PARAMETERS_GROUPS_ADD_MEMBER,
    METHOD_PARAMETERS_GROUPS_REMOVE_MEMBER,
];

pub(super) enum PreparedEdit {
    PartDesignView(crate::part_design_views::PartViewEdit),
    ModelState(crate::model_states::MemberEdit),
    AttachmentRemove(RemoveAttachmentArgs),
    InterestAdd(AddDocumentInterestArgs),
    InterestRemove(RemoveDocumentInterestArgs),
    AttributeSet(SetAttributeArgs),
    AttributeDelete(DeleteAttributeArgs),
    Settings(ParameterSettingsUpdateArgs),
    Import(ParameterImportArgs),
    DerivedDelete(DerivedParameterTableDeleteArgs),
    Units(SetDocumentUnitsArgs),
    Property(SetPropertyArgs),
    Tolerance(ParameterToleranceArgs),
    Update(ParameterUpdateArgs),
    Choices(ParameterExpressionListArgs),
    Sweep(ParameterSweepArgs),
    Add(ParameterSetArgs),
    Set(ParameterSetArgs),
    Rename(ParameterRenameArgs),
    Convert(ParameterConvertArgs),
    Delete(ParameterNameArgs),
    GroupAdd(ParameterGroupAddArgs),
    GroupDelete(ParameterGroupDeleteArgs),
    GroupRename(ParameterGroupDisplayNameArgs),
    GroupMember(ParameterGroupMemberArgs, bool),
}

impl PreparedEdit {
    pub(super) fn requires_checkpoint_replay(&self, snapshot: Option<&DocumentSnapshot>) -> bool {
        match self {
            Self::Set(args) => snapshot
                .is_some_and(|snapshot| parameter_set_requires_checkpoint_replay(snapshot, args)),
            Self::Update(_)
            | Self::ModelState(
                crate::model_states::MemberEdit::Activate(_)
                | crate::model_states::MemberEdit::Delete(_),
            ) => true,
            _ => false,
        }
    }

    pub(super) fn decode(method: &str, request: &[u8]) -> Result<Self, Error> {
        match method {
            METHOD_PART_DESIGN_VIEWS_CAPTURE_CAMERA => Ok(Self::PartDesignView(
                crate::part_design_views::PartViewEdit::Camera(decode(method, request)?),
            )),
            METHOD_PART_DESIGN_VIEWS_COPY => Ok(Self::PartDesignView(
                crate::part_design_views::PartViewEdit::Copy(decode(method, request)?),
            )),
            METHOD_PART_DESIGN_VIEWS_RENAME => Ok(Self::PartDesignView(
                crate::part_design_views::PartViewEdit::Rename(decode(method, request)?),
            )),
            METHOD_PART_DESIGN_VIEWS_SET_OPTIONS => Ok(Self::PartDesignView(
                crate::part_design_views::PartViewEdit::Options(decode(method, request)?),
            )),
            METHOD_MODEL_STATES_CREATE => Ok(Self::ModelState(
                crate::model_states::MemberEdit::Create(decode(method, request)?),
            )),
            METHOD_MODEL_STATES_RENAME => Ok(Self::ModelState(
                crate::model_states::MemberEdit::Rename(decode(method, request)?),
            )),
            METHOD_MODEL_STATES_COPY => Ok(Self::ModelState(
                crate::model_states::MemberEdit::Copy(decode(method, request)?),
            )),
            METHOD_MODEL_STATES_ACTIVATE => Ok(Self::ModelState(
                crate::model_states::MemberEdit::Activate(decode(method, request)?),
            )),
            METHOD_MODEL_STATES_DELETE => Ok(Self::ModelState(
                crate::model_states::MemberEdit::Delete(decode(method, request)?),
            )),
            METHOD_DOCUMENTS_REMOVE_ATTACHMENT => {
                Ok(Self::AttachmentRemove(decode(method, request)?))
            }
            METHOD_DOCUMENTS_ADD_INTEREST => Ok(Self::InterestAdd(decode(method, request)?)),
            METHOD_DOCUMENTS_REMOVE_INTEREST => Ok(Self::InterestRemove(decode(method, request)?)),
            METHOD_ATTRIBUTES_SET => Ok(Self::AttributeSet(decode(method, request)?)),
            METHOD_ATTRIBUTES_DELETE => Ok(Self::AttributeDelete(decode(method, request)?)),
            METHOD_PARAMETERS_DERIVED_TABLES_DELETE => {
                Ok(Self::DerivedDelete(decode(method, request)?))
            }
            METHOD_DOCUMENTS_SET_UNITS => Ok(Self::Units(decode(method, request)?)),
            METHOD_DOCUMENTS_SET_PROPERTY => Ok(Self::Property(decode(method, request)?)),
            METHOD_PARAMETERS_UPDATE => Ok(Self::Update(decode(method, request)?)),
            METHOD_PARAMETERS_SET_TOLERANCE => Ok(Self::Tolerance(decode(method, request)?)),
            METHOD_PARAMETERS_SET_EXPRESSION_LIST => Ok(Self::Choices(decode(method, request)?)),
            METHOD_PARAMETERS_SET_ALL_MODEL_VALUE_TYPE => Ok(Self::Sweep(decode(method, request)?)),
            METHOD_PARAMETERS_ADD => Ok(Self::Add(decode(method, request)?)),
            METHOD_PARAMETERS_SET => Ok(Self::Set(decode(method, request)?)),
            METHOD_PARAMETERS_RENAME => Ok(Self::Rename(decode(method, request)?)),
            METHOD_PARAMETERS_CONVERT => Ok(Self::Convert(decode(method, request)?)),
            METHOD_PARAMETERS_DELETE => Ok(Self::Delete(decode(method, request)?)),
            METHOD_PARAMETERS_SET_SETTINGS => Ok(Self::Settings(decode(method, request)?)),
            METHOD_PARAMETERS_IMPORT => Ok(Self::Import(decode(method, request)?)),
            METHOD_PARAMETERS_GROUPS_ADD => Ok(Self::GroupAdd(decode(method, request)?)),
            METHOD_PARAMETERS_GROUPS_DELETE => Ok(Self::GroupDelete(decode(method, request)?)),
            METHOD_PARAMETERS_GROUPS_SET_DISPLAY_NAME => {
                Ok(Self::GroupRename(decode(method, request)?))
            }
            METHOD_PARAMETERS_GROUPS_ADD_MEMBER => {
                Ok(Self::GroupMember(decode(method, request)?, true))
            }
            METHOD_PARAMETERS_GROUPS_REMOVE_MEMBER => {
                Ok(Self::GroupMember(decode(method, request)?, false))
            }
            _ => Err(Error(format!(
                "method {method:?}: expected an edit from {EDIT_METHODS:?}"
            ))),
        }
    }

    pub(super) fn label(&self) -> &'static str {
        match self {
            Self::PartDesignView(edit) => edit.label(),
            Self::ModelState(edit) => edit.label(),
            Self::AttachmentRemove(_) => "Remove Attachment",
            Self::InterestAdd(_) => "Register Interest",
            Self::InterestRemove(_) => "Remove Interest",
            Self::AttributeSet(_) => "Set Attribute",
            Self::AttributeDelete(_) => "Delete Attribute",
            Self::DerivedDelete(_) => "Edit Derived Parameters",
            Self::Units(_) => "Set Units",
            Self::Property(_) => "Set Property",
            Self::Update(_) => "Edit Parameter",
            Self::Tolerance(_) => "Edit Tolerance",
            Self::Choices(_) => "Edit Value List",
            Self::Sweep(_) => "Sweep Tolerances",
            Self::Add(_) => "Add Parameter",
            Self::Set(_) => "Edit Parameter",
            Self::Rename(_) => "Rename Parameter",
            Self::Convert(_) => "Convert Parameter",
            Self::Delete(_) => "Delete Parameter",
            Self::Settings(_) => "Edit Parameter Settings",
            Self::Import(_) => "Import Parameters",
            Self::GroupAdd(_) => "Add Parameter Group",
            Self::GroupDelete(_) => "Delete Parameter Group",
            Self::GroupRename(_) => "Rename Parameter Group",
            Self::GroupMember(_, true) => "Edit Parameters",
            Self::GroupMember(_, false) => "Edit Parameter Group",
        }
    }

    pub(super) fn apply(
        self,
        snapshot: &mut DocumentSnapshot,
        reservations: &mut RecipeReservations<'_>,
    ) -> Result<Vec<u8>, Error> {
        let rename_plan = if let Self::Rename(request) = &self {
            crate::model_states::plan_parameter_rename(snapshot, request)?
        } else {
            None
        };
        let record_parameters = matches!(
            &self,
            Self::Add(_)
                | Self::Set(_)
                | Self::Update(_)
                | Self::Convert(_)
                | Self::Delete(_)
                | Self::Import(_)
                | Self::DerivedDelete(_)
        );
        let parameters = &mut snapshot.parameters;
        let response = match self {
            Self::PartDesignView(edit) => edit.apply(snapshot, reservations),
            Self::ModelState(edit) => edit.apply(snapshot, reservations),
            Self::AttachmentRemove(request) => encode(&crate::attachments::remove(
                &mut snapshot.attachments,
                request,
            )?),
            Self::InterestAdd(request) => {
                encode(&crate::interests::add(&mut snapshot.interests, request)?)
            }
            Self::InterestRemove(request) => {
                encode(&crate::interests::remove(&mut snapshot.interests, request)?)
            }
            Self::AttributeSet(request) => {
                encode(&crate::attributes::set(&mut snapshot.attributes, request)?)
            }
            Self::AttributeDelete(request) => encode(&crate::attributes::delete(
                &mut snapshot.attributes,
                request,
            )?),
            Self::DerivedDelete(request) => {
                ParameterWireService::derived_delete(parameters, request)
            }
            Self::Units(request) => {
                encode(&ParameterWireService::apply_units(parameters, request)?)
            }
            Self::Property(request) => {
                let result = properties::set(&mut snapshot.properties, parameters, request)?;
                crate::model_states::record_property_edit(snapshot, &result.property)?;
                encode(&result)
            }
            Self::Update(request) => encode(&ParameterWireService::update(parameters, request)?),
            Self::Tolerance(request) => {
                encode(&ParameterWireService::apply_tolerance(parameters, request)?)
            }
            Self::Choices(request) => {
                encode(&ParameterWireService::replace_choices(parameters, request)?)
            }
            Self::Sweep(request) => {
                encode(&ParameterWireService::sweep_choices(parameters, request)?)
            }
            Self::Add(request) => {
                let mut alloc = || reservations.allocate().map_err(|e| Error(e.to_string()));
                encode(&ParameterWireService::add(parameters, &mut alloc, request)?)
            }
            Self::Set(request) => encode(&ParameterWireService::set(parameters, request)?),
            Self::Rename(request) => encode(&ParameterWireService::rename(parameters, request)?),
            Self::Convert(request) => encode(&ParameterWireService::convert(parameters, request)?),
            Self::Delete(request) => ParameterWireService::delete(parameters, request),
            Self::Settings(request) => {
                ParameterWireService::apply_settings(parameters, request)?;
                encode(&ParameterWireService::settings(parameters)?)
            }
            Self::Import(request) => {
                let mut alloc = || reservations.allocate().map_err(|e| Error(e.to_string()));
                encode(&ParameterWireService::import(
                    parameters, &mut alloc, request,
                )?)
            }
            Self::GroupAdd(request) => {
                encode(&ParameterWireService::group_add(parameters, request)?)
            }
            Self::GroupDelete(request) => ParameterWireService::group_delete(parameters, request),
            Self::GroupRename(request) => {
                encode(&ParameterWireService::group_rename(parameters, request)?)
            }
            Self::GroupMember(request, add) => encode(&ParameterWireService::group_membership(
                parameters, request, add,
            )?),
        }?;
        if let Some(table) = rename_plan {
            snapshot
                .model_states
                .as_mut()
                .expect("rename plan requires members")
                .set_parameter_table(table)
                .map_err(Error)?;
        }
        if record_parameters {
            crate::model_states::record_parameter_edits(snapshot)?;
        }
        Ok(response)
    }
}

impl PreparedEdit {
    pub(super) fn document(&self, active: Option<u64>) -> Result<u64, Error> {
        match self {
            Self::AttachmentRemove(request) => return Ok(request.document),
            Self::InterestAdd(request) => return Ok(request.document),
            Self::InterestRemove(request) => return Ok(request.document),
            Self::AttributeSet(request) => return Ok(request.document),
            Self::AttributeDelete(request) => return Ok(request.document),
            _ => {}
        }
        if let Self::Property(request) = self {
            return Ok(request.document);
        }
        active.ok_or_else(|| Error("edit: expected an active document".into()))
    }
}

fn parameter_set_requires_checkpoint_replay(
    snapshot: &DocumentSnapshot,
    args: &ParameterSetArgs,
) -> bool {
    use oblikovati_model::feature::{FeatureReadKey, part::PartFeatureDefinition};

    let features = snapshot.work_geometry.features();
    let effective_end = snapshot.work_geometry.effective_end();
    if effective_end == 0 {
        return false;
    }
    if snapshot.model_states.is_some() {
        return true;
    }
    let Some(root_id) = snapshot.parameters.find(&args.name) else {
        return false;
    };
    let mut affected = Vec::with_capacity(4);
    affected.push(root_id);
    let mut cursor = 0;
    while cursor < affected.len() {
        let current = affected[cursor];
        cursor += 1;
        let Ok(readers) = snapshot.parameters.readers(current) else {
            return true;
        };
        for reader in readers {
            if !affected.contains(&reader) {
                affected.push(reader);
            }
        }
    }
    for sketch in snapshot.sketches.sketches() {
        if sketch
            .geometry()
            .parameter_dependencies()
            .iter()
            .any(|id| affected.contains(id))
        {
            return true;
        }
    }
    for feature in &features[..effective_end] {
        if feature.reads().has_unattributed_reads()
            || feature
                .reads()
                .keys()
                .iter()
                .any(|key| matches!(key, FeatureReadKey::Parameter(id) if affected.contains(id)))
        {
            return true;
        }
        let reads = match feature.definition() {
            PartFeatureDefinition::SketchPrism(definition) => definition.reads(snapshot).ok(),
            PartFeatureDefinition::SketchLoft(definition) => definition.reads(snapshot).ok(),
            PartFeatureDefinition::SketchRevolve(definition) => definition.reads(snapshot).ok(),
            PartFeatureDefinition::SketchCoil(definition) => definition.reads(snapshot).ok(),
            PartFeatureDefinition::SketchEmboss(definition) => definition.reads(snapshot).ok(),
            PartFeatureDefinition::SketchRib(definition) => definition.reads(snapshot).ok(),
            PartFeatureDefinition::SketchDecal(definition) => definition.reads(snapshot).ok(),
            PartFeatureDefinition::SketchSweep(definition) => definition.reads(snapshot).ok(),
            definition => Some(definition.reads()),
        };
        let Some(reads) = reads else {
            return true;
        };
        if reads.has_unattributed_reads()
            || reads
                .keys()
                .iter()
                .any(|key| matches!(key, FeatureReadKey::Parameter(id) if affected.contains(id)))
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_api::types::USER_PARAM;
    use oblikovati_model::feature::{
        AuthoredFeature, FeatureId, FeatureReadFootprint, FeatureReadKey,
        part::PartFeatureDefinition, work_geometry::DatumLength,
    };

    fn blank_snapshot() -> DocumentSnapshot {
        DocumentSnapshot {
            work_geometry: Default::default(),
            sketches: Default::default(),
            attributes: Default::default(),
            attachments: Default::default(),
            interests: Default::default(),
            resources: Default::default(),
            assets: Default::default(),
            model_states: None,
            ipart_factory: None,
            assembly: None,
            drawing: None,
            body_names: Default::default(),
            origin_visibility: Default::default(),
            export_objects: Default::default(),
            design_views: Default::default(),
            part_design_views: None,
            sketch_settings: None,
            parameters: oblikovati_model::parameter::ParameterCollection::new(Default::default()),
            properties: Default::default(),
        }
    }

    fn set_args(name: &str) -> ParameterSetArgs {
        ParameterSetArgs {
            name: name.into(),
            expression: "20 mm".into(),
            ..Default::default()
        }
    }

    #[test]
    fn parameter_set_replay_skips_unreferenced_and_keeps_direct_and_transitive_readers() {
        let mut snapshot = blank_snapshot();
        snapshot
            .parameters
            .insert_expression(1, "unused", USER_PARAM, "10 mm")
            .unwrap();
        snapshot
            .parameters
            .insert_expression(2, "driver", USER_PARAM, "5 mm")
            .unwrap();
        snapshot
            .parameters
            .insert_expression(3, "offset", USER_PARAM, "driver * 2")
            .unwrap();

        assert!(!parameter_set_requires_checkpoint_replay(
            &snapshot,
            &set_args("unused"),
        ));

        snapshot
            .work_geometry
            .append(AuthoredFeature::new(
                FeatureId(1),
                "Work Point1",
                PartFeatureDefinition::Point([
                    DatumLength::Parameter(3),
                    DatumLength::Constant(0.0),
                    DatumLength::Constant(0.0),
                ]),
                FeatureReadFootprint::new([FeatureReadKey::Parameter(3)], false),
            ))
            .unwrap();

        assert!(!parameter_set_requires_checkpoint_replay(
            &snapshot,
            &set_args("unused"),
        ));
        assert!(parameter_set_requires_checkpoint_replay(
            &snapshot,
            &set_args("offset"),
        ));
        assert!(parameter_set_requires_checkpoint_replay(
            &snapshot,
            &set_args("driver"),
        ));
    }
}
