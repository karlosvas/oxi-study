use crate::exercise::{Exercise, int_distractors};
use crate::frac::gcd;
use crate::rng::Rng;

fn affine(k: i64, m: i64) -> String {
    let lead = if k == 1 { "a_(n-1)".to_string() } else { format!("{k} a_(n-1)") };
    match m {
        0 => lead,
        m if m > 0 => format!("{lead} + {m}"),
        m => format!("{lead} - {}", -m),
    }
}

pub fn gen_recurrence(rng: &mut Rng) -> Exercise {
    let kind = rng.below(4);
    let (def, terms): (String, Vec<i64>) = match kind {
        0 => {
            let (a0, k, m) = (rng.range(0, 3), rng.range(2, 3), rng.range(-2, 3));
            let n = rng.range(4, 6) as usize;
            let mut t = vec![a0];
            for _ in 0..n {
                t.push(k * t.last().unwrap() + m);
            }
            (format!("a_0 = {a0}, quad a_n = {} quad (n >= 1)", affine(k, m)), t)
        }
        1 => {
            let (a0, a1, c) = (rng.range(0, 3), rng.range(1, 4), rng.range(1, 2));
            let n = rng.range(5, 7) as usize;
            let mut t = vec![a0, a1];
            for i in 2..=n {
                t.push(t[i - 1] + c * t[i - 2]);
            }
            let rule = if c == 1 { "a_(n-1) + a_(n-2)".to_string() } else { format!("a_(n-1) + {c} a_(n-2)") };
            (format!("a_0 = {a0}, quad a_1 = {a1}, quad a_n = {rule} quad (n >= 2)"), t)
        }
        2 => {
            let a0 = rng.range(0, 4);
            let n = rng.range(5, 9) as usize;
            let mut t = vec![a0];
            for i in 1..=n as i64 {
                t.push(t.last().unwrap() + i);
            }
            (format!("a_0 = {a0}, quad a_n = a_(n-1) + n quad (n >= 1)"), t)
        }
        _ => {
            let a0 = rng.range(1, 2);
            let n = rng.range(4, 6) as usize;
            let mut t = vec![a0];
            for i in 1..=n as i64 {
                t.push(i * t.last().unwrap());
            }
            (format!("a_0 = {a0}, quad a_n = n dot a_(n-1) quad (n >= 1)"), t)
        }
    };
    let n = terms.len() - 1;
    let ans = terms[n];
    let steps: Vec<String> = terms.iter().enumerate().map(|(i, t)| format!("a_{i} = {t}")).collect();
    let near: Vec<i64> = [n.wrapping_sub(1), n.saturating_sub(2)].iter().filter_map(|i| terms.get(*i).copied()).collect();
    Exercise::value(format!("Calcula $a_{n}$ aplicando la definición recursiva."), ans)
        .math(def)
        .solution(format!("Se calculan los términos en orden:\n\n$ {} $", steps.join(", quad ")))
        .distractors(int_distractors(ans, rng, &near))
}

struct Sum {
    shown: fn(i64) -> String,
    value: fn(i64) -> i64,
    formula: &'static str,
    last: &'static str,
    min: i64,
    max: i64,
}

const SUMS: &[Sum] = &[
    Sum { shown: |n| format!("1 + 2 + 3 + dots.c + {n}"), value: |n| n * (n + 1) / 2, formula: "(n(n+1))/2", last: "n", min: 12, max: 60 },
    Sum { shown: |n| format!("1 + 3 + 5 + dots.c + {}", 2 * n - 1), value: |n| n * n, formula: "n^2", last: "2n - 1", min: 8, max: 40 },
    Sum { shown: |n| format!("1 + 2 + 4 + dots.c + 2^({n})"), value: |n| (1 << (n + 1)) - 1, formula: "2^(n+1) - 1", last: "2^n", min: 5, max: 12 },
    Sum { shown: |n| format!("3 + 7 + 11 + dots.c + {}", 4 * n - 1), value: |n| n * (2 * n + 1), formula: "n(2n + 1)", last: "4n - 1", min: 6, max: 30 },
    Sum { shown: |n| format!("1^2 + 2^2 + 3^2 + dots.c + {n}^2"), value: |n| n * (n + 1) * (2 * n + 1) / 6, formula: "(n(n+1)(2n+1))/6", last: "n^2", min: 5, max: 15 },
    Sum { shown: |n| format!("1 dot 2 + 2 dot 3 + dots.c + {n} dot {}", n + 1), value: |n| n * (n + 1) * (n + 2) / 3, formula: "(n(n+1)(n+2))/3", last: "n(n+1)", min: 4, max: 15 },
    Sum { shown: |n| format!("1 + 3 + 9 + dots.c + 3^({n})"), value: |n| (3i64.pow(n as u32 + 1) - 1) / 2, formula: "(3^(n+1) - 1)/2", last: "3^n", min: 4, max: 8 },
];

