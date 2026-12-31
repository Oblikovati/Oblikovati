// SPDX-License-Identifier: GPL-2.0-only
//! The panels of Dynamic Section and Visual Clip, and what a click or a drag changes (#4405).

use super::{
    super::source_args::SourceArgs, DEFAULT_SAMPLES, DynamicSectionConfig, NAME,
    settings::SectionSettings,
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    features::wire_helpers::wire_err,
    kernel::{NamedSolid, body_queries::hex_key, shape_bounding_box},
    vec3,
};
use oblikovati_api::wire::featureargs::{KIND_CONTOUR_SECTIONS, SurfacingEntityRef};
use oblikovati_command_core::{
    PanelControlSpec as Control, PanelSection, PanelValue, PropertyPanelSpec, SelectorKind,
};
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::{Value, json};

const SECTIONS_COMMAND: &str = "Inspect.DynamicSection";
const CLIP_COMMAND: &str = "Inspect.VisualClip";
const DIRECTION: &str = "direction";
const OTHER: &str = "Other";
const PLANE: &str = "plane";
const BY_PLANE: &str = "Plane";
const ORIGIN: [(&str, &str); 3] = [
    ("originX", "Plane Origin X"),
    ("originY", "Plane Origin Y"),
    ("originZ", "Plane Origin Z"),
];
/// The panel shows a length in mm with this many parts of a millimeter.
const SHOWN_PARTS: f64 = 1.0e6;
const AXES: [(&str, [f64; 3]); 3] = [
    ("X", [1.0, 0.0, 0.0]),
    ("Y", [0.0, 1.0, 0.0]),
    ("Z", [0.0, 0.0, 1.0]),
];
const DEFAULT_STEP: &str = "10 mm";
/// The settings that a file, a contour, and the panel have in common.
const CONTOUR_ARGS: [&str; 6] = [
    "surfaces",
    "planeRef",
    "origin",
    "normal",
    "planeCount",
    "stepSize",
];

type Vec3 = [f64; 3];

impl PartDocument {
    /// The panel of the tool `command` for the current settings; `None` for each other command.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let panel = doc.dynamic_section_panel("Inspect.DynamicSection").unwrap();
    /// assert_eq!(panel.title, "Dynamic Section");
    /// assert!(doc.dynamic_section_panel("View.Fit").is_none());
    /// ```
    pub fn dynamic_section_panel(&self, command: &str) -> Option<PropertyPanelSpec> {
        let config = self.dynamic_section().cloned().unwrap_or_default();
        let (title, controls) = match command {
            SECTIONS_COMMAND => ("Dynamic Section", section_controls(&config)),
            CLIP_COMMAND => ("Visual Clip", clip_controls(&config)),
            _ => return None,
        };
        let mut panel = PropertyPanelSpec::new(command, title);
        // Each change is in the view at once, thus there is nothing to apply or to cancel.
        panel.actions.can_apply = false;
        panel.actions.can_cancel = false;
        panel.sections.push(PanelSection {
            id: "main".into(),
            title: title.into(),
            collapsed: false,
            controls,
        });
        Some(panel)
    }

    /// The settings `before` after the user changed `field` of a panel. The middle of the planes
    /// stays, but a new origin or a new plane moves them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let edited = doc.edited_dynamic_section(
    ///     Default::default(), "stepSize", &PanelValue::Expression("5 mm".into()));
    /// assert!(edited.is_err(), "no surface is selected");
    /// ```
    pub fn edited_dynamic_section(
        &self,
        before: DynamicSectionConfig,
        field: &str,
        value: &PanelValue,
    ) -> Result<DynamicSectionConfig, DomainError> {
        let mut edited = before.clone();
        if let (Some(axis), PanelValue::Expression(text)) = (origin_axis(field), value) {
            let place = self.section_length(field, text)?;
            edited.origin.get_or_insert_with(|| vec![0.0; 3])[axis] = place;
            return Ok(edited);
        }
        set_field(&mut edited, field, value)?;
        if !edited.plane_ref.is_empty() {
            return Ok(edited);
        }
        let middle = self.middle_of(&before)?;
        self.section_through(edited, middle)
    }

