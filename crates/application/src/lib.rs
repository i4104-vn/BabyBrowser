//! Application layer: commands and state transitions for the browser shell.

use babybrowser_domain::{BrowserWorkspace, SidebarItemId, TabId};
use babybrowser_ports::PreferencesRepository;

#[derive(Debug, Clone, PartialEq)]
pub enum BrowserCommand {
    SelectTab(TabId),
    TogglePin(TabId),
    MoveTabLeft(TabId),
    MoveTabRight(TabId),
    NewTab,
    CloseTab(TabId),
    ToggleSidebar,
    PinTabToSidebar(TabId),
    OpenSidebarItem(SidebarItemId),
    ResizeSidebar { delta: f32, viewport_width: f32 },
}

pub struct BrowserSession {
    pub workspace: BrowserWorkspace,
    preferences: std::sync::Arc<dyn PreferencesRepository>,
    next_tab_id: u64,
    next_sidebar_item_id: u64,
}

impl BrowserSession {
    pub fn new(preferences: std::sync::Arc<dyn PreferencesRepository>) -> Self {
        let saved = preferences.load_sidebar();
        Self {
            workspace: BrowserWorkspace::demo(saved.width),
            preferences,
            next_tab_id: 10,
            next_sidebar_item_id: 10,
        }
    }

    pub fn dispatch(&mut self, command: BrowserCommand) {
        match command {
            BrowserCommand::SelectTab(id) => self.workspace.select_tab(id),
            BrowserCommand::TogglePin(id) => self.workspace.toggle_pin(id),
            BrowserCommand::MoveTabLeft(id) => self.workspace.move_tab(id, -1),
            BrowserCommand::MoveTabRight(id) => self.workspace.move_tab(id, 1),
            BrowserCommand::NewTab => self.new_tab(),
            BrowserCommand::CloseTab(id) => self.close_tab(id),
            BrowserCommand::ToggleSidebar => {
                self.workspace.sidebar.open = !self.workspace.sidebar.open
            }
            BrowserCommand::PinTabToSidebar(id) => self.pin_tab_to_sidebar(id),
            BrowserCommand::OpenSidebarItem(id) => self.open_sidebar_item(id),
            BrowserCommand::ResizeSidebar {
                delta,
                viewport_width,
            } => {
                self.workspace.viewport_width = viewport_width;
                self.workspace.sidebar.resize_by(delta, viewport_width);
                let _ = self.preferences.save_sidebar(self.workspace.sidebar);
            }
        }
    }

    fn new_tab(&mut self) {
        let id = TabId(self.next_tab_id);
        self.next_tab_id += 1;
        self.workspace.tabs.push(babybrowser_domain::Tab::new(
            id,
            "New tab",
            "baby://newtab",
            '✦',
        ));
        self.workspace.select_tab(id);
    }

    fn close_tab(&mut self, id: TabId) {
        if self.workspace.tabs.len() == 1 {
            return;
        }
        let was_active = self.workspace.active_tab == id;
        self.workspace.tabs.retain(|tab| tab.id != id);
        if was_active && let Some(tab) = self.workspace.tabs.first() {
            self.workspace.active_tab = tab.id;
        }
    }

    fn open_sidebar_item(&mut self, id: SidebarItemId) {
        if let Some(item) = self
            .workspace
            .sidebar_items
            .iter()
            .find(|item| item.id == id)
        {
            let tab_id = TabId(self.next_tab_id);
            self.next_tab_id += 1;
            self.workspace.tabs.push(babybrowser_domain::Tab::new(
                tab_id,
                item.title.clone(),
                item.target_url.clone(),
                item.icon,
            ));
            self.workspace.select_tab(tab_id);
            self.workspace.sidebar.open = false;
        }
    }

    fn pin_tab_to_sidebar(&mut self, id: TabId) {
        let Some(tab) = self.workspace.tabs.iter().find(|tab| tab.id == id) else {
            return;
        };
        if self
            .workspace
            .sidebar_items
            .iter()
            .any(|item| item.target_url == tab.url)
        {
            self.workspace.sidebar.open = true;
            return;
        }

        self.workspace
            .sidebar_items
            .push(babybrowser_domain::SidebarItem {
                id: SidebarItemId(self.next_sidebar_item_id),
                title: tab.title.clone(),
                subtitle: "Pinned tab".into(),
                icon: tab.icon,
                target_url: tab.url.clone(),
            });
        self.next_sidebar_item_id += 1;
        self.workspace.sidebar.open = true;
    }
}
