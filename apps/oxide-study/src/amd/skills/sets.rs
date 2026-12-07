use crate::exercise::{Exercise, frac_distractors, int_distractors};
use crate::frac::Frac;
use crate::rng::Rng;

pub fn set_tx<T: ToString>(s: &[T]) -> String {
    if s.is_empty() {
        return "emptyset".into();
    }
    format!("{{{}}}", s.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "))
}

fn subset(rng: &mut Rng, lo: usize, hi: usize) -> Vec<i64> {
    let n = rng.range(lo as i64, hi as i64) as usize;
    let mut all: Vec<i64> = (1..=9).collect();
    rng.shuffle(&mut all);
    let mut s = all[..n].to_vec();
    s.sort();
    s
}

pub fn gen_card(rng: &mut Rng) -> Exercise {
    let (a, b, c) = (subset(rng, 3, 6), subset(rng, 3, 6), subset(rng, 3, 5));
    let u: Vec<i64> = (1..=9).collect();
    let has = |s: &[i64], x: &i64| s.contains(x);
    let filter = |f: &dyn Fn(&i64) -> bool| -> Vec<i64> { u.iter().filter(|x| f(x)).copied().collect() };
    let kind = rng.below(9);
    let (expr, result, size): (&str, Option<Vec<i64>>, i64) = match kind {
        0 => ("A union B", Some(filter(&|x| has(&a, x) || has(&b, x))), 0),
        1 => ("A inter B", Some(filter(&|x| has(&a, x) && has(&b, x))), 0),
        2 => ("A - B", Some(filter(&|x| has(&a, x) && !has(&b, x))), 0),
        3 => ("A triangle.stroked.small B", Some(filter(&|x| has(&a, x) != has(&b, x))), 0),
        4 => ("(A union B) - C", Some(filter(&|x| (has(&a, x) || has(&b, x)) && !has(&c, x))), 0),
        5 => ("A inter (B union C)", Some(filter(&|x| has(&a, x) && (has(&b, x) || has(&c, x)))), 0),
        6 => ("A^c inter B", Some(filter(&|x| !has(&a, x) && has(&b, x))), 0),
        7 => ("A times B", None, (a.len() * b.len()) as i64),
        _ => ("cal(P)(A)", None, 1 << a.len()),
    };
    let n = result.as_ref().map(|r| r.len() as i64).unwrap_or(size);
    let explain = match (&result, kind) {
        (Some(r), _) => format!("$ {expr} = {} quad => quad |{expr}| = {n} $", set_tx(r)),
        (None, 7) => format!("$ |A times B| = |A| dot |B| = {} dot {} = {n} $", a.len(), b.len()),
        _ => format!("$ |cal(P)(A)| = 2^(|A|) = 2^({}) = {n} $", a.len()),
    };
    let def = match kind {
        2 => "\n$A - B$: elementos de $A$ que no están en $B$.",
        3 => "\n$A triangle.stroked.small B$: elementos que están en uno solo de los dos.",
        6 => "\n$A^c$: elementos de $U$ que no están en $A$.",
        _ => "",
    };
    Exercise::value(format!("Con $U = {{1, dots, 9}}$, ¿cuántos elementos tiene ${expr}$?"), n)
        .math(format!("A = {} \\ B = {} \\ C = {}", set_tx(&a), set_tx(&b), set_tx(&c)))
        .solution(format!("{explain}{def}"))
        .distractors(int_distractors(n, rng, &[]))
}

const FN_TYPES: [&str; 4] = ["Inyectiva, no sobreyectiva", "Sobreyectiva, no inyectiva", "Biyectiva", "Ni inyectiva ni sobreyectiva"];

pub fn gen_function(rng: &mut Rng) -> Exercise {
    let kind = rng.below(4);
    let (na, nb) = match kind {
        0 => (rng.range(3, 4) as usize, 5),
        1 => (5, rng.range(3, 4) as usize),
        2 => {
            let n = rng.range(3, 5) as usize;
            (n, n)
        }
        _ => (4, 4),
    };
    let codomain: Vec<char> = "abcde"[..nb].chars().collect();
    let images: Vec<usize> = loop {
        let mut img: Vec<usize> = match kind {
            0 | 2 => {
                let mut v: Vec<usize> = (0..nb).collect();
                rng.shuffle(&mut v);
                v[..na].to_vec()
            }
            _ => (0..na).map(|_| rng.below(nb)).collect(),
        };
        if kind == 1 {
            let mut covered: Vec<usize> = (0..nb).collect();
            rng.shuffle(&mut covered);
            for (i, c) in covered.iter().enumerate() {
                img[i] = *c;
            }
        }
        let mut uniq = img.clone();
        uniq.sort();
        uniq.dedup();
        let class = match (uniq.len() == na, uniq.len() == nb) {
            (true, false) => 0,
            (false, true) => 1,
            (true, true) => 2,
            _ => 3,
        };
        if class == kind {
            break img;
        }
    };
    let pairs: Vec<String> = images.iter().enumerate().map(|(i, j)| format!("f({}) = {}", i + 1, codomain[*j])).collect();
    let a_set: Vec<i64> = (1..=na as i64).collect();
    let mut repeated = None;
    for i in 0..na {
        for j in i + 1..na {
            if images[i] == images[j] && repeated.is_none() {
                repeated = Some((i + 1, j + 1, codomain[images[i]]));
            }
        }
    }
    let missing: Vec<char> = (0..nb).filter(|j| !images.contains(j)).map(|j| codomain[j]).collect();
    let inj_line = match repeated {
        None => "*Inyectiva*: elementos distintos tienen imágenes distintas.".to_string(),
        Some((x, y, c)) => format!("*No es inyectiva*: $f({x}) = f({y}) = {c}$."),
    };
    let surj_line = if missing.is_empty() {
        "*Sobreyectiva*: todo elemento de $B$ es imagen de alguno de $A$.".to_string()
    } else {
        format!("*No es sobreyectiva*: ${}$ no es imagen de nadie.", missing.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", "))
    };
    Exercise::choice("Clasifica la función $f: A -> B$.", &FN_TYPES, kind)
        .math(format!("A = {}, quad B = {} \\ {}", set_tx(&a_set), set_tx(&codomain), pairs.join(", quad ")))
        .solution(format!("{inj_line}\n\n{surj_line}"))
}

