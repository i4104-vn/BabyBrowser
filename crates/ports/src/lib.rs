//! Ports define the boundary between the application core and external systems.

use babybrowser_domain::{SidebarState, TabId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineNavigation {
    pub tab_id: TabId,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowserEngineEvent {
    TitleChanged { tab_id: TabId, title: String },
    AddressChanged { tab_id: TabId, url: String },
    FaviconChanged { tab_id: TabId, icon: char },
    LoadingChanged { tab_id: TabId, loading: bool },
    Crashed { tab_id: TabId },
}

/// Outbound port implemented by the future CEF adapter.
pub trait BrowserEngine: Send + Sync {
    fn open(&self, navigation: EngineNavigation) -> Result<(), EngineError>;
    fn close(&self, tab_id: TabId) -> Result<(), EngineError>;
    fn navigate(&self, navigation: EngineNavigation) -> Result<(), EngineError>;
    fn go_back(&self, tab_id: TabId) -> Result<(), EngineError>;
    fn go_forward(&self, tab_id: TabId) -> Result<(), EngineError>;
    fn reload(&self, tab_id: TabId) -> Result<(), EngineError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError {
    pub message: String,
}

impl EngineError {
    pub fn unavailable(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Outbound port for user-level browser preferences.
pub trait PreferencesRepository: Send + Sync {
    fn load_sidebar(&self) -> SidebarState;
    fn save_sidebar(&self, sidebar: SidebarState) -> Result<(), PreferencesError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreferencesError {
    pub message: String,
}
