//! File-backed preference adapter.

use std::path::PathBuf;

use babybrowser_domain::SidebarState;
use babybrowser_ports::{PreferencesError, PreferencesRepository};

pub struct FilePreferencesRepository {
    path: PathBuf,
}

impl FilePreferencesRepository {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn in_local_project() -> Self {
        Self::new(PathBuf::from(".babybrowser/preferences.conf"))
    }
}

impl PreferencesRepository for FilePreferencesRepository {
    fn load_sidebar(&self) -> SidebarState {
        let Ok(contents) = std::fs::read_to_string(&self.path) else {
            return SidebarState::new(SidebarState::DEFAULT_WIDTH);
        };
        let width = contents
            .lines()
            .find_map(|line| line.strip_prefix("sidebar_width=")?.parse::<f32>().ok())
            .unwrap_or(SidebarState::DEFAULT_WIDTH);
        SidebarState::new(width)
    }

    fn save_sidebar(&self, sidebar: SidebarState) -> Result<(), PreferencesError> {
        let Some(parent) = self.path.parent() else {
            return Err(PreferencesError {
                message: "preferences path has no parent".into(),
            });
        };
        std::fs::create_dir_all(parent).map_err(|error| PreferencesError {
            message: format!("failed to create preferences directory: {error}"),
        })?;
        std::fs::write(&self.path, format!("sidebar_width={}\n", sidebar.width)).map_err(|error| {
            PreferencesError {
                message: format!("failed to write preferences: {error}"),
            }
        })
    }
}
