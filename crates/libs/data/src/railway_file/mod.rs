//! The `.railway` file: a layout as versioned JSON, compressed with Zstandard.
//!
//! `docs/adr/0002-railway-file-format.md` explains the format.

mod v1;

use common::layout::{Layout, LayoutError};
use serde_json::Value;
use std::fs::{self, File};
use std::io::{self, Read as _, Write as _};
use std::path::Path;
use thiserror::Error;

/// The extension of the files, without the dot.
pub const EXTENSION: &str = "railway";
/// The version that [`encode`] writes.
pub const CURRENT_VERSION: u64 = v1::VERSION;

const COMPRESSION_LEVEL: i32 = 9;
/// The largest document, after decompression.
const MAX_DOCUMENT_SIZE: u64 = 16 * 1024 * 1024;
/// The largest file. A compressed document is never much larger than the document.
const MAX_FILE_SIZE: u64 = MAX_DOCUMENT_SIZE + 1024 * 1024;

/// Why a file cannot be read or written.
#[derive(Debug, Error)]
pub enum RailwayFileError {
    /// The file cannot be opened, read or written.
    #[error("cannot access the file")]
    Io(#[source] io::Error),
    /// The document breaks a rule that the schema cannot express.
    #[error("the layout is not consistent")]
    Layout(#[source] LayoutError),
    /// The file is not compressed with Zstandard, or it is damaged.
    #[error("the file is not a layout, or it is damaged")]
    NotCompressed(#[source] io::Error),
    /// The content is not JSON.
    #[error("the content of the file is not JSON")]
    NotJson(#[source] serde_json::Error),
    /// The document does not follow the schema of its version.
    #[error("the document is not valid at `{path}`: {details}")]
    Schema {
        /// What is wrong.
        details: String,
        /// Where it is, as a JSON Pointer.
        path: String,
    },
    /// The file is larger than any layout.
    #[error("the file is too large")]
    TooLarge,
    /// The document has no version, or one that this version of Commander does not know.
    #[error("the version of the file is not supported")]
    UnsupportedVersion(Option<u64>),
}

/// Returns the content of the file for `layout`.
///
/// # Errors
/// Returns an error when the compression fails.
pub fn encode(layout: &Layout) -> Result<Vec<u8>, RailwayFileError> {
    let document = serde_json::to_vec(&v1::Document::from(layout)).map_err(RailwayFileError::NotJson)?;
    zstd::encode_all(document.as_slice(), COMPRESSION_LEVEL).map_err(RailwayFileError::Io)
}

/// Reads a layout from the content of a file.
///
/// # Errors
/// Returns an error when the content is damaged, has another version, or is not a valid layout.
pub fn decode(content: &[u8]) -> Result<Layout, RailwayFileError> {
    let document: Value = serde_json::from_slice(&decompress(content)?).map_err(RailwayFileError::NotJson)?;
    match document.get("version").and_then(Value::as_u64) {
        Some(v1::VERSION) => v1::read(document),
        version => Err(RailwayFileError::UnsupportedVersion(version)),
    }
}

/// Reads a file. It blocks, so never call it from a frame.
///
/// # Errors
/// Returns an error when the file cannot be read, and the ones of [`decode`].
pub fn load(path: &Path) -> Result<Layout, RailwayFileError> {
    let file = File::open(path).map_err(RailwayFileError::Io)?;
    let mut content = Vec::new();
    file.take(MAX_FILE_SIZE + 1)
        .read_to_end(&mut content)
        .map_err(RailwayFileError::Io)?;
    if content.len() as u64 > MAX_FILE_SIZE {
        return Err(RailwayFileError::TooLarge);
    }
    decode(&content)
}

/// Writes a file, or replaces it. It blocks, so never call it from a frame.
///
/// An error while writing leaves the old file as it was.
///
/// # Errors
/// Returns an error when the file cannot be written.
pub fn save(path: &Path, layout: &Layout) -> Result<(), RailwayFileError> {
    let content = encode(layout)?;
    let mut temporary_name = path.as_os_str().to_owned();
    temporary_name.push(".tmp");
    let temporary = Path::new(&temporary_name);

    let written = File::create(temporary)
        .and_then(|mut file| {
            file.write_all(&content)?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(temporary, path));
    written.map_err(|error| {
        // The first error is the one to report.
        let _ = fs::remove_file(temporary);
        RailwayFileError::Io(error)
    })
}

fn decompress(content: &[u8]) -> Result<Vec<u8>, RailwayFileError> {
    let decoder = zstd::Decoder::new(content).map_err(RailwayFileError::NotCompressed)?;
    let mut document = Vec::new();
    decoder
        .take(MAX_DOCUMENT_SIZE + 1)
        .read_to_end(&mut document)
        .map_err(RailwayFileError::NotCompressed)?;
    if document.len() as u64 > MAX_DOCUMENT_SIZE {
        return Err(RailwayFileError::TooLarge);
    }
    Ok(document)
}
