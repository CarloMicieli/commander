//! Reading and writing `.railway` files.

use claims::{assert_err, assert_ok, assert_ok_eq, assert_some};
use common::layout::{LayoutError, Piece};
use common::signal::SignalLights;
use data::railway_file::{self, CURRENT_VERSION, RailwayFileError};
use pretty_assertions::assert_eq;
use rstest::rstest;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::{env, fs, process};

/// Every kind of piece, as written by version 1. This file never changes: it is a file that a user
/// could have saved.
const EVERY_PIECE: &str = include_str!("fixtures/every-piece-v1.json");

fn document() -> Value {
    assert_ok!(serde_json::from_str(EVERY_PIECE))
}

fn compress(document: &Value) -> Vec<u8> {
    assert_ok!(zstd::encode_all(document.to_string().as_bytes(), 1))
}

/// A folder that is removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = env::temp_dir().join(format!("commander-{name}-{}", process::id()));
        assert_ok!(fs::create_dir_all(&path));
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn it_should_write_the_same_document_that_it_read() {
    let layout = assert_ok!(railway_file::decode(&compress(&document())));
    assert_eq!(24, layout.elements().count());

    let content = assert_ok!(railway_file::encode(&layout));

    let written: Value = assert_ok!(serde_json::from_slice(&assert_ok!(zstd::decode_all(
        content.as_slice()
    ))));
    assert_eq!(document(), written);
    assert_eq!(Some(CURRENT_VERSION), written["version"].as_u64());
    assert_ok_eq!(railway_file::decode(&content), layout);
}

#[test]
fn it_should_have_every_kind_of_piece_in_the_schema() {
    let schema: Value = assert_ok!(serde_json::from_str(include_str!(
        "../../../../assets/schemas/railway-v1.schema.json"
    )));
    let elements = document()["layout"]["elements"].clone();
    let elements = assert_some!(elements.as_array());
    for (piece, field) in [
        ("label", "style"),
        ("signal", "kind"),
        ("track", "kind"),
        ("turnout", "kind"),
    ] {
        for value in assert_some!(schema["$defs"][piece]["properties"][field]["enum"].as_array()) {
            assert!(
                elements
                    .iter()
                    .any(|element| &element[field] == value && element["type"] == piece),
                "the fixture has no {piece} with the {field} {value}"
            );
        }
    }
}

#[rstest]
#[case::no_version(json!({"layout": {}}), None)]
#[case::text_version(json!({"version": "1"}), None)]
#[case::newer_version(json!({"version": 2, "anything": true}), Some(2))]
#[case::not_an_object(json!([1, 2, 3]), None)]
fn it_should_refuse_other_versions(#[case] document: Value, #[case] expected: Option<u64>) {
    match assert_err!(railway_file::decode(&compress(&document))) {
        RailwayFileError::UnsupportedVersion(version) => assert_eq!(expected, version),
        error => panic!("unexpected {error:?}"),
    }
}

#[rstest]
#[case::missing_name("/layout/name", None, "/layout")]
#[case::blank_name("/layout/name", Some(json!("  ")), "/layout/name")]
#[case::long_name("/layout/name", Some(json!("x".repeat(65))), "/layout/name")]
#[case::empty_grid("/layout/grid/rows", Some(json!(0)), "/layout/grid/rows")]
#[case::huge_grid("/layout/grid/rows", Some(json!(201)), "/layout/grid/rows")]
#[case::negative_column("/layout/elements/0/column", Some(json!(-1)), "/layout/elements/0/column")]
#[case::unknown_type("/layout/elements/0/type", Some(json!("bridge")), "/layout/elements/0/type")]
#[case::unknown_kind("/layout/elements/0/kind", Some(json!("spiral")), "/layout/elements/0/kind")]
#[case::wrong_angle("/layout/elements/0/rotation", Some(json!(30)), "/layout/elements/0/rotation")]
#[case::missing_reference("/layout/elements/5/turnout", None, "/layout/elements/5")]
#[case::imprecise_reference(
    "/layout/elements/5/turnout", Some(json!(9_007_199_254_740_992_u64)), "/layout/elements/5/turnout"
)]
#[case::no_lights("/layout/elements/9/lights", Some(json!(0)), "/layout/elements/9/lights")]
#[case::distant_with_three_lights("/layout/elements/11/lights", Some(json!(3)), "/layout/elements/11/lights")]
#[case::shunting_with_two_lights("/layout/elements/12/lights", Some(json!(2)), "/layout/elements/12/lights")]
#[case::one_motor("/layout/elements/21/right", None, "/layout/elements/21")]
#[case::empty_block("/layout/elements/13/length", Some(json!(0)), "/layout/elements/13/length")]
fn it_should_say_where_the_document_is_not_valid(
    #[case] changed: &str,
    #[case] value: Option<Value>,
    #[case] expected: &str,
) {
    let mut document = document();
    let (parent, key) = assert_some!(changed.rsplit_once('/'));
    let parent = assert_some!(assert_some!(document.pointer_mut(parent)).as_object_mut());
    match value {
        Some(value) => parent.insert(key.to_owned(), value),
        None => parent.remove(key),
    };

    match assert_err!(railway_file::decode(&compress(&document))) {
        RailwayFileError::Schema { path, .. } => assert_eq!(expected, path),
        error => panic!("unexpected {error:?}"),
    }
}

