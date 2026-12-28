pub mod cards;
pub mod skills;
pub mod lessons;
pub mod manual;

use std::sync::OnceLock;

use crate::subject::{Deadline, Skill, Subject, Topic, Week, calendar};
use skills::{gauss, graphs, induction, logic, lp, matrix, numbers, relations, sets, trees};

pub const TOPICS: &[Topic] = &[
    Topic { n: 1, code: "T1", name: "Métodos de prueba", block: "Lógica y demostraciones" },
    Topic { n: 2, code: "T2", name: "Inducción y recursión", block: "Lógica y demostraciones" },
    Topic { n: 3, code: "T3", name: "Operaciones con matrices", block: "Matrices" },
    Topic { n: 4, code: "T4", name: "Eliminación gaussiana", block: "Matrices" },
    Topic { n: 5, code: "T5", name: "Programación lineal. Simplex", block: "Matrices" },
    Topic { n: 6, code: "T6", name: "Teoría de números", block: "Teoría de números" },
    Topic { n: 7, code: "T7", name: "Conjuntos y funciones", block: "Relaciones" },
    Topic { n: 8, code: "T8", name: "Relaciones", block: "Relaciones" },
    Topic { n: 9, code: "T9", name: "Grafos", block: "Grafos y árboles" },
    Topic { n: 10, code: "T10", name: "Árboles", block: "Grafos y árboles" },
];

pub const SKILLS: &[Skill] = &[
    Skill { key: "logic.classify", topic: 1, name: "Tautología, contradicción o contingencia", generate: logic::gen_classify },
    Skill { key: "logic.eval", topic: 1, name: "Valor de verdad", generate: logic::gen_eval },
    Skill { key: "logic.count", topic: 1, name: "Tablas de verdad", generate: logic::gen_count },
    Skill { key: "logic.equiv", topic: 1, name: "Equivalencias lógicas", generate: logic::gen_equiv },
    Skill { key: "logic.argument", topic: 1, name: "Reglas de inferencia y falacias", generate: logic::gen_argument },
    Skill { key: "ind.recurrence", topic: 2, name: "Definiciones recursivas", generate: induction::gen_recurrence },
    Skill { key: "ind.sum", topic: 2, name: "Sumas con fórmula cerrada", generate: induction::gen_sum },
    Skill { key: "ind.step", topic: 2, name: "Paso inductivo", generate: induction::gen_step },
    Skill { key: "ind.divisible", topic: 2, name: "Divisibilidad por inducción", generate: induction::gen_divisible },
    Skill { key: "mat.product", topic: 3, name: "Producto de matrices", generate: matrix::gen_product },
    Skill { key: "mat.det", topic: 3, name: "Determinantes", generate: matrix::gen_det },
    Skill { key: "mat.inverse2", topic: 3, name: "Inversa 2×2", generate: matrix::gen_inverse2 },
    Skill { key: "mat.inverse3", topic: 3, name: "Inversa 3×3", generate: matrix::gen_inverse3 },
    Skill { key: "mat.boolean", topic: 3, name: "Matrices cero-uno", generate: matrix::gen_boolean },
    Skill { key: "gauss.solve", topic: 4, name: "Resolver sistemas", generate: gauss::gen_solve },
    Skill { key: "gauss.classify", topic: 4, name: "Clasificar sistemas", generate: gauss::gen_classify },
    Skill { key: "gauss.pivot", topic: 4, name: "Pivotaje parcial escalado", generate: gauss::gen_pivot },
    Skill { key: "lp.max", topic: 5, name: "Maximizar (método gráfico)", generate: lp::gen_max },
    Skill { key: "lp.min", topic: 5, name: "Minimizar (método gráfico)", generate: lp::gen_min },
    Skill { key: "lp.simplex", topic: 5, name: "Pivote del Simplex", generate: lp::gen_simplex },
    Skill { key: "lp.dual", topic: 5, name: "Escribir el dual", generate: lp::gen_dual },
    Skill { key: "num.gcd", topic: 6, name: "Algoritmo de Euclides", generate: numbers::gen_gcd },
    Skill { key: "num.inverse", topic: 6, name: "Inverso modular", generate: numbers::gen_inverse },
    Skill { key: "num.congruence", topic: 6, name: "Congruencias lineales", generate: numbers::gen_congruence },
    Skill { key: "num.crt", topic: 6, name: "Teorema chino del resto", generate: numbers::gen_crt },
    Skill { key: "num.powmod", topic: 6, name: "Pequeño teorema de Fermat", generate: numbers::gen_powmod },
    Skill { key: "num.primitive", topic: 6, name: "Raíces primitivas", generate: numbers::gen_primitive },
    Skill { key: "num.lcm", topic: 6, name: "Mínimo común múltiplo", generate: numbers::gen_lcm },
    Skill { key: "num.phi", topic: 6, name: "Función de Euler", generate: numbers::gen_phi },
    Skill { key: "num.euler", topic: 6, name: "Potencias con el teorema de Euler", generate: numbers::gen_euler },
    Skill { key: "num.solutions", topic: 6, name: "Cuántas soluciones hay", generate: numbers::gen_solutions },
    Skill { key: "set.card", topic: 7, name: "Operaciones con conjuntos", generate: sets::gen_card },
    Skill { key: "set.function", topic: 7, name: "Inyectiva, sobreyectiva, biyectiva", generate: sets::gen_function },
    Skill { key: "set.compose", topic: 7, name: "Composición e inversa", generate: sets::gen_compose },
    Skill { key: "rel.property", topic: 8, name: "Propiedades de relaciones", generate: relations::gen_property },
    Skill { key: "rel.warshall", topic: 8, name: "Cierre transitivo (Warshall)", generate: relations::gen_warshall },
    Skill { key: "graph.bipartite", topic: 9, name: "Grafos bipartitos", generate: graphs::gen_bipartite },
    Skill { key: "graph.iso", topic: 9, name: "Isomorfismo", generate: graphs::gen_isomorphic },
    Skill { key: "graph.degrees", topic: 9, name: "Sucesiones de grados", generate: graphs::gen_degree_seq },
    Skill { key: "graph.count", topic: 9, name: "Familias notables y aristas", generate: graphs::gen_count },
    Skill { key: "tree.traversal", topic: 10, name: "ABB y recorridos", generate: trees::gen_traversal },
    Skill { key: "tree.height", topic: 10, name: "Altura de un ABB", generate: trees::gen_height },
    Skill { key: "tree.mary", topic: 10, name: "Árboles m-arios", generate: trees::gen_mary },
];

