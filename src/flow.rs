//! Breaks paragraphs into lines, and the lines into pages.

use crate::kit::*;
use std::collections::BTreeMap;

/// One set line and the room above it.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub s: String,
    pub x: i32,
    pub above: i32,
    pub heading: bool,
}

/// Line heights, and the widths of the words already measured.
pub struct Fonts {
    pub body: i32,
    pub small: i32,
    blank: i32,
    widths: BTreeMap<&'static str, i32>,
}

impl Fonts {
    pub fn new(k: &mut impl Kit) -> Fonts {
        let blank = (k.measure_width("a b", ROLE_BODY) - k.measure_width("ab", ROLE_BODY)).max(4);
        let (body, small) = (k.metric(M_LINE_BODY).max(20), k.metric(M_LINE_SMALL).max(16));
        Fonts { body, small, blank, widths: BTreeMap::new() }
    }

    fn word(&mut self, k: &mut impl Kit, s: &'static str) -> i32 {
        *self.widths.entry(s).or_insert_with(|| k.measure_width(s, ROLE_BODY).max(0))
    }

    pub fn height(&self, l: &Line) -> i32 {
        if l.heading { self.small + self.body / 4 } else { self.body }
    }
}

/// Sets paragraphs in the width `w`: `above` between them, `hang` before each line after a paragraph's first.
pub fn set(k: &mut impl Kit, f: &mut Fonts, paras: &[&'static str], w: i32, above: i32, hang: i32) -> Vec<Line> {
    let mut out = Vec::new();
    for p in paras {
        let mut line = Line { s: String::new(), x: 0, above, heading: false };
        let mut at = 0;
        for word in p.split(' ') {
            let ww = f.word(k, word);
            if !line.s.is_empty() && at + f.blank + ww > w {
                out.push(std::mem::replace(&mut line, Line { s: String::new(), x: hang, above: 2, heading: false }));
                at = hang;
            }
            if !line.s.is_empty() {
                line.s.push(' ');
                at += f.blank;
            }
            line.s.push_str(word);
            at += ww;
        }
        out.push(line);
    }
    out
}

/// Where each page starts, in lines, for pages `h` high; never empty.
pub fn pages(f: &Fonts, lines: &[Line], h: i32) -> Vec<usize> {
    let mut starts = vec![0];
    let mut y = 0;
    for (i, l) in lines.iter().enumerate() {
        let first = *starts.last().unwrap() == i;
        let need = f.height(l) + if first { 0 } else { l.above };
        // a heading goes with the line after it
        let next = lines.get(i + 1).filter(|_| l.heading).map_or(0, |n| n.above + f.height(n));
        if !first && y + need + next > h {
            starts.push(i);
            y = f.height(l);
        } else {
            y += need;
        }
    }
    starts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fonts() -> Fonts {
        Fonts { body: 40, small: 30, blank: 5, widths: BTreeMap::new() }
    }

    fn line(heading: bool) -> Line {
        Line { s: "a".into(), x: 0, above: 10, heading }
    }

    #[test]
    fn a_heading_is_not_left_alone_at_a_pages_foot() {
        let l = [line(false), line(true), line(false)];
        assert_eq!(pages(&fonts(), &l, 100), [0, 1]);
        assert_eq!(pages(&fonts(), &l, 140), [0]);
        assert_eq!(pages(&fonts(), &[], 100), [0]);
    }
}
