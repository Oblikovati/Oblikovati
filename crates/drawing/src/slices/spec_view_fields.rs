// SPDX-License-Identifier: GPL-2.0-only
//! The panel fields of the view commands (#4399).
//!
//! The clicks on the sheet fill the selection fields from the first to the last. The id of a field
//! tells the host what to look for: `parent` and `view` need a view, `edge` needs a straight curve,
//! `profile` and the fields with `sketch` need a sketch, `depth_hole` needs a circle, `part` needs
//! an edge, and each other field needs a location.

use super::spec::{FieldBlueprint, FieldLook, SectionBlueprint};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::Dimension;

/// The label of a view style that has the name `api` in the API.
pub(super) fn label_of_style(api: &str) -> Option<&'static str> {
    let found = STYLES.iter().find(|(_, name)| *name == api);
    found.map(|(label, _)| *label)
}

/// The view styles of a panel with their names in the API.
pub(super) const STYLES: [(&str, &str); 6] = [
    ("From Base", "fromBase"),
    ("Hidden Line", "hiddenLine"),
    ("Hidden Line Removed", "hiddenLineRemoved"),
    ("Wireframe", "wireframe"),
    ("Shaded", "shaded"),
    ("Shaded with Hidden Lines", "shadedHiddenLine"),
];
const STYLE_LABELS: &[&str] = &labels();
/// The style of the parent is not in the list, because a check box takes it.
const OWN_STYLE_LABELS: &[&str] = STYLE_LABELS.split_at(1).1;

const fn labels() -> [&'static str; STYLES.len()] {
    let mut labels = [""; STYLES.len()];
    let mut index = 0;
    while index < STYLES.len() {
        labels[index] = STYLES[index].0;
        index += 1;
    }
    labels
}

const fn pick(id: &'static str, label: &'static str) -> FieldBlueprint {
    FieldBlueprint::selector(id, label, SelectorKind::AnyEntity, 1, Some(1))
}

pub(super) const fn millimetres(
    id: &'static str,
    label: &'static str,
    default: &'static str,
) -> FieldBlueprint {
    FieldBlueprint::quantity(id, label, Dimension::Unitless, default)
}

const PARENT: FieldBlueprint = pick("parent", "Parent View");
const LOCATION: FieldBlueprint = pick("location", "Placement");
const TARGET: FieldBlueprint = pick("view", "Target View");
const NAME: FieldBlueprint = FieldBlueprint::text("name", "View Identifier");
const FILE: FieldBlueprint = FieldBlueprint::text("model", "File");
const STYLE: FieldBlueprint =
    FieldBlueprint::choice("style", "Style", OWN_STYLE_LABELS, "Hidden Line");
const STYLE_LINK: FieldBlueprint = FieldBlueprint::toggle("style_link", "Style from Base", true);
const SCALE: FieldBlueprint = FieldBlueprint::text("scale", "Scale");
const SCALE_LINK: FieldBlueprint = FieldBlueprint::toggle("scale_link", "Scale from Base", true);
/// A detail is larger than its parent, thus it starts with its own scale.
const OWN_SCALE: FieldBlueprint = FieldBlueprint::toggle("scale_link", "Scale from Base", false);
const LABEL: FieldBlueprint = FieldBlueprint::toggle("label", "Show View Label", false);
/// The label of a section or of a detail tells the reader which callout it belongs to.
const SHOWN_LABEL: FieldBlueprint = FieldBlueprint::toggle("label", "Show View Label", true);
/// The Format Text window changes the text of the label.
const LABEL_TEXT: FieldBlueprint =
    FieldBlueprint::text("label_text", "Label Text").with_look(FieldLook::Hidden);
const LABEL_RUNS: FieldBlueprint =
    FieldBlueprint::text("label_runs", "Label Format").with_look(FieldLook::Hidden);
const MODEL_STATE: FieldBlueprint =
    FieldBlueprint::choice("model_state", "Model State", CURRENT, "Current");
const DESIGN_VIEW: FieldBlueprint =
    FieldBlueprint::choice("design_view", "Design View", CURRENT, "Current");
/// The sheet shows the model as it is open now; it cannot show a different state.
const CURRENT: &[&str] = &["Current"];