fn lin(a: i64, b: i64) -> String {
    let lead = match a {
        1 => "x".to_string(),
        -1 => "-x".to_string(),
        a => format!("{a} x"),
    };
    match b {
        0 => lead,
        b if b > 0 => format!("{lead} + {b}"),
        b => format!("{lead} - {}", -b),
    }
}

pub fn gen_compose(rng: &mut Rng) -> Exercise {
    let (a, b) = (rng.nonzero(-4, 5), rng.range(-6, 6));
    let (c, d) = (rng.nonzero(-3, 4), rng.range(-5, 5));
    let quad = rng.chance(0.4);
    let g = |x: Frac| if quad { Frac::int(c) * x * x + Frac::int(d) } else { Frac::int(c) * x + Frac::int(d) };
    let f = |x: Frac| Frac::int(a) * x + Frac::int(b);
    let g_text = if quad {
        let lead = if c == 1 { "x^2".to_string() } else { format!("{c} x^2") };
        if d == 0 { lead } else { format!("{lead} {} {}", if d > 0 { "+" } else { "-" }, d.abs()) }
    } else {
        lin(c, d)
    };
    let k = Frac::int(rng.range(-3, 4));
    let defs = format!("f(x) = {}, quad g(x) = {g_text}", lin(a, b));
    let kt = k.typst();
    match rng.below(3) {
        0 => {
            let inner = g(k);
            let ans = f(inner);
            Exercise::value(format!("Calcula $(f compose g)({kt})$."), ans)
                .math(defs)
                .solution(format!(
                    "$(f compose g)(x) = f(g(x))$: primero $g$, luego $f$.\n$ g({kt}) = {} quad => quad f({}) = {} $",
                    inner.typst(),
                    inner.typst(),
                    ans.typst()
                ))
                .distractors(frac_distractors(ans, &[g(f(k))]))
        }
        1 => {
            let inner = f(k);
            let ans = g(inner);
            Exercise::value(format!("Calcula $(g compose f)({kt})$."), ans)
                .math(defs)
                .solution(format!(
                    "$(g compose f)(x) = g(f(x))$: primero $f$, luego $g$.\n$ f({kt}) = {} quad => quad g({}) = {} $",
                    inner.typst(),
                    inner.typst(),
                    ans.typst()
                ))
                .distractors(frac_distractors(ans, &[f(g(k))]))
        }
        _ => {
            let y = Frac::int(rng.range(-8, 8));
            let ans = (y - Frac::int(b)) / Frac::int(a);
            Exercise::value(format!("$f$ es biyectiva. Calcula $f^(-1)({})$. Usa fracciones si hace falta.", y.typst()), ans)
                .math(format!("f(x) = {}", lin(a, b)))
                .solution(format!(
                    "$f^(-1)(y)$ es el $x$ que cumple $f(x) = y$:\n$ {} = {} quad => quad x = ({} - ({b}))/({a}) = {} $",
                    lin(a, b),
                    y.typst(),
                    y.typst(),
                    ans.typst()
                ))
                .distractors(frac_distractors(ans, &[f(y), (y + Frac::int(b)) / Frac::int(a)]))
        }
    }
}
