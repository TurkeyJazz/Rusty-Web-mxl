use crate::model::Score;
use super::{measure_layout::PositionedMeasure, note_layout::PositionedNote, pitch_position::pitch_to_y, spacing::measure_min_width, system_layout::SystemLayout};

#[derive(Clone, Debug)]
pub struct Layout {
    pub pages: Vec<PageLayout>
}

#[derive(Clone, Debug)]
pub struct PageLayout {
    pub page_number: usize,
    pub width: f32,
    pub height: f32,
    pub systems: Vec<SystemLayout>
}

#[derive(Clone, Copy, Debug)]
pub struct LayoutConfig {
    pub page_width: f32,
    pub page_height: f32,
    pub margin_left: f32,
    pub margin_right: f32,
    pub margin_top: f32,
    pub margin_bottom: f32,
    pub system_height: f32,
    pub staff_line_spacing: f32,
    pub min_measure_width: f32,
    pub note_spacing: f32
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            page_width: 800.00,
            page_height: 1100.0,
            margin_left: 60.0,
            margin_right: 60.0,
            margin_top: 90.0, margin_bottom: 70.0,
            system_height: 130.0,
            staff_line_spacing: 10.0,
            min_measure_width: 110.0,
            note_spacing: 26.0
        }
    }
}

impl LayoutConfig {
    pub fn validate(&self) -> Result<(), String> {
        let vals = [
            self.page_width,
            self.page_height,
            self.margin_left,
            self.margin_right,
            self.margin_top,
            self.margin_bottom,
            self.system_height,
            self.staff_line_spacing,
            self.min_measure_width,
            self.note_spacing
        ];
        if vals.iter().any(|v| !v.is_finite() || *v <= 0.0) {
            return Err("all layout settings must be finite and positive".into());
        }
        if self.page_width <= self.margin_left + self.margin_right + self.min_measure_width {
            return Err("not enough horizontal space for a measure".into());
        }
        if self.page_height <= self.margin_top + self.margin_bottom + self.system_height {
            return Err("not enough vertical space for one system".into());
        }
        if self.system_height < 4.0 * self.staff_line_spacing + 30.0 {
            return Err("system height too small for the staff".into());
        }
        Ok(())
    }
}

pub fn layout_score(score: &Score) -> Layout {
    layout_score_with_config(score, LayoutConfig::default()).expect("default layout configuration must be valid")
}

pub fn layout_score_with_config(score: &Score, cfg: LayoutConfig) -> Result<Layout, String> {
    cfg.validate();
    if score.measures.is_empty() {
        return Ok(Layout {pages: Vec::new()});
    }
    let avalible_width = cfg.page_width - cfg.margin_left - cfg.margin_right;
    let max_systems = ((cfg.page_height - cfg.margin_top - cfg.margin_bottom) / cfg.system_height).floor().max(1.0) as usize;
    let mut pages: Vec<PageLayout> = Vec::new();
    let mut next_measure = 0usize;
    while next_measure < score.measures.len() {
        let page_index = pages.len();
        let mut page = PageLayout {
            page_number:  page_index + 1,
            width: cfg.page_width,
            height: cfg.page_height,
            systems: Vec::new()
        };
        for local_system_index in 0..max_systems {
            if next_measure == score.measures.len() {
                break;
            }
            let staff_y = cfg.margin_top + local_system_index as f32 * cfg.system_height;
            let start = next_measure;
            let mut needed = 0.0;

            while next_measure < score.measures.len() {
                let width = measure_min_width(&score.measures[next_measure], cfg.min_measure_width, cfg.note_spacing);
                if next_measure > start && needed + width > avalible_width {
                    break;
                }
                needed += width;
                next_measure += 1;
            }

            let indicies = start..next_measure;
            let count = indicies.len();
            let extra_per_measure = (avalible_width - needed).max(0.0) / count as f32;
            let mut x = cfg.margin_left;
            let mut positioned = Vec::with_capacity(count);
            for index in indicies {
                let measure = &score.measures[index];
                let width = measure_min_width(measure, cfg.min_measure_width, cfg.note_spacing) + extra_per_measure;
                let n = measure.notes.len();
                let notes = measure.notes.iter().enumerate().map(|(note_index, note)| {
                    PositionedNote {
                        note_index,
                        x: x + width * ((note_index + 1) as f32 / ((n + 1) as f32)),
                        y: pitch_to_y(&note.pitch, staff_y, cfg.staff_line_spacing),
                        stem_up: pitch_to_y(&note.pitch, staff_y, cfg.staff_line_spacing) >= staff_y + 2.0 * cfg.staff_line_spacing
                    }
                }).collect();
                positioned.push(PositionedMeasure {measure_index: index, x, staff_y, width, page_index, system_index: local_system_index, notes});
                x += width;
            }
            let system_right = positioned.last().map(|measure| measure.barline_x()).unwrap_or(cfg.margin_left);
            let system_width = system_right - cfg.margin_left;

            page.systems.push(SystemLayout {x: cfg.margin_left, staff_y, width: system_width, measures: positioned});
        }
        pages.push(page);
    }
    Ok(Layout {pages})
}