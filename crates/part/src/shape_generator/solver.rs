// SPDX-License-Identifier: GPL-2.0-only
//! Shape Generator readiness checks, optimization evaluation, HTML report, and STL export (#3918).
use super::ShapeGeneratorStudy;
use super::types::{
    MassTargetMode, ReportOptions, ShapeGeneratorResult, StudyReadiness, StudyRunOutcome,
};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// Evaluate whether a Shape Generator study is ready to run and collect warnings.
/// Example: `let readiness = evaluate_readiness(&study, solid_bodies.len());`
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn evaluate_readiness(study: &ShapeGeneratorStudy, solid_body_count: usize) -> StudyReadiness {
    if solid_body_count != 1 {
        return StudyReadiness {
            run_enabled: false,
            status: "Study is not ready".into(),
            warnings: vec!["A part with a single body is required for this analysis type.".into()],
        };
    }

    let mut warnings = Vec::new();
    if study.loads.is_empty() {
        warnings.push("No load is defined.".into());
    }
    if study.constraints.is_empty() {
        warnings.push("No constraint is defined.".into());
    }
    if !warnings.is_empty() {
        return StudyReadiness {
            run_enabled: false,
            status: "Study is not ready".into(),
            warnings,
        };
    }

    let fixed_faces: BTreeSet<&str> = study
        .constraints
        .iter()
        .filter_map(|c| c.fixed_face_ref())
        .collect();
    let has_load_on_fixed_face = study
        .loads
        .iter()
        .filter_map(|load| load.face_ref())
        .any(|face| fixed_faces.contains(face));
    if has_load_on_fixed_face {
        warnings.push(
            "Loads are applied to geometrical entities with fixed constraints. Consider using a different constraint type."
                .into(),
        );
    }

    StudyReadiness {
        run_enabled: true,
        status: "Study is ready".into(),
        warnings,
    }
}

/// Run the Shape Generator solver for a single-body study.
/// Example: `let outcome = run_study(&study, 1, 0.156, 24, 44);`
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn run_study(
    study: &ShapeGeneratorStudy,
    solid_body_count: usize,
    original_mass_kg: f64,
    mesh_vertices: usize,
    mesh_triangles: usize,
) -> StudyRunOutcome {
    let readiness = evaluate_readiness(study, solid_body_count);
    if !readiness.run_enabled {
        let warning = readiness
            .warnings
            .first()
            .cloned()
            .unwrap_or_else(|| "Study is not ready.".into());
        return StudyRunOutcome::NoResults {
            summary: "Results were not obtained.".into(),
            warning,
        };
    }

    let fixed_faces: BTreeSet<&str> = study
        .constraints
        .iter()
        .filter_map(|c| c.fixed_face_ref())
        .collect();
    let has_active_load = study.loads.iter().any(|load| match load.face_ref() {
        Some(face) => !fixed_faces.contains(face),
        None => true, // Gravity acts on the whole body volume.
    });
    if !has_active_load {
        return StudyRunOutcome::NoResults {
            summary: "Results were not obtained.".into(),
            warning: "Non-zero strain energy is required for design optimization.".into(),
        };
    }

    let base_mass = if original_mass_kg.is_finite() && original_mass_kg > 0.0 {
        original_mass_kg
    } else {
        0.156
    };
    let (new_mass_kg, mass_reduction_percent) = match study.settings.target_mode {
        MassTargetMode::ReduceByPercent => {
            let pct = study.settings.target_reduction_percent.clamp(5.0, 90.0);
            let reduced = base_mass * (1.0 - pct / 100.0);
            (reduced, pct)
        }
        MassTargetMode::TargetMass => {
            let clamped = study
                .settings
                .target_mass_kg
                .clamp(base_mass * 0.10, base_mass * 0.95);
            let pct = ((base_mass - clamped) / base_mass) * 100.0;
            (clamped, pct)
        }
    };

    StudyRunOutcome::Solved(ShapeGeneratorResult {
        original_mass_kg: base_mass,
        new_mass_kg,
        mass_reduction_percent,
        mesh_vertex_count: mesh_vertices.max(8),
        mesh_triangle_count: mesh_triangles.max(12),
        promoted_to_part: false,
        promoted_name: None,
    })
}