/// The fields that the sheet cannot follow. The user sees their values and cannot change them.
pub(super) const FIXED_FIELDS: &[&str] = &[
    "model_state",
    "design_view",
    "threads",
    "interference",
    "surfaces",
    "meshes",
    "work_features",
    "model_dimensions",
    "method",
    "cut_edges",
    "view_projection",
    "attach_fence",
];

const THREADS: FieldBlueprint = FieldBlueprint::toggle("threads", "Thread Feature", false);
const TANGENT: FieldBlueprint = FieldBlueprint::toggle("tangent", "Tangent Edges", true);
const INTERFERENCE: FieldBlueprint =
    FieldBlueprint::toggle("interference", "Interference Edges", false);
/// A fixed view keeps the model at its place on the sheet when the size of the model changes.
const JUSTIFICATION: FieldBlueprint = FieldBlueprint::choice(
    "justification",
    "View Justification",
    &["Centered", "Fixed"],
    "Centered",
);

const DISPLAY_OPTIONS: SectionBlueprint = SectionBlueprint::new(
    "display_options",
    "Display Options",
    &[THREADS, TANGENT, INTERFERENCE, JUSTIFICATION],
)
.closed();

const PROJECTED_DISPLAY_OPTIONS: SectionBlueprint = SectionBlueprint::new(
    "display_options",
    "Display Options",
    &[
        THREADS,
        TANGENT,
        INTERFERENCE,
        FieldBlueprint::toggle("align_base", "Align to Base", true),
        FieldBlueprint::toggle("definition_base", "Definition in Base View", true),
        FieldBlueprint::toggle("orientation_base", "Orientation from Base", true),
        JUSTIFICATION,
    ],
)
.closed();

const RECOVERY_OPTIONS: SectionBlueprint = SectionBlueprint::new(
    "recovery_options",
    "Recovery Options",
    &[
        FieldBlueprint::toggle("surfaces", "Include Surface Bodies", false),
        FieldBlueprint::toggle("meshes", "Include Mesh Bodies", false),
        FieldBlueprint::toggle("work_features", "Include Work Features", false),
        FieldBlueprint::toggle("model_dimensions", "Include Model Dimensions", false),
    ],
)
.closed();

pub(super) const BASE_VIEW_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new(
        "base_view",
        "Component",
        &[
            FILE,
            MODEL_STATE,
            DESIGN_VIEW,
            FieldBlueprint::choice(
                "orientation",
                "Orientation",
                &["Front", "Back", "Top", "Bottom", "Left", "Right", "Iso"],
                "Front",
            ),
            STYLE,
            FieldBlueprint::quantity("scale", "Scale", Dimension::Unitless, "1:1"),
            NAME,
            LABEL,
            LABEL_TEXT,
            LABEL_RUNS,
            // After the base view has its place, each click adds a view in line with it.
            FieldBlueprint::selector(
                "projected",
                "Projected Views",
                SelectorKind::AnyEntity,
                0,
                None,
            ),
            pick("placement", "Sheet Location"),
        ],
    ),
    DISPLAY_OPTIONS,
    RECOVERY_OPTIONS,
];

pub(super) const PROJECTED_VIEW_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new(
        "derived_view",
        "Projected View",
        &[
            PARENT,
            // Each click makes one more view of the same parent.
            FieldBlueprint::selector("location", "Placement", SelectorKind::AnyEntity, 1, None),
            FILE,
            MODEL_STATE,
            STYLE,
            STYLE_LINK,
            SCALE,
            SCALE_LINK,
            NAME,
            LABEL,
            LABEL_TEXT,
            LABEL_RUNS,
        ],
    ),
    PROJECTED_DISPLAY_OPTIONS,
];

const SECTION_DEPTH: FieldBlueprint =
    FieldBlueprint::choice("depth", "Section Depth", &["Full", "Distance"], "Full");
const DEPTH_MM: FieldBlueprint = millimetres("depth_mm", "Distance (mm)", "10");
const INCLUDE_SLICE: FieldBlueprint =
    FieldBlueprint::toggle("include_slice", "Include Slice", false);
const WHOLE_SLICE: FieldBlueprint =
    FieldBlueprint::toggle("only_cut", "Slice The Whole Part", false);
