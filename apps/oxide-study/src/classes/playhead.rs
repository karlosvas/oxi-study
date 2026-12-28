//! What happens when playback crosses from one chapter to the next: the rules of the timeline, without a video.

use super::Outline;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Stay,
    /// Playback goes on in another chapter.
    Enter(usize),
    /// Stop at this second to ask the question of the chapter that ends.
    Ask(f64),
    /// Jump over filler to this chapter.
    Skip(usize),
    /// The class ends in filler.
    Finish(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Rules {
    pub skip: bool,
    pub ask: bool,
}

pub fn chapter_at(o: &Outline, t: f64) -> usize {
    o.chapters.partition_point(|c| c.start <= t + 0.05).saturating_sub(1)
}

pub fn end_of(o: &Outline, i: usize) -> f64 {
    o.chapters.get(i + 1).map_or(o.end, |c| c.start)
}

#[derive(Clone, Debug)]
pub struct Playhead {
    pub chapter: usize,
    last: f64,
    /// Filler that the user opened on purpose.
    allowed: Option<usize>,
}

impl Playhead {
    pub fn new(o: &Outline, t: f64) -> Playhead {
        Playhead { chapter: chapter_at(o, t), last: t, allowed: None }
    }

    /// The user goes to a second.
    pub fn seek(&mut self, o: &Outline, t: f64) {
        self.chapter = chapter_at(o, t);
        self.allowed = Some(self.chapter);
        self.last = t;
    }

    pub fn tick(&mut self, o: &Outline, t: f64, rules: Rules, unasked: impl Fn(usize) -> bool) -> Move {
        let i = chapter_at(o, t);
        if i == self.chapter {
            self.last = t;
            return Move::Stay;
        }
        // At 2× a slow frame can be more than a second later.
        let onwards = t > self.last && t - self.last < 3.0 && i == self.chapter + 1;
        if onwards && rules.ask && unasked(self.chapter) {
            let stop = (o.chapters[i].start - 0.3).max(o.chapters[self.chapter].start);
            self.last = stop;
            return Move::Ask(stop);
        }
        self.last = t;
        if onwards && rules.skip && o.chapters[i].filler() && self.allowed != Some(i) {
            return match (i + 1..o.chapters.len()).find(|n| !o.chapters[*n].filler()) {
                Some(n) => {
                    self.seek(o, o.chapters[n].start);
                    Move::Skip(n)
                }
                None => {
                    self.chapter = i;
                    Move::Finish(i)
                }
            };
        }
        self.chapter = i;
        Move::Enter(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classes::Chapter;

    fn class(kinds: &str) -> Outline {
        let chapters = kinds.chars().enumerate().map(|(i, k)| Chapter { start: i as f64 * 100.0, title: i.to_string(), html: if k == 'x' { String::new() } else { "a".into() }, ..Default::default() }).collect();
        Outline { end: kinds.len() as f64 * 100.0, chapters, ..Default::default() }
    }

    const BOTH: Rules = Rules { skip: true, ask: true };

    #[test]
    fn asks_once_and_then_goes_on() {
        let o = class("aa");
        let mut p = Playhead::new(&o, 99.0);
        assert_eq!(p.tick(&o, 100.1, BOTH, |_| true), Move::Ask(99.7));
        assert_eq!(p.tick(&o, 99.8, BOTH, |_| false), Move::Stay);
        assert_eq!(p.tick(&o, 100.1, BOTH, |_| false), Move::Enter(1));
    }

    #[test]
    fn skips_all_the_filler_unless_it_was_opened() {
        let o = class("axxax");
        let mut p = Playhead::new(&o, 99.9);
        assert_eq!(p.tick(&o, 100.0, BOTH, |_| false), Move::Skip(3));
        assert_eq!(p.chapter, 3);
        p.tick(&o, 399.0, BOTH, |_| false);
        assert_eq!(p.tick(&o, 400.0, BOTH, |_| false), Move::Finish(4));
        p.seek(&o, 100.0);
        assert_eq!(p.tick(&o, 150.0, BOTH, |_| false), Move::Stay);
        let mut p = Playhead::new(&o, 99.9);
        assert_eq!(p.tick(&o, 100.0, Rules { skip: false, ask: true }, |_| false), Move::Enter(1));
    }

    #[test]
    fn a_jump_does_not_ask() {
        let o = class("aaa");
        let mut p = Playhead::new(&o, 10.0);
        assert_eq!(p.tick(&o, 250.0, BOTH, |_| true), Move::Enter(2));
        assert_eq!(end_of(&o, 2), 300.0);
        assert_eq!(end_of(&o, 0), 100.0);
    }
}
