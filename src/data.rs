//! The passages, compiled in from data/prosa.txt and data/poesia.txt.

// `LISTS`: for each kind and level, the passages' (source, text). Written by build.rs.
include!(concat!(env!("OUT_DIR"), "/passages.rs"));

/// Prose and verse.
pub const TOPICS: usize = 2;
pub const LEVELS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    Latin,
    Words,
    Hint,
    Translation,
}

#[derive(Debug, Clone, Copy)]
pub struct Passage {
    /// Author, work and place.
    pub source: &'static str,
    body: &'static str,
}

impl Passage {
    pub fn part(&self, p: Part) -> Vec<&'static str> {
        let c = match p {
            Part::Latin => 'q',
            Part::Words => 'l',
            Part::Hint => 'h',
            Part::Translation => 't',
        };
        self.body.lines().filter_map(|l| l.strip_prefix(c)).collect()
    }
}

pub fn passages(topic: usize, level: usize) -> impl ExactSizeIterator<Item = Passage> {
    LISTS[topic * LEVELS + level].iter().map(|&(source, body)| Passage { source, body })
}

/// The passage of a day: the list in its fixed order, one a day, again from its start at the end.
pub fn of_day(topic: usize, level: usize, day: i64) -> Passage {
    let list = LISTS[topic * LEVELS + level];
    let (source, body) = list[day.rem_euclid(list.len() as i64) as usize];
    Passage { source, body }
}

/// The calendar date (year, month 1 to 12, day) of a day counted from 1970-01-01.
pub fn civil(day: i64) -> (i64, usize, i64) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m as usize, doy - (153 * mp + 2) / 5 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_passage_has_all_its_parts() {
        let mut texts = std::collections::HashSet::new();
        for t in 0..TOPICS {
            for l in 0..LEVELS {
                assert_eq!(passages(t, l).len(), 365, "{t} {l}");
                for p in passages(t, l) {
                    for part in [Part::Latin, Part::Words, Part::Hint, Part::Translation] {
                        assert!(!p.part(part).is_empty(), "{} {part:?}", p.source);
                    }
                    assert_eq!(p.part(Part::Translation).len(), 1, "{}", p.source);
                    assert!(p.part(Part::Words).iter().all(|w| w.contains(':')), "{}", p.source);
                    assert!(p.body.lines().all(|l| l.starts_with(['q', 'l', 'h', 't'])), "{}", p.source);
                    assert!(texts.insert(p.part(Part::Latin)), "{} is there twice", p.source);
                }
            }
        }
        assert_eq!(texts.len(), 6 * 365);
    }

    #[test]
    fn no_repeat_until_the_list_ends() {
        let n = passages(1, 0).len() as i64;
        let ids: std::collections::HashSet<_> = (20_000..20_000 + n).map(|d| of_day(1, 0, d).body).collect();
        assert_eq!(ids.len() as i64, n);
        assert_eq!(of_day(1, 0, 20_000).body, of_day(1, 0, 20_000 + n).body);
    }

    #[test]
    fn dates() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_812), (2026, 12, 25));
        assert_eq!(civil(11_016), (2000, 2, 29));
    }
}
