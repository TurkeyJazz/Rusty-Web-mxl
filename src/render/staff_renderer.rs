use crate::layout::{LayoutConfig, SystemLayout};

pub(super) fn draw_staff(svg: &mut String, system: &SystemLayout, cfg: &LayoutConfig) {
    let staff_left = system.x;
    let staff_right = system.measures.last().map(|m| m.barline_x()).unwrap_or(system.x + system.width);
    let staff_top = system.staff_y;
    let staff_bottom = staff_top + 4.0 * cfg.staff_line_spacing;

    for i in 0..5 {
        let y = staff_top + i as f32 * cfg.staff_line_spacing;

        svg.push_str(&format!(
            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="currentColor" stroke-width="1"/>"#,
            staff_left,
            y,
            staff_right,
            y
        ));
    }

    svg.push_str(&format!(
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="currentColor" stroke-width="1.25"/>"#,
        staff_left,
        staff_top,
        staff_left,
        staff_bottom
    ));
}