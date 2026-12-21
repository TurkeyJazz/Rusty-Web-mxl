use crate::layout::LayoutConfig;

pub(super) fn draw_ledgers(svg: &mut String, x: f32, note_y: f32, staff_y: f32, cfg: &LayoutConfig) {
    let step = cfg.staff_line_spacing;
    let bottom = staff_y + 4.0 * step;

    if note_y < staff_y - step / 2.0 {
        let mut y = staff_y - step;
        for _ in 0..32 {
            if y < note_y - 0.1 {
                break;
            }
            line(svg, x, y);
            y -= step;
        }
    } else if note_y > bottom + step / 2.0 {
        let mut y = bottom + step;
        for _ in 0..32 {
            if y > note_y + 0.1 {
                break;
            }
            line(svg, x, y);
            y += step;
        }
    }
}

fn line(svg: &mut String, x: f32, y: f32) {
    svg.push_str(&format!(
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="currentColor" stroke-width="1.1"/>"#,
        x - 12.0, y, x + 12.0, y
    ));
}