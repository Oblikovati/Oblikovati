// SPDX-License-Identifier: GPL-2.0-only
//! Pure assembly Mirror Components rules: transforms, file-name tokens, and occurrence naming.
use oblikovati_api::types::Matrix;

/// Default file-name rule applied to newly created mirrored components and assemblies.
pub const DEFAULT_MIRROR_FILE_NAME_RULE: &str = "<Source File Name>_MIR";

/// Origin mirror plane options supported by Assembly Mirror Components.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssemblyMirrorPlane {
    Yz,
    Xz,
    Xy,
}

impl AssemblyMirrorPlane {
    /// Human-readable plane label matching the model browser Origin branch.
    /// Example: `assert_eq!(AssemblyMirrorPlane::Yz.label(), "YZ Plane")`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Yz => "YZ Plane",
            Self::Xz => "XZ Plane",
            Self::Xy => "XY Plane",
        }
    }

    /// Zero-based row index inside `ORIGIN_ROWS` (`YZ`, `XZ`, `XY`).
    /// Example: `assert_eq!(AssemblyMirrorPlane::Yz.origin_row_index(), 0)`.
    pub fn origin_row_index(self) -> usize {
        match self {
            Self::Yz => 0,
            Self::Xz => 1,
            Self::Xy => 2,
        }
    }

    /// Diagonal signs `[sx, sy, sz]` of the reflection across this origin plane.
    /// Example: `assert_eq!(AssemblyMirrorPlane::Yz.reflection_signs(), [-1.0, 1.0, 1.0])`.
    pub fn reflection_signs(self) -> [f64; 3] {
        match self {
            Self::Yz => [-1.0, 1.0, 1.0],
            Self::Xz => [1.0, -1.0, 1.0],
            Self::Xy => [1.0, 1.0, -1.0],
        }
    }
}

/// Per-component mirror disposition in the Mirror Components status hierarchy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AssemblyMirrorStatus {
    /// Create a mirrored copy of the component (green marker).
    #[default]
    Mirror,
    /// Reuse the existing component file at the mirrored location (yellow marker).
    Reuse,
    /// Omit this component from the mirror operation (red-cross marker).
    Exclude,
}

/// Token values used to evaluate a Mirror Components file-name rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MirrorFileNameTokens<'a> {
    pub assembly_name: &'a str,
    pub project_name: &'a str,
    pub source_file_name: &'a str,
    pub year: u32,
    pub month: u32,
    pub day: u32,
    pub unique_number: u32,
}

/// Evaluate a file-name rule and append `extension` (without leading dot) when non-empty.
/// Example: `evaluate_file_name_rule("<Source File Name>_MIR", &tokens, "opd")?`.
pub fn evaluate_file_name_rule(
    rule: &str,
    tokens: &MirrorFileNameTokens<'_>,
    extension: &str,
) -> Result<String, String> {
    let trimmed = rule.trim();
    if trimmed.is_empty() {
        return Err("file-name rule \"\": expected a non-empty rule".into());
    }
    let expanded = trimmed
        .replace("<Assembly Name>", tokens.assembly_name)
        .replace("<Project Name>", tokens.project_name)
        .replace("<Source File Name>", tokens.source_file_name)
        .replace("<Year>", &format!("{:04}", tokens.year))
        .replace("<Month>", &format!("{:02}", tokens.month))
        .replace("<Day>", &format!("{:02}", tokens.day))
        .replace("<Unique Number>", &format!("{:03}", tokens.unique_number));
    let stem = expanded.trim();
    if stem.is_empty() {
        return Err(format!(
            "file-name rule {rule:?}: expected a non-empty output file name"
        ));
    }
    if extension.is_empty() {
        return Ok(stem.to_owned());
    }
    let suffix = format!(".{extension}");
    if stem.ends_with(&suffix) {
        Ok(stem.to_owned())
    } else {
        Ok(format!("{stem}{suffix}"))
    }
}

