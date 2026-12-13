use crate::model::*;

pub fn render_svg(score: &Score) -> String {
    let mut svg = String::from(
        r#"<svg xmlns="http://www.w3.org/2000/svg"
        width="1000"
        height="300">"#,
    );

    for i in 0..5 {
        let y = 100 + i * 20;

        svg.push_str(&format!(
            r#"<line
            x1="50"
            y1="{y}"
            x2="950"
            y2="{y}"
            stroke="black"/>"#
        ));

    }

    let mut x = 80;

    for measure in &score.measures {
        for note in &measure.notes {
            let y = match note.step.as_str() {
                "C" => 180,
                "D" => 170,
                "E" => 160,
                "F" => 150,
                "G" => 140,
                "A" => 130,
                "B" => 120,
                _ => 160,
            };

            svg.push_str(&format!(
                r#"<ellipse
                cx="{x}"
                cy="{y}"
                rx="8"
                ry="6"
                fill="black"/>"#
            ));

            x += 40;
        }

        x += 20;
    }

    svg.push_str("</svg>");

    svg
}