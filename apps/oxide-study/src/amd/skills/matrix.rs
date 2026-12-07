use crate::exercise::{Answer, Exercise, Grid, bits_distractors, int_distractors, mat_body, values_text};
use crate::frac::Frac;
use crate::rng::Rng;

pub type Mat = Vec<Vec<Frac>>;

pub fn to_frac(m: &[Vec<i64>]) -> Mat {
    m.iter().map(|r| r.iter().map(|v| Frac::int(*v)).collect()).collect()
}

pub fn random_ints(rng: &mut Rng, rows: usize, cols: usize, lo: i64, hi: i64) -> Vec<Vec<i64>> {
    (0..rows).map(|_| (0..cols).map(|_| rng.range(lo, hi)).collect()).collect()
}

pub fn det(m: &Mat) -> Frac {
    match m.len() {
        1 => m[0][0],
        2 => m[0][0] * m[1][1] - m[0][1] * m[1][0],
        n => (0..n).fold(Frac::ZERO, |acc, j| {
            let c = m[0][j] * det(&minor(m, 0, j));
            if j % 2 == 0 { acc + c } else { acc - c }
        }),
    }
}

pub fn minor(m: &Mat, r: usize, c: usize) -> Mat {
    m.iter()
        .enumerate()
        .filter(|(i, _)| *i != r)
        .map(|(_, row)| row.iter().enumerate().filter(|(j, _)| *j != c).map(|(_, v)| *v).collect())
        .collect()
}

pub fn adjugate(m: &Mat) -> Mat {
    let n = m.len();
    if n == 2 {
        return vec![vec![m[1][1], -m[0][1]], vec![-m[1][0], m[0][0]]];
    }
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let c = det(&minor(m, j, i));
                    if (i + j) % 2 == 0 { c } else { -c }
                })
                .collect()
        })
        .collect()
}

pub fn mul(a: &Mat, b: &Mat) -> Mat {
    (0..a.len())
        .map(|i| (0..b[0].len()).map(|j| (0..b.len()).fold(Frac::ZERO, |s, k| s + a[i][k] * b[k][j])).collect())
        .collect()
}

pub fn inverse(m: &Mat) -> Option<Mat> {
    let d = det(m);
    if d.is_zero() {
        return None;
    }
    Some(adjugate(m).iter().map(|r| r.iter().map(|v| *v / d).collect()).collect())
}

fn flat(m: &Mat) -> Vec<Frac> {
    m.iter().flatten().copied().collect()
}

fn cells(m: &Mat) -> Vec<Vec<String>> {
    m.iter().map(|r| r.iter().map(|v| v.typst()).collect()).collect()
}

fn frac_grid(name: &str, m: &Mat) -> Grid {
    Grid::matrix(name, cells(m))
}

pub fn mat_tx(m: &Mat) -> String {
    format!("mat({})", mat_body(&cells(m)))
}

pub fn paren(v: Frac) -> String {
    if v < Frac::ZERO { format!("({})", v.typst()) } else { v.typst() }
}

pub fn gen_product(rng: &mut Rng) -> Exercise {
    let (m, k, n) = (rng.range(2, 3) as usize, rng.range(2, 3) as usize, rng.range(2, 3) as usize);
    let a = to_frac(&random_ints(rng, m, k, -3, 4));
    let b = to_frac(&random_ints(rng, k, n, -3, 4));
    let c = mul(&a, &b);
    let mut steps = Vec::new();
    for i in 0..m {
        for j in 0..n {
            let terms: Vec<String> = (0..k).map(|t| format!("{} dot {}", paren(a[i][t]), paren(b[t][j]))).collect();
            steps.push(format!("c_({}{}) &= {} = {}", i + 1, j + 1, terms.join(" + "), c[i][j].typst()));
        }
    }
    let ans = flat(&c);
    let mut d = Vec::new();
    for _ in 0..4 {
        let mut w = ans.clone();
        let i = rng.below(w.len());
        w[i] = w[i] + Frac::int(if rng.chance(0.5) { 1 } else { -1 });
        d.push(values_text(&w, &[], n));
    }
    let neg: Vec<Frac> = ans.iter().map(|v| -*v).collect();
    d.push(values_text(&neg, &[], n));
    Exercise::new(
        format!("Calcula el producto $C = A B$ (${m} times {k}$ por ${k} times {n}$: el resultado es ${m} times {n}$)."),
        Answer::Values(ans),
    )
    .grid(frac_grid("A", &a))
    .grid(frac_grid("B", &b))
    .cols(n)
    .solution(format!(
        "Cada $c_(i j)$ es la fila $i$ de $A$ por la columna $j$ de $B$:\n\n$ {} $\n\n$ C = {} $",
        steps.join(" \\ "),
        mat_tx(&c)
    ))
    .distractors(d)
}