pub fn gen_sum(rng: &mut Rng) -> Exercise {
    let s = rng.pick(SUMS);
    let n = rng.range(s.min, s.max);
    let ans = (s.value)(n);
    Exercise::value("Calcula la suma usando su fórmula cerrada (la que se demuestra por inducción).", ans)
        .math((s.shown)(n))
        .solution(format!(
            "El último término es ${}$, así que $n = {n}$.\n\n$ S(n) = {} quad => quad S({n}) = {ans} $",
            s.last, s.formula
        ))
        .distractors(int_distractors(ans, rng, &[(s.value)(n - 1), (s.value)(n + 1)]))
}

struct Step {
    p: &'static str,
    hyp: &'static str,
    goal: &'static str,
    wrong: [&'static str; 3],
    why: &'static str,
}

const STEPS: &[Step] = &[
    Step {
        p: "1 + 2 + dots.c + n = (n(n+1))/2",
        hyp: "1 + 2 + dots.c + k = (k(k+1))/2",
        goal: "1 + 2 + dots.c + k + (k+1) = ((k+1)(k+2))/2",
        wrong: [
            "1 + 2 + dots.c + (k+1) = (k(k+1))/2 + 1",
            "k + 1 = ((k+1)(k+2))/2",
            "1 + 2 + dots.c + k + (k+1) = (k(k+1))/2",
        ],
        why: "Sumando $(k+1)$ a la hipótesis: $ (k(k+1))/2 + (k+1) = ((k+1)(k+2))/2 $",
    },
    Step {
        p: "1 + 3 + dots.c + (2n-1) = n^2",
        hyp: "1 + 3 + dots.c + (2k-1) = k^2",
        goal: "1 + 3 + dots.c + (2k-1) + (2k+1) = (k+1)^2",
        wrong: [
            "1 + 3 + dots.c + (2k-1) + 2k = (k+1)^2",
            "1 + 3 + dots.c + (2k+1) = k^2 + 1",
            "2k + 1 = (k+1)^2",
        ],
        why: "El término siguiente es $2(k+1) - 1 = 2k + 1$ y $k^2 + 2k + 1 = (k+1)^2$.",
    },
    Step {
        p: "1 + 2 + 4 + dots.c + 2^n = 2^(n+1) - 1",
        hyp: "1 + 2 + dots.c + 2^k = 2^(k+1) - 1",
        goal: "1 + 2 + dots.c + 2^k + 2^(k+1) = 2^(k+2) - 1",
        wrong: [
            "1 + 2 + dots.c + 2^k + 2^(k+1) = 2^(k+1) - 1",
            "1 + 2 + dots.c + 2^k + 2(k+1) = 2^(k+2) - 1",
            "2^(k+1) = 2^(k+2) - 1",
        ],
        why: "$(2^(k+1) - 1) + 2^(k+1) = 2 dot 2^(k+1) - 1 = 2^(k+2) - 1$.",
    },
    Step {
        p: "3 + 7 + dots.c + (4n-1) = n(2n+1)",
        hyp: "3 + 7 + dots.c + (4k-1) = k(2k+1)",
        goal: "3 + 7 + dots.c + (4k-1) + (4k+3) = (k+1)(2k+3)",
        wrong: [
            "3 + 7 + dots.c + (4k-1) + 4k = (k+1)(2k+3)",
            "3 + 7 + dots.c + (4k+3) = k(2k+1) + 1",
            "3 + 7 + dots.c + (4k-1) + (4k+3) = k(2k+1)",
        ],
        why: "El término siguiente es $4(k+1) - 1 = 4k + 3$ y $k(2k+1) + 4k + 3 = 2k^2 + 5k + 3 = (k+1)(2k+3)$.",
    },
    Step {
        p: "7^n - 1 \"es divisible por\" 6",
        hyp: "7^k - 1 = 6m",
        goal: "7^(k+1) - 1 \"es múltiplo de\" 6",
        wrong: ["7^k - 1 \"es múltiplo de\" 6", "7^k + 1 \"es múltiplo de\" 6", "7(k+1) - 1 \"es múltiplo de\" 6"],
        why: "$7^(k+1) - 1 = 7(7^k - 1) + 6 = 7 dot 6m + 6 = 6(7m + 1)$.",
    },
    Step {
        p: "n^3 - n \"es divisible por\" 3",
        hyp: "k^3 - k = 3m",
        goal: "(k+1)^3 - (k+1) \"es múltiplo de\" 3",
        wrong: ["k^3 - k \"es múltiplo de\" 3", "(k+1)^3 - k \"es múltiplo de\" 3", "k^3 - k + 1 \"es múltiplo de\" 3"],
        why: "$(k+1)^3 - (k+1) = (k^3 - k) + 3k^2 + 3k = 3(m + k^2 + k)$.",
    },
];

pub fn gen_step(rng: &mut Rng) -> Exercise {
    let s = rng.pick(STEPS);
    let mut opts: Vec<String> = s.wrong.iter().map(|w| format!("${w}$")).collect();
    let goal = format!("${}$", s.goal);
    opts.push(goal.clone());
    rng.shuffle(&mut opts);
    let idx = opts.iter().position(|o| *o == goal).unwrap_or(0);
    Exercise::choice_owned(
        "Demostración por inducción de $P(n)$ para $n >= 1$. En el paso inductivo suponemos $P(k)$ cierta. ¿Qué hay que demostrar?",
        opts,
        idx,
    )
    .math(format!("P(n): {}", s.p))
    .solution(format!(
        "Hipótesis de inducción, $P(k)$:\n$ {} $\nHay que probar $P(k+1)$:\n$ {} $\n{}",
        s.hyp, s.goal, s.why
    ))
}

struct Div {
    shown: String,
    value: Box<dyn Fn(i64) -> i64>,
    why: String,
}

pub fn gen_divisible(rng: &mut Rng) -> Exercise {
    let d = match rng.below(5) {
        0 | 1 => {
            let a = rng.range(3, 12);
            Div {
                shown: format!("{a}^n - 1"),
                value: Box::new(move |n| a.pow(n as u32) - 1),
                why: format!(
                    "Paso inductivo: $ {a}^(k+1) - 1 = {a}({a}^k - 1) + {} $ Si ${}$ divide a ${a}^k - 1$, divide a todo.",
                    a - 1,
                    a - 1
                ),
            }
        }
        2 => Div {
            shown: "n^3 - n".into(),
            value: Box::new(|n| n * n * n - n),
            why: "$n^3 - n = (n-1) n (n+1)$: producto de tres consecutivos, siempre hay un par y un múltiplo de 3.".into(),
        },
        3 => Div {
            shown: "n^2 + n".into(),
            value: Box::new(|n| n * n + n),
            why: "$n^2 + n = n(n+1)$: producto de dos consecutivos, uno de ellos es par.".into(),
        },
        _ => Div {
            shown: "n^5 - n".into(),
            value: Box::new(|n| n.pow(5) - n),
            why: "$n^5 - n = (n-1) n (n+1)(n^2+1)$: divisible por 2 y por 3, y por 5 (pequeño teorema de Fermat).".into(),
        },
    };
    let vals: Vec<i64> = (1..=6).map(|n| (d.value)(n)).collect();
    let g = vals.iter().fold(0, |g, x| gcd(g, *x));
    let list: Vec<String> = vals.iter().take(4).enumerate().map(|(i, x)| format!("n = {}: {x}", i + 1)).collect();
    Exercise::value(format!("¿Cuál es el mayor entero $d$ que divide a ${}$ para todo $n >= 1$?", d.shown), g)
        .math(format!("d divides {}", d.shown).replace("divides", "|"))
        .solution(format!(
            "Primeros valores:\n$ {} $\nSu máximo común divisor es *{g}*.\n\n{}",
            list.join(", quad "),
            d.why
        ))
        .distractors(int_distractors(g, rng, &[g / 2, g * 2, g + 1].map(|x| x.max(1))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_match_brute_force() {
        let brute: [fn(i64) -> i64; 7] = [
            |n| (1..=n).sum(),
            |n| (1..=n).map(|i| 2 * i - 1).sum(),
            |n| (0..=n).map(|i| 1 << i).sum(),
            |n| (1..=n).map(|i| 4 * i - 1).sum(),
            |n| (1..=n).map(|i| i * i).sum(),
            |n| (1..=n).map(|i| i * (i + 1)).sum(),
            |n| (0..=n).map(|i| 3i64.pow(i as u32)).sum(),
        ];
        for (s, b) in SUMS.iter().zip(brute) {
            for n in s.min..=s.max {
                assert_eq!((s.value)(n), b(n), "{}", (s.shown)(n));
            }
        }
    }

    #[test]
    fn divisibility_answers() {
        assert_eq!((1..=6).map(|n: i64| 7i64.pow(n as u32) - 1).fold(0, gcd), 6);
        assert_eq!((1..=6).map(|n: i64| n.pow(5) - n).fold(0, gcd), 30);
    }
}
