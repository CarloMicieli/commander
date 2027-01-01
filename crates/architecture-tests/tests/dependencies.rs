//! The dependency rules of `docs/technical_design.md`, checked on the manifests of the workspace.

use claims::{assert_ok, assert_some};
use pretty_assertions::assert_eq;
use rstest::rstest;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

/// The normal and build dependencies of each crate of the workspace. Tests can use any crate.
fn dependencies() -> BTreeMap<String, BTreeSet<String>> {
    let output = assert_ok!(
        Command::new(env!("CARGO"))
            .args(["metadata", "--format-version=1", "--no-deps", "--offline"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
    );
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let metadata: Value = assert_ok!(serde_json::from_slice(&output.stdout));
    let name = |value: &Value| assert_some!(value["name"].as_str()).to_owned();
    assert_some!(metadata["packages"].as_array())
        .iter()
        .map(|package| {
            let dependencies = assert_some!(package["dependencies"].as_array())
                .iter()
                .filter(|dependency| dependency["kind"] != "dev")
                .map(name)
                .collect();
            (name(package), dependencies)
        })
        .collect()
}

#[rstest]
#[case("common", &[])]
#[case("data", &["common"])]
#[case("driver", &["common"])]
#[case("layout", &["common"])]
#[case("layout-editor", &["common", "layout"])]
#[case("simulator", &["common", "driver"])]
#[case("z21", &["common", "driver"])]
#[case("architecture-tests", &[])]
fn it_should_depend_only_on_the_allowed_crates(#[case] name: &str, #[case] allowed: &[&str]) {
    let dependencies = dependencies();
    let members: BTreeSet<_> = dependencies.keys().collect();

    let forbidden: Vec<_> = assert_some!(dependencies.get(name))
        .iter()
        .filter(|dependency| members.contains(dependency) && !allowed.contains(&dependency.as_str()))
        .collect();

    assert!(forbidden.is_empty(), "{name} must not depend on {forbidden:?}");
}

#[rstest]
#[case::user_interface("egui", &["app", "layout", "layout-editor"])]
#[case::window("eframe", &["app"])]
#[case::database("sqlx", &["app", "data"])]
#[case::runtime("tokio", &["app", "data", "driver", "simulator", "z21"])]
fn it_should_keep_each_library_in_its_layer(#[case] library: &str, #[case] allowed: &[&str]) {
    let outside: Vec<_> = dependencies()
        .into_iter()
        .filter(|(name, dependencies)| dependencies.contains(library) && !allowed.contains(&name.as_str()))
        .map(|(name, _)| name)
        .collect();

    assert!(outside.is_empty(), "{outside:?} must not depend on {library}");
}

#[test]
fn it_should_have_a_rule_for_every_crate() {
    let covered = BTreeSet::from([
        // The composition root, which can depend on every crate.
        "app",
        "architecture-tests",
        "common",
        "data",
        "driver",
        "layout",
        "layout-editor",
        "simulator",
        "z21",
    ]);

    let members = dependencies();

    assert_eq!(covered, members.keys().map(String::as_str).collect());
}