/// The sheet turns no part of a section into the plane of the view.
const METHOD: FieldBlueprint =
    FieldBlueprint::choice("method", "Method", &["Projected", "Aligned"], "Projected");
const CUT_EDGES: FieldBlueprint =
    FieldBlueprint::choice("cut_edges", "Cut Edges", &["Smooth", "Jagged"], "Smooth");
const PROJECTION: FieldBlueprint = FieldBlueprint::choice(
    "view_projection",
    "View Projection",
    &["Projected", "Aligned"],
    "Projected",
);

pub(super) const SECTION_VIEW_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new(
        "derived_view",
        "Section View",
        &[
            PARENT,
            pick("start", "Start of Cutting Line"),
            pick("end", "End of Cutting Line"),
            LOCATION,
            FILE,
            NAME,
            SCALE,
            SCALE_LINK,
            STYLE,
            STYLE_LINK,
            SHOWN_LABEL,
            LABEL_TEXT,
            LABEL_RUNS,
            FieldBlueprint::choice("line", "Section Type", &["Full", "Half", "Stepped"], "Full"),
            FieldBlueprint::toggle("reverse", "Reverse Direction", false),
            // The points of the line after its first two; the clicks on the sheet give them.
            FieldBlueprint::text("bends", "Further Points").with_look(FieldLook::Hidden),
        ],
    ),
    SectionBlueprint::new(
        "section",
        "Section",
        &[
            SECTION_DEPTH,
            DEPTH_MM,
            INCLUDE_SLICE,
            WHOLE_SLICE,
            METHOD,
            CUT_EDGES,
            PROJECTION,
        ],
    ),
    DISPLAY_OPTIONS,
];

/// The values of a section that the menu of its cutting line opens.
pub(super) const SECTION_PROPERTIES: &[SectionBlueprint] = &[SectionBlueprint::new(
    "section",
    "Section",
    &[
        SECTION_DEPTH,
        DEPTH_MM,
        INCLUDE_SLICE,
        WHOLE_SLICE,
        METHOD,
        CUT_EDGES,
    ],
)];

pub(super) const SECTION_ARROWHEAD: &[SectionBlueprint] = &[SectionBlueprint::new(
    "arrowhead",
    "Cutting Line",
    &[FieldBlueprint::choice(
        "arrowhead",
        "Arrowhead",
        &["By Style", "Open", "Closed", "Filled", "Circle", "None"],
        "By Style",
    )],
)];

const FENCE: FieldBlueprint = FieldBlueprint::choice(
    "fence",
    "Fence Shape",
    &["Circular", "Rectangular"],
    "Circular",
);
const CUTOUT: FieldBlueprint =
    FieldBlueprint::choice("cutout", "Cutout Shape", &["Irregular", "Smooth"], "Smooth");
/// A fence always stays at its place in the parent, thus the user cannot attach it to a point.
const ATTACH_FENCE: FieldBlueprint = FieldBlueprint::toggle("attach_fence", "Attach Fence", false);
const FULL_BOUNDARY: FieldBlueprint =
    FieldBlueprint::toggle("full_boundary", "Display Full Detail Boundary", true);
const CONNECTION_LINE: FieldBlueprint =
    FieldBlueprint::toggle("connection_line", "Display Connection Line", false);

/// The values of a detail that the menu of its fence opens.
pub(super) const DETAIL_PROPERTIES: &[SectionBlueprint] = &[SectionBlueprint::new(
    "detail",
    "Detail",
    &[FENCE, CUTOUT, ATTACH_FENCE, FULL_BOUNDARY, CONNECTION_LINE],
)];

pub(super) const DETAIL_VIEW_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new(
        "derived_view",
        "Detail View",
        &[
            PARENT,
            pick("center", "Fence Center"),
            pick("rim", "Point on the Fence"),
            LOCATION,
            FILE,
            NAME,
            SCALE,
            OWN_SCALE,
            STYLE,
            STYLE_LINK,
            SHOWN_LABEL,
            LABEL_TEXT,
            LABEL_RUNS,
            FENCE,
            CUTOUT,
            ATTACH_FENCE,
            FULL_BOUNDARY,
            CONNECTION_LINE,
        ],
    ),
    DISPLAY_OPTIONS,
];

