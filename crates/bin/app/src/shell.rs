//! The main window: the top bar, the messages, and the mode that the user chose.

use crate::about::{AppInfo, about_dialog};
use crate::banner::{self, BannerAction};
use crate::control::{Control, Operation, Snapshot};
use crate::files::FileDialogs;
use crate::localization::Localization;
use crate::message::{Message, Problem};
use crate::theme;
use crate::top_bar::{self, TopBarAction};
use crate::train::{TrainAction, TrainController};
use common::layout::{GridSize, Layout};
use common::name::LayoutName;
use common::speed::Speed;
use eframe::egui::{Align2, Area, CentralPanel, Context, Frame, Id, Key, Modal, Modifiers, Order, Ui, ViewportCommand};
use layout::panel::{Dragging, PanelAction, PanelView, Scene, operate};
use layout_editor::command::{EditCommand, EditError};
use layout_editor::editor::{Editor, EditorAction};
use layout_editor::history::{History, complete_equipment};
use std::sync::mpsc::Receiver;

const CONFIRMATION_WIDTH: f32 = 420.0;

/// What the window is for.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Draw the layout.
    Build,
    /// Run the trains.
    #[default]
    Drive,
}

/// The state of the main window.
pub struct CommanderApp {
    about_open: bool,
    control: Control,
    editor: Editor,
    files: Box<dyn FileDialogs>,
    history: History,
    info: AppInfo,
    /// Waits for the confirmation of the user, because it replaces the current layout.
    imported: Option<Box<Layout>>,
    /// `None` until the saved one is loaded.
    layout: Option<Layout>,
    localization: Localization,
    messages: Receiver<Message>,
    mode: Mode,
    panel: PanelView,
    problem: Option<Problem>,
    trains: TrainController,
}

