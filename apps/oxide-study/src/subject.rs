use chrono::NaiveDate;

use crate::exercise::Exercise;
use crate::rng::Rng;

pub struct Topic {
    pub n: u8,
    pub code: &'static str,
    pub name: &'static str,
    pub block: &'static str,
}

pub struct Skill {
    pub key: &'static str,
    pub topic: u8,
    pub name: &'static str,
    pub generate: fn(&mut Rng) -> Exercise,
}

#[derive(Clone, Copy)]
pub enum Block {
    H(&'static str),
    P(&'static str),
    Def(&'static str, &'static str),
    Math(&'static str),
    Ex(&'static str, &'static str),
    Tip(&'static str),
    Check(&'static str, [&'static str; 3], usize, &'static str),
}

#[derive(Clone, Copy)]
pub struct Lesson {
    pub key: &'static str,
    pub topic: u8,
    pub title: &'static str,
    pub summary: &'static str,
    pub skills: &'static [&'static str],
    pub blocks: &'static [Block],
}

impl Lesson {
    pub fn minutes(&self) -> u32 {
        let words: usize = self
            .blocks
            .iter()
            .map(|b| match b {
                Block::H(t) | Block::P(t) | Block::Math(t) | Block::Tip(t) => t.split_whitespace().count(),
                Block::Def(a, b) | Block::Ex(a, b) => a.split_whitespace().count() + b.split_whitespace().count(),
                Block::Check(q, o, _, w) => {
                    q.split_whitespace().count() + o.iter().map(|x| x.split_whitespace().count()).sum::<usize>() + w.split_whitespace().count()
                }
            })
            .sum();
        ((words as f64 / 110.0).ceil() as u32).max(2)
    }
}

pub struct Question {
    pub key: &'static str,
    pub topic: u8,
    pub q: &'static str,
    pub options: [&'static str; 4],
    pub correct: usize,
    pub why: &'static str,
}

pub struct Card {
    pub key: &'static str,
    pub topic: u8,
    pub front: &'static str,
    pub back: &'static str,
}

pub struct Week {
    pub start: (i32, u32, u32),
    pub topic: u8,
}

pub struct Deadline {
    pub date: (i32, u32, u32),
    pub title: &'static str,
    pub detail: &'static str,
}

pub struct Subject {
    pub key: &'static str,
    pub name: &'static str,
    pub short: &'static str,
    pub sigla: &'static str,
    pub concept: &'static str,
    pub topics: &'static [Topic],
    pub skills: &'static [Skill],
    pub lessons: &'static [Lesson],
    pub cards: &'static [Card],
    pub questions: &'static [Question],
    pub manual: &'static [Question],
    pub methods: &'static [(&'static str, &'static str)],
    pub weeks: &'static [Week],
    pub deadlines: &'static [Deadline],
}

pub fn date(d: (i32, u32, u32)) -> NaiveDate {
    NaiveDate::from_ymd_opt(d.0, d.1, d.2).unwrap_or_default()
}

pub fn in_break(today: NaiveDate) -> bool {
    today >= date((2026, 12, 21)) && today < date((2027, 1, 4))
}

impl Subject {
    pub fn topic(&self, n: u8) -> &'static Topic {
        self.topics.iter().find(|t| t.n == n).unwrap_or(&self.topics[0])
    }

    pub fn topic_numbers(&self) -> impl Iterator<Item = u8> + '_ {
        self.topics.iter().map(|t| t.n)
    }

    pub fn skill(&self, key: &str) -> Option<&'static Skill> {
        self.skills.iter().find(|s| s.key == key)
    }

    pub fn skills_of(&self, topic: u8) -> impl Iterator<Item = &'static Skill> {
        self.skills.iter().filter(move |s| s.topic == topic)
    }

