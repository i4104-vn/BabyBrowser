//! Iced adapter for the BabyBrowser chrome prototype.

use std::sync::Arc;
use std::time::Duration;

use babybrowser_application::{BrowserCommand, BrowserSession};
use babybrowser_chromium::UnavailableChromiumEngine;
use babybrowser_domain::{SidebarItem, Tab, TabId};
use babybrowser_persistence::FilePreferencesRepository;
use babybrowser_ports::{BrowserEngine, BrowserSurface, PreferencesRepository};
use iced::widget::{
    Space, button, column, container, image, mouse_area, row, scrollable, stack, text, text_input,
};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Shadow, Subscription, Task, Theme,
};

const BG: Color = Color::from_rgb(0.055, 0.067, 0.09);
const SURFACE: Color = Color::from_rgb(0.09, 0.11, 0.15);
const SURFACE_2: Color = Color::from_rgb(0.12, 0.14, 0.19);
const BORDER: Color = Color::from_rgb(0.18, 0.21, 0.28);
const TEXT: Color = Color::from_rgb(0.89, 0.91, 0.96);
const MUTED: Color = Color::from_rgb(0.52, 0.57, 0.68);
const ACCENT: Color = Color::from_rgb(0.36, 0.68, 0.96);

#[derive(Debug, Clone)]
pub enum Message {
    SelectTab(TabId),
    TogglePin(TabId),
    MoveTabLeft(TabId),
    MoveTabRight(TabId),
    CloseTab(TabId),
    NewTab,
    ToggleSidebar,
    PinToSidebar(TabId),
    OpenSidebarItem(babybrowser_domain::SidebarItemId),
    ResizeSidebar(f32),
    AddressChanged(String),
    Navigate,
    Minimize,
    Maximize,
    CloseWindow,
    BeginWindowDrag,
    FrameTick,
}

pub struct BrowserShell {
    session: BrowserSession,
    address: String,
    maximized: bool,
    surface: Option<Arc<dyn BrowserSurface>>,
    browser_image: Option<iced::widget::image::Handle>,
}

fn app_theme(_: &BrowserShell) -> Theme {
    Theme::Dark
}

fn app_title(_: &BrowserShell) -> String {
    "BabyBrowser".to_string()
}

impl BrowserShell {
    pub fn new(
        preferences: Arc<dyn PreferencesRepository>,
        engine: Arc<dyn BrowserEngine>,
        surface: Option<Arc<dyn BrowserSurface>>,
    ) -> Self {
        let session = BrowserSession::new(preferences, engine);
        let address = session
            .workspace
            .active_tab()
            .map(|tab| tab.url.clone())
            .unwrap_or_default();
        Self {
            session,
            address,
            maximized: false,
            surface,
            browser_image: None,
        }
    }

    pub fn run() -> iced::Result {
        let preferences: Arc<dyn PreferencesRepository> =
            Arc::new(FilePreferencesRepository::in_local_project());
        let engine: Arc<dyn BrowserEngine> = Arc::new(UnavailableChromiumEngine);
        Self::run_with_engine(preferences, engine, None)
    }

    pub fn run_with_engine(
        preferences: Arc<dyn PreferencesRepository>,
        engine: Arc<dyn BrowserEngine>,
        surface: Option<Arc<dyn BrowserSurface>>,
    ) -> iced::Result {
        iced::application(
            move || {
                (
                    Self::new(
                        Arc::clone(&preferences),
                        Arc::clone(&engine),
                        surface.clone(),
                    ),
                    Task::none(),
                )
            },
            update,
            view,
        )
        .theme(app_theme)
        .title(app_title)
        .subscription(subscription)
        .window_size(iced::Size::new(1440.0, 900.0))
        .decorations(false)
        .run()
    }
}

fn subscription(shell: &BrowserShell) -> Subscription<Message> {
    if shell.surface.is_some() {
        iced::time::every(Duration::from_millis(16)).map(|_| Message::FrameTick)
    } else {
        Subscription::none()
    }
}

