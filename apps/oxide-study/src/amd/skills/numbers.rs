use crate::exercise::{Exercise, int_distractors};
use crate::frac::gcd;
use crate::rng::Rng;

pub fn modp(a: i64, m: i64) -> i64 {
    a.rem_euclid(m)
}

pub fn pow_mod(mut b: i64, mut e: i64, m: i64) -> i64 {
    let mut r = 1 % m;
    b = modp(b, m);
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % m;
        }
        b = b * b % m;
        e >>= 1;
    }
    r
}

pub fn euclid_steps(a: i64, b: i64) -> (i64, Vec<String>) {
    let (mut x, mut y) = (a, b);
    let mut steps = Vec::new();
    while y != 0 {
        let (q, r) = (x / y, x % y);
        steps.push(format!("{x} &= {q} dot {y} + {r}"));
        (x, y) = (y, r);
    }
    (x, steps)
}

pub fn ext_gcd(a: i64, b: i64) -> (i64, i64, i64) {
    if b == 0 {
        return (a, 1, 0);
    }
    let (g, x, y) = ext_gcd(b, a % b);
    (g, y, x - (a / b) * y)
}

pub fn inverse_mod(a: i64, m: i64) -> Option<i64> {
    let (g, x, _) = ext_gcd(modp(a, m), m);
    (g == 1).then(|| modp(x, m))
}

pub fn is_prime(n: i64) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

fn p(v: i64) -> String {
    if v < 0 { format!("({v})") } else { v.to_string() }
}

pub fn gen_gcd(rng: &mut Rng) -> Exercise {
    let (a, b) = loop {
        let g = *rng.pick(&[1, 2, 3, 4, 6, 7, 8, 9, 12, 14, 15, 18, 21]);
        let (x, y) = (rng.range(5, 40), rng.range(3, 30));
        if gcd(x, y) == 1 && x != y {
            let (a, b) = (g * x.max(y), g * x.min(y));
            if a <= 900 {
                break (a, b);
            }
        }
    };
    let (g, steps) = euclid_steps(a, b);
    Exercise::value("Calcula el máximo común divisor con el algoritmo de Euclides.", g)
        .math(format!("gcd({a}, {b})"))
        .solution(format!(
            "Se divide y se sigue con el divisor y el resto:\n$ {} $\nEl último resto no nulo es el mcd: $gcd({a}, {b}) = {g}$.",
            steps.join(" \\ ")
        ))
        .distractors(int_distractors(g, rng, &[g * 2, (g / 2).max(1), a % b]))
}

pub fn gen_inverse(rng: &mut Rng) -> Exercise {
    let (a, m) = loop {
        let m = rng.range(7, 60);
        let a = rng.range(2, m - 1);
        if gcd(a, m) == 1 {
            break (a, m);
        }
    };
    let inv = inverse_mod(a, m).unwrap_or(0);
    let (_, steps) = euclid_steps(m, a);
    let (_, x, y) = ext_gcd(a, m);
    Exercise::value(format!("Calcula el inverso de ${a}$ módulo ${m}$ (un número entre 0 y {}).", m - 1), inv)
        .math(format!("{a} x equiv 1 space (mod {m})"))
        .solution(format!(
            "Euclides extendido:\n$ {} $\nDeshaciendo los pasos (Bézout):\n$ {a} dot {} + {m} dot {} = 1 $\nEl coeficiente de ${a}$ reducido módulo ${m}$ es *{inv}*. Comprobación: ${a} dot {inv} = {} = {} dot {m} + 1$.",
            steps.join(" \\ "),
            p(x),
            p(y),
            a * inv,
            a * inv / m
        ))
        .distractors(int_distractors(inv, rng, &[m - inv, modp(-inv, m)]))
}

pub fn gen_congruence(rng: &mut Rng) -> Exercise {
    let (a, b, m) = loop {
        let m = rng.range(5, 31);
        let a = rng.range(2, m - 1);
        let b = rng.range(1, m - 1);
        if gcd(a, m) == 1 {
            break (a, b, m);
        }
    };
    let inv = inverse_mod(a, m).unwrap_or(0);
    let x = modp(inv * b, m);
    Exercise::value(format!("Resuelve la congruencia lineal. Da la solución entre 0 y {}.", m - 1), x)
        .math(format!("{a} x equiv {b} space (mod {m})"))
        .solution(format!(
            "$gcd({a}, {m}) = 1$, así que hay solución única módulo ${m}$.\n\nInverso de ${a}$: ${a}^(-1) equiv {inv}$ (porque ${a} dot {inv} equiv 1$).\n$ x equiv {inv} dot {b} = {} equiv {x} space (mod {m}) $\nComprobación: ${a} dot {x} = {} equiv {b} space (mod {m})$.",
            inv * b,
            a * x
        ))
        .distractors(int_distractors(x, rng, &[modp(b * a, m), inv]))
}

