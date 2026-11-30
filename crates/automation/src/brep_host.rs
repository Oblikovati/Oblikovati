// SPDX-License-Identifier: GPL-2.0-only
//! Transient B-Rep (`brep.*`) wire dispatch backed by `TransientBrepRegistry` (#4217).
use crate::{PartTopologyAccess, PartUpdateAccess, body_queries::with_active_body, decode, encode};
use oblikovati_api::{Error, json::EmptyObject, wire::*};
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Transient B-Rep methods wired through `FileHost`.
pub const BREP_METHODS: [&str; 7] = [
    METHOD_BREP_LIST,
    METHOD_BREP_CREATE_PRIMITIVE,
    METHOD_BREP_DESCRIBE,
    METHOD_BREP_COPY,
    METHOD_BREP_TRANSFORM,
    METHOD_BREP_BOOLEAN,
    METHOD_BREP_DELETE,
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
    fn as_ref(&self) -> &TransientBrepRegistry {
        match self {
            Self::Owned(reg) => reg,
            Self::Borrowed(reg) => reg,
        }
    }

    fn as_mut(&mut self) -> &mut TransientBrepRegistry {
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
                    |_, body, history, guid| store.as_mut().copy_named_solid(body, history, guid),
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
                    |_, body, history, guid| {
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
        _ => Err(Error(format!(
            "brep method {method:?}: expected {BREP_METHODS:?}"
        ))),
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
