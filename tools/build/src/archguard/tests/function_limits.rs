// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::{archguard::function_limits::*, process::Runner};

/// Git that knows one list of changed files.
struct ChangedFiles(&'static str);

impl Runner for ChangedFiles {
    fn output(&self, _: &Path, program: &str, arguments: &[&str]) -> BuildResult<String> {
        assert_eq!((program, arguments[0]), ("git", "diff"));
        Ok(self.0.into())
    }

    fn output_env(
        &self,
        root: &Path,
        program: &str,
        arguments: &[&str],
        _: &[(&str, &str)],
    ) -> BuildResult<String> {
        self.output(root, program, arguments)
    }
}

/// A function with `lines` lines from `fn` to its last brace.
fn function(head: &str, lines: usize) -> String {
    format!("{head} {{\n{}}}\n", "    work();\n".repeat(lines - 2))
}

fn summaries(tree: &FixtureTree) -> BTreeMap<String, CrateAstSummary> {
    let rule = rules::crate_rule("oblikovati-gui").unwrap();
    let src = tree.root().join("crates/gui/src");
    let summary = ast::inspect_crate_sources("oblikovati-gui", &src, &rule, &BTreeSet::new());
    BTreeMap::from([("oblikovati-gui".to_owned(), summary.unwrap())])
}

fn put_limits(tree: &FixtureTree, long: usize, undocumented: usize) {
    let row = format!("[crates.oblikovati-gui]\nlong = {long}\nundocumented = {undocumented}\n");
    tree.put(LIMITS_FILE, &row);
}

fn violations_of(tree: &FixtureTree, changed: &'static str) -> Vec<String> {
    let mut violations = Vec::new();
    let runner = ChangedFiles(changed);
    check_function_limits(tree.root(), &summaries(tree), &runner, &mut violations).unwrap();
    violations
}

#[test]
fn only_production_functions_with_more_than_twenty_lines_count() {
    let tree = FixtureTree::new();
    let long = function("/// Why.\npub fn too_long()", 21);
    let limit = function("fn at_the_limit()", 20);
    let method = format!("struct S;\nimpl S {{\n{}}}\n", function("fn method()", 30));
    let test = function("#[test]\nfn a_test()", 40);
    let helper = format!("#[cfg(test)]\nmod t {{\n{}}}\n", function("fn h()", 40));
    let source = [long, limit, method, test, helper].concat();
    tree.put("crates/gui/src/lib.rs", &source);
    tree.put("crates/gui/src/tests.rs", &function("fn helper()", 50));
    let census = &summaries(&tree)["oblikovati-gui"].functions;
    let found: Vec<_> = census
        .long
        .iter()
        .map(|it| (it.name.as_str(), it.lines))
        .collect();
    assert_eq!(found, [("too_long", 21), ("method", 30)]);
    assert!(census.undocumented.is_empty(), "{census:?}");
}

#[test]
fn a_public_function_needs_a_docstring_and_a_private_one_does_not() {
    let tree = FixtureTree::new();
    let source =
        "/// Why.\npub fn told() {}\npub fn untold() {}\npub(crate) fn inner() {}\nfn own() {}\n";
    tree.put("crates/gui/src/lib.rs", source);
    let census = &summaries(&tree)["oblikovati-gui"].functions;
    assert_eq!(census.undocumented.len(), 1);
    assert_eq!(
        (
            census.undocumented[0].name.as_str(),
            census.undocumented[0].line
        ),
        ("untold", 3)
    );
}

#[test]
fn a_new_long_function_is_named_with_its_file_its_length_and_the_limit() {
    let tree = FixtureTree::new();
    tree.put("crates/gui/src/old.rs", &function("fn old_one()", 25));
    tree.put("crates/gui/src/new.rs", &function("fn new_one()", 22));
    put_limits(&tree, 1, 0);
    let told = violations_of(&tree, "crates/gui/src/new.rs\n").join("\n");
    assert!(told.contains("oblikovati-gui has 2 functions"), "{told}");
    assert!(told.contains("expected 1"), "{told}");
    assert!(
        told.contains("crates/gui/src/new.rs:1 new_one (22 lines)"),
        "{told}"
    );
    assert!(
        !told.contains("old_one"),
        "the branch did not change it: {told}"
    );
    let all = violations_of(&tree, "").join("\n");
    assert!(all.contains("old_one") && all.contains("new_one"), "{all}");
}

#[test]
fn a_better_number_must_be_stored_and_a_worse_one_cannot() {
    let tree = FixtureTree::new();
    tree.put("crates/gui/src/lib.rs", &function("fn old_one()", 25));
    put_limits(&tree, 2, 1);
    let told = violations_of(&tree, "");
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told[0].contains("--lower-limits"), "{told:?}");
    lower_limits(tree.root(), &summaries(&tree)).unwrap();
    assert!(violations_of(&tree, "").is_empty());
    let stored = std::fs::read_to_string(tree.root().join(LIMITS_FILE)).unwrap();
    assert!(stored.starts_with("# SPDX-License-Identifier"), "{stored}");

    put_limits(&tree, 0, 0);
    let refused = lower_limits(tree.root(), &summaries(&tree)).unwrap_err();
    assert!(
        refused.contains("oblikovati-gui") && refused.contains("at most"),
        "{refused}"
    );
    assert_eq!(violations_of(&tree, "").len(), 1, "the file did not change");
}
