// SPDX-License-Identifier: GPL-2.0-only
//! Wire requests for derived assemblies, shrinkwraps, substitutes, and flexible children.
use crate::wire_fixture::{ASSEMBLY, WireAssembly, at, position};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

/// The identity of the assembly that the tests derive from.
const SOURCE: u64 = 7;

fn with_source() -> WireAssembly {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3], [1.0, 0.0, 0.0]]);
    assembly.sources.revisions.insert(SOURCE, "first".into());
    assembly
}

fn status(assembly: &mut WireAssembly, id: u64) -> DeriveStatusResult {
    assembly.call(METHOD_ASSEMBLY_DERIVE_STATUS, json!({"id": id}))
}

fn derive(assembly: &mut WireAssembly, source: u64) -> FeatureDetail {
    let request = json!({"source": source});
    let created: FeatureDetailResult = assembly.call(METHOD_ASSEMBLY_DERIVE_CREATE, request);
    created.feature
}

#[test]
fn a_derived_assembly_is_out_of_date_until_its_update() {
    let mut assembly = with_source();
    let id = derive(&mut assembly, SOURCE).feature_info.id;
    let fresh = status(&mut assembly, id);
    assert!(fresh.linked && !fresh.out_of_date);
    assert_eq!(fresh.source_document, "doc:7");
    assembly.sources.revisions.insert(SOURCE, "second".into());
    let old = status(&mut assembly, id);
    assert!(old.out_of_date);
    let revisions = [old.saved_revision, old.current_revision];
    assert_eq!(revisions, ["first", "second"]);
    let updated: DeriveStatusResult =
        assembly.call(METHOD_ASSEMBLY_DERIVE_UPDATE, json!({"id": id}));
    assert!(!updated.out_of_date);
    assert_eq!(updated.saved_revision, "second");
    assert_eq!(status(&mut assembly, id), updated);
}

#[test]
fn a_broken_link_does_not_follow_its_source() {
    let mut assembly = with_source();
    let id = derive(&mut assembly, SOURCE).feature_info.id;
    let request = json!({"id": id});
    let broken: FeatureDetailResult = assembly.call(METHOD_ASSEMBLY_DERIVE_BREAK_LINK, &request);
    assert_eq!(broken.feature.feature_info.id, id);
    assembly.sources.revisions.insert(SOURCE, "second".into());
    let kept = status(&mut assembly, id);
    assert!(!kept.linked && !kept.out_of_date);
    assert_eq!(kept.current_revision, "first");
    let refused = assembly.refusal(METHOD_ASSEMBLY_DERIVE_UPDATE, request);
    assert!(refused.contains("broken link"), "{refused}");
}

#[test]
fn a_derive_of_the_same_assembly_follows_its_own_edits() {
    let mut assembly = with_source();
    let id = derive(&mut assembly, ASSEMBLY).feature_info.id;
    assert!(!status(&mut assembly, id).out_of_date);
    assembly
        .document
        .set_occurrence_suppressed(2, true)
        .unwrap();
    assert!(status(&mut assembly, id).out_of_date);
    let updated: DeriveStatusResult =
        assembly.call(METHOD_ASSEMBLY_DERIVE_UPDATE, json!({"id": id}));
    assert_eq!(status(&mut assembly, id), updated);
}

#[test]
fn a_derive_needs_an_open_source_and_a_known_record() {
    let mut assembly = with_source();
    let create = [
        METHOD_ASSEMBLY_DERIVE_CREATE,
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
    ];
    for method in create {
        let refused = assembly.refusal(method, json!({"source": 0}));
        assert!(refused.contains("non-zero source document"), "{refused}");
        let refused = assembly.refusal(method, json!({"source": 42}));
        assert!(refused.contains("got 42"), "{refused}");
    }
    let known = [
        METHOD_ASSEMBLY_DERIVE_STATUS,
        METHOD_ASSEMBLY_DERIVE_UPDATE,
        METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
    ];
    for method in known {
        let refused = assembly.refusal(method, json!({"id": 5}));
        assert!(refused.contains("existing derive id, got 5"), "{refused}");
    }
}

fn shrinkwrap(patch: bool) -> Value {
    json!({
        "source": SOURCE, "removeStyle": 1, "envelopeStyle": 2,
        "minPartVolume": 2.5, "maxHoleDiameter": 1.5, "patchHoles": patch,
    })
}

#[test]
fn a_shrinkwrap_shows_its_values_and_the_hole_size_only_with_patches() {
    let mut assembly = with_source();
    for (patch, hole) in [(true, 1.5), (false, 0.0)] {
        let request = shrinkwrap(patch);
        let created: FeatureDetailResult =
            assembly.call(METHOD_ASSEMBLY_SHRINKWRAP_CREATE, request);
        assert_eq!(created.feature.feature_info.kind, "shrinkwrap");
        let scalars = created.feature.scalars.unwrap().into_iter();
        let values: Vec<_> = scalars.map(|s| (s.label, s.value)).collect();
        let expected = [
            ("minPartVolume", 2.5),
            ("maxHoleDiameter", hole),
            ("removeStyle", 1.0),
            ("envelopeStyle", 2.0),
        ];
        assert_eq!(
            values,
            expected.map(|(label, value)| (label.to_owned(), value))
        );
    }
}

#[test]
fn a_shrinkwrap_refuses_unknown_styles_and_negative_sizes() {
    let mut assembly = with_source();
    let cases = [
        ("removeStyle", json!(9), "removeStyle, got 9"),
        ("envelopeStyle", json!(9), "envelopeStyle, got 9"),
        ("minPartVolume", json!(-1.0), "got (-1, 1.5)"),
        ("maxHoleDiameter", json!(-2.0), "got (2.5, -2)"),
    ];
    for (field, value, expected) in cases {
        let mut request = shrinkwrap(true);
        request[field] = value;
        let refused = assembly.refusal(METHOD_ASSEMBLY_SHRINKWRAP_CREATE, request);
        assert!(refused.contains(expected), "{expected}: {refused}");
    }
}

#[test]
fn a_substitute_replaces_its_sources_by_one_component() {
    let mut assembly = with_source();
    let mut request = SubstituteComponentsArgs {
        sources: Some(vec![1, 2]),
        document: SOURCE,
        name: "Simple".into(),
        transform: at(3.0, 0.0, 0.0),
    };
    let added: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SUBSTITUTE, &request);
    let added = added.occurrence;
    assert!(added.substitute && !added.suppressed);
    assert_eq!(position(&added), [3.0, 0.0, 0.0]);
    let suppressed = [1, 2].map(|id| assembly.component(id).suppressed);
    assert_eq!(suppressed, [true, true]);
    request.name = "  ".into();
    let refused = assembly.refusal(METHOD_ASSEMBLY_SUBSTITUTE, request);
    assert!(refused.contains("non-empty substitute name"), "{refused}");
}

#[test]
fn a_flexible_child_keeps_its_own_placement() {
    let mut assembly = with_source();
    let mut request = SetFlexibleChildArgs {
        occurrence: 2,
        child: " Arm:1 ".into(),
        transform: at(0.0, 4.0, 0.0),
    };
    let changed: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD, &request);
    assert!(changed.occurrence.flexible);
    let row = assembly.document.find_occurrence(2).unwrap();
    assert_eq!(row.child_transforms["Arm:1"][7], 4.0);
    request.child = " ".into();
    let refused = assembly.refusal(METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD, request);
    assert!(
        refused.contains("non-empty child occurrence name"),
        "{refused}"
    );
}
