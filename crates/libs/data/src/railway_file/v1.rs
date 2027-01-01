//! Version 1 of the document. Its types mirror `assets/schemas/railway-v1.schema.json`.

use super::RailwayFileError;
use common::id::{SignalId, TurnoutId};
use common::layout::{
    Cell, Element, ElementId, GridSize, LabelStyle, Layout, Orientation, Piece, Rotation, Span, TrackKind, TurnoutKind,
};
use common::name::{BlockName, LabelText, LayoutName, NameError, PlatformName};
use common::signal::SignalKind;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::Display;

pub(super) const VERSION: u64 = 1;

const SCHEMA: &str = include_str!("../../../../../assets/schemas/railway-v1.schema.json");
const SCHEMA_URL: &str =
    "https://raw.githubusercontent.com/CarloMicieli/commander/main/assets/schemas/railway-v1.schema.json";

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Document {
    #[serde(rename = "$schema", default)]
    schema: String,
    version: u64,
    layout: LayoutDocument,
}

#[derive(Debug, Serialize, Deserialize)]
struct LayoutDocument {
    name: String,
    grid: GridDocument,
    elements: Vec<ElementDocument>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GridDocument {
    columns: u16,
    rows: u16,
}

#[derive(Debug, Serialize, Deserialize)]
struct ElementDocument {
    id: u32,
    column: u16,
    row: u16,
    #[serde(flatten)]
    piece: PieceDocument,
}

#[derive(Debug, Serialize, Deserialize)]
struct SpanDocument {
    length: u16,
    orientation: OrientationDocument,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
enum PieceDocument {
    Block {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(flatten)]
        span: SpanDocument,
    },
    Label {
        text: String,
        style: LabelStyleDocument,
        #[serde(flatten)]
        span: SpanDocument,
    },
    Platform {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(flatten)]
        span: SpanDocument,
    },
    Signal {
        kind: SignalKindDocument,
        rotation: u16,
        signal: u64,
    },
    Track {
        kind: TrackKindDocument,
        rotation: u16,
    },
    Turnout {
        kind: TurnoutKindDocument,
        rotation: u16,
        turnout: u64,
    },
}

/// Defines how the values of a domain enum are written in the document.
macro_rules! document_enum {
    ($document:ident, $domain:ident, [$($value:ident),+ $(,)?]) => {
        #[derive(Debug, Clone, Copy, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        enum $document {
            $($value),+
        }

        impl From<$domain> for $document {
            fn from(value: $domain) -> Self {
                match value {
                    $($domain::$value => Self::$value),+
                }
            }
        }

        impl From<$document> for $domain {
            fn from(value: $document) -> Self {
                match value {
                    $($document::$value => Self::$value),+
                }
            }
        }
    };
}

document_enum!(LabelStyleDocument, LabelStyle, [Plain, StationBlack, StationBlue]);
document_enum!(OrientationDocument, Orientation, [Horizontal, Vertical]);
document_enum!(SignalKindDocument, SignalKind, [Distant, Main, MainRight, Shunting]);
document_enum!(
    TrackKindDocument,
    TrackKind,
    [BufferStop, Crossing, Curve, Straight, TightCurve]
);
document_enum!(TurnoutKindDocument, TurnoutKind, [DoubleSlip, Left, Right, Wye]);

impl From<&Layout> for Document {
    fn from(layout: &Layout) -> Self {
        Self {
            schema: SCHEMA_URL.to_owned(),
            version: VERSION,
            layout: LayoutDocument {
                name: layout.name().to_string(),
                grid: GridDocument {
                    columns: layout.grid().columns(),
                    rows: layout.grid().rows(),
                },
                elements: layout.elements().map(ElementDocument::from).collect(),
            },
        }
    }
}

impl From<&Element> for ElementDocument {
    fn from(element: &Element) -> Self {
        Self {
            id: element.id.value(),
            column: element.cell.column,
            row: element.cell.row,
            piece: PieceDocument::from(&element.piece),
        }
    }
}

impl From<Span> for SpanDocument {
    fn from(span: Span) -> Self {
        Self {
            length: span.length(),
            orientation: span.orientation().into(),
        }
    }
}

