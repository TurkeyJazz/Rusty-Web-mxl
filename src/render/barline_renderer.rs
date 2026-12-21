use core::borrow;

use crate::layout::{LayoutConfig, PositionedMeasure};

pub(super) fn draw_barline(svg: &mut String, measure: &PositionedMeasure, cfg: &LayoutConfig, final_in_score: bool) {
    let x = measure.barline_x();
    let top = measure.staff_y;
    let bottom = top + 4.0 * cfg.staff_line_spacing;

    if final_in_score {
        svg.push_str(&format!(
            r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="currentColor" stroke-width="1"/>"#,
            x - 5.0, top, x - 5.0, bottom
        ));
    }
    
    svg.push_str(&format!(
        r#"<line x1="{:.2}" y1="{:.2}" x2="{:.2}" y2="{:.2}" stroke="currentColor" stroke-width="{:.2}"/>"#,
        x, top, x, bottom, if final_in_score { 
            3.0 
        } else { 
            1.25 
        }
    ));
}