use crate::layout::{LayoutConfig, PositionedMeasure, PositionedNote};
use crate::model::{Note, NoteValue};
use super::ledger_line_renderer::draw_ledgers;
pub(super) fn draw_note(
    svg: &mut String, measure: &PositionedMeasure, positioned: &PositionedNote,
    note: &Note, cfg: &LayoutConfig
) {
    let x = positioned.x;
    let y = positioned.y;

    draw_ledgers(svg, x, y, measure.staff_y, cfg);

    let (hollow, stem, flags) = match note.duration.value {
        NoteValue::Whole => (true, false, 0),
        NoteValue::Half => (true, true, 0),
        NoteValue::Quarter => (false, true, 0),
        NoteValue::Eighth => (false, true, 1),
        NoteValue::Sixteenth => (false, true, 2),
        NoteValue::ThirtySecond => (false, true, 3)
    };
    
    svg.push_str(&format!(
        r#"<ellipse cx="{x:.2}" cy="{y:.2}" rx="7.3" ry="5.0" fill="{}" stroke="currentColor" stroke-width="1.5" transform="rotate(-18 {x:.2} {y:.2})"/>"#,
        if hollow {
            "white"
        } else { 
            "currentColor"
        }
    ));

    if stem {
        let up = positioned.stem_up;
        let sx = x + if up {
            6.7
        } else {
            -6.7
        };
        let end = y + if up {
            -35.0
        } else {
            35.0
        };
        svg.push_str(&format!(
            r#"<line x1="{sx:.2}" y1="{y:.2}" x2="{sx:.2}" y2="{end:.2}" stroke="currentColor" stroke-width="1.3"/>"#
        ));
        for flag in 0..flags {
            let fy = end + if up {
                flag as f32 * 9.0
            } else {
                -(flag as f32) * 9.0
            };
            let dx = if up {
                12.0
            } else {
                -12.0
            };
            let dy = if up {
                15.0
            } else {
                -15.0
            };
            svg.push_str(&format!(
                r#"<path d="M {sx:.2} {fy:.2} Q {:.2} {:.2} {:.2} {:.2}" fill="none" stroke="currentColor" stroke-width="2"/>"#,
                sx + dx, fy + dy / 3.0, sx + dx, fy + dy
            ));
        }
    }

    for n in 0..note.duration.dots.min(3) {
        svg.push_str(&format!(
            r#"<circle cx="{:.2}" cy="{:.2}" r="1.8" fill="currentColor"/>"#,
            x + 14.0 + n as f32 * 7.0, y - 2.5
        ));
    }
}