pub const DEADLINES: &[Deadline] = &[
    Deadline { date: (2026, 11, 30), title: "Actividad 1 · Laboratorio", detail: "Eliminación gaussiana con pivotaje parcial escalado · 4 pt" },
    Deadline { date: (2027, 1, 4), title: "Actividad 2", detail: "Crear y resolver un problema de programación lineal · 5 pt" },
    Deadline { date: (2027, 1, 25), title: "Actividad 3 (grupal)", detail: "Análisis y simulación de Diffie-Hellman · 3 pt" },
    Deadline { date: (2027, 2, 15), title: "Semana de exámenes", detail: "Confirma la fecha exacta en el campus" },
    Deadline { date: (2027, 2, 21), title: "Tests de los temas 1–10", detail: "Último día para los tests · 0,18 pt cada uno" },
];

pub fn weeks() -> &'static [Week] {
    static W: OnceLock<[Week; 16]> = OnceLock::new();
    W.get_or_init(|| calendar([1, 2, 3, 4, 5, 5, 5, 6, 6, 6, 7, 8, 9, 9, 10, 0]))
}

pub fn subject() -> &'static Subject {
    static S: OnceLock<Subject> = OnceLock::new();
    S.get_or_init(|| Subject {
        key: "amd",
        name: "Álgebra y Matemática Discreta",
        short: "Álgebra",
        sigla: "AMD",
        concept: "concept.",
        topics: TOPICS,
        skills: SKILLS,
        lessons: lessons::all(),
        cards: cards::CARDS,
        questions: cards::QUESTIONS,
        manual: manual::TESTS,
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
        assert!(subject().topics.iter().all(|t| subject().skills_of(t.n).count() >= 2));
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
        assert_eq!(s.current_topic(d(10, 28)), 2);
        assert_eq!(s.week_label(d(10, 28)), "SEMANA 2 DE 16");
        assert_eq!(s.seen_topics(d(10, 28)), vec![1, 2]);
        assert_eq!(s.current_topic(d(11, 2)), 3);
        let u = s.upcoming(d(10, 28));
        assert_eq!(u[0].1, 33);
    }
}