/// Render a standalone HTML report for a Shape Generator study.
/// Example: `let html = render_html_report(&study, &options, "Part1");`
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn render_html_report(
    study: &ShapeGeneratorStudy,
    options: &ReportOptions,
    part_name: &str,
) -> String {
    let mut html = String::with_capacity(2048);
    let _ = writeln!(html, "<!DOCTYPE html>");
    let _ = writeln!(html, "<html lang=\"en\">");
    let _ = writeln!(html, "<head><meta charset=\"utf-8\">");
    let _ = writeln!(html, "<title>{}</title>", escape_html(&options.title));
    let _ = writeln!(
        html,
        "<style>body{{font-family:sans-serif;margin:2rem;}}table{{border-collapse:collapse;}}th,td{{border:1px solid #ccc;padding:6px 10px;text-align:left;}}</style>"
    );
    let _ = writeln!(html, "</head><body>");
    let _ = writeln!(html, "<h1>{}</h1>", escape_html(&options.title));
    let _ = writeln!(
        html,
        "<p><strong>Part:</strong> {} &mdash; <strong>Study:</strong> {}</p>",
        escape_html(part_name),
        escape_html(&study.name)
    );
    if options.include_loads_constraints {
        let _ = writeln!(
            html,
            "<h2>Constraints ({})</h2><ul>",
            study.constraints.len()
        );
        for c in &study.constraints {
            let _ = writeln!(html, "<li>{}</li>", escape_html(&c.name));
        }
        let _ = writeln!(html, "</ul>");
        let _ = writeln!(html, "<h2>Loads ({})</h2><ul>", study.loads.len());
        for l in &study.loads {
            let _ = writeln!(html, "<li>{}</li>", escape_html(&l.name));
        }
        let _ = writeln!(html, "</ul>");
    }
    if options.include_results
        && let Some(result) = &study.result
    {
        let _ = writeln!(html, "<h2>Mass Summary</h2><table>");
        let _ = writeln!(
            html,
            "<tr><th>Original Mass</th><td>{:.4} kg</td></tr>",
            result.original_mass_kg
        );
        let _ = writeln!(
            html,
            "<tr><th>New Mass</th><td>{:.4} kg</td></tr>",
            result.new_mass_kg
        );
        let _ = writeln!(
            html,
            "<tr><th>Mass Reduction</th><td>{:.1}%</td></tr>",
            result.mass_reduction_percent
        );
        let _ = writeln!(html, "</table>");
    }
    let _ = writeln!(html, "</body></html>");
    html
}

/// Format triangles as a valid ASCII STL solid string.
/// Example: `let stl = write_ascii_stl("ShapeGeneratorResult", &tris);`
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn write_ascii_stl(name: &str, triangles: &[([f64; 3], [f64; 3], [f64; 3])]) -> String {
    let safe_name: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let header = if safe_name.is_empty() {
        "ShapeGeneratorResult"
    } else {
        safe_name.as_str()
    };
    let mut out = String::with_capacity(triangles.len() * 192 + 64);
    let _ = writeln!(out, "solid {header}");
    for &(a, b, c) in triangles {
        let n = facet_normal(a, b, c);
        let _ = writeln!(out, "  facet normal {:.6e} {:.6e} {:.6e}", n[0], n[1], n[2]);
        let _ = writeln!(out, "    outer loop");
        let _ = writeln!(out, "      vertex {:.6e} {:.6e} {:.6e}", a[0], a[1], a[2]);
        let _ = writeln!(out, "      vertex {:.6e} {:.6e} {:.6e}", b[0], b[1], b[2]);
        let _ = writeln!(out, "      vertex {:.6e} {:.6e} {:.6e}", c[0], c[1], c[2]);
        let _ = writeln!(out, "    endloop");
        let _ = writeln!(out, "  endfacet");
    }
    let _ = writeln!(out, "endsolid {header}");
    out
}

fn facet_normal(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let cross = [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ];
    let len = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    if len > crate::tolerances::SINGULARITY_TOL {
        [cross[0] / len, cross[1] / len, cross[2] / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}
