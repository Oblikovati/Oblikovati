// SPDX-License-Identifier: GPL-2.0-only
#[path = "owner_browser_seeds.rs"]
mod seeds;
use super::*;
use oblikovati_api::{
    client::Client,
    types::{
        DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION, DocumentType,
        SUB_TYPE_SHEET_METAL_PART,
    },
    wire::SketchArgs,
};
use oblikovati_gui::{GuiBrowserFeature, GuiBrowserSketch, GuiModelBrowser};
#[path = "owner_browser/inspection_cache.rs"]
mod inspection_cache;
#[path = "owner_browser/occurrences.rs"]
pub(super) mod occurrences;
pub(super) use inspection_cache::PlanarInspectionSlot;
impl_desktop_owner! {
    pub(super) fn gui_browser_snapshot(&self, document: u64) -> Result<GuiModelBrowser, String> {
        self.browser_snapshot(document, None)
    }
    fn browser_snapshot(
        &self,
        document: u64,
        retained: Option<&inspection_cache::PlanarInspectionCache>,
    ) -> Result<GuiModelBrowser, String> {
        let mut browser = self.gui_browser_root(document)?;
        if !browser.has_origin {
            return Ok(browser);
        }
        let session = self.workspace_session(document)?;
        let snapshot = session.snapshot();
        let all_cached = retained.is_some_and(|cache| {
            snapshot
                .sketches
                .sketches()
                .iter()
                .all(|sketch| cache.inspection(sketch.id()).is_some())
        });
        if all_cached {
            populate_browser(&mut browser, snapshot, |sketch, _| {
                let inspection = retained
                    .and_then(|cache| cache.inspection(sketch.id()))
                    .ok_or_else(|| "expected cached sketch inspection".to_owned());
                browser_sketch(snapshot, sketch, inspection)
            })?;
        } else {
            let mut query = oblikovati_automation::FileQueryHost::new(&self.files)
                .with_sketch_edit(self.sketch_inspection_edit());
            if oblikovati_automation::requires_part_replay(snapshot) {
                let resolver = self
                    .part_scenes
                    .sketch_continuity_resolver(&self.files, document)?;
                query = query.with_part_sketch_continuity(resolver);
            }
            let client = Client::new(query);
            populate_browser(&mut browser, snapshot, |sketch, index| {
                let inspection = retained
                    .and_then(|cache| cache.inspection(sketch.id()))
                    .map_or_else(|| inspection_cache::sketch_inspection(&client, index), Ok);
                browser_sketch(snapshot, sketch, inspection)
            })?;
        }
        seeds::populate_blend_edit_seeds(&mut browser, snapshot, session.generation());
        self.populate_browser_edit_seeds(document, session, snapshot, &mut browser)?;
        occurrences::populate_browser_occurrences(&self.files, document, &mut browser)?;
        self.populate_assembly_selection_browser(document, &mut browser);
        browser.selected_sketches = self.selected_browser_sketches(document);
        browser.projected_2d_sketches =
            super::sketch_interaction::sketch_project_geometry::project_to_3d::browser_projected_2d_sketches(
                snapshot,
                self.create_features
                    .spatial_sketch
                    .line
                    .project_to_surface
                    .selected_projected_2d,
            );
        (browser.bodies, browser.surface_bodies, browser.curve_bodies) =
            self.gui_browser_bodies(document);
        browser.sketch_cut_positive = match retained {
            Some(cache) => cache.sketch_cut_positive(),
            None => self
                .part_scenes
                .sketch_cut_positive_sides(&self.files, document),
        };
        browser.analyses = self.gui_browser_analyses(document);
        if matches!(
            browser.kind,
            oblikovati_gui::GuiBrowserKind::Part | oblikovati_gui::GuiBrowserKind::SheetMetal
        ) {
            browser.materials = self.gui_material_choices(document)?;
            browser.part_material = snapshot
                .assets
                .assignments
                .part_material_id()
                .map(str::to_owned);
            browser.part_material_appearance =
                self.gui_part_material_appearance(&snapshot.assets)?;
            browser.appearances =
                self.gui_appearance_choices(document, browser.part_material_appearance.as_deref())?;
            browser.part_appearance = snapshot
                .assets
                .assignments
                .part_appearance_id()
                .map(str::to_owned);
        } else if !browser.bodies.is_empty() {
            browser.appearances = self.gui_appearance_choices(document, None)?;
        }
        if let Ok(session) = self.files.workspace().session(document) {
            browser.selected_feature = session.selected_browser_feature();
            browser.selected_features = session.selected_browser_features();
            browser.selected_body = session.selected_browser_body().map(|(_, feature)| feature);
            browser.root_selected = session.browser_root_selected();
            seeds::populate_feature_perf(&mut browser, session);
        }
        browser.path = self
            .files
            .path(document)
            .ok()
            .and_then(|path| path.to_str().map(str::to_owned));
        Ok(browser)
    }
    fn gui_browser_root(&self, document: u64) -> Result<GuiModelBrowser, String> {
        let info = self
            .files
            .document_info(document)
            .map_err(|cause| cause.to_string())?;
        let kind = self
            .files
            .document_type(document)
            .map_err(|cause| cause.to_string())?;
        let guid = self
            .files
            .workspace()
            .identity(document)
            .ok()
            .map(|id| id.internal_name);
        Ok(GuiModelBrowser {
            kind: browser_kind(kind, &info.sub_type),
            name: info.name,
            document_guid: guid,
            has_origin: matches!(kind, DOCUMENT_PART | DOCUMENT_ASSEMBLY),
            ..Default::default()
        })
    }
}
fn browser_kind(kind: DocumentType, sub_type: &str) -> oblikovati_gui::GuiBrowserKind {
    use oblikovati_gui::GuiBrowserKind;
    match kind {
        DOCUMENT_ASSEMBLY => GuiBrowserKind::Assembly,
        DOCUMENT_DRAWING => GuiBrowserKind::Drawing,
        DOCUMENT_PRESENTATION => GuiBrowserKind::Presentation,
        _ if sub_type == SUB_TYPE_SHEET_METAL_PART.0 => GuiBrowserKind::SheetMetal,
        _ => GuiBrowserKind::Part,
    }
}
fn populate_browser(
    browser: &mut GuiModelBrowser,
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    mut browser_row: impl FnMut(
        &oblikovati_model::document_sketch::PlacedSketch,
        usize,
    ) -> GuiBrowserSketch,
) -> Result<(), String> {
    browser.model_states = snapshot.model_states.clone();
    super::owner_blend::owner_ipart::populate_ipart_browser(browser, snapshot);
    browser.part_design_views = snapshot.part_design_views.clone();
    owner_browser_blocks::populate_browser_blocks(browser, snapshot)?;
    browser.rectangular_patterns = browser_rectangular_patterns(snapshot);
    browser.sketches = snapshot
        .sketches
        .sketches()
        .iter()
        .enumerate()
        .filter(|(_, sketch)| !sketch.name().starts_with("__block_edit_"))
        .map(|(index, sketch)| browser_row(sketch, index))
        .chain(
            snapshot
                .sketches
                .spatial_sketches()
                .iter()
                .enumerate()
                .map(|(index, spatial)| browser_spatial_sketch(snapshot, spatial, index)),
        )
        .collect();
    browser.features = snapshot
        .work_geometry
        .features()
        .iter()
        .map(|feature| GuiBrowserFeature {
            id: feature.id(),
            name: feature.name().into(),
            suppressed: snapshot
                .feature_suppressed(feature.id())
                .unwrap_or(feature.suppressed()),
            extended: extended_feature_name(snapshot, feature),
            kind: feature_kind_name(feature.definition()),
            perf_summary: None,
        })
        .collect();
    browser.hidden_datums = snapshot
        .work_geometry
        .features()
        .iter()
        .filter(|feature| !feature.is_visible())
        .map(|feature| feature.id())
        .collect();
    browser.loft_edits = super::loft::loft_edits(snapshot);
    browser.sweep_edits = super::owner_blend::owner_sweep::edit_seeds(snapshot);
    browser.helical_curve_edits =
        super::owner_blend::owner_spatial_sketch::spatial_helix_edit_seeds(snapshot);
    browser.curves_on_face =
        super::owner_blend::owner_spatial_sketch::line::curve_on_face::browser_curves_on_face(
            snapshot,
        );
    browser.projected_curves =
        super::owner_blend::owner_spatial_sketch::line::project_to_surface::browser_projected_curves(
            snapshot,
        );
    browser.silhouette_curves =
        super::owner_blend::owner_spatial_sketch::line::silhouette::browser_silhouette_curves(
            snapshot,
        );
    browser.equation_curves =
        super::sketch_tools_gui::equation_curve::ops::browser_equation_curves(snapshot);
    browser.images = super::sketch_tools_gui::sketch_image::props::browser_sketch_images(snapshot);
    browser.revolve_edits = super::owner_blend::owner_revolve::edit_seeds(snapshot);
    browser.coil_edits = super::owner_blend::owner_coil::edit_seeds(snapshot);
    browser.emboss_edits = super::owner_blend::owner_emboss::edit_seeds(snapshot);
    browser.derive_edits = super::owner_blend::owner_derive::edit_seeds(snapshot);
    browser.rib_edits = super::owner_blend::owner_rib::edit_seeds(snapshot);
    browser.decal_edits = super::owner_blend::owner_decal::edit_seeds(snapshot);
    browser.import_edits = super::owner_blend::owner_import::edit_seeds(snapshot);
    browser.unwrap_edits = super::owner_blend::owner_unwrap::edit_seeds(snapshot);
    browser.hole_edits = super::owner_blend::owner_hole::edit_seeds(snapshot);
    browser.slot_edits = super::owner_blend::owner_slot::edit_seeds(snapshot);
    browser.combine_edits = super::owner_blend::owner_combine::edit_seeds(snapshot);
    browser.direct_edit_edits = super::owner_blend::owner_direct_edit::edit_seeds(snapshot);
    browser.draft_edits = super::owner_blend::owner_draft::edit_seeds(snapshot);
    browser.delete_face_edits = super::owner_blend::owner_delete_face::edit_seeds(snapshot);
    browser.replace_face_edits = super::owner_blend::owner_replace_face::edit_seeds(snapshot);
    browser.thicken_offset_edits = super::owner_blend::owner_thicken_offset::edit_seeds(snapshot);
    browser.stitch_edits = super::owner_blend::owner_stitch::edit_seeds(snapshot);
    browser.surface_trim_edits = super::owner_blend::owner_surface_trim::edit_seeds(snapshot);
    browser.sculpt_edits = super::owner_blend::owner_sculpt::edit_seeds(snapshot);
    browser.mark_edits = super::owner_blend::owner_mark::edit_seeds(snapshot);
    browser.ruled_surface_edits = super::owner_blend::owner_ruled_surface::edit_seeds(snapshot);
    browser.ucs_features = super::owner_blend::owner_ucs::browser_entries(snapshot);
    browser.extend_surface_edits = super::owner_blend::owner_extend_surface::edit_seeds(snapshot);
    browser.repair_bodies_entries =
        super::owner_blend::owner_repair_bodies::browser_entries(snapshot);
    browser.third_party_entries = super::owner_blend::owner_import::third_party_entries(snapshot);
    browser.extrusion_edits = snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| {
            let oblikovati_model::feature::part::PartFeatureDefinition::SketchPrism(definition) =
                feature.definition()
            else {
                return None;
            };
            if definition.extent().is_some() {
                return None;
            }
            let two_sided = definition.second_depth().is_some();
            let expression =
                |source| prism_distance_expression(snapshot, feature, source, two_sided);
            let distance = expression(definition.displacement()[2])?;
            let second_distance = match definition.second_depth() {
                Some(source) => Some(expression(source)?),
                None => None,
            };
            Some((
                feature.id(),
                oblikovati_gui::GuiExtrudeEditSeed {
                    sketch: definition.sketch(),
                    profile_count: definition.additional_outputs().len() + 1,
                    distance,
                    second_distance,
                    direction: definition.direction(),
                    taper: prism_taper_expression(snapshot, feature, definition),
                },
            ))
        })
        .collect();
    Ok(())
}
fn prism_taper_expression(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    feature: &oblikovati_model::feature::AuthoredFeature<
        oblikovati_model::feature::part::PartFeatureDefinition,
    >,
    definition: &oblikovati_model::feature::sketch_prism::SketchPrismDefinition,
) -> Option<String> {
    use oblikovati_model::feature::sketch_prism::SketchPrismDirection;
    use oblikovati_model::feature::work_geometry::DatumLength;
    use oblikovati_model::quantity::{Dimension, Quantity};
    if !matches!(
        definition.direction(),
        SketchPrismDirection::Positive
            | SketchPrismDirection::Negative
            | SketchPrismDirection::Symmetric
    ) || definition.displacement()[..2] != [DatumLength::Constant(0.); 2]
    {
        return None;
    }
    let parameters = &snapshot.parameters;
    let units = parameters.units();
    let radians = match definition.taper() {
        Some(source) => {
            if let Some(id) = source.parameter_id() {
                let parameter = parameters.get(id)?;
                return Some(
                    if feature
                        .owned_scalars()
                        .iter()
                        .any(|binding| binding.parameter == id)
                    {
                        parameter.source.clone()
                    } else {
                        parameter.name.clone()
                    },
                );
            }
            source.resolve(parameters).ok()?
        }
        None => 0.,
    };
    let value = units.to_preferred(Quantity::new(radians, Dimension::Angle));
    Some(
        if units.from_preferred(value, Dimension::Angle).value == radians {
            format!("{value} {}", units.preferred_name(Dimension::Angle))
        } else {
            format!("{radians} rad")
        },
    )
}
fn prism_distance_expression(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    feature: &oblikovati_model::feature::AuthoredFeature<
        oblikovati_model::feature::part::PartFeatureDefinition,
    >,
    source: oblikovati_model::feature::work_geometry::DatumLength,
    two_sided: bool,
) -> Option<String> {
    use oblikovati_model::feature::work_geometry::DatumLength;
    match source {
        DatumLength::Constant(value) => {
            use oblikovati_model::quantity::{Dimension, Quantity};
            let units = snapshot.parameters.units();
            let length = units.to_preferred(Quantity::new(value, Dimension::Length));
            let unit = units.preferred_name(Dimension::Length);
            Some(
                if units.from_preferred(length, Dimension::Length).value == value {
                    format!("{length} {unit}")
                } else {
                    format!("{value} cm")
                },
            )
        }
        DatumLength::Parameter(id) => {
            let parameter = snapshot.parameters.get(id)?;
            // A/B swapping needs their expressions, without turning two owned lengths into a cycle.
            if two_sided
                && feature
                    .owned_scalars()
                    .iter()
                    .any(|binding| binding.parameter == id)
            {
                return Some(parameter.source.clone());
            }
            Some(parameter.name.clone())
        }
    }
}
fn browser_rectangular_patterns(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
) -> Vec<oblikovati_gui::GuiBrowserRectangularPattern> {
    let mut rows = Vec::new();
    for sketch in snapshot.sketches.sketches() {
        for (index, pattern) in sketch.geometry().rectangular_patterns().iter().enumerate() {
            let resolve = |id| {
                snapshot
                    .parameters
                    .get(id)
                    .map(|state| state.source.clone())
                    .ok_or_else(|| {
                        format!("pattern spacing parameter {id}: expected an existing parameter")
                    })
            };
            let spacing = resolve(pattern.definition.spacing[0]).and_then(|first| {
                resolve(pattern.definition.spacing[1]).map(|second| [first, second])
            });
            rows.push(oblikovati_gui::GuiBrowserRectangularPattern {
                sketch: sketch.id(),
                ordinal: index + 1,
                pattern: crate::runtime::gui_dto_bridge::rect_pattern_to_gui(pattern.clone()),
                spacing,
            });
        }
    }
    rows
}
#[path = "owner_browser_blocks.rs"]
mod owner_browser_blocks;
#[path = "owner_browser_kind.rs"]
mod owner_browser_kind;
use owner_browser_kind::feature_kind_name;
/// What a long row adds to a feature's name: its operation and depth.
fn extended_feature_name(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    feature: &oblikovati_model::feature::AuthoredFeature<
        oblikovati_model::feature::part::PartFeatureDefinition,
    >,
) -> Option<String> {
    use oblikovati_model::{
        feature::part::PartFeatureDefinition::SketchPrism,
        quantity::{Dimension, Quantity},
    };
    let SketchPrism(definition) = feature.definition() else {
        return None;
    };
    let operation = definition.boolean_target().map_or_else(
        || "New Solid".to_owned(),
        |target| target.operation().to_string(),
    );
    if let Some(extent) = definition.extent() {
        use oblikovati_model::feature::sketch_prism::SketchPrismExtent;
        let label = match extent {
            SketchPrismExtent::ThroughAll { .. } => "Through All",
            SketchPrismExtent::ToFace { .. } => "To Face",
            SketchPrismExtent::FromTo { .. } => "From–To",
            SketchPrismExtent::DistanceFromPlane { .. } => "Distance from Plane",
            SketchPrismExtent::Directional { .. } => "Directional",
        };
        return Some(format!("{operation}, {label}"));
    }
    let depth = definition.displacement()[2]
        .resolve(&snapshot.parameters)
        .ok()?;
    let shown = snapshot
        .parameters
        .units()
        .display_rounded_expression(Quantity::new(depth.abs(), Dimension::Length))
        .ok()?;
    Some(format!("{operation}, {shown}"))
}
fn browser_sketch(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    sketch: &oblikovati_model::document_sketch::PlacedSketch,
    inspection: Result<oblikovati_api::wire::SketchInfo, String>,
) -> GuiBrowserSketch {
    GuiBrowserSketch {
        id: sketch.id(),
        visible: sketch.visible(),
        line_style: oblikovati_gui::GuiSketchLineStyle {
            color: sketch.line_style().color,
            line_type: sketch.line_style().line_type.clone(),
            weight: sketch.line_style().weight,
            scale: sketch.line_style().scale,
        },
        dimensions_shown: !sketch.line_style().dimensions_hidden,
        name: sketch.name().into(),
        inspection,
        consumed_by: inspection_cache::exclusive_sketch_consumer(snapshot, sketch.id()),
    }
}
fn browser_spatial_sketch(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    spatial: &oblikovati_model::spatial_sketch::SpatialSketch,
    index: usize,
) -> GuiBrowserSketch {
    let name = spatial
        .name()
        .map(str::to_owned)
        .unwrap_or_else(|| format!("3D Sketch{}", index + 1));
    let entity_count = (spatial.points().len()
        + spatial.lines().len()
        + spatial.circles().len()
        + spatial.helices().len()) as i64;
    GuiBrowserSketch {
        id: spatial.id(),
        visible: spatial.visible(),
        line_style: oblikovati_gui::GuiSketchLineStyle::default(),
        dimensions_shown: false,
        name: name.clone(),
        inspection: Ok(oblikovati_api::wire::SketchInfo {
            name,
            plane: "3D".into(),
            entity_count,
            healthy: true,
            ..Default::default()
        }),
        consumed_by: inspection_cache::exclusive_sketch_consumer(snapshot, spatial.id()),
    }
}
