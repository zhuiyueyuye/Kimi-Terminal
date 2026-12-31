use super::state::OutputHighlightPreset;
use crate::config::OutputHighlightRule;
use crate::terminal::CompiledOutputRule;

pub(crate) fn compile_output_rules(rules: &[OutputHighlightRule]) -> Vec<CompiledOutputRule> {
    rules
        .iter()
        .filter(|rule| rule.enabled && !rule.pattern.trim().is_empty())
        .filter_map(|rule| {
            let pattern = if rule.regex {
                rule.pattern.clone()
            } else {
                regex::escape(&rule.pattern)
            };
            let matcher = fancy_regex::RegexBuilder::new(&pattern)
                .case_insensitive(!rule.case_sensitive)
                .build()
                .ok()?;
            Some(CompiledOutputRule {
                matcher,
                whole_line: rule.whole_line,
                color: highlight_color(&rule.color),
            })
        })
        .collect()
}

fn highlight_color(color: &str) -> vt100::Color {
    if let Some(hex) = color.strip_prefix('#').filter(|h| h.len() == 6) {
        if let Ok(rgb) = u32::from_str_radix(hex,16) {
            return vt100::Color::Rgb((rgb>>16) as u8,(rgb>>8) as u8,rgb as u8);
        }
    }
    vt100::Color::Idx(match color {
        "yellow" => 11,
        "green" => 10,
        "cyan" => 14,
        "magenta" => 13,
        "gray" => 8,
        _ => color.parse().unwrap_or(9),
    })
}

impl OutputHighlightPreset {
    pub(crate) fn from_settings(enabled: bool, preset: &str) -> Self {
        if !enabled {
            Self::Off
        } else if preset == "devops" {
            Self::DevOps
        } else {
            Self::Log
        }
    }
}
