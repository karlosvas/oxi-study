use crate::exercise::{Exercise, frac_distractors};
use crate::frac::Frac;
use crate::rng::Rng;

#[derive(Clone, Copy, Debug)]
struct Line {
    a: i64,
    b: i64,
    r: i64,
}

fn meet(p: Line, q: Line) -> Option<(Frac, Frac)> {
    let d = p.a * q.b - p.b * q.a;
    if d == 0 {
        return None;
    }
    Some((Frac::new(p.r * q.b - p.b * q.r, d), Frac::new(p.a * q.r - p.r * q.a, d)))
}

fn lhs(l: Line, x: Frac, y: Frac) -> Frac {
    Frac::int(l.a) * x + Frac::int(l.b) * y
}

fn term(c: i64, v: &str) -> String {
    if c == 1 { v.to_string() } else { format!("{c} {v}") }
}

fn constraint(l: Line, ge: bool) -> String {
    let left = match (l.a, l.b) {
        (0, b) => term(b, "y"),
        (a, 0) => term(a, "x"),
        (a, b) => format!("{} + {}", term(a, "x"), term(b, "y")),
    };
    format!("{left} &{} {}", if ge { ">=" } else { "<=" }, l.r)
}

fn vertices(cons: &[Line], ge: bool) -> Vec<(Frac, Frac)> {
    let mut lines = cons.to_vec();
    lines.push(Line { a: 1, b: 0, r: 0 });
    lines.push(Line { a: 0, b: 1, r: 0 });
    let mut out: Vec<(Frac, Frac)> = Vec::new();
    for i in 0..lines.len() {
        for j in i + 1..lines.len() {
            let Some((x, y)) = meet(lines[i], lines[j]) else { continue };
            if x < Frac::ZERO || y < Frac::ZERO {
                continue;
            }
            let ok = cons.iter().all(|l| {
                let v = lhs(*l, x, y);
                if ge { v >= Frac::int(l.r) } else { v <= Frac::int(l.r) }
            });
            if ok && !out.contains(&(x, y)) {
                out.push((x, y));
            }
        }
    }
    out.sort();
    out
}

struct Problem {
    c: (i64, i64),
    cons: Vec<Line>,
    verts: Vec<(Frac, Frac)>,
    best: usize,
    z: Vec<Frac>,
}

fn build(rng: &mut Rng, ge: bool) -> Problem {
    loop {
        let (px, py) = (rng.range(1, 6), rng.range(1, 6));
        let n = rng.range(2, 3) as usize;
        let mut cons = Vec::new();
        for _ in 0..n {
            let (a, b) = (rng.range(1, 4), rng.range(1, 4));
            let r = if cons.len() < 2 { a * px + b * py } else { a * px + b * py + rng.range(1, 6) * if ge { -1 } else { 1 } };
            cons.push(Line { a, b, r });
        }
        let c = (rng.range(1, 6), rng.range(1, 6));
        let verts = vertices(&cons, ge);
        if verts.len() < 3 {
            continue;
        }
        let z: Vec<Frac> = verts.iter().map(|(x, y)| Frac::int(c.0) * *x + Frac::int(c.1) * *y).collect();
        let target = if ge { *z.iter().min().unwrap_or(&Frac::ZERO) } else { *z.iter().max().unwrap_or(&Frac::ZERO) };
        if z.iter().filter(|v| **v == target).count() != 1 || !target.is_int() {
            continue;
        }
        let best = z.iter().position(|v| *v == target).unwrap_or(0);
        if verts[best].0.is_zero() && verts[best].1.is_zero() {
            continue;
        }
        return Problem { c, cons, verts, best, z };
    }
}

fn statement(p: &Problem, ge: bool) -> String {
    let mut lines: Vec<String> = p.cons.iter().map(|l| constraint(*l, ge)).collect();
    lines.push("x, y &>= 0".into());
    format!(
        "\"{}\" z = {} + {} \\ \"sujeto a\" cases({})",
        if ge { "Minimizar" } else { "Maximizar" },
        term(p.c.0, "x"),
        term(p.c.1, "y"),
        lines.join(", ")
    )
}

