use crate::exercise::{Answer, Exercise, Grid, int_distractors, mat_body};
use crate::frac::Frac;
use crate::rng::Rng;

use super::matrix::{Mat, det, random_ints, to_frac};

const VARS: [&str; 3] = ["x", "y", "z"];

pub fn equation(coefs: &[Frac], rhs: Frac) -> String {
    let mut s = String::new();
    for (i, c) in coefs.iter().enumerate() {
        if c.is_zero() {
            continue;
        }
        let mag = c.abs();
        let num = if mag == Frac::ONE { String::new() } else { mag.typst() };
        if s.is_empty() {
            if *c < Frac::ZERO {
                s.push('-');
            }
        } else {
            s.push_str(if *c < Frac::ZERO { " - " } else { " + " });
        }
        s.push_str(&format!("{num} {}", VARS[i]));
    }
    if s.is_empty() {
        s.push('0');
    }
    format!("{s} &= {}", rhs.typst())
}

fn aug_tx(m: &Mat) -> String {
    let n = m[0].len() - 1;
    let rows: Vec<Vec<String>> = m.iter().map(|r| r.iter().map(|v| v.typst()).collect()).collect();
    format!("mat({}; augment: #{n})", mat_body(&rows))
}

fn row(i: usize) -> String {
    format!("F_{}", i + 1)
}

pub fn eliminate(mut m: Mat, log: &mut Vec<String>) -> (Mat, usize) {
    let rows = m.len();
    let cols = m[0].len() - 1;
    let mut r = 0;
    for c in 0..cols {
        if r == rows {
            break;
        }
        let Some(p) = (r..rows).find(|i| !m[*i][c].is_zero()) else { continue };
        if p != r {
            m.swap(p, r);
            log.push(format!("$ {} <-> {} quad {} $", row(r), row(p), aug_tx(&m)));
        }
        let mut ops = Vec::new();
        for i in r + 1..rows {
            if m[i][c].is_zero() {
                continue;
            }
            let f = m[i][c] / m[r][c];
            let pivot = m[r].clone();
            for (x, p) in m[i][c..].iter_mut().zip(&pivot[c..]) {
                *x = *x - f * *p;
            }
            let fs = if f.abs() == Frac::ONE { String::new() } else { format!("{} ", f.abs().typst()) };
            ops.push(format!("{} <- {} {} {fs}{}", row(i), row(i), if f < Frac::ZERO { "+" } else { "-" }, row(r)));
        }
        if !ops.is_empty() {
            log.push(format!("$ {} quad arrow.r.long quad {} $", ops.join(", quad "), aug_tx(&m)));
        }
        r += 1;
    }
    (m, r)
}

fn rank(m: &Mat, cols: usize) -> usize {
    m.iter().filter(|row| row[..cols].iter().any(|v| !v.is_zero())).count()
}

fn system(aug: &Mat) -> String {
    format!("cases({})", aug.iter().map(|r| equation(&r[..3], r[3])).collect::<Vec<_>>().join(", "))
}

pub fn gen_solve(rng: &mut Rng) -> Exercise {
    let (a, x) = loop {
        let a = random_ints(rng, 3, 3, -3, 3);
        let d = det(&to_frac(&a));
        if !d.is_zero() && a[0][0] != 0 && a.iter().flatten().filter(|v| **v == 0).count() <= 3 {
            break (a, [rng.range(-4, 4), rng.range(-4, 4), rng.range(-4, 4)]);
        }
    };
    let b: Vec<i64> = a.iter().map(|r| r.iter().zip(x).map(|(c, v)| c * v).sum()).collect();
    let aug: Mat = a.iter().zip(&b).map(|(r, bi)| r.iter().chain(std::iter::once(bi)).map(|v| Frac::int(*v)).collect()).collect();
    let mut log = vec![format!("Matriz ampliada:\n$ {} $", aug_tx(&aug))];
    let (u, _) = eliminate(aug.clone(), &mut log);
    let mut sol = [Frac::ZERO; 3];
    let mut back = Vec::new();
    for i in (0..3).rev() {
        let s = (i + 1..3).fold(u[i][3], |acc, j| acc - u[i][j] * sol[j]);
        sol[i] = s / u[i][i];
        back.push(format!("{} = {}", VARS[i], sol[i].typst()));
    }
    let ans: Vec<Frac> = x.iter().map(|v| Frac::int(*v)).collect();
    debug_assert_eq!(sol.to_vec(), ans);
    let mut d = Vec::new();
    for k in 0..3 {
        let mut w = x;
        w[k] += if rng.chance(0.5) { 1 } else { -1 };
        d.push(format!("$x = {}, quad y = {}, quad z = {}$", w[0], w[1], w[2]));
    }
    d.push(format!("$x = {}, quad y = {}, quad z = {}$", x[2], x[1], x[0]));
    Exercise::new("Resuelve el sistema por eliminación gaussiana.", Answer::Values(ans))
        .math(system(&aug))
        .labels(&VARS)
        .cols(3)
        .solution(format!("{}\n\nSustitución hacia atrás:\n$ {} $", log.join("\n"), back.join(", quad ")))
        .distractors(d)
}