pub(super) const AUXILIARY_VIEW_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new(
        "derived_view",
        "Auxiliary View",
        &[
            PARENT,
            pick("edge", "Edge"),
            LOCATION,
            FILE,
            STYLE,
            STYLE_LINK,
            SCALE,
            SCALE_LINK,
            NAME,
            LABEL,
            LABEL_TEXT,
            LABEL_RUNS,
        ],
    ),
    DISPLAY_OPTIONS,
];

pub(super) const BREAK_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint::new(
    "view_modifier",
    "Break",
    &[
        TARGET,
        pick("start", "Start of Break"),
        pick("end", "End of Break"),
        FieldBlueprint::choice(
            "orientation",
            "Orientation",
            &["Horizontal", "Vertical"],
            "Horizontal",
        )
        .with_look(FieldLook::Radio),
        FieldBlueprint::choice(
            "break_style",
            "Style",
            &["Rectangular", "Structural"],
            "Structural",
        )
        .with_look(FieldLook::Radio),
        millimetres("display", "Display", "1"),
        millimetres("gap", "Gap (mm)", "5"),
        FieldBlueprint::choice("symbols", "Symbols", &["1", "2", "3"], "1"),
        FieldBlueprint::toggle("propagate", "Propagate to parent view", false),
    ],
)];

/// The depth types of a break-out, and the field that each one needs.
pub(super) const DEPTH_PICKS: [(&str, &str); 4] = [
    ("From Point", "depth_point"),
    ("To Sketch", "depth_sketch"),
    ("To Hole", "depth_hole"),
    ("Through Part", "part"),
];

pub(super) const BREAK_OUT_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new(
        "view_modifier",
        "Boundary",
        &[TARGET, pick("profile", "Profile")],
    ),
    SectionBlueprint::new(
        "depth",
        "Depth",
        &[
            FieldBlueprint::choice(
                "depth",
                "Depth Type",
                &["From Point", "To Sketch", "To Hole", "Through Part"],
                "From Point",
            ),
            pick("depth_point", "Depth Point"),
            pick("depth_sketch", "Depth Sketch"),
            pick("depth_hole", "Depth Hole"),
            pick("part", "Part"),
            millimetres("depth_mm", "Depth", "0.000"),
        ],
    ),
    SectionBlueprint::new(
        "display",
        "Display",
        &[
            FieldBlueprint::toggle("all_parts", "Section All Parts", false),
            FieldBlueprint::toggle("within", "Components within the section cut", false),
            MODEL_KIND,
        ],
    ),
];

/// The host tells the panel if the view shows a part or an assembly.
const MODEL_KIND: FieldBlueprint =
    FieldBlueprint::text("model_kind", "Model Type").with_look(FieldLook::Hidden);

pub(super) const SLICE_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new("view_modifier", "View", &[TARGET]),
    SectionBlueprint::new(
        "slice_line",
        "Slice Line Geometry",
        &[
            pick("line_sketch", "Select Sketch"),
            FieldBlueprint::toggle("whole_part", "Slice The Whole Part", false),
        ],
    ),
];

pub(super) const CENTERLINE_SECTIONS: &[SectionBlueprint] =
    &[SectionBlueprint::new("annotation", "Annotation", &[TARGET])];

/// A model of the drawing has only its primary state and its primary design view.
const PRIMARY: &[&str] = &["Primary"];

pub(super) const OVERLAY_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint::new(
        "view_modifier",
        "Component",
        &[
            TARGET,
            FieldBlueprint::choice("state", "Model State", PRIMARY, "Primary"),
            FieldBlueprint::choice("representation", "Design View", PRIMARY, "Primary"),
            NAME,
            FieldBlueprint::toggle("label", "Label", true),
            LABEL_TEXT,
            LABEL_RUNS,
        ],
    ),
    SectionBlueprint::new(
        "display",
        "Display",
        &[
            FieldBlueprint::choice("style", "Style", OWN_STYLE_LABELS, "Hidden Line"),
            FieldBlueprint::choice("layer", "Layer", &["As Overlay", "As Parts"], "As Overlay"),
            FieldBlueprint::toggle("tangent", "Tangent Edges", false),
            FieldBlueprint::toggle("foreshortened", "Foreshortened", false),
            FieldBlueprint::toggle("work_features", "User Work Features", false),
        ],
    ),
];
