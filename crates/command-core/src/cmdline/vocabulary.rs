// SPDX-License-Identifier: GPL-2.0-only
//! Canonical Command Window vocabulary covering the Go Command Manual and Unified Surfacing.
use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::{vocab_env, vocab_part, vocab_sketch, vocab_surfacing};

/// High-level manual category grouping commands in `HELP` and generated documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CommandCategory {
    Sketch2D,
    Sketch3D,
    PartCreate,
    PartModify,
    Surface,
    WorkPlane,
    MoldFreeformMesh,
    SheetMetal,
    Assembly,
    Drawing,
    Manage,
    View,
    Application,
}

impl CommandCategory {
    /// Human-readable section heading matching the Command Manual.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sketch2D => "Sketch — draw & modify",
            Self::Sketch3D => "Sketch — 3D",
            Self::PartCreate => "Part — create",
            Self::PartModify => "Part — modify",
            Self::Surface => "Surfaces",
            Self::WorkPlane => "Work planes",
            Self::MoldFreeformMesh => "Mold, freeform & mesh",
            Self::SheetMetal => "Sheet metal",
            Self::Assembly => "Assembly",
            Self::Drawing => "Drawing",
            Self::Manage => "Manage",
            Self::View => "View & visual styles",
            Self::Application => "Application & files",
        }
    }
}

/// Authoring context where a command is primarily available (used for autocomplete ranking).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CommandContext {
    #[default]
    Global,
    Part,
    Sketch2D,
    Sketch3D,
    Assembly,
    Drawing,
    SheetMetal,
}

impl CommandContext {
    /// Short badge label shown next to autocomplete candidates.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Global => "Global",
            Self::Part => "Part",
            Self::Sketch2D => "Sketch",
            Self::Sketch3D => "Sketch3D",
            Self::Assembly => "Assembly",
            Self::Drawing => "Drawing",
            Self::SheetMetal => "SheetMetal",
        }
    }
}

/// One canonical command entry in the built-in vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    pub action_id: &'static str,
    pub canonical: &'static str,
    pub aliases: &'static [&'static str],
    pub category: CommandCategory,
    pub context: CommandContext,
    pub summary: &'static str,
    pub example: &'static str,
}

impl CommandSpec {
    pub(super) const fn new(
        action_id: &'static str,
        canonical: &'static str,
        aliases: &'static [&'static str],
        category: CommandCategory,
        context: CommandContext,
        summary: &'static str,
        example: &'static str,
    ) -> Self {
        Self {
            action_id,
            canonical,
            aliases,
            category,
            context,
            summary,
            example,
        }
    }
}

/// Indexed many-to-one lookup table from uppercase command words/aliases to `CommandSpec`.
#[derive(Debug)]
pub struct CommandVocabulary {
    entries: Vec<CommandSpec>,
    word_to_index: BTreeMap<String, usize>,
    action_to_index: BTreeMap<&'static str, usize>,
}

static DEFAULT_VOCABULARY: OnceLock<CommandVocabulary> = OnceLock::new();

