//! Lists the rolling stock symbols, so that the application contains every file of the folder.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

const FOLDERS: [&str; 3] = ["families", "generic", "prototypes"];

fn main() -> io::Result<()> {
    let root = Path::new(&variable("CARGO_MANIFEST_DIR")?).join("../../../assets/rolling-stock");
    let mut catalogue = String::from("[\n");
    for folder in FOLDERS {
        let path = root.join(folder);
        println!("cargo:rerun-if-changed={}", path.display());
        let mut files: Vec<PathBuf> = fs::read_dir(&path)?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<io::Result<_>>()?;
        files.sort();
        for file in files
            .iter()
            .filter(|file| file.extension().is_some_and(|kind| kind == "svg"))
        {
            let name = file.file_stem().unwrap_or_default().to_string_lossy();
            let file = file.canonicalize()?;
            writeln!(
                catalogue,
                "    Symbol {{ id: \"{folder}/{name}\", svg: include_str!({:?}) }},",
                file.display().to_string()
            )
            .map_err(io::Error::other)?;
        }
    }
    catalogue.push_str("]\n");
    fs::write(Path::new(&variable("OUT_DIR")?).join("rolling_stock.rs"), catalogue)
}

fn variable(name: &str) -> io::Result<String> {
    env::var(name).map_err(io::Error::other)
}
