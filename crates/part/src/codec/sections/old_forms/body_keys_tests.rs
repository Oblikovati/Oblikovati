// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::identity::DocumentGuid;

fn key(form: u64, (kind, tag, role): (u32, &str, &str), number: u64) -> String {
    let document: DocumentGuid = "33330000-0000-4000-8000-000000000001".parse().unwrap();
    let name = SemanticReferenceName::new(document, form, kind, tag, role, &[number]);
    hex_key(&name.unwrap().encode().unwrap())
}

fn root(text: &str) -> Mapping {
    serde_yaml_ng::from_str(text).unwrap()
}

#[test]
fn a_setting_of_an_old_body_goes_to_the_present_body() {
    let present = key(2, (4, FORM_TAG, "body"), 1);
    for tag in OLD_TAGS {
        let old = key(2, (4, tag, "body"), 1);
        let mut file = root(&format!("names: {{'{old}': Sheet}}\nhidden: ['{old}']"));
        rename_bodies(&mut file, &[2].into());
        let expected = root(&format!(
            "names: {{'{present}': Sheet}}\nhidden: ['{present}']"
        ));
        assert_eq!(file, expected, "{tag}");
    }
}

#[test]
fn faces_features_and_other_bodies_keep_their_keys() {
    let old = key(2, (4, "base-surface", "body"), 1);
    let face = key(2, (1, "base-surface", "face"), 1);
    let other = key(3, (4, "base-surface", "body"), 1);
    let text = format!("looks: ['{face}', '{other}', 4f4b]\nmodel: {{workPlanes: ['{old}']}}");
    let mut file = root(&text);
    rename_bodies(&mut file, &[2].into());
    assert_eq!(file, root(&text));
}