impl CommanderApp {
    /// Creates the window with no dialog open. `messages` are the ones of `control`.
    pub fn new(
        localization: Localization,
        info: AppInfo,
        control: Control,
        messages: Receiver<Message>,
        files: Box<dyn FileDialogs>,
    ) -> Self {
        Self {
            about_open: false,
            control,
            editor: Editor::default(),
            files,
            history: History::default(),
            info,
            imported: None,
            layout: None,
            localization,
            messages,
            mode: Mode::default(),
            panel: PanelView::default(),
            problem: None,
            trains: TrainController::default(),
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        self.receive();
        self.stop_shortcuts(ui);

        let snapshot = self.control.snapshot();
        let from_bar = top_bar::show(ui, self.mode, snapshot.state.connection(), &self.localization);
        if let Some(action) = from_bar {
            self.perform(ui, action);
        }
        if let Some(action) = banner::show(ui, &snapshot, self.problem, &self.localization) {
            self.answer(action);
        }
        match self.mode {
            Mode::Build => self.build(ui, &snapshot),
            Mode::Drive => self.drive(ui, &snapshot),
        }

        if self.imported.is_some() {
            self.confirm_import(ui.ctx());
        }
        if self.about_open && about_dialog(ui.ctx(), &self.localization, &self.info) {
            self.about_open = false;
        }
    }

    fn receive(&mut self) {
        while let Ok(message) = self.messages.try_recv() {
            match message {
                Message::Imported(layout) => {
                    let is_empty = self
                        .layout
                        .as_ref()
                        .is_none_or(|layout| layout.elements().next().is_none());
                    if is_empty {
                        self.replace_layout(*layout);
                    } else {
                        self.imported = Some(layout);
                    }
                }
                Message::Loaded(layout) => {
                    self.layout = layout.map(|layout| *layout).or_else(|| self.new_layout());
                    self.complete_equipment();
                }
                Message::Problem(problem) => self.problem = Some(problem),
            }
        }
    }

    fn new_layout(&self) -> Option<Layout> {
        // A test checks that every translation is a valid name.
        let name = LayoutName::new(&self.localization.text("layout-new-name")).ok()?;
        Some(Layout::new(name, GridSize::default()))
    }

    /// Stops all trains with the keyboard, before any widget can use the same keys.
    fn stop_shortcuts(&mut self, ui: &Ui) {
        // Also while typing, and also with a dialog open, which it closes too.
        let escape = ui.input(|input| input.key_pressed(Key::Escape));
        let space = self.mode == Mode::Drive
            && !ui.ctx().text_edit_focused()
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Space));
        if escape || space {
            self.control.perform(Operation::StopAll);
        }
    }

    fn drive(&mut self, ui: &mut Ui, snapshot: &Snapshot) {
        let Some(layout) = &self.layout else {
            return loading(ui, &self.localization);
        };
        let scene = Scene {
            equipment: &snapshot.equipment,
            layout,
            state: Some(&snapshot.state),
        };
        let from_trains = self.trains.show(ui, snapshot, &self.localization);
        let mut action = None;
        let mut wants_to_build = false;
        CentralPanel::no_frame().show(ui, |ui| {
            let canvas = self.panel.show(ui, &scene, Dragging::Pans);
            action = operate(ui, &canvas, &scene, &self.localization);
            self.panel.controls(ui, canvas.response.rect, &self.localization);
            if layout.elements().next().is_none() {
                wants_to_build = no_layout(ui, &self.localization);
            }
        });
        if let Some(action) = action {
            self.control.perform(operation(action));
        }
        if wants_to_build {
            self.mode = Mode::Build;
        }
        for action in from_trains {
            self.control_train(action, snapshot);
        }
    }

    fn control_train(&mut self, action: TrainAction, snapshot: &Snapshot) {
        match action {
            TrainAction::Add => self.trains.add(),
            TrainAction::Edit(id) => {
                if let Some(train) = snapshot.equipment.locomotive(id) {
                    self.trains.edit(train);
                }
            }
            TrainAction::Operate(operation) => self.control.perform(operation),
            TrainAction::Remove(id) => self.control.remove_locomotive(id),
            TrainAction::Save(train) => {
                let old = snapshot.equipment.locomotive(train.id);
                if old.is_some_and(|old| old.address != train.address) {
                    // Nothing could stop it later, because the old address is forgotten.
                    self.control.perform(Operation::Drive(train.id, Speed::STOPPED));
                }
                self.trains.select(train.id);
                self.control.put_locomotive(train);
            }
            TrainAction::Select(id) => self.trains.select(id),
        }
    }

    fn build(&mut self, ui: &mut Ui, snapshot: &Snapshot) {
        let Some(layout) = &self.layout else {
            return loading(ui, &self.localization);
        };
        let scene = Scene {
            equipment: &snapshot.equipment,
            layout,
            state: Some(&snapshot.state),
        };
        let actions = self
            .editor
            .show(ui, &scene, &mut self.panel, &self.history, &self.localization);
        for action in actions {
            match action {
                EditorAction::Edit(command) => self.edit(command),
                EditorAction::Test(action) => self.control.perform(operation(action)),
            }
        }
    }

    fn edit(&mut self, command: EditCommand) {
        let Some(layout) = &mut self.layout else { return };
        let history = &mut self.history;
        match self
            .control
            .edit_equipment(|equipment| history.run(command, layout, equipment))
        {
            Ok(outcome) => {
                if outcome.selected.is_some() {
                    self.editor.select(outcome.selected);
                }
                self.control.save_accessories(outcome.signals, outcome.turnouts);
                self.control.save_layout(layout);
            }
            Err(EditError::NothingToDo) => {}
            Err(EditError::NoRoom | EditError::Refused(_)) => self.problem = Some(Problem::EditRefused),
        }
    }

    fn change_mode(&mut self, mode: Mode) {
        if let Some(command) = self.editor.finish() {
            self.edit(command);
        }
        self.mode = mode;
    }

    fn replace_layout(&mut self, layout: Layout) {
        self.control.save_layout(&layout);
        self.editor = Editor::default();
        self.history = History::default();
        self.layout = Some(layout);
        self.complete_equipment();
        self.panel.fit();
    }

    /// Creates the turnouts and the signals that only the layout has.
    fn complete_equipment(&self) {
        let Some(layout) = &self.layout else { return };
        let created = self
            .control
            .edit_equipment(|equipment| complete_equipment(layout, equipment));
        self.control.save_accessories(created.signals, created.turnouts);
    }

    fn confirm_import(&mut self, ctx: &Context) {
        let frame = Frame::popup(&ctx.global_style()).inner_margin(f32::from(theme::PADDING) * 1.5);
        let texts = &self.localization;
        let modal = Modal::new(Id::unique("confirm-import")).frame(frame).show(ctx, |ui| {
            ui.set_width(CONFIRMATION_WIDTH);
            ui.heading(texts.text("import-title"));
            ui.label(texts.text("import-replaces"));
            ui.horizontal(|ui| {
                let is_cancelled = ui.button(texts.text("import-cancel")).clicked();
                let is_confirmed = ui.button(texts.text("import-confirm")).clicked();
                (is_cancelled, is_confirmed)
            })
            .inner
        });
        let should_close = modal.should_close();
        match modal.inner {
            (_, true) => {
                if let Some(layout) = self.imported.take() {
                    self.replace_layout(*layout);
                }
            }
            (is_cancelled, false) if is_cancelled || should_close => self.imported = None,
            (_, false) => {}
        }
    }

    fn answer(&mut self, action: BannerAction) {
        match action {
            BannerAction::Connect => {
                self.problem = None;
                self.control.connect();
            }
            BannerAction::Dismiss => self.problem = None,
            BannerAction::Perform(Operation::Release) => self.control.perform(Operation::Release),
            BannerAction::Perform(operation) => {
                self.problem = None;
                self.control.perform(operation);
            }
        }
    }

    fn perform(&mut self, ui: &Ui, action: TopBarAction) {
        match action {
            TopBarAction::ChangeMode(mode) => self.change_mode(mode),
            TopBarAction::Connect => {
                self.problem = None;
                self.control.connect();
            }
            TopBarAction::Disconnect => self.control.disconnect(),
            TopBarAction::Export => {
                if let Some(layout) = &self.layout {
                    let choice = self.files.save(layout, &self.localization);
                    self.control.export(layout.clone(), choice);
                }
            }
            TopBarAction::Import => self.control.import(self.files.open(&self.localization)),
            TopBarAction::OpenAbout => {
                self.about_open = true;
                ui.ctx().request_repaint();
            }
            TopBarAction::Quit => ui.ctx().send_viewport_cmd(ViewportCommand::Close),
            TopBarAction::StopAll => self.control.perform(Operation::StopAll),
        }
    }
}