pub fn update(shell: &mut BrowserShell, message: Message) -> Task<Message> {
    match message {
        Message::SelectTab(id) => {
            shell.session.dispatch(BrowserCommand::SelectTab(id));
            shell.browser_image = None;
            if let Some(tab) = shell.session.workspace.active_tab() {
                shell.address = tab.url.clone();
            }
        }
        Message::TogglePin(id) => shell.session.dispatch(BrowserCommand::TogglePin(id)),
        Message::MoveTabLeft(id) => shell.session.dispatch(BrowserCommand::MoveTabLeft(id)),
        Message::MoveTabRight(id) => shell.session.dispatch(BrowserCommand::MoveTabRight(id)),
        Message::CloseTab(id) => {
            shell.session.dispatch(BrowserCommand::CloseTab(id));
            shell.browser_image = None;
        }
        Message::NewTab => {
            shell.session.dispatch(BrowserCommand::NewTab);
            shell.browser_image = None;
        }
        Message::ToggleSidebar => shell.session.dispatch(BrowserCommand::ToggleSidebar),
        Message::PinToSidebar(id) => shell.session.dispatch(BrowserCommand::PinTabToSidebar(id)),
        Message::OpenSidebarItem(id) => {
            shell.session.dispatch(BrowserCommand::OpenSidebarItem(id));
            shell.browser_image = None;
        }
        Message::ResizeSidebar(delta) => shell.session.dispatch(BrowserCommand::ResizeSidebar {
            delta,
            viewport_width: shell.session.workspace.viewport_width,
        }),
        Message::AddressChanged(address) => shell.address = address,
        Message::Navigate => {
            shell.browser_image = None;
            shell.session.dispatch(BrowserCommand::Navigate {
                tab_id: shell.session.workspace.active_tab,
                url: shell.address.clone(),
            });
        }
        Message::Minimize => {
            return iced::window::latest().then(|id| match id {
                Some(id) => iced::window::minimize(id, true),
                None => Task::none(),
            });
        }
        Message::Maximize => {
            shell.maximized = !shell.maximized;
            return iced::window::latest().then(|id| match id {
                Some(id) => iced::window::toggle_maximize(id),
                None => Task::none(),
            });
        }
        Message::CloseWindow => return iced::exit(),
        Message::BeginWindowDrag => {
            return iced::window::latest().then(|id| match id {
                Some(id) => iced::window::drag(id),
                None => Task::none(),
            });
        }
        Message::FrameTick => {
            let Some(surface) = shell.surface.as_ref() else {
                return Task::none();
            };
            let Some(frame) = surface.take_frame(shell.session.workspace.active_tab) else {
                return Task::none();
            };
            shell.browser_image = Some(iced::widget::image::Handle::from_rgba(
                frame.width,
                frame.height,
                frame.pixels,
            ));
        }
    }
    Task::none()
}

pub fn view(shell: &BrowserShell) -> Element<'_, Message> {
    let base = column![titlebar(shell), navigation_bar(shell), content(shell)]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill);

    let page = row![sidebar_rail(shell), stack![base, drawer(shell)]]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill);

    container(page)
        .style(|_| surface_style(BG, 0.0))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn titlebar(shell: &BrowserShell) -> Element<'_, Message> {
    let pinned = shell
        .session
        .workspace
        .pinned_tabs()
        .map(|tab| tab_chip(tab, shell.session.workspace.active_tab))
        .collect::<Vec<_>>();
    let regular = shell
        .session
        .workspace
        .unpinned_tabs()
        .map(|tab| tab_chip(tab, shell.session.workspace.active_tab))
        .collect::<Vec<_>>();

    let mut tabs = row![text("B").size(18).color(ACCENT)]
        .spacing(6)
        .align_y(Alignment::Center);
    for tab in pinned.into_iter().chain(regular) {
        tabs = tabs.push(tab);
    }
    tabs = tabs.push(
        button(text("+").size(20))
            .on_press(Message::NewTab)
            .style(icon_button),
    );

    let drag_region = mouse_area(
        container(Space::new().width(Length::Fill).height(Length::Fill))
            .style(|_| container::Style::default())
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::BeginWindowDrag)
    .on_double_click(Message::Maximize)
    .interaction(iced::mouse::Interaction::Grab);

    let controls = row![
        button(text("—").size(16))
            .on_press(Message::Minimize)
            .style(window_button),
        button(text(if shell.maximized { "❐" } else { "□" }).size(14))
            .on_press(Message::Maximize)
            .style(window_button),
        button(text("×").size(18))
            .on_press(Message::CloseWindow)
            .style(close_button),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    container(
        row![tabs, drag_region, controls]
            .spacing(12)
            .align_y(Alignment::Center),
    )
    .padding([8, 12])
    .style(|_| surface_style(SURFACE, 0.0))
    .width(Length::Fill)
    .height(Length::Fixed(52.0))
    .into()
}

