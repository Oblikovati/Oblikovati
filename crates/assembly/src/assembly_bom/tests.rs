// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn sample_components() -> Vec<BomSourceComponent> {
    vec![
        BomSourceComponent {
            occurrence_name: "BOMPart1:1".into(),
            component_path: "part-1.opd".into(),
            part_number: "BOM-Part-Long-01".into(),
            stock_number: "STK-01".into(),
            description: "First component".into(),
            revision: "A".into(),
            bom_structure: "Normal".into(),
            unit_qty: "Each".into(),
            qty: 1,
            ..Default::default()
        },
        BomSourceComponent {
            occurrence_name: "BOMPart2:1".into(),
            component_path: "part-2.opd".into(),
            part_number: "BOM-Part-02".into(),
            qty: 1,
            ..Default::default()
        },
        BomSourceComponent {
            occurrence_name: "BOMPart3:1".into(),
            component_path: "part-3.opd".into(),
            part_number: "BOM-Part-03".into(),
            qty: 1,
            ..Default::default()
        },
    ]
}

#[test]
fn structured_and_parts_only_number_and_roll_up_rows() {
    let mut components = sample_components();
    components.push(BomSourceComponent {
        occurrence_name: "BOMPart2:2".into(),
        component_path: "part-2.opd".into(),
        part_number: "BOM-Part-02".into(),
        qty: 1,
        ..Default::default()
    });
    let structured = build_structured_rows(&components, &StructuredViewProperties::default());
    assert_eq!(structured.len(), 3);
    assert_eq!(structured[0].item, "1");
    assert_eq!(structured[1].item, "2");
    assert_eq!(structured[1].qty, 2);
    assert_eq!(structured[2].item, "3");

    let parts_only = build_parts_only_rows(&components, &PartsOnlyViewProperties::default());
    assert_eq!(parts_only.len(), 3);
    assert_eq!(parts_only[1].qty, 2);
}

#[test]
fn alpha_renumbering_rejects_numeric_start_and_accepts_letters() {
    let components = sample_components();
    let mut props = PartsOnlyViewProperties::default();
    let mut rows = build_parts_only_rows(&components, &props);
    props.numbering = BomNumberingKind::Alpha;
    props.alpha_case = BomAlphaCase::Lower;

    let error = renumber_rows(&mut rows, None, &props, "1", "1").unwrap_err();
    assert!(error.contains("cannot be evaluated"));
    assert_eq!(rows[0].item, "1");

    renumber_rows(&mut rows, None, &props, "a", "1").unwrap();
    assert_eq!(
        rows.iter().map(|r| r.item.as_str()).collect::<Vec<_>>(),
        vec!["a", "b", "c"]
    );
}

#[test]
fn sort_orders_by_part_number_descending() {
    let mut rows = build_parts_only_rows(&sample_components(), &PartsOnlyViewProperties::default());
    let mut spec = BomSortSpec::default();
    spec.keys[0] = BomSortKey {
        column: Some(BomColumnId::PartNumber),
        direction: BomSortDirection::Descending,
    };
    sort_rows(&mut rows, &spec);
    assert_eq!(
        rows.iter()
            .map(|r| r.part_number.as_str())
            .collect::<Vec<_>>(),
        vec!["BOM-Part-Long-01", "BOM-Part-03", "BOM-Part-02"]
    );
}

#[test]
fn tsv_export_omits_unchecked_columns() {
    let rows = build_parts_only_rows(&sample_components(), &PartsOnlyViewProperties::default());
    let mut options = BomExportOptions::default();
    for (col, enabled) in &mut options.columns {
        if *col == BomColumnId::Thumbnail {
            *enabled = false;
        }
    }
    let tsv = format_bom_tsv(&rows, &options);
    let header = tsv.lines().next().unwrap();
    assert!(!header.contains("Thumbnail"));
    assert!(header.contains("Part Number"));
}