pub fn gen_det(rng: &mut Rng) -> Exercise {
    let n = if rng.chance(0.35) { 2 } else { 3 };
    let a = if n == 2 { to_frac(&random_ints(rng, 2, 2, -5, 6)) } else { to_frac(&random_ints(rng, 3, 3, -3, 4)) };
    let d = det(&a);
    let sol = if n == 2 {
        format!(
            "$ |A| = a d - b c = {} dot {} - {} dot {} = {} - {} = {} $",
            paren(a[0][0]),
            paren(a[1][1]),
            paren(a[0][1]),
            paren(a[1][0]),
            paren(a[0][0] * a[1][1]),
            paren(a[0][1] * a[1][0]),
            d.typst()
        )
    } else {
        let p = |i: [usize; 3]| a[0][i[0]] * a[1][i[1]] * a[2][i[2]];
        let pos = [[0, 1, 2], [1, 2, 0], [2, 0, 1]];
        let neg = [[2, 1, 0], [0, 2, 1], [1, 0, 2]];
        let term = |i: [usize; 3]| format!("{} dot {} dot {}", paren(a[0][i[0]]), paren(a[1][i[1]]), paren(a[2][i[2]]));
        let sp: Frac = pos.iter().fold(Frac::ZERO, |s, i| s + p(*i));
        let sn: Frac = neg.iter().fold(Frac::ZERO, |s, i| s + p(*i));
        format!(
            "*Regla de Sarrus.* Suman la diagonal principal y sus paralelas:\n$ {} = {} $\nRestan la diagonal secundaria y sus paralelas:\n$ {} = {} $\n$ |A| = {} - {} = {} $",
            pos.map(term).join(" + "),
            sp.typst(),
            neg.map(term).join(" + "),
            sn.typst(),
            sp.typst(),
            paren(sn),
            d.typst()
        )
    };
    let di = d.numer();
    let extra = if n == 2 { vec![(a[0][0] * a[1][1] + a[0][1] * a[1][0]).numer()] } else { vec![] };
    Exercise::value(format!("Calcula el determinante de la matriz ${n} times {n}$."), d)
        .grid(frac_grid("A", &a))
        .solution(sol)
        .distractors(int_distractors(di, rng, &extra))
}

pub fn gen_inverse2(rng: &mut Rng) -> Exercise {
    let a = loop {
        let m = to_frac(&random_ints(rng, 2, 2, -4, 5));
        let d = det(&m);
        if !d.is_zero() && d.abs() <= Frac::int(4) {
            break m;
        }
    };
    let d = det(&a);
    let inv = inverse(&a).unwrap_or_default();
    let adj = adjugate(&a);
    let ans = flat(&inv);
    let wrong_sign: Vec<Frac> = flat(&adj).iter().map(|v| *v / -d).collect();
    let no_div: Vec<Frac> = flat(&adj);
    let transposed: Vec<Frac> = vec![inv[0][0], inv[1][0], inv[0][1], inv[1][1]];
    Exercise::new("Calcula la matriz inversa $A^(-1)$. Escribe las fracciones como 3/4.", Answer::Values(ans))
        .grid(frac_grid("A", &a))
        .cols(2)
        .solution(format!(
            "$ mat(a, b; c, d)^(-1) = 1/(a d - b c) mat(d, -b; -c, a) $\n$|A| = {}$. Intercambia $a$ y $d$ y cambia el signo de $b$ y $c$:\n$ {} $\nDivide entre ${}$:\n$ A^(-1) = {} $",
            d.typst(),
            mat_tx(&adj),
            d.typst(),
            mat_tx(&inv)
        ))
        .distractors(vec![values_text(&wrong_sign, &[], 2), values_text(&no_div, &[], 2), values_text(&transposed, &[], 2)])
}

fn unimodular(rng: &mut Rng) -> Mat {
    loop {
        let mut m: Vec<Vec<i64>> = (0..3).map(|i| (0..3).map(|j| i64::from(i == j)).collect()).collect();
        for _ in 0..rng.range(4, 6) {
            let (i, j) = (rng.below(3), rng.below(3));
            if i == j {
                continue;
            }
            let t = rng.nonzero(-2, 2);
            let src = m[j].clone();
            for (x, y) in m[i].iter_mut().zip(&src) {
                *x += t * y;
            }
        }
        if rng.chance(0.3) {
            m.swap(0, rng.range(1, 2) as usize);
        }
        let f = to_frac(&m);
        let Some(inv) = inverse(&f) else { continue };
        let small = |x: &Mat| x.iter().flatten().all(|v| v.abs() <= Frac::int(6));
        let zeros = f.iter().flatten().filter(|v| v.is_zero()).count();
        if small(&f) && small(&inv) && zeros <= 3 {
            return f;
        }
    }
}

