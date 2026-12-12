use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

pub struct Tray {
    _icon: TrayIcon,
}

pub fn init() -> Option<Tray> {
    let rgba = make_icon_rgba();
    let icon = Icon::from_rgba(rgba, 32, 32).ok()?;
    let tray = TrayIconBuilder::new()
        .with_tooltip("Palisades")
        .with_icon(icon)
        .build()
        .ok()?;
    Some(Tray { _icon: tray })
}

pub fn poll_clicked() -> bool {
    let rx = TrayIconEvent::receiver();
    loop {
        match rx.try_recv() {
            Ok(TrayIconEvent::Click { button, button_state, .. }) => {
                if button == MouseButton::Left && button_state == MouseButtonState::Up {
                    return true;
                }
            }
            Ok(_) => continue,
            Err(_) => return false,
        }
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