// SPDX-License-Identifier: GPL-2.0-only
//! Colors on the faces that show the quality of a surface: zebra, curvature, and draft (#4308).

use super::DesktopRuntime;
use oblikovati_api::wire::{DiagnosticShadingArgs, METHOD_INSPECT_SET_DIAGNOSTIC_SHADING};
use oblikovati_viewport::{DiagnosticShaderMode, ViewportDiagnosticShader};
use oblikovati_workspace::DocumentFiles;

pub(super) const CURVATURE_COMB: &str = "Inspect.CurvatureComb";
const OFF: &str = "off";
/// (command, mode of the API)
const SHADING_COMMANDS: [(&str, &str); 5] = [
    ("Inspect.Zebra", "zebra"),
    ("Inspect.Isophotes", "isophotes"),
    ("Inspect.GaussianCurvature", "gaussianCurvature"),
    ("Inspect.MeanCurvature", "meanCurvature"),
    ("Inspect.DraftAngle", "draft"),
];
/// Dark zebra stripes from one side of a sphere to the other at one repeat.
const STRIPES_PER_REPEAT: f64 =
    oblikovati_foundation::DiagnosticShader::ZEBRA_HALF_STRIPES_PER_REPEAT;

pub(super) fn shading_mode(command: &str) -> Option<&'static str> {
    let entry = SHADING_COMMANDS.iter().find(|(name, _)| *name == command);
    entry.map(|(_, mode)| *mode)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The command of the mode that shows now turns the colors off.
    pub(super) fn toggle_surface_shading(&mut self, mode: &str) -> Result<(), String> {
        let shown = self.shading_args().map(|args| args.mode);
        let shown = shown.ok_or_else(|| format!("{mode} shading: expected an active part"))?;
        let next = if shown == mode { OFF } else { mode };
        if next != OFF {
            self.frame.last_analysis_mode = Some(next.into());
        }
        let args = DiagnosticShadingArgs {
            mode: next.into(),
            ..Default::default()
        };
        self.run_wire_change(METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, &args)?;
        self.sync_analysis_browser_row();
        self.status_message = format!("Surface shading: {next}");
        Ok(())
    }

    /// Toggle surface analysis visibility off/on while remembering the last shading mode.
    pub(super) fn toggle_analysis_visibility(&mut self) -> Result<(), String> {
        let shown = self
            .shading_args()
            .ok_or_else(|| "View.Analysis: expected an active part".to_owned())?
            .mode;
        let next = self.next_analysis_mode(shown);
        let args = DiagnosticShadingArgs {
            mode: next.clone(),
            ..Default::default()
        };
        self.run_wire_change(METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, &args)?;
        self.sync_analysis_browser_row();
        self.status_message = format!("Analysis display: {next}");
        Ok(())
    }

    /// Keep the Model Browser row for the active or remembered surface analysis in sync.
    pub(super) fn sync_analysis_browser_row(&mut self) {
        self.frame
            .browser_rows
            .retain(|row| row.kind != "Analysis");
        let active = self.surface_shader().is_some();
        let mode = self
            .shading_args()
            .map(|args| args.mode)
            .filter(|m| m != OFF)
            .or_else(|| self.frame.last_analysis_mode.clone());
        let Some(mode) = mode else {
            return;
        };
        let label = match mode.as_str() {
            "zebra" => "Zebra",
            "isophotes" => "Isophotes",
            "gaussianCurvature" => "Gaussian Curvature",
            "meanCurvature" => "Mean Curvature",
            "draft" => "Draft Angle",
            _ => "Analysis",
        };
        let state = if active { "On" } else { "Off" };
        let Ok(id) = oblikovati_foundation::FeatureId::new(u64::MAX - 101) else {
            return;
        };
        self.frame
            .browser_rows
            .push(oblikovati_gui::BrowserFeatureRow {
                id,
                name: format!("{label} ({state})"),
                kind: "Analysis",
                editable: false,
                suppressed: !active,
                healthy: true,
                health_summary: String::new(),
                extended_name: None,
            });
    }

    fn next_analysis_mode(&mut self, shown: String) -> String {
        if shown != OFF {
            self.frame.last_analysis_mode = Some(shown);
            return OFF.to_owned();
        }
        self.frame
            .last_analysis_mode
            .clone()
            .unwrap_or_else(|| "zebra".to_owned())
    }

    /// The combs of the selected sketch curves come and go with the same command (#4424).
    pub(super) fn toggle_curvature_combs(&mut self) -> Result<(), String> {
        let status = self.workspace.toggle_curvature_combs();
        self.status_message = status.map_err(|cause| cause.to_string())?;
        // The combs are not a part of the document, thus it has the same generation.
        self.show_accepted_scene()
    }

    fn shading_args(&self) -> Option<DiagnosticShadingArgs> {
        let part = self.workspace.active_document()?.as_part()?;
        Some(part.document().diagnostic_shading())
    }

    /// The colors for the faces of the active part; `None` shows the part as usual.
    pub(super) fn surface_shader(&self) -> Option<ViewportDiagnosticShader> {
        if let Some(shader) = self.shading_args().as_ref().and_then(shader_of) {
            return Some(shader);
        }
        let part = self.workspace.active_document()?.as_part()?;
        let sym = part.document().symmetry_state();
        (sym.enabled && sym.show_zebra)
            .then(|| ViewportDiagnosticShader::from_mode(DiagnosticShaderMode::Zebra))
    }
}

fn shader_of(args: &DiagnosticShadingArgs) -> Option<ViewportDiagnosticShader> {
    let mut shader =
        ViewportDiagnosticShader::from_mode(DiagnosticShaderMode::from_name(&args.mode)?);
    if args.stripe_count > 0 {
        shader.zebra.repeats = args.stripe_count as f64 / STRIPES_PER_REPEAT;
    }
    if let Some([x, y, z]) = args.pull_direction.as_deref() {
        shader.draft.pull_direction = [*x, *y, *z];
    }
    if args.draft_angle_deg > 0. {
        shader.draft.positive_threshold_deg = args.draft_angle_deg;
        shader.draft.negative_threshold_deg = -args.draft_angle_deg;
    }
    Some(shader)
}