    fn section_length(&self, field: &str, text: &str) -> Result<f64, DomainError> {
        let args = json!({ field: text });
        let source = SourceArgs {
            args: &args,
            kind: NAME,
        };
        source.length(self, field)
    }

    /// The settings with the middle of the planes at `place` (cm).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_api::wire::DynamicSectionConfig;
    /// use oblikovati_part::{PartDocument};
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let no_surface = DynamicSectionConfig::default();
    /// assert!(doc.section_through(no_surface, [1.0, 0.0, 0.0]).is_err());
    /// ```
    pub fn section_through(
        &self,
        mut config: DynamicSectionConfig,
        place: Vec3,
    ) -> Result<DynamicSectionConfig, DomainError> {
        let to_middle = self.first_to_middle(&config)?;
        config.origin = Some(vec3::sub(place, to_middle).to_vec());
        Ok(config)
    }

    /// As [`Self::section_through`], and the face with `key` is one of the surfaces. The first
    /// selected face replaces the full bodies of the start.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let picked = doc.section_with_face(Default::default(), "4f4b", [5.0, 0.0, 0.0]).unwrap();
    /// assert_eq!(picked.surfaces.unwrap()[0].reference_key, "4f4b");
    /// ```
    pub fn section_with_face(
        &self,
        mut config: DynamicSectionConfig,
        key: &str,
        place: Vec3,
    ) -> Result<DynamicSectionConfig, DomainError> {
        add_section_surface(&mut config, key);
        self.section_through(config, place)
    }

    /// The `features.add` arguments of the contour that keeps the shown sections, when the user
    /// wants persistent sections.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.persistent_section_args(), None);
    /// ```
    pub fn persistent_section_args(&self) -> Option<Value> {
        let config = self.dynamic_section().filter(|it| it.persistent_sections)?;
        let mut args = json!(config);
        args.as_object_mut()?
            .retain(|key, _| CONTOUR_ARGS.contains(&key.as_str()));
        Some(json!({ "kind": KIND_CONTOUR_SECTIONS, "args": args }))
    }

    fn middle_of(&self, config: &DynamicSectionConfig) -> Result<Vec3, DomainError> {
        let planes = SectionSettings::read(self, config)?.planes;
        Ok(vec3::add(planes.origin, self.first_to_middle(config)?))
    }

    /// The way from the first plane to the middle of all planes.
    fn first_to_middle(&self, config: &DynamicSectionConfig) -> Result<Vec3, DomainError> {
        let planes = SectionSettings::read(self, config)?.planes;
        let half = 0.5 * (planes.count - 1) as f64 * planes.step;
        let length = vec3::norm(planes.normal);
        Ok(vec3::scale(planes.normal, half / length))
    }
}

impl EvaluatedPart {
    /// The first settings of the tool: one plane across X through the middle of the surfaces. They
    /// are the selected `faces`, or each visible body when the user selected none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(evaluated.first_dynamic_section(&doc, &[]).is_err(), "the part is empty");
    /// ```
    pub fn first_dynamic_section(
        &self,
        doc: &PartDocument,
        faces: &[String],
    ) -> Result<DynamicSectionConfig, DomainError> {
        let (bodies, middle) = self.visible_bodies(doc)?;
        let mut config = DynamicSectionConfig {
            surfaces: Some(bodies),
            normal: Some(AXES[0].1.to_vec()),
            step_size: DEFAULT_STEP.into(),
            origin: Some(middle.to_vec()),
            ..Default::default()
        };
        for face in faces {
            add_section_surface(&mut config, face);
        }
        Ok(config)
    }

    fn visible_bodies(
        &self,
        doc: &PartDocument,
    ) -> Result<(Vec<SurfacingEntityRef>, Vec3), DomainError> {
        let (mut keys, mut limits) = (Vec::new(), [f64::MAX, f64::MIN].map(|end| [end; 3]));
        for body in self.evaluation().ordered_bodies() {
            let read = self.key_and_limits(body);
            let (key, own) = read.map_err(|cause| wire_err(NAME, cause))?;
            if doc.body_visible(&key) {
                keys.push(body_reference(key));
                limits = joined(limits, own);
            }
        }
        if keys.is_empty() {
            return Err(wire_err(NAME, "a visible body or surface in the part"));
        }
        Ok((keys, vec3::scale(vec3::add(limits[0], limits[1]), 0.5)))
    }

