// SPDX-License-Identifier: GPL-2.0-only
//! Transient B-Rep (`brep.*`) wire dispatch backed by `TransientBrepRegistry` (#4217).
use crate::{
    PartTopologyAccess, PartUpdateAccess,
    body_queries::{
        geometry::{METHOD_BREP_TO_DEFINITION, handle_brep_to_definition},
        with_active_body,
    },
    decode, encode,
};
use oblikovati_api::{Error, json::EmptyObject, wire::*};
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Transient B-Rep methods wired through `FileHost`.
pub const BREP_METHODS: [&str; 16] = [
    METHOD_BREP_LIST,
    METHOD_BREP_CREATE_PRIMITIVE,
    METHOD_BREP_CREATE_FROM_DEFINITION,
    METHOD_BREP_TO_DEFINITION,
    METHOD_BREP_DESCRIBE,
    METHOD_BREP_COPY,
    METHOD_BREP_TRANSFORM,
    METHOD_BREP_BOOLEAN,
    METHOD_BREP_DELETE,
    METHOD_BREP_DELETE_FACES,
    METHOD_BREP_SECTION_WITH_PLANE,
    METHOD_BREP_SILHOUETTE,
    METHOD_BREP_OFFSET_FACES,
    METHOD_BREP_RULED_SURFACE,
    METHOD_BREP_IMPRINT,
    METHOD_BREP_IDENTICAL_BODIES,
];

/// Either an owned default transient B-Rep registry or a caller-injected shared one.
pub(crate) enum TransientBrepStore<'a> {
    Owned(TransientBrepRegistry),
    Borrowed(&'a mut TransientBrepRegistry),
}

impl Default for TransientBrepStore<'_> {
    fn default() -> Self {
        Self::Owned(TransientBrepRegistry::new())
    }
}

