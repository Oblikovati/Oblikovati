// SPDX-License-Identifier: GPL-2.0-only
//! Seed `CommandCatalog` directly from `CommandVocabulary` plus `CreateCommandArgs` conversion.

use super::{CommandAvailability, CommandCatalog, CommandDescriptor};
use crate::cmdline::{CommandContext, CommandSpec, CommandVocabulary};
use oblikovati_api::{
    types::{
        ASSEMBLY_RIBBON, BASE_ENVIRONMENT, DRAWING_RIBBON, Environment, LARGE_ICON_BUTTON,
        PART_RIBBON, RibbonKey, SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT,
    },
    wire::CreateCommandArgs,
};

const SINGLE_LETTER_ALIASES: &[(&str, &str)] = &[
    ("Sketch.Line", "L"),
    ("Sketch.Circle", "C"),
    ("Sketch3D.Trim", "X"),
    ("Create.Extrude", "E"),
    ("Create.Revolve", "R"),
    ("Modify.Fillet", "F"),
    ("edit.undo", "U"),
];

impl CommandCatalog {
    /// Construct a catalog seeded directly from [`crate::CommandVocabulary`].
    pub fn with_canonical_defaults() -> Self {
        let mut catalog = Self::new();
        catalog.seed_missing_defaults();
        catalog
    }

    /// Seed any [`crate::CommandVocabulary`] default descriptor whose ID is not yet registered.
    ///
    /// Vertical slices registered beforehand keep their domain-owned descriptors; vocabulary
    /// commands without a dedicated slice become discoverable and executable in the live catalog.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::CommandCatalog;
    /// let mut catalog = CommandCatalog::new();
    /// catalog.seed_missing_defaults();
    /// assert!(catalog.get("View.ZoomAll").is_some());
    /// ```
    pub fn seed_missing_defaults(&mut self) {
        self.seed_missing_defaults_matching(|_| true);
    }

    /// Seed [`crate::CommandVocabulary`] default descriptors matching `predicate` whose ID is not
    /// yet registered.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::CommandCatalog;
    /// let mut catalog = CommandCatalog::new();
    /// catalog.seed_missing_defaults_matching(|id| id == "View.ZoomAll");
    /// assert!(catalog.get("View.ZoomAll").is_some());
    /// assert!(catalog.get("Create.Decal").is_none());
    /// ```
    pub fn seed_missing_defaults_matching(&mut self, predicate: impl Fn(&str) -> bool) {
        for desc in canonical_default_descriptors() {
            if predicate(&desc.id) && !self.entries.contains_key(&desc.id) {
                self.register(desc)
                    .expect("CommandVocabulary entries are unique and valid");
            }
        }
    }
}

fn canonical_default_descriptors() -> Vec<CommandDescriptor> {
    CommandVocabulary::default_vocabulary()
        .entries()
        .iter()
        .map(descriptor_from_spec)
        .collect()
}

fn descriptor_from_spec(spec: &CommandSpec) -> CommandDescriptor {
    let (ribbon, environment, availability) = context_mapping(spec.context);
    let mut desc = CommandDescriptor::builtin(spec.action_id, display_name_for(spec));
    desc.ribbon = ribbon;
    desc.tab = spec.context.label().into();
    desc.category = spec.category.label().into();
    desc.environment = environment;
    desc.availability = availability;
    desc.alias = single_letter_alias(spec.action_id)
        .unwrap_or(spec.canonical)
        .into();
    desc.tooltip = spec.summary.into();
    desc.tooltip_title = desc.display_name.clone();
    desc.tooltip_expanded = spec.example.into();
    desc.keywords = spec_keywords(spec);
    if matches!(spec.action_id, "Sketch.Line" | "Create.Extrude") {
        desc.button_style = LARGE_ICON_BUTTON;
    }
    desc
}

