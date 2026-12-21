use super::measure_layout::PositionedMeasure;

#[derive(Clone, Debug)]
pub struct SystemLayout {
    pub x: f32,
    pub staff_y: f32,
    pub width: f32,
    pub measures: Vec<PositionedMeasure>
}