    pub fn lesson(&self, key: &str) -> Option<&'static Lesson> {
        self.lessons.iter().find(|l| l.key == key)
    }

    pub fn lessons_of(&self, topic: u8) -> impl Iterator<Item = &'static Lesson> {
        self.lessons.iter().filter(move |l| l.topic == topic)
    }

    pub fn lesson_for_skill(&self, skill: &str) -> Option<&'static Lesson> {
        self.lessons.iter().find(|l| l.skills.contains(&skill))
    }

    pub fn next_lesson(&self, key: &str) -> Option<&'static Lesson> {
        let i = self.lessons.iter().position(|l| l.key == key)?;
        self.lessons.get(i + 1)
    }

    pub fn card(&self, key: &str) -> Option<&'static Card> {
        self.cards.iter().find(|c| c.key == key)
    }

    pub fn cards_of(&self, topic: u8) -> impl Iterator<Item = &'static Card> {
        self.cards.iter().filter(move |c| c.topic == topic)
    }

    pub fn questions_of(&self, topic: u8) -> impl Iterator<Item = &'static Question> {
        self.questions.iter().filter(move |q| q.topic == topic)
    }

    pub fn manual_of(&self, topic: u8) -> impl Iterator<Item = &'static Question> {
        self.manual.iter().filter(move |q| q.topic == topic)
    }

    pub fn method_card(&self, skill: &str) -> Option<&'static Card> {
        self.methods.iter().find(|(s, _)| *s == skill).and_then(|(_, c)| self.card(c))
    }

    pub fn concept_key(&self, topic: u8) -> String {
        format!("{}{topic}", self.concept)
    }

    pub fn concept_topic(&self, key: &str) -> Option<u8> {
        key.strip_prefix(self.concept).and_then(|t| t.parse().ok())
    }

    pub fn has_content(&self, topic: u8) -> bool {
        self.skills_of(topic).next().is_some() || self.lessons_of(topic).next().is_some()
    }

    fn week_index(&self, today: NaiveDate) -> Option<usize> {
        if today < date(self.weeks[0].start) {
            return None;
        }
        self.weeks.iter().rposition(|w| date(w.start) <= today)
    }

    pub fn current_topic(&self, today: NaiveDate) -> u8 {
        match self.week_index(today) {
            None => self.topics[0].n,
            Some(i) => self.weeks[i].topic,
        }
    }

    pub fn seen_topics(&self, today: NaiveDate) -> Vec<u8> {
        let last = match self.week_index(today) {
            None => self.weeks[0].topic,
            Some(i) => self.weeks[..=i].iter().map(|w| w.topic).max().unwrap_or(self.weeks[0].topic),
        };
        let pos = self.topics.iter().position(|t| t.n == last).unwrap_or(0);
        self.topics[..=pos].iter().map(|t| t.n).filter(|n| self.has_content(*n)).collect()
    }

    pub fn week_label(&self, today: NaiveDate) -> String {
        if in_break(today) {
            return "NAVIDAD · REPASO".into();
        }
        match self.week_index(today) {
            None => "ANTES DEL CURSO".into(),
            Some(i) if i + 1 == self.weeks.len() => format!("SEMANA {} · EXÁMENES", i + 1),
            Some(i) => format!("SEMANA {} DE {}", i + 1, self.weeks.len()),
        }
    }

    pub fn upcoming(&self, today: NaiveDate) -> Vec<(&'static Deadline, i64)> {
        self.deadlines.iter().map(|d| (d, (date(d.date) - today).num_days())).filter(|(_, n)| *n >= 0).collect()
    }
}

pub fn calendar(topics: [u8; 16]) -> [Week; 16] {
    const STARTS: [(i32, u32, u32); 16] = [
        (2026, 10, 19),
        (2026, 10, 26),
        (2026, 11, 2),
        (2026, 11, 9),
        (2026, 11, 16),
        (2026, 11, 23),
        (2026, 11, 30),
        (2026, 12, 7),
        (2026, 12, 14),
        (2027, 1, 4),
        (2027, 1, 11),
        (2027, 1, 18),
        (2027, 1, 25),
        (2027, 2, 1),
        (2027, 2, 8),
        (2027, 2, 15),
    ];
    std::array::from_fn(|i| Week { start: STARTS[i], topic: topics[i] })
}

pub fn subjects() -> [&'static Subject; 2] {
    [crate::amd::subject(), crate::ffi::subject()]
}

pub fn by_key(key: &str) -> &'static Subject {
    subjects().into_iter().find(|s| s.key == key).unwrap_or(crate::amd::subject())
}

#[cfg(test)]
pub mod checks {
    use std::collections::HashSet;

    use super::*;
    use crate::exercise::Answer;
    use crate::typeset::Typesetter;

