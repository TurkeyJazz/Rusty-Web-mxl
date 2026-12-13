use crate::model::*;

pub fn render_svg(score: &Score) -> String {
    

    let measure_count = score.measures.len();

    let width = 100 + measure_count * 100;

    let staff_top = 100;
    let staff_bottom = 180;
    
    let mut svg = format!(
        r#"<svg
        xmlns="http://www.w3.org/2000/svg"
        width="100%"
        height="300"
        viewBox="0 0 {width} 300">"#
    );

    for i in 0..5 {
        let y = staff_top + i * 20;

        svg.push_str(&format!(
            r#"<line
            x1="50"
            y1="{y}"
            x2="1150"
            y2="{y}"
            stroke="black"
            stroke-width="1"/>"#
        ));

    }

    let mut x = 80;

    svg.push_str(&format!(
        r#"<line
            x1="60"
            y1="{staff_top}"
            x2="60"
            y2="{staff_bottom}"
            stroke="black"
            stroke-width="2"/>"#
    ));

    for measure in &score.measures {
        let measure_start = x;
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
            

            // note head
            svg.push_str(&format!(
                r#"<ellipse
                cx="{x}"
                cy="{y}"
                rx="8"
                ry="6"
                fill="black"/>"#
            ));

            // note stem
            svg.push_str(&format!(
                r#"<line
                    x1="{}"
                    y1="{}"
                    x2="{}"
                    y2="{}"
                    stroke="black"
                    stroke-width="1"/>"#,
                x + 8,
                y,
                x + 8,
                y - 35
            ));

            x += 40;
        }

        // measure width padding
        x += 20;

        // measure barlines
        svg.push_str(&format!(
            r#"<line
                x1="{x}"
                y1="{staff_top}"
                x2="{x}"
                y2="{staff_bottom}"
                stroke="black"
                stroke-width="1.5"/>"#
        ));

        x += 15;

        // spacing safeguard
        if x - measure_start < 80 {
            x += 40;
        }
    }

    // final double barline
    svg.push_str(&format!(
        r#"<line
            x1="{x}"
            y1="{staff_top}"
            x2="{x}"
            y2="{staff_bottom}"
            stroke="black"
            stroke-width="1"/>"#
    ));

    svg.push_str(&format!(
        r#"<line
            x1="{}"
            y1="{staff_top}"
            x2="{}"
            y2="{staff_bottom}"
            stroke="black"
            stroke-width="3"/>"#,
        x + 6,
        x + 6
    ));

    svg.push_str("</svg>");

    svg
}