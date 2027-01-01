// SPDX-License-Identifier: GPL-2.0-only
//! Colors on the faces that show the quality of a surface: zebra, curvature, and draft (#4308).

use super::DesktopRuntime;
use oblikovati_api::wire::{
    DiagnosticShadingArgs, METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, ViewportLegendSpec,
};
use oblikovati_foundation::DiagnosticShader;
use oblikovati_gui::GuiViewportLegend;
use oblikovati_viewport::{DiagnosticShaderMode, ViewportDiagnosticShader};
use oblikovati_workspace::DocumentFiles;

pub(super) const CURVATURE_COMB: &str = "Inspect.CurvatureComb";
pub(super) const OFF: &str = "off";
/// The grey look without highlights. The API does not have this mode, thus the window keeps it.
pub(super) const CLAY: &str = "clay";
/// (command, mode of the API)
const SHADING_COMMANDS: [(&str, &str); 5] = [
    ("Inspect.Zebra", "zebra"),
    ("Inspect.Isophotes", "isophotes"),
    ("Inspect.GaussianCurvature", "gaussianCurvature"),
    ("Inspect.MeanCurvature", "meanCurvature"),
    ("Inspect.DraftAngle", "draft"),
];
/// Dark zebra stripes from one side of a sphere to the other at one repeat.
const STRIPES_PER_REPEAT: f64 = DiagnosticShader::ZEBRA_HALF_STRIPES_PER_REPEAT;
/// The bar of the legend has one color more.
const LEGEND_STEPS: u32 = 32;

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
        self.shade_surfaces(args)?;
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
        self.shade_surfaces(args)?;
        self.status_message = format!("Analysis display: {next}");
        Ok(())
    }

    /// Keep the Model Browser row for the active or remembered surface analysis in sync.
    pub(super) fn sync_analysis_browser_row(&mut self) {
        self.frame.browser_rows.retain(|row| row.kind != "Analysis");
        let active = self.surface_shader().is_some();
        let mode = self
            .shading_args()
            .map(|args| args.mode)
            .filter(|m| m != OFF)
            .or_else(|| self.frame.last_analysis_mode.clone());
        if let Some(row) = mode.and_then(|m| analysis_browser_row(&m, active)) {
            self.frame.browser_rows.push(row);
        }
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

    /// The legend of the colors that the faces of the active part have now.
    pub(super) fn shading_legend(&self) -> Option<GuiViewportLegend> {
        curvature_legend(&self.shading_args()?)
    }

    pub(super) fn shading_args(&self) -> Option<DiagnosticShadingArgs> {
        let document = self.workspace.active_document()?;
        let mut args = document.as_part()?.document().diagnostic_shading();
        // A mode that the API sets later has priority.
        if args.mode == OFF && self.frame.studio_tools.clay == Some(document.id()) {
            args.mode = CLAY.into();
        }
        Some(args)
    }

    /// Show the colors of `args` on all surfaces of the active part.
    pub(super) fn shade_surfaces(&mut self, mut args: DiagnosticShadingArgs) -> Result<(), String> {
        let is_clay = args.mode == CLAY;
        if is_clay {
            args.mode = OFF.into();
        }
        self.run_wire_change(METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, &args)?;
        let part = self.workspace.active_document_id();
        self.frame.studio_tools.clay = part.filter(|_| is_clay);
        self.sync_analysis_browser_row();
        Ok(())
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

fn analysis_label(mode: &str) -> &'static str {
    match mode {
        "zebra" => "Zebra",
        "isophotes" => "Isophotes",
        "gaussianCurvature" => "Gaussian Curvature",
        "meanCurvature" => "Mean Curvature",
        "draft" => "Draft Angle",
        CLAY => "Clay",
        _ => "Analysis",
    }
}

fn analysis_browser_row(mode: &str, active: bool) -> Option<oblikovati_gui::BrowserFeatureRow> {
    let id = oblikovati_foundation::FeatureId::new(u64::MAX - 101).ok()?;
    let state = if active { "On" } else { "Off" };
    Some(oblikovati_gui::BrowserFeatureRow {
        id,
        name: format!("{} ({state})", analysis_label(mode)),
        kind: "Analysis",
        editable: false,
        suppressed: !active,
        healthy: true,
        health_summary: String::new(),
        extended_name: None,
    })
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
    shader.curvature.value_range = value_range(args);
    Some(shader)
}

fn curvature_color(at: f64, is_gaussian: bool, shader: &ViewportDiagnosticShader) -> [f32; 4] {
    let color = DiagnosticShader::eval_curvature_color_rgba(at, is_gaussian, &shader.curvature);
    drawn_color(color)
}

/// The view takes the colors of a map as linear light, and a legend takes sRGB channels. Without
/// this conversion the same value has two colors.
fn drawn_color([red, green, blue, alpha]: [f32; 4]) -> [f32; 4] {
    let encoded = |light: f32| {
        if light <= 0.003_130_8 {
            return 12.92 * light;
        }
        1.055 * light.powf(1.0 / 2.4) - 0.055
    };
    [encoded(red), encoded(green), encoded(blue), alpha]
}

fn value_range(args: &DiagnosticShadingArgs) -> Option<[f64; 2]> {
    Some([**args.min_value.as_ref()?, **args.max_value.as_ref()?])
}

/// The curvature of each color of a map with a chosen range. A map without a range has no legend,
/// because its colors have no limits.
fn curvature_legend(args: &DiagnosticShadingArgs) -> Option<GuiViewportLegend> {
    let [min, max] = value_range(args)?;
    let shader = shader_of(args)?;
    let is_gaussian = shader.mode == DiagnosticShaderMode::GaussianCurvature;
    let color = |step: u32| {
        let at = min + (max - min) * f64::from(step) / f64::from(LEGEND_STEPS);
        curvature_color(at, is_gaussian, &shader)
    };
    let spec = ViewportLegendSpec {
        id: "host.curvature".into(),
        title: analysis_label(&args.mode).into(),
        unit: if is_gaussian { "1/cm^2" } else { "1/cm" }.into(),
        min,
        max,
        ..Default::default()
    };
    let colors = (0..=LEGEND_STEPS).map(color).collect();
    Some(GuiViewportLegend::with_numbers(spec, colors))
}