/// Compute the mirrored placement matrix for a component across an origin plane.
/// Reused occurrences preserve right-handed orientation while reflecting their origin.
/// Example: `let placed = mirror_transform(&source, AssemblyMirrorPlane::Yz, false)`.
pub fn mirror_transform(source: &Matrix, plane: AssemblyMirrorPlane, reuse: bool) -> Matrix {
    let [sx, sy, sz] = plane.reflection_signs();
    let c = source.cells;
    let cells = if reuse {
        [
            c[0],
            c[1],
            c[2],
            sx * c[3],
            c[4],
            c[5],
            c[6],
            sy * c[7],
            c[8],
            c[9],
            c[10],
            sz * c[11],
            0.0,
            0.0,
            0.0,
            1.0,
        ]
    } else {
        [
            sx * c[0],
            sx * c[1],
            sx * c[2],
            sx * c[3],
            sy * c[4],
            sy * c[5],
            sy * c[6],
            sy * c[7],
            sz * c[8],
            sz * c[9],
            sz * c[10],
            sz * c[11],
            0.0,
            0.0,
            0.0,
            1.0,
        ]
    };
    Matrix { cells }
}

/// Strip a trailing `:N` occurrence index, if present.
/// Example: `assert_eq!(occurrence_base_name("LayoutComponent:2"), "LayoutComponent")`.
pub fn occurrence_base_name(name: &str) -> &str {
    match name.rsplit_once(':') {
        Some((base, suffix))
            if !base.is_empty()
                && !suffix.is_empty()
                && suffix.bytes().all(|b| b.is_ascii_digit()) =>
        {
            base
        }
        _ => name,
    }
}

/// Compute the next numbered occurrence name (`<base>:<N>`) not present in `existing`.
/// Example: `assert_eq!(next_occurrence_name(&["Part:1", "Part:2"], "Part:2"), "Part:3")`.
pub fn next_occurrence_name(existing: &[&str], base_or_occurrence: &str) -> String {
    let base = occurrence_base_name(base_or_occurrence);
    let prefix = format!("{base}:");
    let max_index = existing
        .iter()
        .filter_map(|name| name.strip_prefix(&prefix))
        .filter_map(|suffix| suffix.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    format!("{base}:{}", max_index.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tokens() -> MirrorFileNameTokens<'static> {
        MirrorFileNameTokens {
            assembly_name: "RigidAssembly",
            project_name: "Default",
            source_file_name: "extrusion-rect-8mm",
            year: 2026,
            month: 11,
            day: 29,
            unique_number: 1,
        }
    }

    #[test]
    fn default_rule_appends_mir_suffix_and_extension() {
        let name = evaluate_file_name_rule(DEFAULT_MIRROR_FILE_NAME_RULE, &sample_tokens(), "opd")
            .unwrap();
        assert_eq!(name, "extrusion-rect-8mm_MIR.opd");
    }

    #[test]
    fn empty_rule_is_rejected() {
        let err = evaluate_file_name_rule("   ", &sample_tokens(), "opd").unwrap_err();
        assert!(err.contains("non-empty"), "{err}");
    }

    #[test]
    fn all_tokens_expand_cleanly() {
        let name = evaluate_file_name_rule(
            "<Assembly Name>-<Project Name>-<Year><Month><Day>-<Unique Number>",
            &sample_tokens(),
            "oad",
        )
        .unwrap();
        assert_eq!(name, "RigidAssembly-Default-20261129-001.oad");
    }

    #[test]
    fn yz_mirror_transform_reflects_x_coordinate() {
        let src = Matrix {
            cells: [
                1., 0., 0., 6., 0., 1., 0., 2., 0., 0., 1., 3., 0., 0., 0., 1.,
            ],
        };
        let mirrored = mirror_transform(&src, AssemblyMirrorPlane::Yz, false);
        assert_eq!(mirrored.cells[0], -1.0);
        assert_eq!(mirrored.cells[3], -6.0);
        assert_eq!(mirrored.cells[7], 2.0);

        let reused = mirror_transform(&src, AssemblyMirrorPlane::Yz, true);
        assert_eq!(reused.cells[0], 1.0);
        assert_eq!(reused.cells[3], -6.0);
        assert_eq!(reused.cells[7], 2.0);
    }

    #[test]
    fn next_occurrence_name_increments_existing_suffixes() {
        let existing = ["LayoutComponent:1", "LayoutComponent:2"];
        assert_eq!(
            next_occurrence_name(&existing, "LayoutComponent:2"),
            "LayoutComponent:3"
        );
        assert_eq!(
            next_occurrence_name(&existing, "extrusion-rect-8mm_MIR"),
            "extrusion-rect-8mm_MIR:1"
        );
    }
}