pub fn gen_inverse3(rng: &mut Rng) -> Exercise {
    let a = unimodular(rng);
    let d = det(&a);
    let adj = adjugate(&a);
    let inv = inverse(&a).unwrap_or_default();
    let ans = flat(&inv);
    let mut cof = Vec::new();
    for i in 0..3 {
        let row: Vec<String> = (0..3)
            .map(|j| {
                let m = det(&minor(&a, i, j));
                let c = if (i + j) % 2 == 0 { m } else { -m };
                format!("A_({}{}) = {}", i + 1, j + 1, c.typst())
            })
            .collect();
        cof.push(row.join(", quad "));
    }
    let transposed: Vec<Frac> = (0..3).flat_map(|j| (0..3).map(move |i| (i, j))).map(|(i, j)| inv[i][j]).collect();
    let neg: Vec<Frac> = ans.iter().map(|v| -*v).collect();
    Exercise::new("Calcula la matriz inversa $A^(-1)$ (sus elementos son enteros).", Answer::Values(ans))
        .grid(frac_grid("A", &a))
        .cols(3)
        .solution(format!(
            "$ A^(-1) = (\"Adj\" A)^T / (|A|) $\n$|A| = {}$. Adjuntos $A_(i j) = (-1)^(i+j) dot$ menor:\n$ {} $\nTraspuesta de la matriz de adjuntos:\n$ {} $\nDivide entre ${}$:\n$ A^(-1) = {} $",
            d.typst(),
            cof.join(" \\ "),
            mat_tx(&adj),
            d.typst(),
            mat_tx(&inv)
        ))
        .distractors(vec![values_text(&transposed, &[], 3), values_text(&neg, &[], 3)])
}

pub fn gen_boolean(rng: &mut Rng) -> Exercise {
    let n = 3;
    let bits = |rng: &mut Rng| -> Vec<Vec<bool>> { (0..n).map(|_| (0..n).map(|_| rng.chance(0.45)).collect()).collect() };
    let (a, b) = (bits(rng), bits(rng));
    let op = rng.below(3);
    let mut steps = Vec::new();
    let c: Vec<Vec<bool>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| match op {
                    0 => a[i][j] || b[i][j],
                    1 => a[i][j] && b[i][j],
                    _ => {
                        let terms: Vec<String> = (0..n).map(|k| format!("({} and {})", u8::from(a[i][k]), u8::from(b[k][j]))).collect();
                        let v = (0..n).any(|k| a[i][k] && b[k][j]);
                        steps.push(format!("c_({}{}) &= {} = {}", i + 1, j + 1, terms.join(" or "), u8::from(v)));
                        v
                    }
                })
                .collect()
        })
        .collect();
    let (name, rule) = match op {
        0 => ("$A or B$ (join)", "$c_(i j) = 1$ si $a_(i j) = 1$ o $b_(i j) = 1$ (unión)."),
        1 => ("$A and B$ (meet)", "$c_(i j) = 1$ si $a_(i j) = 1$ y $b_(i j) = 1$ (intersección)."),
        _ => ("$A dot.o B$ (producto booleano)", "$c_(i j) = (a_(i 1) and b_(1 j)) or (a_(i 2) and b_(2 j)) or (a_(i 3) and b_(3 j))$"),
    };
    let flat_c: Vec<bool> = c.iter().flatten().copied().collect();
    let d = bits_distractors(&flat_c, n, rng);
    let res = Grid::of_bits("C", &c).typst();
    Exercise::new(format!("Calcula {name} de las matrices cero-uno. Toca las casillas para poner 1."), Answer::Bits(flat_c))
        .grid(Grid::of_bits("A", &a))
        .grid(Grid::of_bits("B", &b))
        .cols(n)
        .solution(format!(
            "{rule}\n\n{}$ {res} $",
            if steps.is_empty() { String::new() } else { format!("$ {} $\n", steps.join(" \\ ")) }
        ))
        .distractors(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity(n: usize) -> Mat {
        (0..n).map(|i| (0..n).map(|j| if i == j { Frac::ONE } else { Frac::ZERO }).collect()).collect()
    }

    #[test]
    fn determinant_known() {
        let m = to_frac(&[vec![2, -3, 1], vec![2, 0, -1], vec![1, 4, 5]]);
        assert_eq!(det(&m), Frac::int(49));
    }

    #[test]
    fn inverses_are_inverses() {
        for seed in 0..100 {
            let mut r = Rng::new(seed);
            let a = unimodular(&mut r);
            let inv = inverse(&a).unwrap();
            assert_eq!(mul(&a, &inv), identity(3));
            assert!(inv.iter().flatten().all(|v| v.is_int()));
        }
    }
}