#[test]
fn it_should_read_the_signals_saved_without_their_lights() {
    let mut document = document();
    for index in 9..13 {
        let signal = &mut document["layout"]["elements"][index];
        assert_some!(assert_some!(signal.as_object_mut()).remove("lights"));
    }

    let layout = assert_ok!(railway_file::decode(&compress(&document)));

    let lights: Vec<_> = layout
        .elements()
        .filter_map(|element| match element.piece {
            Piece::Signal { lights, .. } => Some(lights),
            _ => None,
        })
        .take(4)
        .collect();
    use SignalLights::{Three, Two};
    assert_eq!(vec![Two, Two, Two, Three], lights);
}

#[test]
fn it_should_refuse_fields_that_the_schema_does_not_have() {
    for parent in ["", "/layout", "/layout/elements/0"] {
        let mut document = document();
        let fields = assert_some!(assert_some!(document.pointer_mut(parent)).as_object_mut());
        fields.insert("address".to_owned(), json!(3));

        let error = assert_err!(railway_file::decode(&compress(&document)));
        assert!(matches!(error, RailwayFileError::Schema { .. }), "{parent}: {error:?}");
    }
}

#[test]
fn it_should_apply_the_rules_that_the_schema_cannot_express() {
    let mut document = document();
    document["layout"]["elements"][1]["column"] = json!(0);

    let error = assert_err!(railway_file::decode(&compress(&document)));

    assert!(
        matches!(error, RailwayFileError::Layout(LayoutError::Occupied(_))),
        "{error:?}"
    );
}

#[test]
fn it_should_refuse_a_damaged_file() {
    let whole = compress(&document());

    for content in [&b""[..], b"{\"version\": 1}", &whole[..whole.len() / 2]] {
        let error = assert_err!(railway_file::decode(content));
        assert!(
            matches!(error, RailwayFileError::NotCompressed(_) | RailwayFileError::NotJson(_)),
            "{error:?}"
        );
    }
}

#[test]
fn it_should_refuse_a_small_file_with_a_huge_content() {
    let content = assert_ok!(zstd::encode_all(vec![b' '; 17 * 1024 * 1024].as_slice(), 1));
    assert!(content.len() < 10_000);

    assert!(matches!(
        railway_file::decode(&content),
        Err(RailwayFileError::TooLarge)
    ));
}

#[test]
fn it_should_replace_a_file() {
    let folder = Folder::new("replace");
    let path = folder.0.join("Forlì.railway");
    let mut layout = assert_ok!(railway_file::decode(&compress(&document())));
    assert_ok!(railway_file::save(&path, &layout));
    let first = assert_some!(layout.elements().next()).id;
    let removed = assert_ok!(layout.remove(first));
    assert!(matches!(removed.piece, Piece::Track { .. }));

    assert_ok!(railway_file::save(&path, &layout));

    assert_ok_eq!(railway_file::load(&path), layout);
    // The temporary file is gone.
    assert_eq!(1, assert_ok!(fs::read_dir(&folder.0)).count());
}

#[test]
fn it_should_report_a_file_that_cannot_be_opened() {
    let folder = Folder::new("missing");
    let layout = assert_ok!(railway_file::decode(&compress(&document())));

    assert!(matches!(
        railway_file::load(&folder.0.join("missing.railway")),
        Err(RailwayFileError::Io(_))
    ));
    assert!(matches!(
        railway_file::save(&folder.0.join("missing/file.railway"), &layout),
        Err(RailwayFileError::Io(_))
    ));
}
