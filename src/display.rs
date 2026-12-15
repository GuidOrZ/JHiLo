use console::{style, Term};
use crate::{config::{Config, Element}, pitch::Word};

fn color_graph(graph: [String; 3], low: console::Color, high: console::Color, to_high: console::Color, to_low: console::Color)
-> [String; 3] {
    std::array::from_fn(|i| {
        graph[i].chars()
            .map(|c| {
                let color = match c {
                    '┘' | '┌' => Some(to_high),
                    '┐' | '└' => Some(to_low),
                    _ if i == 1 => Some(low),
                    _ if i == 2 => Some(high),
                    _ => None,
                };

                match color {
                    Some(color) => style(c.to_string()).fg(color).to_string(),
                    None => c.to_string(),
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

pub fn display(word: Word, config: &Config) {
    let width = Term::stdout().size().1 as usize;
    let graph = color_graph(word.to_graph(),
        config.graph.low,
        config.graph.high,
        config.graph.to_high,
        config.graph.to_low
    );

    let mut lines = build_lines(config,
        &graph[0], &graph[1], &graph[2],
        &word.headword,
        &word.reading,
        &word.to_pattern()
    );

    let max_width = lines
        .iter()
        .filter(|line| *line != "__LINE__")
        .map(|line| console::measure_text_width(line))
        .max()
        .unwrap_or(0);

    for line in &mut lines {
        if line == "__LINE__" {
            *line = "─".repeat(max_width);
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
