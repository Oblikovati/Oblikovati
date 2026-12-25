// SPDX-License-Identifier: GPL-2.0-only
use crate::{AssemblyDocument, identity_transform};
use oblikovati_command_core::{BillChange, BillComponent, BillTable, BillView, BillViewSettings};
use oblikovati_foundation::DocumentId;

fn part(key: &str, structure: &str) -> BillComponent {
    BillComponent {
        key: key.into(),
        structure: structure.into(),
        texts: [("Part Number".to_owned(), key.to_uppercase())].into(),
        ..BillComponent::default()
    }
}

fn assembly(key: &str, structure: &str, children: Vec<BillComponent>) -> BillComponent {
    BillComponent {
        is_assembly: true,
        children,
        ..part(key, structure)
    }
}

/// Two bolts, a frame of two plates and a bolt, a phantom kit with a nut, a bought motor of one
/// rotor, and a skeleton that only shows sizes.
fn machine() -> Vec<BillComponent> {
    let plate = || part("plate", "Normal");
    let frame = vec![plate(), plate(), part("bolt", "Normal")];
    vec![
        part("bolt", "Normal"),
        assembly("frame", "Normal", frame),
        assembly("kit", "Phantom", vec![part("nut", "Normal")]),
        part("bolt", "Normal"),
        assembly("motor", "Purchased", vec![part("rotor", "Normal")]),
        part("skeleton", "Reference"),
    ]
}

struct Bench {
    document: AssemblyDocument,
    components: Vec<BillComponent>,
}

impl Bench {
    fn new(components: Vec<BillComponent>) -> Self {
        let id = DocumentId::new(1).unwrap();
        let document = AssemblyDocument::new(id, "Machine");
        Self {
            document,
            components,
        }
    }

    fn table(&self, view: BillView) -> BillTable {
        self.document.bill_table(&self.components, view)
    }

    fn change(&mut self, change: &BillChange) -> Result<(), String> {
        let done = self.document.change_bill(&self.components, change);
        done.map_err(|cause| cause.to_string())
    }

    fn set(&mut self, view: BillView, change: impl FnOnce(&mut BillViewSettings)) {
        let mut settings = self.table(view).settings_of(view).clone();
        settings.enabled = true;
        change(&mut settings);
        self.change(&BillChange::Settings(view, Box::new(settings)))
            .unwrap();
    }

    fn renumber(
        &mut self,
        view: BillView,
        start: &str,
        rows: Option<&[&str]>,
    ) -> Result<(), String> {
        self.change(&BillChange::Renumber {
            view,
            rows: rows.map(|keys| keys.iter().map(|&key| key.to_owned()).collect()),
            start: start.into(),
            increment: "2".into(),
        })
    }

    /// The texts of two columns of each row.
    fn pairs(&self, view: BillView, columns: [&str; 2]) -> Vec<[String; 2]> {
        let table = self.table(view);
        let place = |name: &str| table.columns.iter().position(|it| it == name).unwrap();
        let places = columns.map(place);
        let rows = table.rows.iter();
        rows.map(|row| places.map(|place| row.cells[place].clone()))
            .collect()
    }

    fn items(&self, view: BillView) -> Vec<String> {
        let pairs = self.pairs(view, ["Item", "QTY"]).into_iter();
        pairs.map(|[item, _]| item).collect()
    }
}

const NUMBER: [&str; 2] = ["Part Number", "QTY"];

#[test]
fn only_the_data_of_the_model_is_enabled_in_a_new_assembly() {
    let bench = Bench::new(machine());
    let all = bench.pairs(BillView::ModelData, NUMBER);
    let expected = [
        ["BOLT", "2"],
        ["FRAME", "1"],
        ["KIT", "1"],
        ["MOTOR", "1"],
        ["SKELETON", "1"],
    ];
    assert_eq!(all, expected);
    for view in [BillView::Structured, BillView::PartsOnly] {
        let table = bench.table(view);
        assert!(table.rows.is_empty() && !table.settings_of(view).enabled);
        assert_eq!(table.columns, view.columns());
    }
}

#[test]
fn a_phantom_gives_its_components_to_the_level_above_and_a_reference_is_not_counted() {
    let mut bench = Bench::new(machine());
    bench.set(BillView::Structured, |_| {});
    let first = bench.pairs(BillView::Structured, NUMBER);
    let expected = [["BOLT", "2"], ["FRAME", "1"], ["NUT", "1"], ["MOTOR", "1"]];
    assert_eq!(first, expected);
    bench.set(BillView::Structured, |it| {
        it.all_levels = true;
        it.delimiter = "-".into();
    });
    let items = bench.items(BillView::Structured);
    assert_eq!(
        items,
        ["1", "2", "2-1", "2-2", "3", "4"],
        "a bought motor is closed"
    );
}

#[test]
fn parts_only_adds_the_quantities_of_all_levels() {
    let mut bench = Bench::new(machine());
    bench.set(BillView::PartsOnly, |it| it.min_digits = 2);
    let parts = bench.pairs(BillView::PartsOnly, NUMBER);
    let expected = [["BOLT", "3"], ["PLATE", "2"], ["NUT", "1"], ["MOTOR", "1"]];
    assert_eq!(parts, expected);
    assert_eq!(bench.items(BillView::PartsOnly), ["01", "02", "03", "04"]);
}