    fn key_and_limits(&self, body: &NamedSolid) -> Result<(String, [f64; 6]), String> {
        let (scope, document) = (self.scope(), self.document_guid());
        let key = hex_key(body.body_reference_key(scope, document)?);
        Ok((
            key,
            shape_bounding_box(body.native_shape(scope, document)?)?,
        ))
    }
}

fn joined([low, high]: [Vec3; 2], own: [f64; 6]) -> [Vec3; 2] {
    [
        [0, 1, 2].map(|axis| low[axis].min(own[axis])),
        [0, 1, 2].map(|axis| high[axis].max(own[axis + 3])),
    ]
}

fn body_reference(body_key: String) -> SurfacingEntityRef {
    SurfacingEntityRef {
        body_key,
        ..Default::default()
    }
}

/// Cut the face with `key` too. The first selected face replaces the full bodies of the start.
fn add_section_surface(config: &mut DynamicSectionConfig, key: &str) {
    let surfaces = config.surfaces.get_or_insert_default();
    surfaces.retain(|surface| surface.body_key.is_empty());
    if surfaces.iter().all(|surface| surface.reference_key != key) {
        surfaces.push(SurfacingEntityRef {
            reference_key: key.to_owned(),
            ..Default::default()
        });
    }
}

fn set_field(
    config: &mut DynamicSectionConfig,
    field: &str,
    value: &PanelValue,
) -> Result<(), DomainError> {
    match value {
        PanelValue::Expression(text) => set_text(config, field, text.trim()),
        PanelValue::Toggle(on) => set_toggle(config, field, *on),
        PanelValue::Choice(name) if field == DIRECTION => set_direction(config, name),
        PanelValue::Selection(items) if field == PLANE => set_plane(config, items),
        _ => None,
    }
    .ok_or_else(|| {
        let subject = format!("{NAME}.{field}");
        wire_err(subject, format!("a value of the panel, got {value:?}"))
    })
}

fn set_text(config: &mut DynamicSectionConfig, field: &str, text: &str) -> Option<()> {
    match field {
        "planeCount" => config.plane_count = Some(Box::new(text.parse().ok()?)),
        "curvatureSamples" => config.curvature_samples = Some(Box::new(text.parse().ok()?)),
        "curvatureScale" => config.curvature_scale = Some(Box::new(text.parse().ok()?)),
        "stepSize" if !text.is_empty() => config.step_size = text.to_owned(),
        "clipOffset" if !text.is_empty() => config.clip_offset = text.to_owned(),
        _ => return None,
    }
    Some(())
}

fn set_toggle(config: &mut DynamicSectionConfig, field: &str, on: bool) -> Option<()> {
    match field {
        "showComb" => config.show_comb = Some(Box::new(on)),
        "persistentSections" => config.persistent_sections = on,
        "visualClip" => config.visual_clip = on,
        "clipFlip" => config.clip_flip = on,
        "persistentClip" => config.persistent_clip = on,
        _ => return None,
    }
    Some(())
}

fn set_direction(config: &mut DynamicSectionConfig, name: &str) -> Option<()> {
    let (_, axis) = AXES.iter().find(|(own, _)| *own == name)?;
    config.normal = Some(axis.to_vec());
    config.plane_ref.clear();
    Some(())
}

/// The contract takes a plane, or an origin with a normal, but not both. Without a plane, the
/// origin and the normal stay.
fn set_plane(config: &mut DynamicSectionConfig, items: &[String]) -> Option<()> {
    match items {
        [] => config.plane_ref.clear(),
        [item] => {
            config.plane_ref = item.strip_prefix("face:").unwrap_or(item).to_owned();
            (config.origin, config.normal) = (None, None);
        }
        _ => return None,
    }
    Some(())
}

fn origin_axis(field: &str) -> Option<usize> {
    ORIGIN.iter().position(|(id, _)| *id == field)
}

