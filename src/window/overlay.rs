use crate::core::container::Container;
use std::collections::HashSet;

pub fn container_rect(c: &Container, curtain_open: bool, screen_w: f32, screen_h: f32) -> (f32, f32, f32, f32) {
    if c.is_curtain_mode && !c.is_curtain_pinned {
        let dir = c.curtain_direction.to_lowercase();
        if !curtain_open {
            return if dir.contains("right") {
                (screen_w - 48.0, c.y, 48.0, c.height)
            } else if dir.contains("top") {
                (c.x, 0.0, c.width, 48.0)
            } else if dir.contains("bottom") {
                (c.x, screen_h - 48.0, c.width, 48.0)
            } else {
                (0.0, c.y, 48.0, c.height)
            };
        }
        let w = c.curtain_open_width.clamp(150.0, screen_w);
        let h = c.curtain_open_height.max(c.height).min(screen_h);
        return if dir.contains("right") {
            (screen_w - w, c.y.min(screen_h - h), w, h)
        } else if dir.contains("top") {
            (c.x, 0.0, c.width.max(w), h.clamp(48.0, screen_h))
        } else if dir.contains("bottom") {
            (c.x, screen_h - h, c.width.max(w), h.clamp(48.0, screen_h))
        } else {
            (0.0, c.y.min(screen_h - h), w, h)
        };
    }
    let h = if c.is_expanded { c.height } else { c.collapsed_height.max(36.0) };
    (c.x, c.y, c.width, h)
}

pub fn point_in_rect(px: f32, py: f32, rect: (f32, f32, f32, f32)) -> bool {
    px >= rect.0 && px <= rect.0 + rect.2 && py >= rect.1 && py <= rect.1 + rect.3
}

pub fn any_hit(
    px: f32,
    py: f32,
    containers: &[Container],
    open_curtains: &HashSet<String>,
    screen_w: f32,
    screen_h: f32,
) -> bool {
    containers
        .iter()
        .filter(|c| c.is_visible)
        .any(|c| {
            let open = open_curtains.contains(&c.id);
            point_in_rect(px, py, container_rect(c, open, screen_w, screen_h))
        })
}