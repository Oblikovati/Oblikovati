// SPDX-License-Identifier: GPL-2.0-only
//! String-keyed Tier 4 Parallel Environments and host-clamped `WorkspaceLayoutSpec` state (#4261).

use oblikovati_api::{
    Error,
    types::{BASE_ENVIRONMENT, RibbonKey},
    wire::{EnvironmentInfo, EnvironmentSpec, WorkspaceLayoutSpec},
};

/// Default logical viewport width used for clamping headless workspace dock budgets.
const DEFAULT_FRAME_WIDTH_PX: i64 = 1280;
/// Default logical viewport height used for clamping headless workspace dock budgets.
const DEFAULT_FRAME_HEIGHT_PX: i64 = 720;
/// Cap inline SVG icon payloads (16 KiB, matching `ui_commands::MAX_INLINE_ICON_SVG_BYTES`).
const MAX_INLINE_ICON_SVG_BYTES: usize = 16 * 1024;

/// State for string-keyed Parallel Environments and active workspace dock layout.
pub(crate) struct ParallelEnvsState {
    environments: Vec<EnvironmentSpec>,
    active_id: Option<String>,
    workspace_layout: WorkspaceLayoutSpec,
    saved_layout_before_env: Option<WorkspaceLayoutSpec>,
    frame_width_px: i64,
    frame_height_px: i64,
}

impl Default for ParallelEnvsState {
    fn default() -> Self {
        Self {
            environments: Vec::new(),
            active_id: None,
            workspace_layout: WorkspaceLayoutSpec::default(),
            saved_layout_before_env: None,
            frame_width_px: DEFAULT_FRAME_WIDTH_PX,
            frame_height_px: DEFAULT_FRAME_HEIGHT_PX,
        }
    }
}

impl ParallelEnvsState {
    pub(crate) fn is_parallel_active(&self) -> bool {
        self.active_id.is_some()
    }

    pub(crate) fn clear_active_parallel(&mut self) {
        if self.active_id.take().is_some()
            && let Some(prior) = self.saved_layout_before_env.take()
        {
            self.workspace_layout = prior;
        }
    }

    pub(crate) fn register(
        &mut self,
        spec: EnvironmentSpec,
        is_valid_ribbon: impl Fn(&RibbonKey) -> bool,
    ) -> Result<(), Error> {
        if spec.id.trim().is_empty() || spec.display_name.trim().is_empty() {
            return Err(Error(
                "ui.registerParallelEnvironment: id and displayName are required".into(),
            ));
        }
        if spec.icon_svg.len() > MAX_INLINE_ICON_SVG_BYTES {
            return Err(Error(format!(
                "ui.registerParallelEnvironment: iconSvg is {} bytes, over the {MAX_INLINE_ICON_SVG_BYTES}-byte limit",
                spec.icon_svg.len()
            )));
        }
        if spec.icon_small_svg.len() > MAX_INLINE_ICON_SVG_BYTES {
            return Err(Error(format!(
                "ui.registerParallelEnvironment: iconSmallSvg is {} bytes, over the {MAX_INLINE_ICON_SVG_BYTES}-byte limit",
                spec.icon_small_svg.len()
            )));
        }
        if let Some(ribbons) = &spec.ribbons {
            for key in ribbons {
                if !is_valid_ribbon(key) {
                    return Err(Error(format!(
                        "ui.registerParallelEnvironment: unknown ribbon {:?}",
                        key.0
                    )));
                }
            }
        }
        if let Some(existing) = self.environments.iter_mut().find(|env| env.id == spec.id) {
            *existing = spec;
        } else {
            self.environments.push(spec);
        }
        Ok(())
    }

    pub(crate) fn activate(&mut self, id: &str) -> Result<(), Error> {
        let trimmed = id.trim();
        if trimmed.is_empty() {
            self.exit();
            return Ok(());
        }
        let spec = self
            .environments
            .iter()
            .find(|env| env.id == trimmed)
            .cloned()
            .ok_or_else(|| {
                Error(format!(
                    "ui.activateParallelEnvironment: unknown parallel environment {:?}",
                    id
                ))
            })?;
        if self.active_id.is_none() {
            self.saved_layout_before_env = Some(self.workspace_layout.clone());
        }
        self.active_id = Some(spec.id.clone());
        if let Some(layout) = spec.layout {
            let mut next =
                clamp_workspace_layout(&layout, self.frame_width_px, self.frame_height_px);
            if next.environment_id.is_empty() {
                next.environment_id = spec.id;
            }
            self.workspace_layout = next;
        } else {
            self.workspace_layout.environment_id = spec.id;
        }
        Ok(())
    }

    pub(crate) fn exit(&mut self) {
        self.clear_active_parallel();
    }

    pub(crate) fn set_workspace_layout(&mut self, layout: &WorkspaceLayoutSpec) {
        self.workspace_layout =
            clamp_workspace_layout(layout, self.frame_width_px, self.frame_height_px);
    }

    pub(crate) fn workspace_layout(&self) -> WorkspaceLayoutSpec {
        self.workspace_layout.clone()
    }

    pub(crate) fn environment_infos(&self) -> Vec<EnvironmentInfo> {
        self.environments
            .iter()
            .map(|spec| EnvironmentInfo {
                environment: BASE_ENVIRONMENT,
                id: spec.id.clone(),
                name: spec.display_name.clone(),
                exit_label: spec.exit_label.clone(),
                icon_svg: spec.icon_svg.clone(),
                ribbons: spec.ribbons.clone(),
                active: self.active_id.as_deref() == Some(spec.id.as_str()),
            })
            .collect()
    }
}

/// Clamp `WorkspaceLayoutSpec` to host viewport safety bounds:
/// side docks never exceed 45% of window width, combined side docks keep at least 30%
/// viewport width, bottom dock never exceeds 35% of workspace height, and viewport split
/// ratio stays within `[0.2, 0.8]`.
pub fn clamp_workspace_layout(
    layout: &WorkspaceLayoutSpec,
    frame_width_px: i64,
    frame_height_px: i64,
) -> WorkspaceLayoutSpec {
    let mut clamped = layout.clone();
    let max_side = (frame_width_px * 45) / 100;
    let max_combined_side = (frame_width_px * 70) / 100;
    let max_bottom = (frame_height_px * 35) / 100;

    if clamped.left_width_px > 0 {
        clamped.left_width_px = clamped.left_width_px.clamp(160, max_side.max(160));
    }
    if clamped.right_width_px > 0 {
        clamped.right_width_px = clamped.right_width_px.clamp(200, max_side.max(200));
    }
    if clamped.left_width_px > 0
        && clamped.right_width_px > 0
        && clamped.left_width_px + clamped.right_width_px > max_combined_side
        && max_combined_side > 0
    {
        let total = clamped.left_width_px + clamped.right_width_px;
        clamped.left_width_px = (clamped.left_width_px * max_combined_side) / total;
        clamped.right_width_px = max_combined_side - clamped.left_width_px;
    }
    if clamped.bottom_height_px > 0 {
        clamped.bottom_height_px = clamped.bottom_height_px.clamp(100, max_bottom.max(100));
    }
    if clamped.viewport_split_ratio != 0.0 {
        clamped.viewport_split_ratio = clamped.viewport_split_ratio.clamp(0.2, 0.8);
    }
    clamped
}