impl From<&Piece> for PieceDocument {
    fn from(piece: &Piece) -> Self {
        match piece {
            Piece::Block { name, span } => Self::Block {
                name: name.as_ref().map(ToString::to_string),
                span: (*span).into(),
            },
            Piece::Label { span, style, text } => Self::Label {
                text: text.to_string(),
                style: (*style).into(),
                span: (*span).into(),
            },
            Piece::Platform { name, span } => Self::Platform {
                name: name.as_ref().map(ToString::to_string),
                span: (*span).into(),
            },
            Piece::Signal { kind, rotation, signal } => Self::Signal {
                kind: (*kind).into(),
                rotation: rotation.degrees(),
                signal: signal.value(),
            },
            Piece::Track { kind, rotation } => Self::Track {
                kind: (*kind).into(),
                rotation: rotation.degrees(),
            },
            Piece::Turnout {
                kind,
                rotation,
                turnout,
            } => Self::Turnout {
                kind: (*kind).into(),
                rotation: rotation.degrees(),
                turnout: turnout.value(),
            },
        }
    }
}

/// Validates the document against the schema, and builds the layout.
pub(super) fn read(document: Value) -> Result<Layout, RailwayFileError> {
    validate(&document)?;
    let document: Document = serde_json::from_value(document).map_err(RailwayFileError::NotJson)?;
    let source = document.layout;

    // The schema has the same limits, so these errors mean that the two disagree.
    let name = LayoutName::new(&source.name).map_err(|error| invalid("/layout/name", error))?;
    let grid = GridSize::new(source.grid.columns, source.grid.rows).map_err(|error| invalid("/layout/grid", error))?;

    let mut layout = Layout::new(name, grid);
    for (index, element) in source.elements.into_iter().enumerate() {
        let path = format!("/layout/elements/{index}");
        let element = Element {
            cell: Cell::new(element.column, element.row),
            id: ElementId::new(element.id),
            piece: piece(element.piece, &path)?,
        };
        layout.insert(element).map_err(RailwayFileError::Layout)?;
    }
    Ok(layout)
}

fn validate(document: &Value) -> Result<(), RailwayFileError> {
    let schema: Value = serde_json::from_str(SCHEMA).map_err(RailwayFileError::NotJson)?;
    let validator = jsonschema::validator_for(&schema).map_err(|error| invalid("", error))?;
    validator
        .validate(document)
        .map_err(|error| invalid(&error.instance_path().to_string(), &error))
}

fn piece(piece: PieceDocument, path: &str) -> Result<Piece, RailwayFileError> {
    let rotation = |degrees| Rotation::from_degrees(degrees).map_err(|error| invalid(path, error));
    let span =
        |span: SpanDocument| Span::new(span.length, span.orientation.into()).map_err(|error| invalid(path, error));
    let blank = |error: NameError| invalid(path, error);
    Ok(match piece {
        PieceDocument::Block { name, span: tiles } => Piece::Block {
            name: name.as_deref().map(BlockName::new).transpose().map_err(blank)?,
            span: span(tiles)?,
        },
        PieceDocument::Label {
            text,
            style,
            span: tiles,
        } => Piece::Label {
            span: span(tiles)?,
            style: style.into(),
            text: LabelText::new(&text).map_err(blank)?,
        },
        PieceDocument::Platform { name, span: tiles } => Piece::Platform {
            name: name.as_deref().map(PlatformName::new).transpose().map_err(blank)?,
            span: span(tiles)?,
        },
        PieceDocument::Signal {
            kind,
            rotation: degrees,
            signal,
        } => Piece::Signal {
            kind: kind.into(),
            rotation: rotation(degrees)?,
            signal: SignalId::new(signal).map_err(|error| invalid(path, error))?,
        },
        PieceDocument::Track {
            kind,
            rotation: degrees,
        } => Piece::Track {
            kind: kind.into(),
            rotation: rotation(degrees)?,
        },
        PieceDocument::Turnout {
            kind,
            rotation: degrees,
            turnout,
        } => Piece::Turnout {
            kind: kind.into(),
            rotation: rotation(degrees)?,
            turnout: TurnoutId::new(turnout).map_err(|error| invalid(path, error))?,
        },
    })
}

fn invalid(path: &str, details: impl Display) -> RailwayFileError {
    RailwayFileError::Schema {
        details: details.to_string(),
        path: path.to_owned(),
    }
}