impl TransientBrepStore<'_> {
    pub(crate) fn as_ref(&self) -> &TransientBrepRegistry {
        match self {
            Self::Owned(reg) => reg,
            Self::Borrowed(reg) => reg,
        }
    }

    pub(crate) fn as_mut(&mut self) -> &mut TransientBrepRegistry {
        match self {
            Self::Owned(reg) => reg,
            Self::Borrowed(reg) => reg,
        }
    }
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    store: &mut TransientBrepStore<'_>,
    method: &str,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_BREP_LIST => {
            if !encoded.is_empty() {
                let _: EmptyObject = decode(method, encoded)?;
            }
            let handles = store.as_ref().list_handles();
            encode(&BrepListResult {
                handles: (!handles.is_empty()).then_some(handles),
            })
        }
        METHOD_BREP_CREATE_PRIMITIVE => {
            let args: CreatePrimitiveArgs = decode(method, encoded)?;
            let reply = store.as_mut().create_primitive(&args).map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_CREATE_FROM_DEFINITION => {
            let model_def =
                if let Ok(args) = decode::<BrepCreateFromDefinitionArgs>(method, encoded) {
                    crate::body_queries::brep_wire::brep_body_from_wire(&args.definition)
                } else {
                    #[derive(Default, serde::Deserialize)]
                    struct WireCreateFromDefinitionArgs {
                        definition: oblikovati_model::feature::non_parametric_base::BrepBodyModel,
                    }
                    let args: WireCreateFromDefinitionArgs = decode(method, encoded)?;
                    args.definition
                };
            let reply = store
                .as_mut()
                .create_from_model_definition(&model_def)
                .map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_TO_DEFINITION => {
            handle_brep_to_definition(files, part_update, part_topology, encoded)
        }
        METHOD_BREP_DESCRIBE => {
            let args: BrepHandleArgs = decode(method, encoded)?;
            let reply = store.as_ref().describe(args.handle).map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_COPY => {
            let args: BrepCopyArgs = decode(method, encoded)?;
            let reply = match parse_body_ref(&args.source)? {
                BrepSource::Handle(handle) => store.as_mut().copy_handle(handle).map_err(Error)?,
                BrepSource::BodyIndex(index) => with_active_body(
                    files,
                    part_update,
                    part_topology,
                    index,
                    |_, _, body, history, guid| {
                        store.as_mut().copy_named_solid(body, history, guid)
                    },
                )?,
            };
            encode(&reply)
        }
        METHOD_BREP_TRANSFORM => {
            let args: BrepTransformArgs = decode(method, encoded)?;
            let matrix = args.matrix.unwrap_or_default();
            let reply = store
                .as_mut()
                .transform(args.handle, &matrix)
                .map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_BOOLEAN => {
            let args: BrepBooleanArgs = decode(method, encoded)?;
            let reply = match parse_body_ref(&args.tool)? {
                BrepSource::Handle(tool_handle) => store
                    .as_mut()
                    .boolean_with_handle(args.blank_handle, tool_handle, &args.operation)
                    .map_err(Error)?,
                BrepSource::BodyIndex(index) => with_active_body(
                    files,
                    part_update,
                    part_topology,
                    index,
                    |_, _, body, history, guid| {
                        store.as_mut().boolean_with_named_solid(
                            args.blank_handle,
                            body,
                            history,
                            guid,
                            &args.operation,
                        )
                    },
                )?,
            };
            encode(&reply)
        }
        METHOD_BREP_DELETE => {
            let args: BrepHandleArgs = decode(method, encoded)?;
            store.as_mut().delete(args.handle).map_err(Error)?;
            encode(&OKResult { ok: true })
        }
        METHOD_BREP_DELETE_FACES => {
            let args: BrepDeleteFacesArgs = decode(method, encoded)?;
            let keys = args.face_keys.unwrap_or_default();
            let reply = store
                .as_mut()
                .delete_faces(args.handle, &keys, args.keep_instead)
                .map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_SECTION_WITH_PLANE => {
            let args: BrepSectionArgs = decode(method, encoded)?;
            let handle =
                resolve_source_handle(files, part_update, part_topology, store, &args.source)?;
            let reply = store
                .as_mut()
                .section_with_plane(
                    handle,
                    args.plane_origin.as_deref(),
                    args.plane_normal.as_deref(),
                )
                .map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_SILHOUETTE => {
            let args: BrepSilhouetteArgs = decode(method, encoded)?;
            let handle =
                resolve_source_handle(files, part_update, part_topology, store, &args.source)?;
            let reply = store
                .as_mut()
                .silhouette(
                    handle,
                    &args.face_key,
                    args.view_direction.as_deref(),
                    args.include_boundary,
                )
                .map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_OFFSET_FACES => {
            let args: BrepOffsetFacesArgs = decode(method, encoded)?;
            let handle =
                resolve_source_handle(files, part_update, part_topology, store, &args.source)?;
            let keys = args.face_keys.unwrap_or_default();
            let reply = store
                .as_mut()
                .offset_faces(handle, &keys, args.distance, args.reverse)
                .map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_RULED_SURFACE => {
            let args: BrepRuledSurfaceArgs = decode(method, encoded)?;
            let h1 = resolve_source_handle(
                files,
                part_update,
                part_topology,
                store,
                &args.section_one.body,
            )?;
            let h2 = resolve_source_handle(
                files,
                part_update,
                part_topology,
                store,
                &args.section_two.body,
            )?;
            let reply = store
                .as_mut()
                .ruled_surface(
                    h1,
                    args.section_one.wire_index,
                    h2,
                    args.section_two.wire_index,
                )
                .map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_IMPRINT => {
            let args: BrepImprintArgs = decode(method, encoded)?;
            let h1 =
                resolve_source_handle(files, part_update, part_topology, store, &args.body_one)?;
            let h2 =
                resolve_source_handle(files, part_update, part_topology, store, &args.body_two)?;
            let reply = store.as_mut().imprint(h1, h2).map_err(Error)?;
            encode(&reply)
        }
        METHOD_BREP_IDENTICAL_BODIES => {
            let args: BrepIdenticalBodiesArgs = decode(method, encoded)?;
            let sources = args.sources.unwrap_or_default();
            let mut handles = Vec::with_capacity(sources.len());
            for src in &sources {
                handles.push(resolve_source_handle(
                    files,
                    part_update,
                    part_topology,
                    store,
                    src,
                )?);
            }
            let match_reflection = args.match_reflection.as_deref().copied().unwrap_or(true);
            let reply = store
                .as_ref()
                .identical_bodies(
                    &handles,
                    args.tolerance,
                    args.match_topology,
                    match_reflection,
                )
                .map_err(Error)?;
            encode(&reply)
        }
        _ => Err(Error(format!(
            "brep method {method:?}: expected {BREP_METHODS:?}"
        ))),
    }
}

fn resolve_source_handle<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    store: &mut TransientBrepStore<'_>,
    reference: &BrepBodyRef,
) -> Result<i64, Error> {
    match parse_body_ref(reference)? {
        BrepSource::Handle(handle) => {
            // Verify handle exists before proceeding.
            let _ = store.as_ref().describe(handle).map_err(Error)?;
            Ok(handle)
        }
        BrepSource::BodyIndex(index) => {
            let adopted = with_active_body(
                files,
                part_update,
                part_topology,
                index,
                |_, _, body, history, guid| store.as_mut().copy_named_solid(body, history, guid),
            )?;
            Ok(adopted.handle)
        }
    }
}

enum BrepSource {
    Handle(i64),
    BodyIndex(i64),
}

fn parse_body_ref(reference: &BrepBodyRef) -> Result<BrepSource, Error> {
    if reference.handle > 0 && reference.body_index.is_some() {
        return Err(Error(
            "a body ref must set handle OR bodyIndex, got both".into(),
        ));
    }
    if reference.handle > 0 {
        return Ok(BrepSource::Handle(reference.handle));
    }
    if let Some(index) = reference.body_index.as_deref() {
        return Ok(BrepSource::BodyIndex(*index));
    }
    Err(Error("a body ref must set handle or bodyIndex".into()))
}
