use crate::layout::{LayoutConfig, SystemLayout};

pub(super) fn draw_staff(svg: &mut String, system: &SystemLayout, cfg: &LayoutConfig) {
    for i in 0..5 {
        let y = system.staff_y + i as f32 * cfg.staff_line_spacing;
        svg.push_str(&format!(
            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="currentColor" stroke-width="1"/>"#,
            system.x, y, system.width, y
        ));
    }

    let bottom = system.staff_y + 4.0 * cfg.staff_line_spacing;
    svg.push_str(&format!(
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="currentColor" stroke-width="1.25"/>"#,
        system.x, system.staff_y, system.x, bottom
    ));
}