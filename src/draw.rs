//! Draws the widget's body.

use crate::data::{civil, of_day, Part};
use crate::flow::{pages, set, Fonts, Line};
use crate::kit::*;
use crate::model::*;

const TOPIC: [&str; 2] = ["Prosa", "Poesia"];
const LEVEL: [&str; 3] = ["Facile", "Medio", "Difficile"];
const PARTS: [&str; 3] = ["Lessico", "Aiuto", "Traduzione"];
const MONTHS: [&str; 12] = [
    "gennaio", "febbraio", "marzo", "aprile", "maggio", "giugno", "luglio", "agosto", "settembre", "ottobre",
    "novembre", "dicembre",
];

/// The set text, kept between drawings while nothing it depends on changes.
#[derive(Default)]
pub struct Cache {
    fonts: Option<([i32; 4], Fonts)>,
    text: Option<(TextKey, Vec<Line>, usize)>,
}

type TextKey = (i64, usize, usize, Option<Part>, i32);

pub fn draw(k: &mut impl Kit, c: &mut Cache, m: &mut Model, w: i32, h: i32) {
    let look = [M_THEME, M_FONT, M_LINE_BODY, M_LINE_SMALL].map(|id| k.metric(id));
    if c.fonts.as_ref().map(|f| f.0) != Some(look) {
        *c = Cache { fonts: Some((look, Fonts::new(k))), text: None };
    }
    let f = &mut c.fonts.as_mut().unwrap().1;
    let gap = k.metric(M_GAP).clamp(8, 60);
    let (chip_h, button_h) = (k.metric(M_CHIP_H).max(60), k.metric(M_BUTTON_H).max(60));
    let (x, inner) = (gap, w - 2 * gap);
    let half = gap / 2;

    let mut y = half;
    let cell = |n: i32, i: i32| {
        let cw = (inner - (n - 1) * half) / n;
        (x + i * (cw + half), cw)
    };
    for (i, s) in TOPIC.iter().enumerate() {
        let (cx, cw) = cell(2, i as i32);
        k.chip(HIT_TOPIC + i as i32, cx, y, cw, chip_h, s, i == m.topic);
    }
    y += chip_h + half;
    for (i, s) in LEVEL.iter().enumerate() {
        let (cx, cw) = cell(3, i as i32);
        k.chip(HIT_LEVEL + i as i32, cx, y, cw, chip_h, s, i == m.level);
    }
    y += chip_h + half;

    let p = of_day(m.topic, m.level, m.day());
    let (year, month, day) = civil(m.day());
    let month = MONTHS[month - 1];
    let side = chip_h * 5 / 4;
    k.chip(HIT_DAY_BACK, x, y, side, chip_h, "<", false);
    k.chip(HIT_DAY_ON, x + inner - side, y, side, chip_h, ">", false);
    let date = format!("{day} {month} {year}");
    // away from today, the date is a button back to it
    let label = if m.shift == 0 { format!("{}, {date}", "Oggi") } else { date };
    k.chip(HIT_TODAY, x + side + half, y, inner - 2 * (side + half), chip_h, &label, m.shift != 0);
    y += chip_h + half;
    k.text(x, y, inner, f.small, p.source, ROLE_CAPTION, 0);
    y += f.small + half;
    k.divider(x, y, inner);
    y += gap;

    let buttons = h - half - button_h;
    for (i, (s, part)) in PARTS.iter().zip([Part::Words, Part::Hint, Part::Translation]).enumerate() {
        let (cx, cw) = cell(3, i as i32);
        let style = if m.open == Some(part) { STYLE_SELECTED } else { STYLE_PLAIN };
        k.button(HIT_WORDS + i as i32, cx, buttons, cw, button_h, s, style);
    }

    let key = (m.day(), m.topic, m.level, m.open, inner);
    if c.text.as_ref().map(|t| t.0) != Some(key) {
        // a verse too long for the width goes on further in
        let hang = if m.topic == 1 { f.body } else { 0 };
        let mut lines = set(k, f, &p.part(Part::Latin), inner, f.body / 6, hang);
        let at = lines.len();
        if let Some(part) = m.open {
            let s = PARTS[part as usize - 1].to_string();
            lines.push(Line { s, x: 0, above: f.body / 2, heading: true });
            let hang = if part == Part::Words { f.body } else { 0 };
            lines.extend(set(k, f, &p.part(part), inner, f.body / 4, hang));
        }
        c.text = Some((key, lines, at));
    }
    let (_, lines, part_at) = c.text.as_ref().unwrap();

    let mut room = buttons - half - y;
    let mut starts = pages(f, lines, room);
    if starts.len() > 1 {
        room -= PAGER_H + half;
        starts = pages(f, lines, room);
        m.page = m.page.min(starts.len() - 1);
    }
    m.pages = starts.len();
    if std::mem::take(&mut m.seek) {
        m.page = starts.iter().rposition(|s| s <= part_at).unwrap_or(0);
    }
    m.page = m.page.min(m.pages - 1);
    if m.pages > 1 {
        k.pager(HIT_PREV, HIT_NEXT, x, buttons - half - PAGER_H, inner, m.page as i32, m.pages as i32);
    }
    let from = starts[m.page];
    let to = starts.get(m.page + 1).copied().unwrap_or(lines.len());
    for (i, l) in lines[from..to].iter().enumerate() {
        y += if i == 0 { 0 } else { l.above };
        let lh = f.height(l);
        if l.heading {
            k.fill(x, y, inner, 2);
            k.text(x, y + lh - f.small, inner, f.small, &l.s, ROLE_CAPTION, 0);
        } else {
            // up to the frame's edge, so that a rounding never cuts the text short
            k.text(x + l.x, y, inner - l.x + half, lh, &l.s, ROLE_BODY, 0);
        }
        y += lh;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{passages, LEVELS, TOPICS};

    /// Counts what Grimoire limits, and checks that everything stays in the body.
    #[derive(Default)]
    struct Rec {
        w: i32,
        h: i32,
        cmds: usize,
        bytes: usize,
        outside: Vec<String>,
        texts: String,
    }

    impl Rec {
        fn cmd(&mut self, x: i32, y: i32, w: i32, h: i32, what: &str) {
            self.cmds += 1;
            if x < 0 || y < 0 || x + w > self.w || y + h > self.h {
                self.outside.push(format!("{what} at {x},{y} {w}x{h}"));
            }
        }
    }

    impl Kit for Rec {
        fn metric(&mut self, id: i32) -> i32 {
            match id {
                M_LINE_BODY => 54,
                M_LINE_SMALL => 42,
                M_BUTTON_H => 96,
                M_CHIP_H => 88,
                M_GAP => 24,
                _ => 0,
            }
        }
        fn text(&mut self, x: i32, y: i32, w: i32, h: i32, s: &str, role: i32, _f: i32) {
            self.bytes += s.len();
            assert!(s.len() <= 1024);
            self.texts.push_str(s);
            let real = self.measure_width(s, role).min(w);
            self.bytes -= s.len();
            self.cmd(x, y, real, h, s);
        }
        fn measure_width(&mut self, s: &str, role: i32) -> i32 {
            self.bytes += s.len();
            // a wide face: Terminess, half its size a letter
            s.chars().count() as i32 * if role == ROLE_BODY { 22 } else { 17 }
        }
        fn button(&mut self, _: i32, x: i32, y: i32, w: i32, h: i32, s: &str, _: i32) {
            self.bytes += s.len();
            self.cmd(x, y, w, h, s);
        }
        fn chip(&mut self, _: i32, x: i32, y: i32, w: i32, h: i32, s: &str, _: bool) {
            self.bytes += s.len();
            self.cmd(x, y, w, h, s);
        }
        fn divider(&mut self, x: i32, y: i32, w: i32) {
            self.cmd(x, y, w, 10, "divider");
        }
        fn pager(&mut self, _: i32, _: i32, x: i32, y: i32, w: i32, _: i32, _: i32) {
            self.cmd(x, y, w, PAGER_H, "pager");
        }
        fn fill(&mut self, x: i32, y: i32, w: i32, h: i32) {
            self.cmd(x, y, w, h, "fill");
        }
    }

    /// Every page of every passage, at the smallest, default and largest body of package.yaml.
    #[test]
    fn everything_fits_and_keeps_grimoires_limits() {
        let mut most = 0;
        let mut wrong = Vec::new();
        for (w, h) in [(872, 914), (972, 1214), (1274, 1650)] {
            for topic in 0..TOPICS {
                for level in 0..LEVELS {
                    for d in 0..passages(topic, level).len() as i64 {
                        for open in [None, Some(HIT_WORDS), Some(HIT_HINT), Some(HIT_TRANSLATION)] {
                            let mut m = Model::new(&[1, topic as u8, level as u8]);
                            m.set_today(d);
                            open.map(|id| m.tap(id));
                            let mut c = Cache::default();
                            loop {
                                let mut r = Rec { w, h, ..Rec::default() };
                                draw(&mut r, &mut c, &mut m, w, h);
                                most = most.max(r.cmds);
                                assert!(r.cmds <= 512, "{} commands", r.cmds);
                                assert!(r.bytes <= 16_384, "{} bytes", r.bytes);
                                let id = of_day(topic, level, d).source;
                                wrong.extend(r.outside.iter().map(|o| format!("{w} {id} {open:?} p{}: {o}", m.page)));
                                if m.page == 0 || !m.tap(HIT_PREV) {
                                    break;
                                }
                            }
                            while m.tap(HIT_NEXT) {
                                let mut r = Rec { w, h, ..Rec::default() };
                                draw(&mut r, &mut c, &mut m, w, h);
                                assert!(r.cmds <= 512, "{} commands", r.cmds);
                                let id = of_day(topic, level, d).source;
                                wrong.extend(r.outside.iter().map(|o| format!("{w} {id} {open:?} p{}: {o}", m.page)));
                            }
                        }
                    }
                }
            }
        }
        println!("most commands in a pass: {most}");
        assert!(wrong.is_empty(), "{} outside the body:\n{}", wrong.len(), wrong[..wrong.len().min(40)].join("\n"));
    }

    #[test]
    fn the_translation_is_not_shown_until_asked() {
        let mut m = Model::new(&[]);
        let mut c = Cache::default();
        let mut shown = |m: &mut Model| {
            let mut r = Rec { w: 972, h: 1214, ..Rec::default() };
            draw(&mut r, &mut c, m, 972, 1214);
            r.texts.matches("Traduzione").count()
        };
        assert_eq!(shown(&mut m), 0);
        m.tap(HIT_TRANSLATION);
        assert_eq!(shown(&mut m), 1);
    }
}