pub fn gen_crt(rng: &mut Rng) -> Exercise {
    let mods: Vec<i64> = loop {
        let k = if rng.chance(0.6) { 2 } else { 3 };
        let pool = [3, 4, 5, 7, 8, 9, 11, 13];
        let mut v: Vec<i64> = (0..k).map(|_| *rng.pick(&pool)).collect();
        v.sort();
        v.dedup();
        let coprime = v.len() == k && v.iter().enumerate().all(|(i, a)| v[i + 1..].iter().all(|b| gcd(*a, *b) == 1));
        if coprime && v.iter().product::<i64>() <= 600 {
            break v;
        }
    };
    let rems: Vec<i64> = mods.iter().map(|m| rng.range(0, m - 1)).collect();
    let big: i64 = mods.iter().product();
    let mut x = 0;
    let mut lines = Vec::new();
    for (i, (m, r)) in mods.iter().zip(&rems).enumerate() {
        let mi = big / m;
        let yi = inverse_mod(mi, *m).unwrap_or(0);
        x += r * mi * yi;
        lines.push(format!("M_{n} = {mi}, & y_{n} = {mi}^(-1) mod {m} = {yi}, & a_{n} M_{n} y_{n} = {}", r * mi * yi, n = i + 1));
    }
    let x = modp(x, big);
    debug_assert!(mods.iter().zip(&rems).all(|(m, r)| x % m == *r));
    let system: Vec<String> = mods.iter().zip(&rems).map(|(m, r)| format!("x &equiv {r} space (mod {m})")).collect();
    Exercise::value(format!("Teorema chino del resto: halla la menor solución $x >= 0$ (módulo ${big}$)."), x)
        .math(format!("cases({})", system.join(", ")))
        .solution(format!(
            "$M = {} = {big}$\n$ {} $\n$ x equiv sum a_i M_i y_i equiv {x} space (mod {big}) $",
            mods.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(" dot "),
            lines.join(" \\ ")
        ))
        .distractors(int_distractors(x, rng, &[x + big, modp(x - mods[0], big)]))
}

pub fn gen_powmod(rng: &mut Rng) -> Exercise {
    let p = *rng.pick(&[5, 7, 11, 13, 17, 19, 23]);
    let a = loop {
        let a = rng.range(2, 40);
        if a % p > 1 {
            break a;
        }
    };
    let e = rng.range(p, 400);
    let r = e % (p - 1);
    let ans = pow_mod(a, e, p);
    let base = modp(a, p);
    Exercise::value(format!("Usa el pequeño teorema de Fermat para calcular el resto (entre 0 y {}).", p - 1), ans)
        .math(format!("{a}^({e}) mod {p}"))
        .solution(format!(
            "${p}$ es primo y no divide a ${a}$, así que ${a}^({}) equiv 1 space (mod {p})$.\n$ {e} = {} dot {} + {r} quad => quad {a}^({e}) = ({a}^({}))^({}) dot {a}^({r}) equiv {a}^({r}) $\nComo ${a} equiv {base} space (mod {p})$: $ {base}^({r}) equiv {ans} space (mod {p}) $",
            p - 1,
            e / (p - 1),
            p - 1,
            p - 1,
            e / (p - 1)
        ))
        .distractors(int_distractors(ans, rng, &[pow_mod(a, r + 1, p), modp(base * r, p)]))
}

pub fn order(a: i64, p: i64) -> i64 {
    (1..p).find(|k| pow_mod(a, *k, p) == 1).unwrap_or(p - 1)
}

pub fn gen_primitive(rng: &mut Rng) -> Exercise {
    let p = *rng.pick(&[5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43]);
    let g = (2..p).find(|a| order(*a, p) == p - 1).unwrap_or(2);
    let lines: Vec<String> = (2..=g).map(|a| format!("\"ord\"({a}) = {}", order(a, p))).collect();
    let mut factors = Vec::new();
    let mut n = p - 1;
    let mut d = 2;
    while n > 1 {
        if n % d == 0 {
            factors.push(d);
            while n % d == 0 {
                n /= d;
            }
        }
        d += 1;
    }
    let checks: Vec<String> = factors.iter().map(|q| format!("{g}^({}) mod {p} = {}", (p - 1) / q, pow_mod(g, (p - 1) / q, p))).collect();
    Exercise::value(format!("¿Cuál es la menor raíz primitiva módulo ${p}$?"), g)
        .math(format!("\"ord\"(g) = {} space (mod {p})", p - 1))
        .solution(format!(
            "$g$ es raíz primitiva si su orden es $p - 1 = {}$.\n$ {} $\nComprobación rápida: para cada primo $q$ que divide a ${}$, $g^((p-1)/q) equiv.not 1$:\n$ {} $",
            p - 1,
            lines.join(", quad "),
            p - 1,
            checks.join(", quad ")
        ))
        .distractors(int_distractors(g, rng, &[2, 3, 5, 6].map(|x| if x == g { g + 1 } else { x })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_theory_basics() {
        assert_eq!(pow_mod(3, 200, 13), 9);
        assert_eq!(inverse_mod(3, 11), Some(4));
        assert_eq!(inverse_mod(4, 8), None);
        assert_eq!(euclid_steps(48, 18).0, 6);
        assert_eq!((2..7).find(|a| order(*a, 7) == 6), Some(3));
        assert!(is_prime(43) && !is_prime(91));
    }
}
