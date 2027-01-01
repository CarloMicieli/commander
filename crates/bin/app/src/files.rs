//! The dialogs to choose a `.railway` file.

use crate::localization::Localization;
use common::layout::Layout;
use data::railway_file::EXTENSION;
use rfd::AsyncFileDialog;
use std::path::PathBuf;
use std::pin::Pin;

/// The choice of the user, or `None` when there is none.
pub type Choice = Pin<Box<dyn Future<Output = Option<PathBuf>> + Send>>;

/// Characters that a file name cannot have on some systems.
const FORBIDDEN: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// Asks the user for a file, without waiting for the answer.
pub trait FileDialogs {
    /// Asks for a file to read.
    fn open(&self, texts: &Localization) -> Choice;

    /// Asks where to write `layout`.
    fn save(&self, layout: &Layout, texts: &Localization) -> Choice;
}

/// The dialogs of the desktop.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemDialogs;

impl FileDialogs for SystemDialogs {
    fn open(&self, texts: &Localization) -> Choice {
        let choice = dialog(texts, "files-import").pick_file();
        Box::pin(async { choice.await.map(|file| file.path().to_owned()) })
    }

    fn save(&self, layout: &Layout, texts: &Localization) -> Choice {
        let choice = dialog(texts, "files-export")
            .set_file_name(file_name(layout))
            .save_file();
        Box::pin(async { choice.await.map(|file| file.path().to_owned()) })
    }
}

fn dialog(texts: &Localization, title: &str) -> AsyncFileDialog {
    AsyncFileDialog::new()
        .add_filter(texts.text("files-type"), &[EXTENSION])
        .set_title(texts.text(title))
}

fn file_name(layout: &Layout) -> String {
    format!("{}.{EXTENSION}", layout.name().as_str().replace(FORBIDDEN, "-"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_ok;
    use common::layout::GridSize;
    use common::name::LayoutName;
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    #[rstest]
    #[case("Porrettana", "Porrettana.railway")]
    #[case("Bologna / Pistoia", "Bologna - Pistoia.railway")]
    fn it_should_propose_the_name_of_the_layout(#[case] name: &str, #[case] expected: &str) {
        let layout = Layout::new(assert_ok!(LayoutName::new(name)), GridSize::default());

        assert_eq!(expected, file_name(&layout));
    }
}