    pub fn structure(s: &Subject) {
        let keys: HashSet<&str> = s.skills.iter().map(|k| k.key).collect();
        assert_eq!(keys.len(), s.skills.len(), "{}: claves de ejercicio repetidas", s.key);
        let lessons: HashSet<&str> = s.lessons.iter().map(|l| l.key).collect();
        assert_eq!(lessons.len(), s.lessons.len(), "{}: lecciones repetidas", s.key);
        let cards: HashSet<&str> = s.cards.iter().map(|c| c.key).collect();
        assert_eq!(cards.len(), s.cards.len(), "{}: tarjetas repetidas", s.key);
        let qs: HashSet<&str> = s.questions.iter().chain(s.manual).map(|q| q.key).collect();
        assert_eq!(qs.len(), s.questions.len() + s.manual.len(), "{}: preguntas repetidas", s.key);
        let topics: HashSet<u8> = s.topics.iter().map(|t| t.n).collect();
        for k in s.skills {
            assert!(topics.contains(&k.topic), "{}", k.key);
            assert!(s.lesson_for_skill(k.key).is_some(), "{} sin lección", k.key);
            let m = s.method_card(k.key).unwrap_or_else(|| panic!("{} sin método", k.key));
            assert_eq!(m.topic, k.topic, "{}", k.key);
        }
        for l in s.lessons {
            assert!(l.skills.iter().all(|k| s.skill(k).is_some_and(|x| x.topic == l.topic)), "{}", l.key);
            for b in l.blocks {
                if let Block::Check(_, o, ok, _) = b {
                    assert!(*ok < 3, "{}", l.key);
                    assert_eq!(o.iter().collect::<HashSet<_>>().len(), 3, "{}", l.key);
                }
            }
        }
        for q in s.questions.iter().chain(s.manual) {
            assert!(q.correct < 4 && topics.contains(&q.topic), "{}", q.key);
            assert_eq!(q.options.iter().collect::<HashSet<_>>().len(), 4, "{}", q.key);
        }
        for w in s.weeks {
            assert!(w.topic == 0 || topics.contains(&w.topic), "{}: semana con tema desconocido", s.key);
        }
    }

    pub fn typesetting(s: &Subject, seeds: u64) {
        let t = Typesetter::new();
        let ok = |what: &str, src: &str| {
            if let Err(e) = t.check(src) {
                panic!("{}: {what} no compila: {e}\n---\n{src}", s.key);
            }
        };
        for l in s.lessons {
            ok(l.key, l.summary);
            for b in l.blocks {
                match b {
                    Block::H(x) | Block::P(x) | Block::Tip(x) => ok(l.key, x),
                    Block::Math(x) => ok(l.key, x),
                    Block::Def(a, x) | Block::Ex(a, x) => {
                        ok(l.key, a);
                        ok(l.key, x);
                    }
                    Block::Check(q, o, _, w) => {
                        ok(l.key, q);
                        ok(l.key, w);
                        for x in o {
                            ok(l.key, x);
                        }
                    }
                }
            }
        }
        for c in s.cards {
            ok(c.key, c.front);
            ok(c.key, c.back);
        }
        for q in s.questions.iter().chain(s.manual) {
            ok(q.key, q.q);
            ok(q.key, q.why);
            for x in q.options {
                ok(q.key, x);
            }
        }
        for k in s.skills {
            for seed in 0..seeds {
                let e = (k.generate)(&mut Rng::new(seed));
                ok(k.key, &e.statement());
                ok(k.key, &e.solution);
                ok(k.key, &e.answer_text());
                for o in &e.options {
                    ok(k.key, o);
                }
                for d in &e.distractors {
                    ok(k.key, d);
                }
            }
        }
    }

    pub fn exercises(s: &Subject, seeds: u64) {
        for k in s.skills {
            for seed in 0..seeds {
                let e = (k.generate)(&mut Rng::new(seed));
                assert_eq!((k.generate)(&mut Rng::new(seed)), e, "{} no es determinista", k.key);
                assert!(!e.prompt.is_empty() && !e.solution.is_empty(), "{}", k.key);
                match &e.answer {
                    Answer::Choice(c) => assert!(*c < e.options.len(), "{}", k.key),
                    Answer::Values(v) => {
                        let inputs: Vec<String> = v.iter().map(|x| x.to_string()).collect();
                        assert!(e.check_values(&inputs), "{}", k.key);
                    }
                    Answer::Bits(b) => assert!(e.check_bits(b), "{}", k.key),
                    Answer::Approx(v) => {
                        let inputs: Vec<String> = v.iter().map(|x| crate::exercise::sci_input(*x)).collect();
                        assert!(e.check_approx(&inputs), "{} {:?}", k.key, inputs);
                    }
                }
                let (opts, i) = e.as_multiple_choice(&mut Rng::new(seed));
                assert!(opts.len() >= 2, "{} sin distractores (semilla {seed})", k.key);
                assert_eq!(opts[i], e.answer_text(), "{}", k.key);
            }
        }
    }
}
