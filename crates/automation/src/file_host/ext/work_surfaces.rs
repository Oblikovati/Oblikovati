// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `workSurfaces.list`, `workSurfaces.get`, `workSurfaces.rename`,
//! and `workSurfaces.setVisible`.
use super::*;

pub(super) fn list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    topology: &mut Option<&mut dyn crate::PartTopologyAccess<O, W, F>>,
    visibility: &BTreeMap<(u64, String), bool>,
) -> Result<Vec<u8>, Error> {
    let document = crate::part_owner::active_part(files)?;
    let surfaces = collect_surfaces(files, topology, document, visibility)?;
    encode(&ListWorkSurfacesResult {
        surfaces: Some(surfaces),
    })
}

pub(super) fn get<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    topology: &mut Option<&mut dyn crate::PartTopologyAccess<O, W, F>>,
    visibility: &BTreeMap<(u64, String), bool>,
    request: WorkSurfaceRefArgs,
) -> Result<Vec<u8>, Error> {
    let document = crate::part_owner::active_part(files)?;
    let surfaces = collect_surfaces(files, topology, document, visibility)?;
    let surface = surface_at(&surfaces, request.index)?;
    encode(&WorkSurfaceDetailResult { surface })
}

pub(super) fn set_visible<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    topology: &mut Option<&mut dyn crate::PartTopologyAccess<O, W, F>>,
    visibility: &mut BTreeMap<(u64, String), bool>,
    request: SetWorkSurfaceVisibleArgs,
) -> Result<Vec<u8>, Error> {
    let document = crate::part_owner::active_part(files)?;
    let surfaces = collect_surfaces(files, topology, document, visibility)?;
    let mut surface = surface_at(&surfaces, request.index)?;
    visibility.insert((document, surface.ref_.clone()), request.visible);
    surface.visible = request.visible;
    encode(&WorkSurfaceDetailResult { surface })
}

pub(super) fn rename<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    topology: &mut Option<&mut dyn crate::PartTopologyAccess<O, W, F>>,
    visibility: &BTreeMap<(u64, String), bool>,
    request: RenameWorkSurfaceArgs,
) -> Result<Vec<u8>, Error> {
    let document = crate::part_owner::active_part(files)?;
    let surfaces = collect_surfaces(files, topology, document, visibility)?;
    let mut surface = surface_at(&surfaces, request.index)?;
    let trimmed = request.name.trim();
    if trimmed.is_empty() {
        return Err(Error("workSurfaces.rename: name must not be empty".into()));
    }
    if surfaces
        .iter()
        .any(|s| s.index != request.index && s.name == trimmed)
    {
        return Err(Error(format!(
            "workSurfaces.rename: name {trimmed:?} is already used by another surface"
        )));
    }
    let key = surface.ref_.clone();
    files
        .commands(document)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Rename Work Surface", |snapshot, _| {
            snapshot.body_names.insert(key, trimmed.into());
            Ok::<(), String>(())
        })
        .map_err(|cause| Error(cause.to_string()))?;
    surface.name = trimmed.into();
    encode(&WorkSurfaceDetailResult { surface })
}

fn collect_surfaces<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    topology: &mut Option<&mut dyn crate::PartTopologyAccess<O, W, F>>,
    document: u64,
    visibility: &BTreeMap<(u64, String), bool>,
) -> Result<Vec<WorkSurfaceInfo>, Error> {
    let bodies = match topology.as_deref_mut() {
        Some(owner) => owner.list_bodies(files, document).map_err(Error)?,
        None => Vec::new(),
    };
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let mut out = Vec::new();
    for body in bodies.into_iter().filter(|b| !b.solid) {
        let index = out.len() as i64;
        let ref_ = format!("surface/{index}");
        let name = snapshot.body_names.get(&ref_).cloned().unwrap_or_else(|| {
            if body.name.is_empty() {
                format!("Srf{}", index + 1)
            } else {
                body.name.clone()
            }
        });
        let visible = visibility
            .get(&(document, ref_.clone()))
            .copied()
            .unwrap_or(body.visible);
        out.push(WorkSurfaceInfo {
            index,
            name,
            ref_,
            visible,
            translucent: true,
            bodies: 1,
            source: String::new(),
        });
    }
    Ok(out)
}

fn surface_at(surfaces: &[WorkSurfaceInfo], index: i64) -> Result<WorkSurfaceInfo, Error> {
    usize::try_from(index)
        .ok()
        .and_then(|i| surfaces.get(i))
        .cloned()
        .ok_or_else(|| {
            Error(format!(
                "workSurfaces: no surface at index {index} (have {})",
                surfaces.len()
            ))
        })
}
