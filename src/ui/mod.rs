pub mod main_view;
pub mod settings;
pub mod shell;
pub mod theme;
pub mod widgets;

#[derive(Clone, Debug)]
pub enum Action {
    StartSession,
    StopSession,
    ToggleSettings,
    BrowseGamePath,
    ReloadWebhooks,
    TestDiscord,
    CheckUpdates,
    OpenFolder,
    OpenScreenshot(String),
    DismissBeta,
}