impl CommandVocabulary {
    /// Access the process-wide validated default vocabulary; example: `CommandVocabulary::default_vocabulary().resolve("LINE")`.
    pub fn default_vocabulary() -> &'static Self {
        DEFAULT_VOCABULARY.get_or_init(Self::build_default)
    }

    fn build_default() -> Self {
        let mut entries = Vec::new();
        entries.extend_from_slice(vocab_sketch::SKETCH_2D_COMMANDS);
        entries.extend_from_slice(vocab_sketch::SKETCH_3D_COMMANDS);
        entries.extend_from_slice(vocab_part::PART_AND_SURFACE_COMMANDS);
        entries.extend_from_slice(vocab_surfacing::UNIFIED_SURFACING_COMMANDS);
        entries.extend_from_slice(vocab_env::ENV_AND_APP_COMMANDS);
        Self::from_specs(entries)
    }

    fn from_specs(entries: Vec<CommandSpec>) -> Self {
        let mut word_to_index = BTreeMap::new();
        let mut action_to_index = BTreeMap::new();
        for (idx, spec) in entries.iter().enumerate() {
            action_to_index.entry(spec.action_id).or_insert(idx);
            insert_word(&mut word_to_index, spec.canonical, idx);
            for alias in spec.aliases {
                insert_word(&mut word_to_index, alias, idx);
            }
        }
        Self {
            entries,
            word_to_index,
            action_to_index,
        }
    }

    /// Return all registered command specs; example: `vocab.entries().len()`.
    pub fn entries(&self) -> &[CommandSpec] {
        &self.entries
    }

    /// Resolve a typed command word or alias (case-insensitive); example: `vocab.resolve("rec")`.
    pub fn resolve(&self, word: &str) -> Option<&CommandSpec> {
        let key = word.trim().to_ascii_uppercase();
        let idx = *self.word_to_index.get(&key)?;
        self.entries.get(idx)
    }

    /// Look up a spec by its canonical action ID; example: `vocab.by_action_id("Create.Extrude")`.
    pub fn by_action_id(&self, action_id: &str) -> Option<&CommandSpec> {
        let idx = *self.action_to_index.get(action_id)?;
        self.entries.get(idx)
    }

    /// Return the canonical UPPERCASE word for an action ID; example: `vocab.canonical_word("edit.undo")`.
    pub fn canonical_word(&self, action_id: &str) -> Option<&'static str> {
        self.by_action_id(action_id).map(|spec| spec.canonical)
    }

    /// Return ranked autocomplete matches for `prefix`, boosting exact and active-context matches.
    /// Example: `vocab.completions("RE", Some(CommandContext::Sketch2D))`.
    pub fn completions(
        &self,
        prefix: &str,
        active_context: Option<CommandContext>,
    ) -> Vec<&CommandSpec> {
        let needle = prefix.trim().to_ascii_uppercase();
        if needle.is_empty() {
            return Vec::new();
        }
        let mut ranked: Vec<_> = self
            .entries
            .iter()
            .filter_map(|s| rank_spec(s, &needle, active_context))
            .collect();
        ranked.sort_by_key(|&(m, c, s)| (m, c, s.canonical));
        ranked.into_iter().map(|(_, _, spec)| spec).collect()
    }

    /// Format help lines for `HELP` or `HELP <command>`; example: `vocab.help_lines(Some("LINE"))`.
    pub fn help_lines(&self, query: Option<&str>) -> Vec<String> {
        if let Some(word) = query.map(str::trim).filter(|s| !s.is_empty()) {
            return self.help_lines_for_word(word);
        }
        vec![
            format!(
                "Command Bar ({} commands): type a command word (e.g. LINE, EXTRUDE, SURFSKIN, ZOOM, UNDO) or HELP <command>.",
                self.entries.len()
            ),
            "Built-ins: HELP [cmd], CLEAR, HISTORY, STATUS | Press Tab to autocomplete, Up/Down for history, Enter to submit/repeat, Esc to cancel.".into(),
        ]
    }

    fn help_lines_for_word(&self, word: &str) -> Vec<String> {
        if let Some(spec) = self.resolve(word) {
            return format_spec_help(spec);
        }
        let matches = self.completions(word, None);
        if !matches.is_empty() {
            let names: Vec<&str> = matches.iter().take(12).map(|s| s.canonical).collect();
            return vec![format!(
                "No exact command {word:?}. Matches: {}",
                names.join(", ")
            )];
        }
        vec![format!("No command matching {word:?}.")]
    }

    /// Render a Markdown Command Manual grouped by category; example: `vocab.render_manual()`.
    pub fn render_manual(&self) -> String {
        let mut grouped: BTreeMap<CommandCategory, Vec<&CommandSpec>> = BTreeMap::new();
        for spec in &self.entries {
            grouped.entry(spec.category).or_default().push(spec);
        }
        let mut out = String::from("# Command manual\n");
        for (category, mut specs) in grouped {
            specs.sort_by_key(|s| s.canonical);
            append_manual_section(&mut out, category, &specs);
        }
        out
    }
}

fn insert_word(map: &mut BTreeMap<String, usize>, word: &str, idx: usize) {
    let upper = word.to_ascii_uppercase();
    if upper.chars().count() >= 2 {
        map.entry(upper).or_insert(idx);
    }
}

fn format_spec_help(spec: &CommandSpec) -> Vec<String> {
    let aliases = if spec.aliases.is_empty() {
        "none".to_owned()
    } else {
        spec.aliases.join(", ")
    };
    vec![
        format!(
            "{} [{} / {}] — {}",
            spec.canonical,
            spec.category.label(),
            spec.context.label(),
            spec.summary
        ),
        format!("Aliases: {aliases} | Example: {}", spec.example),
    ]
}

fn append_manual_section(out: &mut String, category: CommandCategory, specs: &[&CommandSpec]) {
    out.push_str(&format!("\n## {}\n\n", category.label()));
    out.push_str("| Command | Aliases | Context | Description | Example |\n");
    out.push_str("| --- | --- | --- | --- | --- |\n");
    for spec in specs {
        let aliases = format_manual_aliases(spec.aliases);
        out.push_str(&format!(
            "| `{}` | {} | {} | {} | `{}` |\n",
            spec.canonical,
            aliases,
            spec.context.label(),
            spec.summary,
            spec.example
        ));
    }
}

fn format_manual_aliases(aliases: &[&str]) -> String {
    if aliases.is_empty() {
        return "—".to_owned();
    }
    aliases
        .iter()
        .map(|a| format!("`{a}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn rank_spec<'a>(
    spec: &'a CommandSpec,
    needle: &str,
    active: Option<CommandContext>,
) -> Option<(u8, u8, &'a CommandSpec)> {
    Some((
        match_rank(spec, needle)?,
        context_rank(spec.context, active),
        spec,
    ))
}

fn match_rank(spec: &CommandSpec, needle: &str) -> Option<u8> {
    if spec.canonical == needle {
        Some(0)
    } else if spec.aliases.iter().any(|a| a.eq_ignore_ascii_case(needle)) {
        Some(1)
    } else if spec.canonical.starts_with(needle) {
        Some(2)
    } else if spec
        .aliases
        .iter()
        .any(|a| a.to_ascii_uppercase().starts_with(needle))
    {
        Some(3)
    } else if spec.canonical.contains(needle) {
        Some(4)
    } else {
        None
    }
}

fn context_rank(spec_ctx: CommandContext, active: Option<CommandContext>) -> u8 {
    match active {
        Some(ctx) if spec_ctx == ctx => 0,
        Some(_) if spec_ctx == CommandContext::Global => 1,
        Some(_) => 2,
        None => 0,
    }
}
