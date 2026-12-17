use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub enum TrayAction {
    Dashboard,
    Quit,
}

pub struct Tray {
    _icon: TrayIcon,
    dashboard_id: MenuId,
    quit_id: MenuId,
}

pub fn init() -> Option<Tray> {
    let rgba = make_icon_rgba();
    let icon = Icon::from_rgba(rgba, 32, 32).ok()?;
    // Menu contextuel (clic droit) : ouvrir le dashboard / quitter.
    let menu = Menu::new();
    let dashboard = MenuItem::new("Ouvrir le dashboard", true, None);
    let separator = PredefinedMenuItem::separator();
    let quit = MenuItem::new("Quitter Palisades", true, None);
    let _ = menu.append_items(&[&dashboard, &separator, &quit]);
    let dashboard_id = dashboard.id().clone();
    let quit_id = quit.id().clone();
    let tray = TrayIconBuilder::new()
        .with_tooltip("Palisades")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()
        .ok()?;
    Some(Tray { _icon: tray, dashboard_id, quit_id })
}

impl Tray {
    /// Clic gauche = toggle dashboard ; menu contextuel = dashboard / quitter.
    pub fn poll(&self) -> Option<TrayAction> {
        let mut action = None;
        let menu_rx = MenuEvent::receiver();
        while let Ok(ev) = menu_rx.try_recv() {
            if ev.id == self.dashboard_id {
                action = Some(TrayAction::Dashboard);
            } else if ev.id == self.quit_id {
                action = Some(TrayAction::Quit);
            }
        }
        let rx = TrayIconEvent::receiver();
        loop {
            match rx.try_recv() {
                Ok(TrayIconEvent::Click { button, button_state, .. }) => {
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