impl eframe::App for CommanderApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(command) = self.editor.finish() {
            self.edit(command);
        }
        self.control.shutdown();
    }
}

fn operation(action: PanelAction) -> Operation {
    match action {
        PanelAction::MoveTurnout(id, position) => Operation::MoveTurnout(id, position),
        PanelAction::SetSignal(id, aspect) => Operation::SetSignal(id, aspect),
    }
}

fn loading(ui: &mut Ui, texts: &Localization) {
    CentralPanel::default().show(ui, |ui| {
        ui.centered_and_justified(|ui| ui.label(texts.text("loading")));
    });
}

/// Tells what to do when there is nothing to show. Returns whether the user wants to draw.
fn no_layout(ui: &Ui, texts: &Localization) -> bool {
    Area::new(Id::unique("no-layout"))
        .fixed_pos(ui.max_rect().center())
        .pivot(Align2::CENTER_CENTER)
        .order(Order::Middle)
        .show(ui.ctx(), |ui| {
            ui.vertical_centered(|ui| {
                ui.label(texts.text("drive-no-layout"));
                ui.button(texts.text("drive-build")).clicked()
            })
            .inner
        })
        .inner
}

#[cfg(test)]
impl CommanderApp {
    pub(crate) fn control(&self) -> &Control {
        &self.control
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::files::Choice;
    use crate::localization::Locale;
    use crate::message::Notifier;
    use crate::top_bar::QUIT;
    use claims::{assert_matches, assert_ok, assert_some};
    use common::id::TurnoutId;
    use common::layout::{Cell, Element, Piece, Rotation, TrackKind, TurnoutKind};
    use common::state::{ConnectionState, EmergencyStop};
    use eframe::egui::{Event, Theme};
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;
    use pretty_assertions::assert_eq;
    use rstest::rstest;
    use std::sync::mpsc::{Sender, channel};
    use std::time::{Duration, Instant};
    use std::{future, thread};

    /// Much longer than anything takes, also on a busy computer.
    const PATIENCE: Duration = Duration::from_secs(20);

    /// The user closes every dialog without choosing.
    struct NoFiles;

    impl FileDialogs for NoFiles {
        fn open(&self, _texts: &Localization) -> Choice {
            Box::pin(future::ready(None))
        }

        fn save(&self, _layout: &Layout, _texts: &Localization) -> Choice {
            Box::pin(future::ready(None))
        }
    }

    pub(crate) fn window(locale: Locale) -> Harness<'static, CommanderApp> {
        window_with_theme(locale, Theme::Light)
    }

