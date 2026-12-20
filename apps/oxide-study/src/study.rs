use std::collections::HashMap;

use chrono::{Days, NaiveDate};

use crate::rng::Rng;
use crate::subject::{Question, Skill, Subject};

pub const WINDOW: usize = 12;

pub fn score(correct: bool, hinted: bool) -> f64 {
    match (correct, hinted) {
        (true, false) => 1.0,
        (true, true) => 0.5,
        _ => 0.0,
    }
}

pub fn mastery(recent: &[f64]) -> f64 {
    if recent.is_empty() {
        return 0.0;
    }
    let (mut num, mut den) = (0.0, 0.0);
    for (i, s) in recent.iter().take(WINDOW).enumerate() {
        let w = 0.75f64.powi(i as i32);
        den += w;
        num += w * s.clamp(0.0, 1.0);
    }
    let confidence = (recent.len().min(5) as f64) / 5.0;
    num / den * confidence
}

pub fn topic_mastery(subject: &Subject, topic: u8, history: &HashMap<String, Vec<f64>>) -> f64 {
    let mut keys: Vec<String> = subject.skills_of(topic).map(|s| s.key.to_string()).collect();
    if subject.questions_of(topic).next().is_some() {
        keys.push(subject.concept_key(topic));
    }
    if keys.is_empty() {
        return 0.0;
    }
    let empty = Vec::new();
    keys.iter().map(|k| mastery(history.get(k).unwrap_or(&empty))).sum::<f64>() / keys.len() as f64
}

pub fn subject_mastery(subject: &Subject, topics: &[u8], history: &HashMap<String, Vec<f64>>) -> f64 {
    if topics.is_empty() {
        return 0.0;
    }
    topics.iter().map(|t| topic_mastery(subject, *t, history)).sum::<f64>() / topics.len() as f64
}

