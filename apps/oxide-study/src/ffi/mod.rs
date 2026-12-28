pub mod cards;
pub mod skills;
pub mod lessons;

use std::sync::OnceLock;

use crate::subject::{Deadline, Subject, Topic, Week, calendar};

pub const TOPICS: &[Topic] = &[
    Topic { n: 1, code: "T0", name: "Repaso matemático", block: "Herramientas" },
    Topic { n: 2, code: "T1", name: "Campo eléctrico", block: "Campo electromagnético" },
    Topic { n: 3, code: "T2", name: "Potencial eléctrico", block: "Campo electromagnético" },
    Topic { n: 4, code: "T3", name: "Campo magnético", block: "Campo electromagnético" },
    Topic { n: 5, code: "T4", name: "Inducción magnética", block: "Campo electromagnético" },
    Topic { n: 6, code: "T5", name: "Ondas electromagnéticas", block: "Campo electromagnético" },
    Topic { n: 7, code: "T6", name: "Circuitos de corriente continua", block: "Circuitos" },
    Topic { n: 8, code: "T7", name: "Circuitos de corriente alterna", block: "Circuitos" },
    Topic { n: 9, code: "T8", name: "Elementos ópticos", block: "Elementos de sistemas informáticos" },
    Topic { n: 10, code: "T9", name: "Persistencia magnética", block: "Elementos de sistemas informáticos" },
    Topic { n: 11, code: "T10", name: "Almacenamiento volátil", block: "Elementos de sistemas informáticos" },
];

pub const DEADLINES: &[Deadline] = &[
    Deadline { date: (2026, 11, 30), title: "Actividad 1", detail: "Ejercicios del campo electromagnético · 5 pt" },
    Deadline { date: (2027, 1, 11), title: "Laboratorio SPICE", detail: "Simulación de circuitos con SPICE · 5 pt" },
    Deadline { date: (2027, 2, 4), title: "Actividad grupal", detail: "El efecto fotoeléctrico · 3 pt" },
    Deadline { date: (2027, 2, 15), title: "Semana de exámenes", detail: "Confirma la fecha exacta en el campus" },
    Deadline { date: (2027, 2, 21), title: "Tests de los temas 1–10", detail: "Último día para los tests · 0,15 pt cada uno" },
];

pub fn weeks() -> &'static [Week] {
    static W: OnceLock<[Week; 16]> = OnceLock::new();
    W.get_or_init(|| calendar([2, 3, 4, 5, 5, 6, 7, 8, 9, 9, 10, 10, 11, 11, 11, 0]))
}

pub fn subject() -> &'static Subject {
    static S: OnceLock<Subject> = OnceLock::new();
    S.get_or_init(|| Subject {
        key: "ffi",
        name: "Fundamentos Físicos de la Informática",
        short: "Física",
        sigla: "FFI",
        concept: "ffi.concept.",
        topics: TOPICS,
        skills: skills::SKILLS,
        lessons: lessons::all(),
        cards: cards::CARDS,
        questions: cards::QUESTIONS,
        manual: &[],
        methods: cards::METHOD,
        weeks: weeks(),
        deadlines: DEADLINES,
    })
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::subject::checks;

    #[test]
    fn structure() {
        checks::structure(subject());
        assert!((1..=9).all(|t| subject().skills_of(t).count() >= 2));
    }

    #[test]
    fn exercises() {
        checks::exercises(subject(), 40);
    }

    #[test]
    fn typesetting() {
        checks::typesetting(subject(), 6);
    }

    #[test]
    fn calendar() {
        let s = subject();
        let d = |m, day| NaiveDate::from_ymd_opt(2026, m, day).unwrap();
        assert_eq!(s.current_topic(d(10, 28)), 3);
        assert_eq!(s.week_label(d(10, 28)), "SEMANA 2 DE 16");
        assert_eq!(s.upcoming(d(10, 28))[0].1, 33);
    }
}
