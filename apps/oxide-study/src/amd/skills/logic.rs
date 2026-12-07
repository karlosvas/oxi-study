use std::fmt;

use crate::exercise::{Exercise, int_distractors};
use crate::rng::Rng;

#[derive(Clone, Debug, PartialEq)]
pub enum F {
    Var(u8),
    Not(Box<F>),
    And(Box<F>, Box<F>),
    Or(Box<F>, Box<F>),
    Imp(Box<F>, Box<F>),
    Iff(Box<F>, Box<F>),
}

use F::*;

pub fn v(i: u8) -> F {
    Var(i)
}
pub fn not(a: F) -> F {
    Not(Box::new(a))
}
pub fn and(a: F, b: F) -> F {
    And(Box::new(a), Box::new(b))
}
pub fn or(a: F, b: F) -> F {
    Or(Box::new(a), Box::new(b))
}
pub fn imp(a: F, b: F) -> F {
    Imp(Box::new(a), Box::new(b))
}
pub fn iff(a: F, b: F) -> F {
    Iff(Box::new(a), Box::new(b))
}

const NAMES: [&str; 3] = ["p", "q", "r"];

impl F {
    pub fn eval(&self, vals: &[bool]) -> bool {
        match self {
            Var(i) => vals[*i as usize],
            Not(a) => !a.eval(vals),
            And(a, b) => a.eval(vals) && b.eval(vals),
            Or(a, b) => a.eval(vals) || b.eval(vals),
            Imp(a, b) => !a.eval(vals) || b.eval(vals),
            Iff(a, b) => a.eval(vals) == b.eval(vals),
        }
    }

    pub fn vars(&self) -> usize {
        match self {
            Var(i) => *i as usize + 1,
            Not(a) => a.vars(),
            And(a, b) | Or(a, b) | Imp(a, b) | Iff(a, b) => a.vars().max(b.vars()),
        }
    }

    fn binary(&self) -> bool {
        !matches!(self, Var(_) | Not(_))
    }

    fn rename(&self, map: &[u8; 3]) -> F {
        match self {
            Var(i) => Var(map[*i as usize]),
            Not(a) => not(a.rename(map)),
            And(a, b) => and(a.rename(map), b.rename(map)),
            Or(a, b) => or(a.rename(map), b.rename(map)),
            Imp(a, b) => imp(a.rename(map), b.rename(map)),
            Iff(a, b) => iff(a.rename(map), b.rename(map)),
        }
    }
}

impl fmt::Display for F {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sub = |f: &mut fmt::Formatter<'_>, x: &F| if x.binary() { write!(f, "({x})") } else { write!(f, "{x}") };
        match self {
            Var(i) => write!(f, "{}", NAMES[*i as usize]),
            Not(a) => {
                write!(f, "not ")?;
                sub(f, a)
            }
            And(a, b) | Or(a, b) | Imp(a, b) | Iff(a, b) => {
                let op = match self {
                    And(..) => "and",
                    Or(..) => "or",
                    Imp(..) => "->",
                    _ => "<->",
                };
                sub(f, a)?;
                write!(f, " {op} ")?;
                sub(f, b)
            }
        }
    }
}

pub fn rows(n: usize) -> Vec<Vec<bool>> {
    (0..1usize << n).map(|m| (0..n).map(|i| m >> (n - 1 - i) & 1 == 0).collect()).collect()
}

fn vf(b: bool) -> &'static str {
    if b { "V" } else { "F" }
}

