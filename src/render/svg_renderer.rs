use std::string;

use crate::layout::{Layout, LayoutConfig};
use crate::model::Score;
use super::{barline_renderer::draw_barline, note_renderer::draw_note, staff_renderer::draw_staff, xml_escape};

#[derive(Clone, Copy, Debug)]
pub struct RenderOptions {
    pub layout: LayoutConfig,
    pub show_measure_numbers: bool
}
impl Default for RenderOptions {
    fn default() -> Self {
        Self { layout: LayoutConfig::default(), show_measure_numbers: true}
    }
}

pub fn render_pages(score: &Score, layout: &Layout, options: RenderOptions) -> Vec<String> {
    layout.pages.iter().map(|page| {
        let mut svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{:.0}" height="{:.0}" viewBox="0 0 {:.2} {:.2}" role="img" aria-label="Score page {}" style="background:white;color:#111">"#,
            page.width, page.height, page.width, page.height, page.page_number
        );
        svg.push_str(&format!(r#"<title>Score page {}</title>"#, page.page_number));
        if let Some(title) = &score.title {
            if page.page_number == 1 {
                svg.push_str(&format!(
                    r#"<text x="{:.2}" y="46" text-anchor="middle" font-family="serif" font-size="21" fill="currentColor">{}</text>"#,
                    page.width / 2.0, xml_escape(title)
                ));
            }
        }
        for system in &page.systems {
            draw_staff(&mut svg, system, &options.layout);
            for (within_system, measure) in system.measures.iter().enumerate() {
                if options.show_measure_numbers && within_system == 0 {
                    let number = score.measures.get(measure.measure_index)
                        .map(|m| m.number).unwrap_or(measure.measure_index + 1);
                    svg.push_str(&format!(
                        r#"<text x="{:.2}" y="{:.2}" font-family="sans-serif" font-size="12" fill="currentColor">{}</text>"#,
                        measure.x + 5.0, measure.staff_y - 14.0, number
                    ));
                }
                let Some(source_measure) = score.measures.get(measure.measure_index) else { continue; };
                for positioned in &measure.notes {
                    if let Some(note) = source_measure.notes.get(positioned.note_index) {
                        draw_note(&mut svg, measure, positioned, note, &options.layout);
                    }
                }
                let is_final = measure.measure_index + 1 == score.measures.len();
                draw_barline(&mut svg, measure, &options.layout, is_final);
            }
        }
        svg.push_str("</svg>");
        svg
    }).collect()
}

pub fn render(score: &Score, layout: &Layout) -> String {
    let pages = render_pages(score, layout, RenderOptions::default());
    let mut html = String::from(r#"<div class="music-score-pages" style="height:85vh;overflow-y:auto;overflow-x:auto;background:#777;padding:20px;display:flex;flex-direction:column;align-items:center;gap:22px">"#);
    
    for page in pages {
        html.push_str(
            r#"<div class="music-score-page" style="flex:none;max-width:100%;box-shadow:0 3px 14px #0004;line-height:0">"#,
        );
        html.push_str(&page.replace("style=\"background:white;color:#111\"",
            "style=\"display:block;background:white;color:#111;max-width:100%;height:auto\""));
        html.push_str("</div>");
    
    }
    html.push_str("</div>");
    html
}
