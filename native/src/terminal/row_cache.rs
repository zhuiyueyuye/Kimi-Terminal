//! Last frame per visible terminal. Slint images stay on the UI thread.
//! A text hash only finds a candidate: attributes, positions and text must
//! all match before reusing it. Moving a line changes only its row number.
use super::{
    highlight_plain_output, render_term_span, CompiledOutputRule, HistSpan, OutputHighlightPreset,
};
use crate::ui::TermSpan;
use std::{
    cell::RefCell,
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};

// Slint 1.18's Image(None) does not compare equal even to itself.
// Ordinary text must ignore that unused field when deciding whether to redraw.
pub(crate) fn same_span(a: &TermSpan, b: &TermSpan) -> bool {
    a.row == b.row
        && a.col == b.col
        && a.cells == b.cells
        && a.text == b.text
        && a.font == b.font
        && a.fg == b.fg
        && a.bg == b.bg
        && a.bold == b.bold
        && a.underline == b.underline
        && a.cjk == b.cjk
        && a.emoji == b.emoji
        && (!a.emoji || a.emoji_image == b.emoji_image)
}

#[derive(Default)]
pub(crate) struct Rows {
    previous: HashMap<u64, (Vec<HistSpan>, Vec<TermSpan>)>,
    next: HashMap<u64, (Vec<HistSpan>, Vec<TermSpan>)>,
    context: Option<(bool, OutputHighlightPreset, u64)>,
    budget: usize,
}

thread_local! {
    static TABS: RefCell<HashMap<String,Rows>> = RefCell::new(HashMap::new());
}

pub(crate) fn clear() {
    TABS.with(|tabs| tabs.borrow_mut().clear());
}
pub(crate) fn forget(id: &str) {
    TABS.with(|tabs| {
        tabs.borrow_mut().remove(id);
    });
}

pub(crate) fn with_rows<R>(id: &str, f: impl FnOnce(&mut Rows) -> R) -> R {
    TABS.with(|tabs| {
        let mut tabs = tabs.borrow_mut();
        if tabs.len() >= 8 && !tabs.contains_key(id) {
            if let Some(old) = tabs.keys().next().cloned() {
                tabs.remove(&old);
            }
        }
        f(tabs.entry(id.to_owned()).or_default())
    })
}

impl Rows {
    pub(super) fn start(&mut self, dark: bool, mode: OutputHighlightPreset) {
        let context = (dark, mode, super::scheme::palette_generation());
        if self.context != Some(context) {
            self.previous.clear();
            self.context = Some(context);
        }
        self.budget = 512 * 1024;
        self.next.clear();
    }

    pub(super) fn append(
        &mut self,
        out: &mut Vec<TermSpan>,
        row: i32,
        runs: Vec<HistSpan>,
        rules: &[CompiledOutputRule],
    ) {
        if runs.is_empty() {
            return;
        }
        let (dark, mode, _) = self.context.unwrap();
        let mut h = DefaultHasher::new();
        for run in &runs {
            run.text.hash(&mut h);
        }
        let key = h.finish();
        let reuse = self.previous.remove(&key).filter(|(old, _)| *old == runs);
        let pair = if let Some(pair) = reuse {
            pair
        } else {
            let styled = highlight_plain_output(runs.clone(), mode, rules);
            let spans: Vec<_> = styled
                .iter()
                .flat_map(|s| render_term_span(s, row, dark))
                .collect();
            (runs, spans)
        };
        let bytes = pair
            .0
            .iter()
            .map(|s| s.text.len() * 2 + std::mem::size_of::<HistSpan>())
            .sum::<usize>()
            + pair.1.len() * std::mem::size_of::<TermSpan>();
        if bytes <= self.budget && self.next.len() < 256 {
            self.budget -= bytes;
            out.extend(pair.1.iter().cloned().map(|mut s| {
                s.row = row;
                s
            }));
            self.next.insert(key, pair);
        } else {
            out.extend(pair.1.into_iter().map(|mut s| {
                s.row = row;
                s
            }));
        }
    }
    pub(super) fn finish(&mut self) {
        std::mem::swap(&mut self.previous, &mut self.next);
        self.next.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_rows_move_without_leaking_styles() {
        let mut cache = Rows::default();
        let mut span = HistSpan {
            text: "ERROR".into(),
            fg: vt100::Color::Default,
            bg: vt100::Color::Default,
            bold: false,
            inverse: false,
            underline: false,
            col: 0,
            cells: 5,
        };
        for (row, dark, bold, mode) in [
            (1, true, false, OutputHighlightPreset::Log),
            (3, true, false, OutputHighlightPreset::Log),
            (3, true, true, OutputHighlightPreset::Log),
            (3, false, true, OutputHighlightPreset::Log),
            (5, false, false, OutputHighlightPreset::Off),
        ] {
            span.bold = bold;
            let mut actual = Vec::new();
            cache.start(dark, mode);
            cache.append(&mut actual, row, vec![span.clone()], &[]);
            cache.finish();
            let expected: Vec<_> = highlight_plain_output(vec![span.clone()], mode, &[])
                .iter()
                .flat_map(|s| render_term_span(s, row, dark))
                .collect();
            assert!(!actual.is_empty());
            assert_eq!(actual.len(), expected.len());
            for (a, b) in actual.iter().zip(&expected) {
                assert!(same_span(a, b), "{a:?} vs {b:?}");
                assert!(!same_span(
                    a,
                    &TermSpan {
                        row: b.row + 1,
                        ..b.clone()
                    }
                ));
                assert!(!same_span(
                    a,
                    &TermSpan {
                        bold: !b.bold,
                        ..b.clone()
                    }
                ));
                assert!(!same_span(
                    a,
                    &TermSpan {
                        text: "OTHER".into(),
                        ..b.clone()
                    }
                ));
            }
        }
    }
}