#[test]
fn a_new_way_to_write_numbers_waits_for_the_next_renumber() {
    let view = BillView::PartsOnly;
    let mut bench = Bench::new(machine());
    bench.set(view, |_| {});
    bench.set(view, |it| {
        it.alphabetic = true;
        it.lower_case = true;
    });
    assert_eq!(bench.items(view), ["1", "2", "3", "4"]);
    let refused = bench.renumber(view, "1", None).unwrap_err();
    let reason = "The expression \"1\" cannot be evaluated";
    assert!(refused.contains(reason), "{refused}");
    assert_eq!(bench.items(view), ["1", "2", "3", "4"]);
    bench.renumber(view, "y", None).unwrap();
    assert_eq!(bench.items(view), ["y", "aa", "ac", "ae"]);
}

#[test]
fn a_renumber_can_change_only_the_chosen_rows() {
    let view = BillView::PartsOnly;
    let mut bench = Bench::new(machine());
    bench.set(view, |_| {});
    bench.renumber(view, "10", Some(&["plate", "nut"])).unwrap();
    assert_eq!(bench.items(view), ["1", "10", "12", "4"]);
    let refused = bench.renumber(view, "4", Some(&["bolt"])).unwrap_err();
    assert!(refused.contains("got \"4\" two times"), "{refused}");
    bench.components.push(part("washer", "Normal"));
    assert_eq!(bench.items(view), ["1", "10", "12", "4", "13"]);
    let refused = bench.renumber(BillView::ModelData, "1", None).unwrap_err();
    assert!(refused.contains("Model Data"), "{refused}");
}

#[test]
fn a_sort_moves_the_rows_and_not_their_numbers() {
    let view = BillView::PartsOnly;
    let mut bench = Bench::new(machine());
    let by = |column: &str, descending| vec![(column.to_owned(), descending)];
    bench.set(view, |it| it.sort = by("Part Number", false));
    let sorted = bench.pairs(view, ["Item", "Part Number"]);
    let expected = [["1", "BOLT"], ["4", "MOTOR"], ["3", "NUT"], ["2", "PLATE"]];
    assert_eq!(sorted, expected);
    bench.set(view, |it| {
        it.sort = by("QTY", true);
        it.sort.push(("Item".into(), true));
    });
    assert_eq!(bench.items(view), ["1", "2", "4", "3"]);
    bench.renumber(view, "1", None).unwrap();
    // The item is the second key of the sort, thus the new numbers change places at once.
    assert_eq!(bench.items(view), ["1", "3", "7", "5"]);
}

#[test]
fn a_custom_column_shows_the_property_of_the_component() {
    let mut nut = part("nut", "Normal");
    let _ = nut.texts.insert("Coat".into(), "Zinc".into());
    let mut bench = Bench::new(vec![nut, part("bolt", "Normal")]);
    let columns = |names: &[&str]| BillChange::Columns {
        custom: names.iter().map(|&it| (it.into(), "Text".into())).collect(),
        hidden: vec!["REV".into()],
    };
    bench.change(&columns(&["Coat"])).unwrap();
    let coats = bench.pairs(BillView::ModelData, ["Part Number", "Coat"]);
    assert_eq!(coats, [["NUT", "Zinc"], ["BOLT", ""]]);
    assert_eq!(bench.table(BillView::ModelData).hidden, ["REV"]);
    for wrong in [&["QTY"][..], &["Coat", "Coat"], &[" "]] {
        let refused = bench.change(&columns(wrong)).unwrap_err();
        assert!(refused.contains("no other column has"), "{refused}");
    }
}

#[test]
fn a_view_refuses_settings_that_cannot_number_a_row() {
    let mut bench = Bench::new(machine());
    let wrong = [
        BillViewSettings {
            min_digits: 0,
            ..Default::default()
        },
        BillViewSettings {
            delimiter: String::new(),
            ..Default::default()
        },
    ];
    for settings in wrong {
        let change = BillChange::Settings(BillView::Structured, Box::new(settings));
        assert!(bench.change(&change).is_err());
    }
}

#[test]
fn a_placed_component_tells_its_own_part_number_and_structure() {
    let mut document = AssemblyDocument::new(DocumentId::new(1).unwrap(), "Machine");
    for (name, file) in [
        ("Bolt:1", "bolt.opd"),
        ("Bolt:2", "bolt.opd"),
        ("Nut:1", "nut.opd"),
    ] {
        document
            .place_occurrence(name, file, identity_transform())
            .unwrap();
    }
    document
        .edit_occurrence_by_id(2, |row| row.reference = true)
        .unwrap();
    document
        .edit_occurrence_by_id(3, |row| row.excluded = true)
        .unwrap();
    let found = document.bill_components(|_| Default::default());
    let told = found
        .iter()
        .map(|it| (it.texts["Part Number"].as_str(), it.structure.as_str()));
    assert_eq!(
        told.collect::<Vec<_>>(),
        [("Bolt", "Normal"), ("Bolt", "Reference")]
    );
}