fn tab_chip(tab: &Tab, active_id: TabId) -> Element<'_, Message> {
    let active = tab.id == active_id;
    let label = if tab.pinned {
        format!("{}", tab.icon)
    } else {
        format!("{}  {}", tab.icon, tab.title)
    };
    let mut chip = button(text(label).size(if tab.pinned { 17 } else { 13 }))
        .on_press(Message::SelectTab(tab.id))
        .padding([7, if tab.pinned { 11 } else { 10 }])
        .style(tab_button_style(active));
    if !tab.pinned {
        chip = chip.on_press(Message::SelectTab(tab.id));
    }
    chip.into()
}

fn navigation_bar(shell: &BrowserShell) -> Element<'_, Message> {
    let active = shell.session.workspace.active_tab();
    let title = active.map(|tab| tab.title.as_str()).unwrap_or("New tab");
    container(
        row![
            button(text("‹").size(24)).style(icon_button),
            button(text("›").size(24)).style(icon_button),
            button(text("↻").size(18)).style(icon_button),
            text_input("Search or enter address", &shell.address)
                .on_input(Message::AddressChanged)
                .on_submit(Message::Navigate)
                .padding([9, 14])
                .style(address_style),
            text(title).size(12).color(MUTED),
            Space::new().width(Length::Fill),
            button(text("⋯").size(22)).style(icon_button),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([8, 14])
    .style(|_| surface_style(SURFACE_2, 1.0))
    .width(Length::Fill)
    .height(Length::Fixed(58.0))
    .into()
}

fn content(shell: &BrowserShell) -> Element<'_, Message> {
    if let Some(browser_image) = shell.browser_image.as_ref() {
        return container(
            image(browser_image.clone())
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .style(|_| surface_style(BG, 0.0))
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    }

    let active = shell.session.workspace.active_tab();
    let (icon, title, url) = active
        .map(|tab| (tab.icon, tab.title.as_str(), tab.url.as_str()))
        .unwrap_or(('✦', "New tab", "baby://newtab"));

    let helper = column![
        text(format!("{icon}  {title}")).size(28).color(TEXT),
        text(url).size(14).color(ACCENT),
        text("Browser content surface — Chromium/CEF will appear here when enabled.")
            .size(14)
            .color(MUTED),
        row![
            action_button(
                "← Move tab",
                Message::MoveTabLeft(shell.session.workspace.active_tab)
            ),
            action_button(
                "Move tab →",
                Message::MoveTabRight(shell.session.workspace.active_tab)
            ),
            action_button(
                "Pin / unpin",
                Message::TogglePin(shell.session.workspace.active_tab)
            ),
            action_button(
                "Pin to sidebar",
                Message::PinToSidebar(shell.session.workspace.active_tab)
            ),
        ]
        .spacing(8),
    ]
    .spacing(12)
    .align_x(Alignment::Center);

    container(helper)
        .center(Length::Fill)
        .style(|_| surface_style(BG, 0.0))
        .into()
}

fn sidebar_rail(shell: &BrowserShell) -> Element<'_, Message> {
    let mut rail = column![
        button(text("☰").size(20))
            .on_press(Message::ToggleSidebar)
            .style(icon_button)
    ]
    .spacing(12)
    .padding([14, 10])
    .align_x(Alignment::Center)
    .height(Length::Fill);
    for item in &shell.session.workspace.sidebar_items {
        rail = rail.push(
            button(text(item.icon).size(18))
                .on_press(Message::ToggleSidebar)
                .style(icon_button),
        );
    }
    rail = rail.push(Space::new().height(Length::Fill));
    rail = rail.push(button(text("⚙").size(18)).style(icon_button));

    container(rail)
        .width(Length::Fixed(56.0))
        .height(Length::Fill)
        .style(|_| surface_style(SURFACE, 0.0))
        .into()
}