pub fn truth_table(fs: &[(&str, &F)], n: usize) -> String {
    let mut cells: Vec<String> = NAMES[..n].iter().map(|v| format!("[${v}$]")).collect();
    cells.extend(fs.iter().map(|(name, _)| format!("[${name}$]")));
    let mut body = Vec::new();
    for r in rows(n) {
        for b in &r {
            body.push(format!("[{}]", vf(*b)));
        }
        for (_, f) in fs {
            let x = f.eval(&r);
            body.push(if x { "[*V*]".to_string() } else { "[F]".to_string() });
        }
    }
    format!("#table(columns: {}, table.header({}), {})", n + fs.len(), cells.join(", "), body.join(", "))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Class {
    Tautology,
    Contradiction,
    Contingency,
}

pub fn classify(f: &F) -> Class {
    let n = f.vars();
    let t = rows(n).iter().filter(|r| f.eval(r)).count();
    if t == 1 << n {
        Class::Tautology
    } else if t == 0 {
        Class::Contradiction
    } else {
        Class::Contingency
    }
}

fn atoms(rng: &mut Rng) -> (F, F, F) {
    let mut ids = [0u8, 1, 2];
    rng.shuffle(&mut ids);
    let mut a = [v(ids[0]), v(ids[1]), v(ids[2])];
    if rng.chance(0.3) {
        let i = rng.below(3);
        a[i] = not(a[i].clone());
    }
    let [x, y, z] = a;
    (x, y, z)
}

fn normalize(f: F) -> F {
    let mut seen: Vec<u8> = Vec::new();
    fn walk(f: &F, seen: &mut Vec<u8>) {
        match f {
            Var(i) => {
                if !seen.contains(i) {
                    seen.push(*i);
                }
            }
            Not(a) => walk(a, seen),
            And(a, b) | Or(a, b) | Imp(a, b) | Iff(a, b) => {
                walk(a, seen);
                walk(b, seen);
            }
        }
    }
    walk(&f, &mut seen);
    let mut map = [0u8, 1, 2];
    for (new, old) in seen.iter().enumerate() {
        map[*old as usize] = new as u8;
    }
    f.rename(&map)
}

fn literal_var(f: &F) -> Option<u8> {
    match f {
        Var(i) => Some(*i),
        Not(a) => literal_var(a),
        _ => None,
    }
}

fn silly(f: &F) -> bool {
    match f {
        Var(_) => false,
        Not(a) => matches!(**a, Not(_)) || silly(a),
        And(a, b) | Or(a, b) | Imp(a, b) | Iff(a, b) => {
            let same = literal_var(a).is_some() && literal_var(a) == literal_var(b);
            same || a == b || silly(a) || silly(b)
        }
    }
}

fn random_formula(rng: &mut Rng, depth: u32) -> F {
    if depth == 0 || rng.chance(0.25) {
        let x = v(rng.below(3) as u8);
        return if rng.chance(0.3) { not(x) } else { x };
    }
    let a = random_formula(rng, depth - 1);
    let b = random_formula(rng, depth - 1);
    let f = match rng.below(4) {
        0 => and(a, b),
        1 => or(a, b),
        2 => imp(a, b),
        _ => iff(a, b),
    };
    if rng.chance(0.15) { not(f) } else { f }
}

fn class_formula(rng: &mut Rng) -> F {
    let (a, b, c) = atoms(rng);
    let f = match rng.below(3) {
        0 => match rng.below(8) {
            0 => imp(a.clone(), or(a, b)),
            1 => imp(and(a.clone(), b), a),
            2 => imp(and(imp(a.clone(), b.clone()), a), b),
            3 => imp(and(imp(a.clone(), b.clone()), not(b)), not(a)),
            4 => imp(and(imp(a.clone(), b.clone()), imp(b, c.clone())), imp(a, c)),
            5 => iff(not(and(a.clone(), b.clone())), or(not(a), not(b))),
            6 => iff(imp(a.clone(), b.clone()), or(not(a), b)),
            _ => imp(and(or(a.clone(), b.clone()), not(a)), b),
        },
        1 => match rng.below(5) {
            0 => and(a.clone(), not(a)),
            1 => not(imp(a.clone(), imp(b, a))),
            2 => and(imp(a.clone(), b.clone()), and(a, not(b))),
            3 => and(iff(a.clone(), b.clone()), iff(a, not(b))),
            _ => and(and(or(a.clone(), b.clone()), not(a)), not(b)),
        },
        _ => match rng.below(5) {
            0 => imp(imp(a.clone(), b.clone()), imp(b, a)),
            1 => imp(or(a.clone(), b), a),
            2 => iff(not(and(a.clone(), b.clone())), and(not(a), not(b))),
            3 => imp(and(imp(a.clone(), b.clone()), b), a),
            _ => loop {
                let f = random_formula(rng, 2);
                if f.vars() >= 2 && classify(&f) == Class::Contingency && f.binary() && !silly(&f) {
                    break f;
                }
            },
        },
    };
    normalize(f)
}

const CLASS_OPTIONS: [&str; 3] = ["Tautología", "Contradicción", "Contingencia"];

pub fn gen_classify(rng: &mut Rng) -> Exercise {
    let f = class_formula(rng);
    let class = classify(&f);
    let n = f.vars();
    let why = match class {
        Class::Tautology => "Todas las filas dan V: es una *tautología*.",
        Class::Contradiction => "Todas las filas dan F: es una *contradicción*.",
        Class::Contingency => "Hay filas con V y filas con F: es una *contingencia*.",
    };
    Exercise::choice("Clasifica la fórmula construyendo su tabla de verdad.", &CLASS_OPTIONS, class as usize)
        .math(f.to_string())
        .solution(format!("{}\n\n{why}", truth_table(&[("F", &f)], n)))
}

pub fn gen_eval(rng: &mut Rng) -> Exercise {
    let f = loop {
        let f = normalize(random_formula(rng, 3));
        if f.vars() == 3 && f.binary() && !silly(&f) {
            break f;
        }
    };
    let vals: Vec<bool> = (0..3).map(|_| rng.chance(0.5)).collect();
    let res = f.eval(&vals);
    let assign = format!("p = {}, q = {}, r = {}", vf(vals[0]), vf(vals[1]), vf(vals[2]));
    let mut steps = Vec::new();
    explain(&f, &vals, &mut steps);
    Exercise::choice(
        format!("Con ${assign}$, ¿qué valor de verdad tiene la fórmula?"),
        &["Verdadera (V)", "Falsa (F)"],
        if res { 0 } else { 1 },
    )
    .math(f.to_string())
    .solution(format!(
        "Se evalúa de dentro hacia fuera, sustituyendo los valores:\n\n$ {} $\n\nResultado: *{}*\n\n{}",
        steps.join(" \\ "),
        vf(res),
        reminders(&f)
    ))
}

fn explain(f: &F, vals: &[bool], out: &mut Vec<String>) {
    match f {
        Var(_) => return,
        Not(a) => explain(a, vals, out),
        And(a, b) | Or(a, b) | Imp(a, b) | Iff(a, b) => {
            explain(a, vals, out);
            explain(b, vals, out);
        }
    }
    let q = |x: &F| format!("\"{}\"", vf(x.eval(vals)));
    let values = match f {
        Var(_) => return,
        Not(a) => format!("not {}", q(a)),
        And(a, b) => format!("{} and {}", q(a), q(b)),
        Or(a, b) => format!("{} or {}", q(a), q(b)),
        Imp(a, b) => format!("{} -> {}", q(a), q(b)),
        Iff(a, b) => format!("{} <-> {}", q(a), q(b)),
    };
    out.push(format!("{f} &= {values} = {}", q(f)));
}

fn reminders(f: &F) -> String {
    fn walk(f: &F, seen: &mut [bool; 4]) {
        match f {
            Var(_) => {}
            Not(a) => walk(a, seen),
            And(a, b) | Or(a, b) | Imp(a, b) | Iff(a, b) => {
                seen[match f {
                    And(..) => 0,
                    Or(..) => 1,
                    Imp(..) => 2,
                    _ => 3,
                }] = true;
                walk(a, seen);
                walk(b, seen);
            }
        }
    }
    const RULES: [&str; 4] = [
        "$and$ solo es V si las dos partes son V.",
        "$or$ es V en cuanto una de las dos partes es V; solo es F si las dos son F.",
        "$->$ solo es F en el caso $\"V\" -> \"F\"$.",
        "$<->$ es V cuando las dos partes valen lo mismo.",
    ];
    let mut seen = [false; 4];
    walk(f, &mut seen);
    RULES.iter().zip(seen).filter(|(_, s)| *s).map(|(r, _)| format!("- {r}")).collect::<Vec<_>>().join("\n")
}

pub fn gen_count(rng: &mut Rng) -> Exercise {
    let f = loop {
        let f = normalize(random_formula(rng, 2));
        if f.vars() >= 2 && f.binary() && !silly(&f) {
            break f;
        }
    };
    let n = f.vars();
    let t = rows(n).iter().filter(|r| f.eval(r)).count() as i64;
    Exercise::value(format!("¿En cuántas de las {} filas de su tabla de verdad es verdadera la fórmula?", 1 << n), t)
        .math(f.to_string())
        .solution(format!("{}\n\nFilas con V: *{t}*", truth_table(&[("F", &f)], n)))
        .distractors(int_distractors(t, rng, &[(1 << n) - t]))
}

struct Law {
    a: fn() -> F,
    b: fn() -> F,
    name: &'static str,
    holds: bool,
}

const LAWS: &[Law] = &[
    Law { a: || imp(v(0), v(1)), b: || or(not(v(0)), v(1)), name: "Definición del condicional", holds: true },
    Law { a: || imp(v(0), v(1)), b: || imp(not(v(1)), not(v(0))), name: "Contrarrecíproca", holds: true },
    Law { a: || not(and(v(0), v(1))), b: || or(not(v(0)), not(v(1))), name: "Ley de De Morgan", holds: true },
    Law { a: || not(or(v(0), v(1))), b: || and(not(v(0)), not(v(1))), name: "Ley de De Morgan", holds: true },
    Law { a: || not(imp(v(0), v(1))), b: || and(v(0), not(v(1))), name: "Negación del condicional", holds: true },
    Law { a: || iff(v(0), v(1)), b: || and(imp(v(0), v(1)), imp(v(1), v(0))), name: "Definición del bicondicional", holds: true },
    Law { a: || and(v(0), or(v(1), v(2))), b: || or(and(v(0), v(1)), and(v(0), v(2))), name: "Distributiva", holds: true },
    Law { a: || or(v(0), and(v(1), v(2))), b: || and(or(v(0), v(1)), or(v(0), v(2))), name: "Distributiva", holds: true },
    Law { a: || imp(and(v(0), v(1)), v(2)), b: || imp(v(0), imp(v(1), v(2))), name: "Exportación", holds: true },
    Law { a: || or(v(0), and(v(0), v(1))), b: || v(0), name: "Absorción", holds: true },
    Law { a: || imp(v(0), v(1)), b: || imp(v(1), v(0)), name: "es la recíproca, que no equivale al condicional", holds: false },
    Law { a: || imp(v(0), v(1)), b: || imp(not(v(0)), not(v(1))), name: "es la contraria, que no equivale al condicional", holds: false },
    Law { a: || not(and(v(0), v(1))), b: || and(not(v(0)), not(v(1))), name: "De Morgan cambia $and$ por $or$", holds: false },
    Law { a: || not(or(v(0), v(1))), b: || or(not(v(0)), not(v(1))), name: "De Morgan cambia $or$ por $and$", holds: false },
    Law { a: || not(imp(v(0), v(1))), b: || imp(not(v(0)), not(v(1))), name: "la negación de $p -> q$ es $p and not q$", holds: false },
    Law { a: || imp(imp(v(0), v(1)), v(2)), b: || imp(v(0), imp(v(1), v(2))), name: "el condicional no es asociativo", holds: false },
    Law { a: || and(v(0), or(v(1), v(2))), b: || or(and(v(0), v(1)), v(2)), name: "la distributiva reparte $p$ a los dos lados", holds: false },
];

pub fn gen_equiv(rng: &mut Rng) -> Exercise {
    let law = rng.pick(LAWS);
    let mut map = [0u8, 1, 2];
    rng.shuffle(&mut map);
    let (mut a, mut b) = ((law.a)().rename(&map), (law.b)().rename(&map));
    if rng.chance(0.5) {
        std::mem::swap(&mut a, &mut b);
    }
    let pair = normalize(iff(a, b));
    let Iff(a, b) = pair else { unreachable!() };
    let (a, b) = (*a, *b);
    let n = a.vars().max(b.vars()).max(2);
    let same = rows(n).iter().all(|r| a.eval(r) == b.eval(r));
    debug_assert_eq!(same, law.holds);
    let mut sol = truth_table(&[("A", &a), ("B", &b)], n);
    if same {
        sol.push_str(&format!("\n\nLas columnas $A$ y $B$ coinciden en todas las filas.\n\nLey: *{}*.", law.name));
    } else {
        let r = rows(n).into_iter().find(|r| a.eval(r) != b.eval(r)).unwrap_or_default();
        let assign: Vec<String> = r.iter().enumerate().map(|(i, x)| format!("{} = {}", NAMES[i], vf(*x))).collect();
        sol.push_str(&format!(
            "\n\nContraejemplo: con ${}$ resulta $A = {}$ y $B = {}$.\n\nNo son equivalentes: {}.",
            assign.join(", "),
            vf(a.eval(&r)),
            vf(b.eval(&r)),
            law.name
        ));
    }
    Exercise::choice("¿Son lógicamente equivalentes $A$ y $B$?", &["Sí, $A equiv B$", "No"], if same { 0 } else { 1 })
        .math(format!("A: {a} \\ B: {b}"))
        .solution(sol)
}

struct Context {
    p: (&'static str, &'static str),
    q: (&'static str, &'static str),
    r: (&'static str, &'static str),
}

const CONTEXTS: &[Context] = &[
    Context {
        p: ("estudio", "no estudio"),
        q: ("apruebo el examen", "no apruebo el examen"),
        r: ("supero la asignatura", "no supero la asignatura"),
    },
    Context {
        p: ("el programa compila", "el programa no compila"),
        q: ("pasan los tests", "no pasan los tests"),
        r: ("se despliega la versión", "no se despliega la versión"),
    },
    Context {
        p: ("llueve", "no llueve"),
        q: ("el autobús llega tarde", "el autobús no llega tarde"),
        r: ("llego tarde a clase", "no llego tarde a clase"),
    },
    Context {
        p: ("el servidor está activo", "el servidor no está activo"),
        q: ("la web responde", "la web no responde"),
        r: ("los usuarios pueden entrar", "los usuarios no pueden entrar"),
    },
    Context {
        p: ("entreno", "no entreno"),
        q: ("mejoro mi marca", "no mejoro mi marca"),
        r: ("gano la carrera", "no gano la carrera"),
    },
];

const RULES: [&str; 6] = [
    "Modus ponens",
    "Modus tollens",
    "Silogismo hipotético",
    "Silogismo disyuntivo",
    "Falacia de afirmar el consecuente",
    "Falacia de negar el antecedente",
];

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

pub fn gen_argument(rng: &mut Rng) -> Exercise {
    let c = rng.pick(CONTEXTS);
    let kind = rng.below(6);
    let (p, q, r) = (c.p, c.q, c.r);
    let (premises, conclusion, formal, premise_f, concl_f): (Vec<String>, String, &str, Vec<F>, F) = match kind {
        0 => (
            vec![format!("Si {}, entonces {}.", p.0, q.0), format!("{}.", cap(p.0))],
            q.0.to_string(),
            "p -> q, quad p quad tack.r quad q",
            vec![imp(v(0), v(1)), v(0)],
            v(1),
        ),
        1 => (
            vec![format!("Si {}, entonces {}.", p.0, q.0), format!("{}.", cap(q.1))],
            p.1.to_string(),
            "p -> q, quad not q quad tack.r quad not p",
            vec![imp(v(0), v(1)), not(v(1))],
            not(v(0)),
        ),
        2 => (
            vec![format!("Si {}, entonces {}.", p.0, q.0), format!("Si {}, entonces {}.", q.0, r.0)],
            format!("si {}, entonces {}", p.0, r.0),
            "p -> q, quad q -> r quad tack.r quad p -> r",
            vec![imp(v(0), v(1)), imp(v(1), v(2))],
            imp(v(0), v(2)),
        ),
        3 => (
            vec![format!("{} o {}.", cap(p.0), q.0), format!("{}.", cap(p.1))],
            q.0.to_string(),
            "p or q, quad not p quad tack.r quad q",
            vec![or(v(0), v(1)), not(v(0))],
            v(1),
        ),
        4 => (
            vec![format!("Si {}, entonces {}.", p.0, q.0), format!("{}.", cap(q.0))],
            p.0.to_string(),
            "p -> q, quad q quad tack.r quad p",
            vec![imp(v(0), v(1)), v(1)],
            v(0),
        ),
        _ => (
            vec![format!("Si {}, entonces {}.", p.0, q.0), format!("{}.", cap(p.1))],
            q.1.to_string(),
            "p -> q, quad not p quad tack.r quad not q",
            vec![imp(v(0), v(1)), not(v(0))],
            not(v(1)),
        ),
    };
    let n = if kind == 2 { 3 } else { 2 };
    let counter = rows(n).into_iter().find(|row| premise_f.iter().all(|f| f.eval(row)) && !concl_f.eval(row));
    let valid = counter.is_none();
    debug_assert_eq!(valid, kind < 4);

    let mut others: Vec<usize> = (0..6).filter(|i| *i != kind).collect();
    rng.shuffle(&mut others);
    let mut opts: Vec<usize> = others[..3].to_vec();
    opts.push(kind);
    rng.shuffle(&mut opts);
    let correct = opts.iter().position(|i| *i == kind).unwrap_or(0);
    let options: Vec<&str> = opts.iter().map(|i| RULES[*i]).collect();

    let defs = format!(
        "$p$: {}\\\n$q$: {}{}",
        p.0,
        q.0,
        if n == 3 { format!("\\\n$r$: {}", r.0) } else { String::new() }
    );
    let verdict = match counter {
        None => format!(
            "Es *válido*: en toda fila donde las premisas son V, la conclusión también lo es. Regla: *{}*.",
            RULES[kind]
        ),
        Some(row) => {
            let a: Vec<String> = row.iter().enumerate().map(|(i, x)| format!("{} = {}", NAMES[i], vf(*x))).collect();
            format!(
                "*No es válido*: con ${}$ las premisas son V y la conclusión F. Es la {}.",
                a.join(", "),
                RULES[kind].to_lowercase()
            )
        }
    };
    let text = format!(
        "{}\\\nPor tanto, {}.\n\n¿Qué regla de inferencia se aplica (o qué falacia se comete)?",
        premises.join("\\\n"),
        conclusion
    );
    Exercise::choice(text, &options, correct).math(formal).solution(format!("{defs}\n\n$ {formal} $\n\n{verdict}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_as_typst_math() {
        let f = imp(and(v(0), not(v(1))), or(v(1), v(2)));
        assert_eq!(f.to_string(), "(p and not q) -> (q or r)");
        assert_eq!(not(and(v(0), v(1))).to_string(), "not (p and q)");
    }

    #[test]
    fn classifies_known_formulas() {
        assert_eq!(classify(&or(v(0), not(v(0)))), Class::Tautology);
        assert_eq!(classify(&and(v(0), not(v(0)))), Class::Contradiction);
        assert_eq!(classify(&imp(v(0), v(1))), Class::Contingency);
        let f = imp(and(and(or(v(0), v(1)), imp(v(0), v(2))), imp(v(1), v(2))), v(2));
        assert_eq!(classify(&f), Class::Tautology);
    }

    #[test]
    fn laws_marked_correctly() {
        for law in LAWS {
            let (a, b) = ((law.a)(), (law.b)());
            let same = rows(3).iter().all(|r| a.eval(r) == b.eval(r));
            assert_eq!(same, law.holds, "{}", law.name);
        }
    }

    #[test]
    fn random_formulas_are_not_silly() {
        assert!(silly(&iff(v(0), not(v(0)))));
        assert!(!silly(&iff(v(0), not(v(1)))));
        assert!(silly(&and(not(not(v(0))), v(1))));
    }

    #[test]
    fn all_three_classes_appear() {
        let mut seen = [false; 3];
        for seed in 0..200 {
            if let crate::exercise::Answer::Choice(c) = gen_classify(&mut Rng::new(seed)).answer {
                seen[c] = true;
            }
        }
        assert_eq!(seen, [true; 3]);
    }
}
