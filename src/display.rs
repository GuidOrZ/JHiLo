use console::{style, Term};
use crate::{config::{Config, Element}, pitch::Word};

fn color_graph(graph: [String; 3],
    low: console::Color, high: console::Color, to_high: console::Color, to_low: console::Color, reading: console::Color,
    bold_reading: bool, bold_graph: bool
)
-> [String; 3] {
    std::array::from_fn(|i| {
        graph[i]
            .chars()
            .map(|c| {
                let color = match c {
                    '╛' | '╒' => Some(to_high),
                    '╕' | '╘' => Some(to_low),
                    _ if i == 1 => Some(low),
                    _ if i == 2 => Some(high),
                    _ if i == 0 => Some(reading),
                    _ => None,
                };
                let styled = style(c.to_string());

                let styled = match color {
                    Some(color) => styled.fg(color),
                    None => styled,
                };

                let bold = if i == 0 {
                    bold_reading
                } else {
                    bold_graph
                };

                if bold {
                    styled.bold().to_string()
                } else {
                    styled.to_string()
                }
            })
            .collect()
    })

}

fn build_lines(config: &Config, graph0: &str, graph1: &str, graph2: &str, headword: &str, reading: &str, pattern: &str)
-> Vec<String> {
    let mut lines:Vec<String> = Vec::new();

    for element in config.display.elements.clone() {
        match element {
            Element::Word => {
                lines.push(headword.to_string());
            }
            Element::Reading => {
                lines.push(reading.to_string());
            }
            Element::Graph => {
                lines.push(graph2.to_string());
                lines.push(graph1.to_string());
                lines.push(graph0.to_string());
            }
            Element::Pattern => {
                lines.push(pattern.to_string());
            }
            Element::Space => {
                lines.push(String::new());
            }
            Element::Line => {
                lines.push("__LINE__".to_string());
            }
        }
    }

    lines
}

fn color_headword(headword: &mut String, color: console::Color, bold: bool) {
    let styled = style(headword.as_str()).fg(color);

    *headword = if bold {
        styled.bold().to_string()
    } else {
        styled.to_string()
    };
}

fn color_reading(reading: &mut String, color: console::Color, bold: bool) {
    let styled = style(reading.as_str()).fg(color);

    *reading = if bold {
        styled.bold().to_string()
    } else {
        styled.to_string()
    };
}

fn color_pattern(pattern: String, high_color: console::Color, low_color: console::Color, bold: bool) -> String {
    pattern
        .chars()
        .map(|c| {
            let color = match c {
                'H' => high_color,
                'L' => low_color,
                _ => return c.to_string(),
            };

            let styled = style(c.to_string()).fg(color);

            if bold {
                styled.bold().to_string()
            } else {
                styled.to_string()
            }
        })
        .collect()
}

pub fn display(mut word: Word, config: &Config) {
    let width = Term::stdout().size().1 as usize;

    let graph = color_graph(word.to_graph(),
        config.graph.low,
        config.graph.high,
        config.graph.to_high,
        config.graph.to_low,
        config.graph.reading,
        config.graph.bold[0],
        config.graph.bold[1]
    );

    let pattern = color_pattern(word.to_pattern(), config.pattern.high_color, config.pattern.low_color, config.pattern.bold);

    color_headword(&mut word.headword, config.headword.color, config.headword.bold);
    color_reading(&mut word.reading, config.reading.color, config.reading.bold);

    let mut lines = build_lines(config,
        &graph[0], &graph[1], &graph[2],
        &word.headword,
        &word.reading,
        &pattern
    );

    let max_width = lines
        .iter()
        .filter(|line| *line != "__LINE__")
        .map(|line| console::measure_text_width(line))
        .max()
        .unwrap_or(0);

    for line in &mut lines {
        if line == "__LINE__" {
            let styled = style("─".repeat(max_width)).fg(config.line.color);

            *line = if config.line.bold {
                styled.bold().to_string()
            } else {
                    styled.to_string()
            };
        }
    }
    for line in &lines {
        if config.display.centered {
            let line_width = console::measure_text_width(line);
            let padding = width.saturating_sub(line_width) / 2;
            println!("{}{}", " ".repeat(padding), line);
        } else {
            println!("{}", line);
        }
    }
}
