// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use serde_yaml_ng::Value;

#[test]
fn enforces_input_byte_node_depth_and_expansion_limits() {
    let tiny_bytes = YamlLimits {
        max_input_bytes: 16,
        ..YamlLimits::default()
    };
    assert!(
        parse_package_root_with_limits(b"schemaVersion: 2\ndocumentType: 1\n", tiny_bytes)
            .unwrap_err()
            .to_string()
            .contains("exceeds limit")
    );
    let tiny_nodes = YamlLimits {
        max_nodes: 3,
        ..YamlLimits::default()
    };
    assert!(
        parse_package_root_with_limits(b"a: 1\nb: {c: 2, d: 3}\n", tiny_nodes)
            .unwrap_err()
            .to_string()
            .contains("node count")
    );
    let tiny_depth = YamlLimits {
        max_depth: 3,
        ..YamlLimits::default()
    };
    assert!(
        parse_package_root_with_limits(b"a: {b: {c: {d: 1}}}\n", tiny_depth)
            .unwrap_err()
            .to_string()
            .contains("depth")
    );
    let tiny_aliases = YamlLimits {
        max_alias_expansions: 2,
        ..YamlLimits::default()
    };
    assert!(
        parse_package_root_with_limits(b"a: &x {k: 1}\nb: *x\nc: *x\nd: *x\n", tiny_aliases)
            .unwrap_err()
            .to_string()
            .contains("alias expansion")
    );
    let tiny_resolved = YamlLimits {
        max_resolved_nodes: 10,
        ..YamlLimits::default()
    };
    assert!(
        parse_package_root_with_limits(b"a: &x [1, 2, 3, 4]\nb: *x\nc: *x\n", tiny_resolved)
            .unwrap_err()
            .to_string()
            .contains("expanded node count")
    );
}

#[test]
fn parses_block_scalars_chomping_and_explicit_indent_indicators() {
    let yaml = "\u{feff}lit: |\r\n  line1\r\n  line2\r\nstrip: |-\r\n  no_nl\r\nkeep: |+\r\n  kept\r\n\r\nfolded: >\r\n  hello\r\n  world\r\n\r\n  para2\r\n  indented:\r\n    sub\r\nind: |2-\r\n    two_spaces\r\nwrap:\r\n  empty_block: |\r\nnext: 1\r\n";
    let root = parse_package_root(yaml.as_bytes()).unwrap();
    assert_eq!(
        root.get("lit"),
        Some(&Value::String("line1\nline2\n".into()))
    );
    assert_eq!(root.get("strip"), Some(&Value::String("no_nl".into())));
    assert_eq!(root.get("keep"), Some(&Value::String("kept\n\n".into())));
    assert_eq!(root.get("ind"), Some(&Value::String("  two_spaces".into())));
    let wrap = root.get("wrap").and_then(Value::as_mapping).unwrap();
    assert_eq!(wrap.get("empty_block"), Some(&Value::String(String::new())));
    let folded = root.get("folded").and_then(Value::as_str).unwrap();
    assert!(folded.contains("hello world") && folded.contains("para2"));
}

#[test]
fn parses_anchors_merges_quoted_escapes_tags_and_sequences() {
    let yaml = concat!(
        "base: &base\n",
        "  a: 1\n",
        "  b: true\n",
        "extra: &extra\n",
        "  b: false\n",
        "  c: ~ # null value\n",
        "merged_one:\n",
        "  <<: *base\n",
        "  a: 9\n",
        "merged_seq:\n",
        "  <<: [*base, *extra]\n",
        "  d: [1, 2.5, 0x10, 0o10, .inf, -.inf, .nan, null, yes, no]\n",
        "quoted:\n",
        "  dq: \"a\\nb\\tc\\\"\\\\\\r\\0\\x41\\u0042\\U00000043\"\n",
        "  sq: 'it''s ok'\n",
        "  t_str: !!str 123\n",
        "  t_int: !!int \"42\"\n",
        "  t_flt: !!float \"3.5\"\n",
        "  t_bool: !!bool \"true\"\n",
        "  t_null: !!null \"\"\n",
        "  t_map: !!map {k: v}\n",
        "  t_seq: !!seq [x, y]\n",
        "  t_custom: !custom val\n",
        "block_seq:\n",
        "  - item1\n",
        "  - key: val\n",
        "    nested: [1, 2]\n",
        "  - - inner_a\n",
        "    - inner_b\n",
        "  -\n",
        "empty_map:\n",
        "flow_nested: {a: [1, {b: 'c'}], d: \"e\"}\n",
    );
    let root = parse_package_root(yaml.as_bytes()).unwrap();
    let merged = root.get("merged_one").and_then(Value::as_mapping).unwrap();
    assert_eq!(merged.get("a"), Some(&Value::Number(9.into())));
    assert_eq!(merged.get("b"), Some(&Value::Bool(true)));
    let mseq = root.get("merged_seq").and_then(Value::as_mapping).unwrap();
    assert_eq!(mseq.get("b"), Some(&Value::Bool(true)));
    assert_eq!(mseq.get("c"), Some(&Value::Null));
    let q = root.get("quoted").and_then(Value::as_mapping).unwrap();
    assert_eq!(q.get("sq"), Some(&Value::String("it's ok".into())));
    assert_eq!(q.get("t_str"), Some(&Value::String("123".into())));
    assert_eq!(q.get("t_int"), Some(&Value::Number(42.into())));
    assert_eq!(q.get("t_bool"), Some(&Value::Bool(true)));
    assert_eq!(q.get("t_null"), Some(&Value::Null));
}

#[test]
fn rejects_malformed_yaml_invalid_utf8_bad_anchors_and_bad_merges() {
    for bad in [
        &b"\xff\xfe"[..],
        b"- not_a_mapping\n",
        b"a: *missing\n",
        b"a: &loop\n  b: *loop\n",
        b"a:\n  <<: 123\n",
        b"a:\n  <<: [123]\n",
        b"a: \"unterminated\n",
        b"a: 'unterminated\n",
        b"a: [1, 2\n",
        b"a: {k: v\n",
        b"a: |0\n  bad\n",
        b"a: \"bad\\qescape\"\n",
        b"a: !!int notanint\n",
        b"a: !!float notafloat\n",
        b"a: !!bool notabool\n",
        b"--- \na: 1\n---\nb: 2\n",
        b"a: 1\n  b: 2\n",
        b"a: 1\n\tb: 2\n",
    ] {
        assert!(
            parse_package_root(bad).is_err(),
            "expected error for {bad:?}"
        );
    }
}

#[test]
fn a_file_of_65_mib_opens_and_a_file_above_the_limit_is_refused() {
    let mut large = b"shape: ".to_vec();
    large.resize(65 * 1024 * 1024, b'A');
    assert!(parse_package_root(&large).is_ok());
    let above = vec![b'A'; YamlLimits::default().max_input_bytes + 1];
    let cause = parse_package_root(&above).unwrap_err().to_string();
    assert!(cause.contains("exceeds limit"), "{cause}");
}
