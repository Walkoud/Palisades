use tray_icon::menu::{
    CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem,
};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub enum TrayAction {
    Dashboard,
    ToggleSuspend,
    ToggleDiscord,
    NewContainer,
    ToggleContainers,
    ToggleDesktopIcons,
    InstallContextMenu,
    Restart,
    Quit,
}

pub struct Tray {
    _icon: TrayIcon,
    dashboard_id: MenuId,
    suspend_item: CheckMenuItem,
    presence_item: CheckMenuItem,
    new_container_id: MenuId,
    toggle_containers_id: MenuId,
    toggle_icons_id: MenuId,
    install_menu_id: MenuId,
    restart_id: MenuId,
    quit_id: MenuId,
}

pub fn init() -> Option<Tray> {
    let rgba = make_icon_rgba();
    let icon = Icon::from_rgba(rgba, 32, 32).ok()?;
    // Menu contextuel (clic droit) : libellés et ordre exacts de TrayService.cs.
    let menu = Menu::new();
    let sep = PredefinedMenuItem::separator;
    let open = MenuItem::new("Open Palisades", true, None);
    let suspend = CheckMenuItem::new("Suspend Palisades", true, false, None);
    let presence = CheckMenuItem::new("Disable Discord presence", true, false, None);
    let new_container = MenuItem::new("New Container", true, None);
    let show_hide_all = MenuItem::new("Show / Hide All", true, None);
    let toggle_icons = MenuItem::new("Toggle Desktop Icons", true, None);
    let install_menu = MenuItem::new("Install Desktop Context Menu...", true, None);
    let restart = MenuItem::new("Restart", true, None);
    let exit = MenuItem::new("Exit", true, None);
    let _ = menu.append_items(&[
        &open,
        &suspend,
        &sep(),
        &presence,
        &sep(),
        &new_container,
        &show_hide_all,
        &sep(),
        &toggle_icons,
        &sep(),
        &install_menu,
        &sep(),
        &restart,
        &sep(),
        &exit,
    ]);
    let dashboard_id = open.id().clone();
    let new_container_id = new_container.id().clone();
    let toggle_containers_id = show_hide_all.id().clone();
    let toggle_icons_id = toggle_icons.id().clone();
    let install_menu_id = install_menu.id().clone();
    let restart_id = restart.id().clone();
    let quit_id = exit.id().clone();
    let tray = TrayIconBuilder::new()
        .with_tooltip("Palisades")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()
        .ok()?;
    Some(Tray {
        _icon: tray,
        dashboard_id,
        suspend_item: suspend,
        presence_item: presence,
        new_container_id,
        toggle_containers_id,
        toggle_icons_id,
        install_menu_id,
        restart_id,
        quit_id,
    })
}

impl Tray {
    pub fn set_suspended(&self, v: bool) {
        self.suspend_item.set_checked(v);
        let _ = self._icon.set_tooltip(Some(if v { "Palisades (suspended)" } else { "Palisades" }));
    }
    pub fn set_presence_disabled(&self, v: bool) {
        self.presence_item.set_checked(v);
    }

    /// Clic gauche = toggle dashboard ; menu contextuel = actions du .NET.
    pub fn poll(&self) -> Option<TrayAction> {
        let mut action = None;
        let menu_rx = MenuEvent::receiver();
        while let Ok(ev) = menu_rx.try_recv() {
            if ev.id == self.dashboard_id {
                action = Some(TrayAction::Dashboard);
            } else if ev.id == self.suspend_item.id() {
                action = Some(TrayAction::ToggleSuspend);
            } else if ev.id == self.presence_item.id() {
                action = Some(TrayAction::ToggleDiscord);
            } else if ev.id == self.new_container_id {
                action = Some(TrayAction::NewContainer);
            } else if ev.id == self.toggle_containers_id {
                action = Some(TrayAction::ToggleContainers);
            } else if ev.id == self.toggle_icons_id {
                action = Some(TrayAction::ToggleDesktopIcons);
            } else if ev.id == self.install_menu_id {
                action = Some(TrayAction::InstallContextMenu);
            } else if ev.id == self.restart_id {
                action = Some(TrayAction::Restart);
            } else if ev.id == self.quit_id {
                action = Some(TrayAction::Quit);
            }
        }
        let rx = TrayIconEvent::receiver();
        loop {
            match rx.try_recv() {
                Ok(TrayIconEvent::Click {
                    button,
                    button_state,
                    ..
                }) => {
                    if button == MouseButton::Left && button_state == MouseButtonState::Up {
                        action = Some(TrayAction::Dashboard);
                    }
                }
                Ok(_) => continue,
                Err(_) => break,
            }
        }
        action
    }
}

fn make_icon_rgba() -> Vec<u8> {
    let size = 32u32;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let inside = (5..27).contains(&x) && (5..27).contains(&y);
            let hole = (13..19).contains(&x) && (13..19).contains(&y);
            if inside && !hole {
                out.extend_from_slice(&[124, 58, 237, 255]);
            } else if inside {
                out.extend_from_slice(&[255, 255, 255, 255]);
            } else {
                out.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    out
}