fn drawer(shell: &BrowserShell) -> Element<'_, Message> {
    if !shell.session.workspace.sidebar.open {
        return container(Space::new()).into();
    }

    let items = shell
        .session
        .workspace
        .sidebar_items
        .iter()
        .map(sidebar_item)
        .collect::<Vec<_>>();

    let panel = column![
        row![
            column![
                text("Sidebar").size(18).color(TEXT),
                text("Pinned spaces & tools").size(12).color(MUTED),
            ]
            .spacing(2),
            Space::new().width(Length::Fill),
            button(text("×").size(18))
                .on_press(Message::ToggleSidebar)
                .style(icon_button),
        ]
        .align_y(Alignment::Center),
        scrollable(column(items).spacing(6)).height(Length::Fill),
        row![
            text(format!("{} px", shell.session.workspace.sidebar.width))
                .size(12)
                .color(MUTED),
            Space::new().width(Length::Fill),
            button(text("−"))
                .on_press(Message::ResizeSidebar(-24.0))
                .style(icon_button),
            button(text("+"))
                .on_press(Message::ResizeSidebar(24.0))
                .style(icon_button),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(16)
    .padding(18)
    .width(Length::Fixed(shell.session.workspace.sidebar.width))
    .height(Length::Fill);

    container(panel)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::Alignment::Start)
        .style(|_| container::Style::default())
        .into()
}

fn sidebar_item(item: &SidebarItem) -> Element<'_, Message> {
    button(
        row![
            text(item.icon).size(20).color(ACCENT),
            column![
                text(&item.title).size(14).color(TEXT),
                text(&item.subtitle).size(11).color(MUTED)
            ]
            .spacing(2),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .on_press(Message::OpenSidebarItem(item.id))
    .padding([10, 12])
    .width(Length::Fill)
    .style(sidebar_button)
    .into()
}

fn action_button(label: &str, message: Message) -> Element<'_, Message> {
    button(text(label).size(12))
        .on_press(message)
        .padding([8, 12])
        .style(action_button_style)
        .into()
}

fn surface_style(background: Color, _radius: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(background)),
        text_color: Some(TEXT),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 0.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

fn icon_button(_: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => SURFACE_2,
            _ => Color::TRANSPARENT,
        })),
        text_color: TEXT,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: false,
    }
}

fn window_button(_: &Theme, status: button::Status) -> button::Style {
    icon_button(&Theme::Dark, status)
}

fn close_button(_: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => Color::from_rgb(0.72, 0.20, 0.23),
            _ => Color::TRANSPARENT,
        })),
        text_color: TEXT,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: false,
    }
}

fn tab_button_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: Some(Background::Color(
            if active || matches!(status, button::Status::Hovered) {
                SURFACE_2
            } else {
                Color::TRANSPARENT
            },
        )),
        text_color: if active { TEXT } else { MUTED },
        border: Border {
            color: if active { ACCENT } else { Color::TRANSPARENT },
            width: if active { 1.0 } else { 0.0 },
            radius: 8.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

fn address_style(_: &Theme, status: text_input::Status) -> text_input::Style {
    let focused = matches!(status, text_input::Status::Focused { .. });
    text_input::Style {
        background: Background::Color(SURFACE),
        border: Border {
            color: if focused { ACCENT } else { BORDER },
            width: 1.0,
            radius: 8.0.into(),
        },
        icon: MUTED,
        placeholder: MUTED,
        value: TEXT,
        selection: ACCENT,
    }
}

fn sidebar_button(_: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => SURFACE,
            _ => Color::TRANSPARENT,
        })),
        text_color: TEXT,
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 8.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

fn action_button_style(_: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered => Color::from_rgb(0.16, 0.25, 0.34),
            _ => SURFACE_2,
        })),
        text_color: TEXT,
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: 8.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}