const CLASSES: [&str; 3] = ["Compatible determinado", "Compatible indeterminado", "Incompatible"];

pub fn gen_classify(rng: &mut Rng) -> Exercise {
    let kind = rng.below(3);
    let aug: Mat = loop {
        let mut a = random_ints(rng, 3, 4, -3, 3);
        if kind > 0 {
            let (s, t) = (rng.range(-2, 2), rng.nonzero(-2, 2));
            a[2] = (0..4).map(|j| s * a[0][j] + t * a[1][j]).collect();
            if kind == 2 {
                a[2][3] += rng.nonzero(-3, 3);
            }
            let p = rng.below(3);
            a.swap(2, p);
        }
        let m = to_frac(&a);
        let mut log = Vec::new();
        let (u, _) = eliminate(m.clone(), &mut log);
        let ra = rank(&u, 3);
        let rb = rank(&u, 4);
        let class = if ra < rb { 2 } else if ra == 3 { 0 } else { 1 };
        let tidy = a.iter().all(|r| r[..3].iter().any(|v| *v != 0)) && ra >= 2;
        if class == kind && tidy {
            break m;
        }
    };
    let mut log = vec![format!("Matriz ampliada:\n$ {} $", aug_tx(&aug))];
    let (u, _) = eliminate(aug.clone(), &mut log);
    let (ra, rb) = (rank(&u, 3), rank(&u, 4));
    let verdict = match kind {
        0 => "$\"rg\"(A) = \"rg\"(A|b) = 3 = $ número de incógnitas: *compatible determinado* (solución única).".to_string(),
        1 => format!("$\"rg\"(A) = \"rg\"(A|b) = {ra} < 3$: *compatible indeterminado* (infinitas soluciones)."),
        _ => format!("$\"rg\"(A) = {ra} != \"rg\"(A|b) = {rb}$: *incompatible*, aparece una fila $0 = c$ con $c != 0$."),
    };
    Exercise::choice("Clasifica el sistema (teorema de Rouché-Frobenius).", &CLASSES, kind)
        .math(system(&aug))
        .solution(format!("{}\n\n{verdict}", log.join("\n")))
}

pub fn gen_pivot(rng: &mut Rng) -> Exercise {
    let (a, best, ratios, scales) = loop {
        let a = random_ints(rng, 3, 3, -9, 9);
        let scales: Vec<i64> = a.iter().map(|r| r.iter().map(|v| v.abs()).max().unwrap_or(0)).collect();
        if scales.contains(&0) || a.iter().any(|r| r[0] == 0) {
            continue;
        }
        let ratios: Vec<Frac> = a.iter().zip(&scales).map(|(r, s)| Frac::new(r[0].abs(), *s)).collect();
        let max = *ratios.iter().max().unwrap_or(&Frac::ZERO);
        if ratios.iter().filter(|r| **r == max).count() != 1 {
            continue;
        }
        let best = ratios.iter().position(|r| *r == max).unwrap_or(0);
        let naive = a.iter().enumerate().max_by_key(|(_, r)| r[0].abs()).map(|(i, _)| i).unwrap_or(0);
        if naive == best && rng.chance(0.7) {
            continue;
        }
        break (a, best, ratios, scales);
    };
    let lines: Vec<String> = (0..3)
        .map(|i| format!("{}: & s_{} = {}, quad (|a_({}1)|)/s_{} = {}/{} = {}", row(i), i + 1, scales[i], i + 1, i + 1, a[i][0].abs(), scales[i], ratios[i].typst()))
        .collect();
    let ans = best as i64 + 1;
    Exercise::value("Pivotaje parcial escalado: ¿qué fila (1, 2 o 3) se elige como pivote para eliminar la primera columna?", ans)
        .grid(Grid::of_ints("A", &a))
        .solution(format!(
            "Para cada fila, $s_i = max_j |a_(i j)|$. Se elige la fila con mayor $(|a_(i 1)|)/s_i$:\n$ {} $\nPivote: *fila {ans}*.",
            lines.join(" \\ ")
        ))
        .distractors(int_distractors(ans, rng, &[1, 2, 3]).into_iter().filter(|s| ["$1$", "$2$", "$3$"].contains(&s.as_str())).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_equations() {
        let c = [Frac::int(1), Frac::int(-2), Frac::ZERO];
        assert_eq!(equation(&c, Frac::int(3)), " x - 2 y &= 3");
    }
}
