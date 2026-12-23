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
        let args = DiagnosticShadingArgs {
            mode: next.into(),
            ..Default::default()
        };
        self.run_wire_change(METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, &args)?;
        self.status_message = format!("Surface shading: {next}");
        Ok(())
    }

    /// The combs of the selected sketch curves come and go with the same command (#4424).
    pub(super) fn toggle_curvature_combs(&mut self) -> Result<(), String> {
        let status = self.workspace.toggle_curvature_combs();
        self.status_message = status.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        Ok(())
    }

    fn shading_args(&self) -> Option<DiagnosticShadingArgs> {
        let part = self.workspace.active_document()?.as_part()?;
        Some(part.document().diagnostic_shading())
    }

    /// The colors for the faces of the active part; `None` shows the part as usual.
    pub(super) fn surface_shader(&self) -> Option<ViewportDiagnosticShader> {
        self.shading_args().as_ref().and_then(shader_of)
    }

    /// The window cannot show each request of the API; the user must know what is missing.
    pub(super) fn note_shading_limits(&mut self) {
        let args = self.shading_args().filter(|args| args.mode != OFF);
        if args == self.frame.shading {
            return;
        }
        if let Some(limit) = args.as_ref().and_then(shading_limit) {
            self.status_message = limit;
        }
        self.frame.shading = args;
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

fn shading_limit(args: &DiagnosticShadingArgs) -> Option<String> {
    let mode = &args.mode;
    if shader_of(args).is_none() {
        return Some(format!("{mode} shading is not available in this version"));
    }
    let chosen = |keys: &Option<Vec<String>>| keys.as_ref().is_some_and(|keys| !keys.is_empty());
    let ignored = [
        ("bodyKeys", chosen(&args.body_keys)),
        ("faceKeys", chosen(&args.face_keys)),
        ("stripeDirection", args.stripe_direction.is_some()),
        ("minValue", args.min_value.is_some()),
        ("maxValue", args.max_value.is_some()),
    ];
    let names: Vec<_> = ignored.iter().filter(|(_, set)| *set).collect();
    let names: Vec<_> = names.iter().map(|(name, _)| *name).collect();
    let text = names.join(", ");
    (!names.is_empty()).then(|| format!("{mode} shading: this version does not use {text}"))
}