fn gen_graphical(rng: &mut Rng, ge: bool) -> Exercise {
    let p = build(rng, ge);
    let rows: Vec<String> = p
        .verts
        .iter()
        .zip(&p.z)
        .enumerate()
        .map(|(i, ((x, y), z))| {
            let mark = if i == p.best { "[*óptimo*]" } else { "[]" };
            format!("[$({}, {})$], [${}$], {mark}", x.typst(), y.typst(), z.typst())
        })
        .collect();
    let ans = p.z[p.best];
    let others: Vec<Frac> = p.z.iter().filter(|v| **v != ans).copied().collect();
    let what = if ge { "mínimo" } else { "máximo" };
    Exercise::value(format!("Resuelve por el método gráfico. ¿Cuál es el valor {what} de $z$?"), ans)
        .math(statement(&p, ge))
        .solution(format!(
            "Vértices de la región factible (cortes entre rectas que cumplen todas las restricciones) y valor de $z$ en cada uno:\n\n#table(columns: 3, table.header([Vértice], [$z$], []), {})\n\nEl {what} se alcanza en un vértice: $z = {}$.",
            rows.join(", "),
            ans.typst()
        ))
        .distractors(frac_distractors(ans, &others))
}

pub fn gen_max(rng: &mut Rng) -> Exercise {
    gen_graphical(rng, false)
}

pub fn gen_min(rng: &mut Rng) -> Exercise {
    gen_graphical(rng, true)
}

pub fn gen_simplex(rng: &mut Rng) -> Exercise {
    let (c, cons, enter, leave, ratios) = loop {
        let c = (rng.range(1, 8), rng.range(1, 8));
        if c.0 == c.1 {
            continue;
        }
        let m = rng.range(2, 3) as usize;
        let cons: Vec<Line> = (0..m).map(|_| Line { a: rng.range(0, 5), b: rng.range(0, 5), r: rng.range(4, 30) }).collect();
        let enter = if c.0 > c.1 { 0 } else { 1 };
        let coef = |l: &Line| if enter == 0 { l.a } else { l.b };
        let ratios: Vec<Option<Frac>> = cons.iter().map(|l| (coef(l) > 0).then(|| Frac::new(l.r, coef(l)))).collect();
        let valid: Vec<Frac> = ratios.iter().flatten().copied().collect();
        if valid.len() < 2 {
            continue;
        }
        let min = *valid.iter().min().unwrap_or(&Frac::ZERO);
        if valid.iter().filter(|r| **r == min).count() != 1 {
            continue;
        }
        let leave = ratios.iter().position(|r| *r == Some(min)).unwrap_or(0);
        break (c, cons, enter, leave, ratios);
    };
    let var = ["x", "y"];
    let m = cons.len();
    let slack: Vec<String> = (1..=m).map(|i| format!("s_{i}")).collect();
    let mut header: Vec<String> = vec!["[base]".into(), "[$x$]".into(), "[$y$]".into()];
    header.extend(slack.iter().map(|s| format!("[${s}$]")));
    header.push("[$b$]".into());
    let mut body: Vec<String> = Vec::new();
    for (i, l) in cons.iter().enumerate() {
        body.push(format!("[${}$]", slack[i]));
        body.push(format!("[${}$]", l.a));
        body.push(format!("[${}$]", l.b));
        for j in 0..m {
            body.push(format!("[${}$]", u8::from(i == j)));
        }
        body.push(format!("[${}$]", l.r));
    }
    body.push("[$z$]".into());
    body.push(format!("[$-{}$]", c.0));
    body.push(format!("[$-{}$]", c.1));
    for _ in 0..m {
        body.push("[$0$]".into());
    }
    body.push("[$0$]".into());
    let table = format!("#table(columns: {}, table.header({}), {})", m + 4, header.join(", "), body.join(", "));

    let mut combos: Vec<(usize, usize)> = (0..2).flat_map(|e| (0..m).map(move |s| (e, s))).collect();
    combos.retain(|x| *x != (enter, leave));
    rng.shuffle(&mut combos);
    combos.truncate(3);
    combos.push((enter, leave));
    rng.shuffle(&mut combos);
    let options: Vec<String> = combos.iter().map(|(e, s)| format!("Entra ${}$, sale ${}$", var[*e], slack[*s])).collect();
    let idx = combos.iter().position(|x| *x == (enter, leave)).unwrap_or(0);

    let ratio_lines: Vec<String> = ratios
        .iter()
        .enumerate()
        .map(|(i, r)| match r {
            Some(v) => format!("{}: & {}/{} = {}", slack[i], cons[i].r, if enter == 0 { cons[i].a } else { cons[i].b }, v.typst()),
            None => format!("{}: & \"coeficiente\" <= 0, \"no cuenta\"", slack[i]),
        })
        .collect();
    let mut lines: Vec<String> = cons.iter().map(|l| constraint(*l, false)).collect();
    lines.push("x, y &>= 0".into());
    Exercise::choice_owned("Primera iteración del Simplex: ¿qué variable entra en la base y cuál sale?", options, idx)
        .math(format!("\"Maximizar\" z = {} + {} \\ \"sujeto a\" cases({})", term(c.0, "x"), term(c.1, "y"), lines.join(", ")))
        .solution(format!(
            "Tabla inicial con holguras:\n\n{table}\n\nEntra la variable de coeficiente más negativo en la fila $z$: *${}$* (${}$).\n\nSale la de menor cociente $b slash$ coeficiente positivo:\n$ {} $\nSale *${}$*.",
            var[enter],
            -(if enter == 0 { c.0 } else { c.1 }),
            ratio_lines.join(" \\ "),
            slack[leave]
        ))
}

