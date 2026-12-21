mod barline_renderer;
mod ledger_line_renderer;
mod note_renderer;
mod staff_renderer;
pub mod svg_renderer;

pub use svg_renderer::{render, render_pages, RenderOptions};

fn xml_escape(input: &str) -> String {
    input.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}