fn direction(config: &DynamicSectionConfig) -> Control {
    let normal = config.normal.as_deref();
    let is_it = |(_, axis): &&(&str, Vec3)| normal == Some(axis.as_slice());
    let selected = match config.plane_ref.is_empty() {
        true => AXES.iter().find(is_it).map_or(OTHER, |(name, _)| name),
        false => BY_PLANE,
    };
    let mut options: Vec<String> = AXES.iter().map(|(name, _)| (*name).into()).collect();
    if [OTHER, BY_PLANE].contains(&selected) {
        options.push(selected.into());
    }
    Control::EnumChoice {
        id: DIRECTION.into(),
        label: "Direction Type".into(),
        options,
        selected: selected.into(),
        radio: false,
    }
}

fn number(id: &str, label: &str, dimension: Dimension, expression: String) -> Control {
    Control::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression,
        parameter_menu: false,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> Control {
    Control::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn or_text(text: &str, usual: &str) -> String {
    if text.is_empty() { usual } else { text }.into()
}

fn surface_selector(config: &DynamicSectionConfig) -> Control {
    let surfaces = config.surfaces.iter().flatten();
    Control::Selector {
        id: "surfaces".into(),
        label: "Surface".into(),
        kind: SelectorKind::Face,
        min_count: 0,
        max_count: None,
        selected_count: surfaces.filter(|it| it.body_key.is_empty()).count(),
    }
}

fn section_controls(config: &DynamicSectionConfig) -> Vec<Control> {
    let kept = config.persistent_sections;
    let mut controls = vec![
        surface_selector(config),
        direction(config),
        plane_selector(config),
    ];
    // The plane that the sections follow gives their origin.
    if config.plane_ref.is_empty() {
        controls.extend(origin_controls(config));
    }
    controls.extend(number_controls(config));
    controls.push(toggle("persistentSections", "Persistent Sections", kept));
    controls
}

fn plane_selector(config: &DynamicSectionConfig) -> Control {
    Control::Selector {
        id: PLANE.into(),
        label: BY_PLANE.into(),
        kind: SelectorKind::WorkPlane,
        min_count: 0,
        max_count: Some(1),
        selected_count: usize::from(!config.plane_ref.is_empty()),
    }
}

/// The place of the first plane.
fn origin_controls(config: &DynamicSectionConfig) -> [Control; 3] {
    let origin = config.origin.as_deref().unwrap_or(&[0.0; 3]);
    [0, 1, 2].map(|axis| {
        let place = origin.get(axis).copied().unwrap_or_default();
        // A zero with a sign comes from a small negative number.
        let shown = (place * 10.0 * SHOWN_PARTS).round() / SHOWN_PARTS + 0.0;
        let (id, label) = ORIGIN[axis];
        number(id, label, Dimension::Length, format!("{shown} mm"))
    })
}

fn number_controls(config: &DynamicSectionConfig) -> [Control; 5] {
    let plain = |id, label, value| number(id, label, Dimension::Unitless, value);
    let count = config.plane_count.as_deref().copied().unwrap_or(1);
    let samples = config.curvature_samples.as_deref().copied();
    let samples = samples.unwrap_or(DEFAULT_SAMPLES as i64).to_string();
    let scale = config.curvature_scale.as_deref().copied().unwrap_or(1.0);
    let step = or_text(&config.step_size, DEFAULT_STEP);
    let comb = config.show_comb.as_deref().copied().unwrap_or(true);
    [
        plain("planeCount", "Number of Planes", count.to_string()),
        number("stepSize", "Step Size", Dimension::Length, step),
        plain("curvatureScale", "Curvature Scale", scale.to_string()),
        plain("curvatureSamples", "Curvature Samples", samples),
        toggle("showComb", "Show Comb", comb),
    ]
}

fn clip_controls(config: &DynamicSectionConfig) -> Vec<Control> {
    let offset = or_text(&config.clip_offset, "0 mm");
    let kept = config.persistent_clip;
    vec![
        toggle("visualClip", "Visual Clip", config.visual_clip),
        toggle("clipFlip", "Flip", config.clip_flip),
        number("clipOffset", "Clip Offset", Dimension::Length, offset),
        toggle("persistentClip", "Persistent Visual Clip", kept),
    ]
}