fn context_mapping(ctx: CommandContext) -> (RibbonKey, Environment, CommandAvailability) {
    let (env, avail) = match ctx {
        CommandContext::Global => (BASE_ENVIRONMENT, CommandAvailability::Always),
        CommandContext::Sketch2D => (
            SKETCH_ENVIRONMENT,
            CommandAvailability::RequiresEnvironment(SKETCH_ENVIRONMENT),
        ),
        CommandContext::Sketch3D => (
            SKETCH3_D_ENVIRONMENT,
            CommandAvailability::RequiresEnvironment(SKETCH3_D_ENVIRONMENT),
        ),
        _ => (
            BASE_ENVIRONMENT,
            CommandAvailability::RequiresActiveDocument,
        ),
    };
    (ribbon_for(ctx), env, avail)
}

fn ribbon_for(ctx: CommandContext) -> RibbonKey {
    match ctx {
        CommandContext::Assembly => ASSEMBLY_RIBBON,
        CommandContext::Drawing => DRAWING_RIBBON,
        _ => PART_RIBBON,
    }
}

const DISPLAY_NAME_OVERRIDES: &[(&str, &str)] = &[
    ("Sketch.Smooth", "Smooth (G2)"),
    ("Sketch3D.Smooth", "Smooth (G2)"),
    ("Sketch3D.Collinear", "Colinear"),
    ("Sketch3D.ParallelX", "X Parallel"),
    ("Sketch3D.ParallelY", "Y Parallel"),
    ("Sketch3D.ParallelZ", "Z Parallel"),
    ("Sketch3D.ParallelXY", "XY Parallel"),
    ("Sketch3D.ParallelYZ", "YZ Parallel"),
    ("Sketch3D.ParallelXZ", "XZ Parallel"),
    ("Sketch3D.OnFace", "On Face"),
    ("Sketch3D.ShowConstraints", "Show Constraints"),
    ("Sketch3D.ShowAllConstraints", "Show All Constraints"),
    ("Sketch3D.HideAllConstraints", "Hide All Constraints"),
    ("Sketch3D.ConstraintVisibility", "Constraint Visibility"),
    ("Sketch3D.Start", "Start 3D Sketch"),
    ("Sketch3D.Edit", "Edit 3D Sketch"),
];

fn display_name_for(spec: &CommandSpec) -> String {
    if let Some(&(_, name)) = DISPLAY_NAME_OVERRIDES
        .iter()
        .find(|&&(id, _)| id == spec.action_id)
    {
        return name.to_owned();
    }
    spec.action_id
        .rsplit('.')
        .next()
        .unwrap_or(spec.canonical)
        .to_owned()
}

fn single_letter_alias(action_id: &str) -> Option<&'static str> {
    SINGLE_LETTER_ALIASES
        .iter()
        .find(|&&(id, _)| id == action_id)
        .map(|&(_, alias)| alias)
}

fn spec_keywords(spec: &CommandSpec) -> Vec<String> {
    let mut kw = Vec::with_capacity(1 + spec.aliases.len());
    kw.push(spec.canonical.to_owned());
    kw.extend(spec.aliases.iter().map(|alias| (*alias).to_owned()));
    kw
}

pub(super) fn descriptor_from_create_args(args: &CreateCommandArgs) -> CommandDescriptor {
    let mut d = CommandDescriptor::builtin(&args.id, &args.display_name);
    d.ribbon = args.ribbon.clone();
    d.ribbons = args.ribbons.clone().unwrap_or_default();
    d.tab = args.tab.clone();
    d.category = args.category.clone();
    d.kind = args.kind;
    d.button_style = args.button_style;
    d.placement = args.placement;
    d.environment = args.environment;
    d.environment_id = args.environment_id.clone();
    d.alias = args.alias.clone();
    d.items = args.items.clone().unwrap_or_default();
    d.is_addin = true;
    apply_visual_metadata(&mut d, args);
    d
}

fn apply_visual_metadata(d: &mut CommandDescriptor, args: &CreateCommandArgs) {
    d.icon = args.icon.clone();
    d.icon_svg = args.icon_svg.clone();
    d.icon_small_svg = args.icon_small_svg.clone();
    d.tooltip = args.tooltip.clone();
    d.tooltip_title = args.tooltip_title.clone();
    d.tooltip_expanded = args.tooltip_expanded.clone();
}
