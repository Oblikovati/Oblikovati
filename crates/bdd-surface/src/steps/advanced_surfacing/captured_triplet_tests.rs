// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use serde_json::json;

const LINE: &str = "Six greyed X/Y/Z triplets (mm) that fill in: From Origin, To Plane. \
                    Each defaults to 0.0000, 0.0000, 10.0000.";

#[test]
fn a_triplet_is_a_disabled_field_with_the_three_numbers() {
    let read = triplets(LINE);
    assert_eq!(read.len(), 2);
    assert_eq!(read[1].name, "To Plane");
    assert!(triplets("Curve Degree: 1, 2, 3 (default)").is_empty());
    let node = |value: &str, enabled: bool| -> Vec<A11yNode> {
        let json =
            json!([{ "name": "To Plane", "role": "text", "value": value, "enabled": enabled }]);
        serde_json::from_value(json).expect("nodes")
    };
    let wrong = |nodes: &[A11yNode]| triplet_difference(nodes, &read[1]).is_some();
    assert!(!wrong(&node("0.0000, 0.0000, 10.0000", false)));
    assert!(
        wrong(&node("0.0000, 0.0000, 10.0000", true)),
        "not disabled"
    );
    assert!(
        wrong(&node("0.0000, 1.0000, 10.0000", false)),
        "another place"
    );
    assert!(wrong(&[]), "absent");
}