/// Writing the dual of a maximization problem in canonical form.
pub fn gen_dual(rng: &mut Rng) -> Exercise {
    let (c, a, b) = loop {
        let mut v = |lo, hi| [rng.range(lo, hi), rng.range(lo, hi)];
        let (c, a, b) = (v(2, 9), [v(1, 6), v(1, 6)], v(10, 40));
        if a[0][1] != a[1][0] && c[0] != c[1] && b[0] != b[1] {
            break (c, a, b);
        }
    };
    let term = |k: i64, x: &str| if k == 1 { x.to_string() } else { format!("{k} {x}") };
    let line = |k: [i64; 2], x: &str| format!("{} + {}", term(k[0], &format!("{x}_1")), term(k[1], &format!("{x}_2")));
    let t = [[a[0][0], a[1][0]], [a[0][1], a[1][1]]];
    let dual = |goal: &str, obj: [i64; 2], m: [[i64; 2]; 2], sign: &str, rhs: [i64; 2]| {
        format!("${goal} {}$ con ${} {sign} {}$ y ${} {sign} {}$", line(obj, "y"), line(m[0], "y"), rhs[0], line(m[1], "y"), rhs[1])
    };
    let right = dual("min", b, t, ">=", c);
    let mut opts = vec![right.clone(), dual("min", b, a, ">=", c), dual("max", b, t, "<=", c), dual("min", c, t, ">=", b)];
    rng.shuffle(&mut opts);
    let at = opts.iter().position(|o| *o == right).unwrap_or(0);
    Exercise::choice_owned("¿Cuál es el problema dual? (Todas las variables son $>= 0$.)", opts, at)
        .math(format!("max {} quad \"con\" quad cases({} <= {}, {} <= {})", line(c, "x"), line(a[0], "x"), b[0], line(a[1], "x"), b[1]))
        .solution(format!(
            "Se le da la vuelta a todo:\n- $max$ pasa a $min$ y $<=$ pasa a $>=$.\n- Los términos independientes (${}, {}$) pasan a la función objetivo.\n- Los coeficientes del objetivo (${}, {}$) pasan a la derecha.\n- La matriz se *traspone*: cada *columna* es ahora una fila.\n\n{right}.",
            b[0], b[1], c[0], c[1]
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertices_of_known_problem() {
        let cons = [Line { a: 1, b: 1, r: 4 }, Line { a: 1, b: 3, r: 6 }];
        let v = vertices(&cons, false);
        assert!(v.contains(&(Frac::int(3), Frac::int(1))));
        assert!(v.contains(&(Frac::int(4), Frac::ZERO)));
        assert!(v.contains(&(Frac::ZERO, Frac::int(2))));
        assert_eq!(v.len(), 4);
    }
}
