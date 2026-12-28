//! Pure browser-chrome domain model.
//! This crate intentionally has no UI, filesystem, or Chromium dependency.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TabId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SidebarItemId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub id: TabId,
    pub title: String,
    pub url: String,
    pub icon: char,
    pub pinned: bool,
}

impl Tab {
    pub fn new(id: TabId, title: impl Into<String>, url: impl Into<String>, icon: char) -> Self {
        Self {
            id,
            title: title.into(),
            url: url.into(),
            icon,
            pinned: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarItem {
    pub id: SidebarItemId,
    pub title: String,
    pub subtitle: String,
    pub icon: char,
    pub target_url: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidebarState {
    pub open: bool,
    pub width: f32,
}

impl SidebarState {
    pub const MIN_WIDTH: f32 = 240.0;
    pub const DEFAULT_WIDTH: f32 = 360.0;

    pub fn new(width: f32) -> Self {
        Self {
            open: false,
            width: Self::clamp_width(width, 1440.0),
        }
    }

    pub fn clamp_width(width: f32, viewport_width: f32) -> f32 {
        let viewport_width = viewport_width.max(Self::MIN_WIDTH * 2.0);
        width.clamp(Self::MIN_WIDTH, viewport_width * 0.5)
    }

    pub fn resize_by(&mut self, delta: f32, viewport_width: f32) {
        self.width = Self::clamp_width(self.width + delta, viewport_width);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BrowserWorkspace {
    pub tabs: Vec<Tab>,
    pub active_tab: TabId,
    pub sidebar_items: Vec<SidebarItem>,
    pub sidebar: SidebarState,
    pub viewport_width: f32,
}

impl BrowserWorkspace {
    pub fn demo(sidebar_width: f32) -> Self {
        let tabs = vec![
            Tab::new(TabId(1), "New tab", "baby://newtab", '✦'),
            Tab::new(TabId(2), "Rust Lang", "https://www.rust-lang.org", 'R'),
            Tab::new(
                TabId(3),
                "CEF Docs",
                "https://chromiumembedded.github.io/cef/",
                'C',
            ),
        ];

        Self {
            active_tab: TabId(1),
            tabs,
            sidebar_items: vec![
                SidebarItem {
                    id: SidebarItemId(1),
                    title: "Reading list".into(),
                    subtitle: "Saved pages".into(),
                    icon: '▤',
                    target_url: "baby://reading-list".into(),
                },
                SidebarItem {
                    id: SidebarItemId(2),
                    title: "Bookmarks".into(),
                    subtitle: "Quick access".into(),
                    icon: '★',
                    target_url: "baby://bookmarks".into(),
                },
                SidebarItem {
                    id: SidebarItemId(3),
                    title: "Downloads".into(),
                    subtitle: "Recent files".into(),
                    icon: '↓',
                    target_url: "baby://downloads".into(),
                },
            ],
            sidebar: SidebarState::new(sidebar_width),
            viewport_width: 1440.0,
        }
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.id == self.active_tab)
    }

    pub fn pinned_tabs(&self) -> impl Iterator<Item = &Tab> {
        self.tabs.iter().filter(|tab| tab.pinned)
    }

    pub fn unpinned_tabs(&self) -> impl Iterator<Item = &Tab> {
        self.tabs.iter().filter(|tab| !tab.pinned)
    }

    pub fn tab_index(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == id)
    }

    pub fn toggle_pin(&mut self, id: TabId) {
        if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.pinned = !tab.pinned;
        }
        self.normalize_tab_order();
    }

    pub fn move_tab(&mut self, id: TabId, direction: i8) {
        let Some(index) = self.tab_index(id) else {
            return;
        };
        let target = if direction < 0 {
            index.saturating_sub(1)
        } else {
            (index + 1).min(self.tabs.len().saturating_sub(1))
        };

        if target != index {
            self.tabs.swap(index, target);
        }
        self.normalize_tab_order();
    }

    pub fn select_tab(&mut self, id: TabId) {
        if self.tabs.iter().any(|tab| tab.id == id) {
            self.active_tab = id;
        }
    }

    fn normalize_tab_order(&mut self) {
        let mut pinned = Vec::with_capacity(self.tabs.len());
        let mut regular = Vec::with_capacity(self.tabs.len());
        for tab in self.tabs.drain(..) {
            if tab.pinned {
                pinned.push(tab);
            } else {
                regular.push(tab);
            }
        }
        pinned.extend(regular);
        self.tabs = pinned;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawer_width_is_limited_to_half_of_viewport() {
        assert_eq!(SidebarState::clamp_width(999.0, 1200.0), 600.0);
        assert_eq!(
            SidebarState::clamp_width(10.0, 1200.0),
            SidebarState::MIN_WIDTH
        );
    }

    #[test]
    fn pinning_keeps_pinned_tabs_before_regular_tabs() {
        let mut workspace = BrowserWorkspace::demo(320.0);
        workspace.toggle_pin(TabId(3));

        assert!(workspace.tabs[0].pinned);
        assert_eq!(workspace.tabs[0].id, TabId(3));
    }

    #[test]
    fn moving_a_tab_changes_its_position() {
        let mut workspace = BrowserWorkspace::demo(320.0);
        workspace.move_tab(TabId(2), 1);

        assert_eq!(workspace.tabs[1].id, TabId(3));
        assert_eq!(workspace.tabs[2].id, TabId(2));
    }
}