pub fn pick_skill(
    rng: &mut Rng,
    subject: &'static Subject,
    topics: &[u8],
    focus: u8,
    history: &HashMap<String, Vec<f64>>,
    last: Option<&str>,
) -> Option<&'static Skill> {
    let empty = Vec::new();
    let candidates: Vec<(&'static Skill, f64)> = subject
        .skills
        .iter()
        .filter(|s| topics.contains(&s.topic))
        .map(|s| {
            let h = history.get(s.key).unwrap_or(&empty);
            let mut w = 1.0 - mastery(h) + 0.15;
            if h.is_empty() {
                w += 0.4;
            }
            if s.topic == focus {
                w *= 2.0;
            }
            if last == Some(s.key) {
                w *= 0.1;
            }
            (s, w)
        })
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let total: f64 = candidates.iter().map(|(_, w)| w).sum();
    let mut x = (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64 * total;
    for (s, w) in &candidates {
        if x < *w {
            return Some(s);
        }
        x -= w;
    }
    Some(candidates[candidates.len() - 1].0)
}

#[derive(Clone, Debug, PartialEq)]
pub struct CardState {
    pub reps: u32,
    pub interval: u32,
    pub ease: f64,
    pub due: NaiveDate,
    pub lapses: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grade {
    Again,
    Good,
    Easy,
}

pub fn review(state: Option<&CardState>, grade: Grade, today: NaiveDate) -> CardState {
    let mut s = state.cloned().unwrap_or(CardState { reps: 0, interval: 0, ease: 2.5, due: today, lapses: 0 });
    match grade {
        Grade::Again => {
            s.lapses += u32::from(s.reps > 0);
            s.reps = 0;
            s.interval = 0;
            s.ease = (s.ease - 0.2).max(1.3);
        }
        Grade::Good | Grade::Easy => {
            let base = match s.reps {
                0 => 1,
                1 => 3,
                _ => ((f64::from(s.interval) * s.ease).round() as u32).max(s.interval + 1),
            };
            s.interval = if grade == Grade::Easy {
                s.ease += 0.15;
                ((f64::from(base) * 1.3).ceil() as u32).max(base + 1)
            } else {
                base
            };
            s.reps += 1;
        }
    }
    s.due = today.checked_add_days(Days::new(u64::from(s.interval))).unwrap_or(today);
    s
}

pub const NEW_PER_DAY: usize = 12;

pub fn due_cards(
    subject: &Subject,
    states: &HashMap<String, CardState>,
    today: NaiveDate,
    seen: &[u8],
    new_today: usize,
) -> Vec<&'static str> {
    let mut due: Vec<(&'static str, NaiveDate)> = subject
        .cards
        .iter()
        .filter_map(|c| states.get(c.key).filter(|s| s.due <= today).map(|s| (c.key, s.due)))
        .collect();
    due.sort_by_key(|(_, d)| *d);
    let mut out: Vec<&'static str> = due.into_iter().map(|(k, _)| k).collect();
    let fresh = subject
        .cards
        .iter()
        .filter(|c| seen.contains(&c.topic) && !states.contains_key(c.key))
        .take(NEW_PER_DAY.saturating_sub(new_today))
        .map(|c| c.key);
    out.extend(fresh);
    out
}

pub struct TestItem {
    pub topic: u8,
    pub skill: String,
    pub seed: u64,
    pub prompt: String,
    pub options: Vec<String>,
    pub correct: usize,
    pub explanation: String,
}

fn from_question(subject: &Subject, q: &Question, rng: &mut Rng) -> TestItem {
    let mut order: Vec<usize> = (0..4).collect();
    rng.shuffle(&mut order);
    ordered(subject, q, &order)
}

fn ordered(subject: &Subject, q: &Question, order: &[usize]) -> TestItem {
    let options: Vec<String> = order.iter().map(|i| q.options[*i].to_string()).collect();
    let correct = order.iter().position(|i| *i == q.correct).unwrap_or(0);
    TestItem {
        topic: q.topic,
        skill: subject.concept_key(q.topic),
        seed: 0,
        prompt: q.q.to_string(),
        options,
        correct,
        explanation: format!("*Correcta:* {}\n\n{}", q.options[q.correct], q.why),
    }
}

fn from_skill(skill: &Skill, seed: u64, rng: &mut Rng) -> TestItem {
    let e = (skill.generate)(&mut Rng::new(seed));
    let (options, correct) = e.as_multiple_choice(rng);
    TestItem {
        topic: skill.topic,
        skill: skill.key.to_string(),
        seed,
        prompt: e.statement().replace(" Toca las casillas para poner 1.", ""),
        options,
        correct,
        explanation: e.solution,
    }
}

pub fn build_test(rng: &mut Rng, subject: &Subject, topics: &[u8], len: usize) -> Vec<TestItem> {
    let mut concept: Vec<&Question> = subject.questions.iter().filter(|q| topics.contains(&q.topic)).collect();
    rng.shuffle(&mut concept);
    let mut skills: Vec<&Skill> = subject.skills.iter().filter(|s| topics.contains(&s.topic)).collect();
    rng.shuffle(&mut skills);
    let n_concept = if skills.is_empty() { len.min(concept.len()) } else { (len / 2).min(concept.len()) };
    let mut items: Vec<TestItem> = concept[..n_concept].iter().map(|q| from_question(subject, q, rng)).collect();
    let mut i = 0;
    while items.len() < len && !skills.is_empty() {
        let seed = rng.next_u64();
        items.push(from_skill(skills[i % skills.len()], seed, rng));
        i += 1;
    }
    rng.shuffle(&mut items);
    items
}

pub fn manual_test(subject: &Subject, topic: u8) -> Vec<TestItem> {
    subject.manual_of(topic).map(|q| ordered(subject, q, &[0, 1, 2, 3])).collect()
}

pub fn grade_10(correct: usize, total: usize) -> f64 {
    if total == 0 { 0.0 } else { correct as f64 * 10.0 / total as f64 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amd;

    fn day(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    #[test]
    fn mastery_rewards_recent_success() {
        assert_eq!(mastery(&[]), 0.0);
        let good = mastery(&[1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0]);
        let bad = mastery(&[0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0]);
        assert!(good > bad);
        assert!(mastery(&[1.0]) < mastery(&[1.0; 5]));
        assert!((mastery(&[1.0; 12]) - 1.0).abs() < 1e-9);
        assert!(mastery(&[0.5; 12]) < mastery(&[1.0; 12]));
    }

    #[test]
    fn spaced_repetition_intervals_grow() {
        let t = day(10, 28);
        let s1 = review(None, Grade::Good, t);
        assert_eq!((s1.interval, s1.due), (1, day(10, 29)));
        let s2 = review(Some(&s1), Grade::Good, s1.due);
        assert_eq!(s2.interval, 3);
        let s3 = review(Some(&s2), Grade::Good, s2.due);
        assert!(s3.interval > 3);
        let lapse = review(Some(&s3), Grade::Again, s3.due);
        assert_eq!((lapse.interval, lapse.reps, lapse.lapses), (0, 0, 1));
        assert!(lapse.ease < s3.ease);
        assert!(review(None, Grade::Easy, t).interval > s1.interval);
    }

    #[test]
    fn due_cards_include_new_from_seen_topics() {
        let s = amd::subject();
        let states = HashMap::new();
        let due = due_cards(s, &states, day(10, 28), &[1, 2], 0);
        assert_eq!(due.len(), NEW_PER_DAY);
        assert!(due.iter().all(|k| s.card(k).unwrap().topic <= 2));
        assert!(due_cards(s, &states, day(10, 28), &[1, 2], NEW_PER_DAY).is_empty());
    }

    #[test]
    fn picks_focus_and_weak_skills() {
        let s = amd::subject();
        let mut history = HashMap::new();
        for k in s.skills_of(2) {
            history.insert(k.key.to_string(), vec![1.0; 12]);
        }
        let mut rng = Rng::new(5);
        let mut weak = 0;
        for _ in 0..400 {
            let k = pick_skill(&mut rng, s, &[1, 2], 2, &history, None).unwrap();
            assert!(k.topic == 1 || k.topic == 2);
            if k.topic == 1 {
                weak += 1;
            }
        }
        assert!(weak > 200, "las habilidades sin dominar deberían salir más: {weak}");
    }

    #[test]
    fn tests_have_requested_length_and_valid_answers() {
        let s = amd::subject();
        let mut rng = Rng::new(9);
        let t = build_test(&mut rng, s, &[3], 10);
        assert_eq!(t.len(), 10);
        assert!(t.iter().all(|i| i.correct < i.options.len() && i.topic == 3));
        let exam = build_test(&mut rng, s, &(1..=10).collect::<Vec<_>>(), 20);
        assert_eq!(exam.len(), 20);
    }
}