    pub(crate) fn window_with_theme(locale: Locale, theme: Theme) -> Harness<'static, CommanderApp> {
        window_with_messages(locale, theme).0
    }

    /// Returns the window, and a way to send it the messages of the background work.
    fn window_with_messages(locale: Locale, theme: Theme) -> (Harness<'static, CommanderApp>, Sender<Message>) {
        let (sender, messages) = channel();
        let mut control = assert_ok!(Control::start(None, Notifier::new(sender.clone(), || {})));
        control.connect();
        let localization = assert_ok!(Localization::new(locale));
        let app = CommanderApp::new(localization, AppInfo::current(), control, messages, Box::new(NoFiles));
        let mut harness = Harness::builder()
            .with_context_setup(theme::install)
            .with_size([1024.0, 600.0])
            .with_theme(theme)
            .build_ui_state(|ui, app: &mut CommanderApp| app.show(ui), app);
        harness.run();
        (harness, sender)
    }

    pub(crate) fn click(harness: &mut Harness<'_, CommanderApp>, label: &str) {
        harness.get_by_label(label).click();
        harness.run();
    }

    /// Draws frames until the background work makes `condition` true.
    pub(crate) fn wait_until(
        harness: &mut Harness<'_, CommanderApp>,
        condition: impl Fn(&Harness<'_, CommanderApp>) -> bool,
    ) {
        let start = Instant::now();
        while !condition(harness) {
            assert!(start.elapsed() < PATIENCE, "it did not happen");
            thread::sleep(Duration::from_millis(5));
            harness.run();
        }
    }

    fn is_stopped(harness: &Harness<'_, CommanderApp>) -> bool {
        harness.state().control.snapshot().state.emergency_stop() == EmergencyStop::Active
    }

    fn layout_with(piece: Piece) -> Layout {
        let mut layout = Layout::new(assert_ok!(LayoutName::new("Faentina")), GridSize::default());
        let id = layout.next_id();
        let cell = Cell::new(5, 5);
        assert_ok!(layout.insert(Element { cell, id, piece }));
        layout
    }

    fn turnout() -> Piece {
        Piece::Turnout {
            kind: TurnoutKind::Left,
            rotation: Rotation::NONE,
            turnout: TurnoutId::random(),
        }
    }

    fn straight() -> Piece {
        Piece::Track {
            kind: TrackKind::Straight,
            rotation: Rotation::NONE,
        }
    }

    fn open_menu(harness: &mut Harness<'_, CommanderApp>) {
        harness.get_by_label("Menu").click();
        harness.run();
    }

    fn open_about(harness: &mut Harness<'_, CommanderApp>, about: &str) {
        open_menu(harness);
        harness.get_by_label(about).click();
        harness.run();
        assert!(harness.state().about_open);
    }

    /// Sees only the commands of the last frame. The harness runs one frame for each input event.
    fn asks_to_close(harness: &mut Harness<'_, CommanderApp>) -> bool {
        harness.step();
        harness
            .output()
            .viewport_output
            .values()
            .any(|viewport| viewport.commands.contains(&ViewportCommand::Close))
    }

    #[rstest]
    #[case(Locale::EnUs, "About Commander", "Quit")]
    #[case(Locale::ItIt, "Informazioni su Commander", "Esci")]
    fn it_should_open_the_menu_from_its_button(
        #[case] locale: Locale,
        #[case] about: &str,
        #[case] quit: &str,
        #[values(Theme::Dark, Theme::Light)] theme: Theme,
    ) {
        let mut harness = window_with_theme(locale, theme);
        assert!(harness.query_by_label(about).is_none());

        open_menu(&mut harness);

        assert!(harness.query_by_label(about).is_some());
        assert!(harness.query_by_label_contains(quit).is_some());
    }

    #[rstest]
    #[case(Locale::EnUs, "About Commander", ["Version", "Author", "Licence", "Repository", "Train drawings"])]
    #[case(Locale::ItIt, "Informazioni su Commander", ["Versione", "Autore", "Licenza", "Repository", "Disegni dei treni"])]
    fn it_should_show_the_information_about_the_application(
        #[case] locale: Locale,
        #[case] about: &str,
        #[case] labels: [&str; 5],
        #[values(Theme::Dark, Theme::Light)] theme: Theme,
    ) {
        let mut harness = window_with_theme(locale, theme);

        open_about(&mut harness, about);

        let values = [
            env!("CARGO_PKG_VERSION"),
            "CarloMicieli",
            env!("CARGO_PKG_LICENSE"),
            env!("CARGO_PKG_REPOSITORY"),
        ];
        for text in labels.into_iter().chain(values) {
            assert!(harness.query_by_label(text).is_some(), "{text} is missing");
        }
    }

    #[rstest]
    #[case(Locale::EnUs, "About Commander", "Close")]
    #[case(Locale::ItIt, "Informazioni su Commander", "Chiudi")]
    fn it_should_close_the_dialog_with_its_button(#[case] locale: Locale, #[case] about: &str, #[case] close: &str) {
        let mut harness = window(locale);
        open_about(&mut harness, about);

        harness.get_by_label(close).click();
        harness.run();

        assert!(!harness.state().about_open);
    }

    #[test]
    fn it_should_close_the_dialog_with_escape() {
        let mut harness = window(Locale::EnUs);
        open_about(&mut harness, "About Commander");

        harness.key_press(Key::Escape);
        harness.run();

        assert!(!harness.state().about_open);
    }

    #[test]
    fn it_should_quit_from_the_menu() {
        let mut harness = window(Locale::EnUs);
        open_menu(&mut harness);

        harness.get_by_label_contains("Quit").click();

        assert!(asks_to_close(&mut harness));
    }

    #[rstest]
    #[case(false)]
    #[case(true)]
    fn it_should_quit_with_the_shortcut(#[case] about_open: bool) {
        let mut harness = window(Locale::EnUs);
        harness.state_mut().about_open = about_open;
        harness.run();
        assert!(!asks_to_close(&mut harness));

        harness.event(Event::Key {
            key: QUIT.logical_key,
            modifiers: QUIT.modifiers,
            physical_key: None,
            pressed: true,
            repeat: false,
        });

        assert!(asks_to_close(&mut harness));
    }

    #[rstest]
    #[case(Key::Escape, "Drive")]
    #[case(Key::Escape, "Build")]
    #[case(Key::Space, "Drive")]
    fn it_should_stop_every_train_with_the_keyboard(#[case] key: Key, #[case] mode: &str) {
        let mut harness = window(Locale::EnUs);
        click(&mut harness, mode);

        harness.key_press(key);
        harness.run();

        assert!(is_stopped(&harness));
        click(&mut harness, "Release");
        assert!(!is_stopped(&harness));
    }

    #[test]
    fn it_should_stop_with_the_space_bar_and_not_press_the_focused_button() {
        let mut harness = window(Locale::EnUs);
        harness.get_by_label("Build").focus();
        harness.run();

        harness.key_press(Key::Space);
        harness.run();

        assert!(is_stopped(&harness));
        assert_eq!(Mode::Drive, harness.state().mode);
    }

    #[rstest]
    #[case(Locale::EnUs, "Build", "Stop all")]
    #[case(Locale::ItIt, "Costruisci", "Ferma tutto")]
    fn it_should_have_the_stop_button_in_the_same_place_in_every_mode(
        #[case] locale: Locale,
        #[case] build: &str,
        #[case] stop: &str,
    ) {
        let mut harness = window(locale);
        let place = harness.get_by_label(stop).rect();
        assert!(place.width() >= 100.0 && place.right() < 1024.0);

        click(&mut harness, build);
        assert_eq!(place, harness.get_by_label(stop).rect());

        click(&mut harness, stop);
        assert!(is_stopped(&harness));
    }

    #[test]
    fn it_should_not_react_to_the_space_bar_while_drawing() {
        let mut harness = window(Locale::EnUs);
        click(&mut harness, "Build");

        harness.key_press(Key::Space);
        harness.run();

        assert!(!is_stopped(&harness));
    }

    #[test]
    fn it_should_disconnect_and_connect_again() {
        let mut harness = window(Locale::EnUs);

        click(&mut harness, "Simulator connected");
        let connection = harness.state().control.snapshot().state.connection();
        assert_eq!(ConnectionState::Disconnected, connection);

        click(&mut harness, "Simulator not connected");
        harness.get_by_label("Simulator connected");
    }

    #[test]
    fn it_should_offer_to_connect_after_the_station_is_lost() {
        let mut harness = window(Locale::EnUs);
        assert_some!(harness.state().control.simulator()).disconnect();
        wait_until(&mut harness, |harness| harness.query_by_label("Connect").is_some());

        click(&mut harness, "Connect");

        assert_eq!(None, harness.state().problem);
        harness.get_by_label("Simulator connected");
    }

    #[test]
    fn it_should_import_into_an_empty_layout_without_asking() {
        let (mut harness, messages) = window_with_messages(Locale::EnUs, Theme::Light);
        let imported = layout_with(turnout());

        assert_ok!(messages.send(Message::Imported(Box::new(imported.clone()))));
        harness.run();

        assert_eq!(Some(&imported), harness.state().layout.as_ref());
        // The turnout is not known here, and gets a name.
        harness.get_by_label("Turnout T1: unknown position");
    }

    #[rstest]
    #[case("Cancel", 0)]
    #[case("Replace", 1)]
    fn it_should_ask_before_it_replaces_a_layout(#[case] answer: &str, #[case] expected: usize) {
        let (mut harness, messages) = window_with_messages(Locale::EnUs, Theme::Light);
        let layouts = [layout_with(straight()), layout_with(turnout())];
        for layout in &layouts {
            assert_ok!(messages.send(Message::Imported(Box::new(layout.clone()))));
            harness.run();
        }
        assert_eq!(Some(&layouts[0]), harness.state().layout.as_ref());

        click(&mut harness, answer);

        assert_eq!(Some(&layouts[expected]), harness.state().layout.as_ref());
        assert!(harness.query_by_label(answer).is_none());
    }

    #[test]
    fn it_should_move_a_turnout_from_the_panel() {
        let (mut harness, messages) = window_with_messages(Locale::EnUs, Theme::Light);
        assert_ok!(messages.send(Message::Imported(Box::new(layout_with(turnout())))));
        harness.run();

        click(&mut harness, "Turnout T1: unknown position");
        assert_eq!(Some(Problem::NoAddress), {
            harness.run();
            harness.state().problem
        });
        click(&mut harness, "Close");

        harness.state().control.edit_equipment(|equipment| {
            let mut known = assert_some!(equipment.turnouts().next()).clone();
            known.address = Some(assert_ok!(common::address::AccessoryAddress::new(1)));
            equipment.put_turnout(known);
        });
        harness.run();
        click(&mut harness, "Turnout T1: unknown position");
        harness.get_by_label("Turnout T1: waiting for the station");
        wait_until(&mut harness, |harness| {
            harness.query_by_label("Turnout T1: straight").is_some()
        });
    }

    #[test]
    fn it_should_open_the_editor_from_the_empty_panel() {
        let mut harness = window(Locale::EnUs);

        click(&mut harness, "Draw the layout");

        assert_eq!(Mode::Build, harness.state().mode);
        harness.get_by_label("Left turnout");
    }

    #[test]
    fn it_should_keep_the_text_of_the_editor_when_the_mode_changes() {
        let (mut harness, messages) = window_with_messages(Locale::EnUs, Theme::Light);
        assert_ok!(messages.send(Message::Imported(Box::new(layout_with(turnout())))));
        harness.run();
        click(&mut harness, "Build");
        click(&mut harness, "T1: no address");
        let address = harness.get_by_role_and_label(eframe::egui::accesskit::Role::TextInput, "Address");
        address.focus();
        harness.run();
        harness
            .get_by_role_and_label(eframe::egui::accesskit::Role::TextInput, "Address")
            .type_text("12");
        harness.run();

        click(&mut harness, "Drive");

        let equipment = harness.state().control.snapshot().equipment;
        let address = assert_some!(equipment.turnouts().next()).address;
        assert_eq!(Some(12), address.map(|address| address.value()));
    }

    #[rstest]
    fn it_should_show_both_modes_in_every_language_and_theme(
        #[values((Locale::EnUs, "Build"), (Locale::ItIt, "Costruisci"))] language: (Locale, &str),
        #[values(Theme::Dark, Theme::Light)] theme: Theme,
    ) {
        let (locale, build) = language;
        let mut harness = window_with_theme(locale, theme);
        assert_matches!(&harness.state().layout, Some(_));

        click(&mut harness, build);

        assert_eq!(Mode::Build, harness.state().mode);
    }
}
