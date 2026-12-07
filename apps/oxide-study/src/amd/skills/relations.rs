use crate::exercise::{Answer, Exercise, Grid, bits_distractors};
use crate::rng::Rng;

pub type Rel = Vec<Vec<bool>>;

pub fn reflexive(r: &Rel) -> Result<(), String> {
    match (0..r.len()).find(|i| !r[*i][*i]) {
        None => Ok(()),
        Some(i) => Err(format!("$({0}, {0}) in.not R$", i + 1)),
    }
}

pub fn symmetric(r: &Rel) -> Result<(), String> {
    for (i, row) in r.iter().enumerate() {
        for (j, b) in row.iter().enumerate() {
            if *b && !r[j][i] {
                return Err(format!("$({}, {}) in R$ pero $({}, {}) in.not R$", i + 1, j + 1, j + 1, i + 1));
            }
        }
    }
    Ok(())
}

pub fn antisymmetric(r: &Rel) -> Result<(), String> {
    for (i, row) in r.iter().enumerate() {
        for (j, b) in row.iter().enumerate() {
            if i != j && *b && r[j][i] {
                return Err(format!("$({}, {})$ y $({}, {}) in R$ con ${} != {}$", i + 1, j + 1, j + 1, i + 1, i + 1, j + 1));
            }
        }
    }
    Ok(())
}

pub fn transitive(r: &Rel) -> Result<(), String> {
    let n = r.len();
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                if r[i][j] && r[j][k] && !r[i][k] {
                    return Err(format!(
                        "$({}, {})$ y $({}, {}) in R$ pero $({}, {}) in.not R$",
                        i + 1,
                        j + 1,
                        j + 1,
                        k + 1,
                        i + 1,
                        k + 1
                    ));
                }
            }
        }
    }
    Ok(())
}

type Check = fn(&Rel) -> Result<(), String>;

const PROPS: [(&str, Check, &str); 4] = [
    ("reflexiva", reflexive, "*Reflexiva*: $(a, a) in R$ para todo $a$ (diagonal llena de 1)."),
    ("simétrica", symmetric, "*Simétrica*: si $(a, b) in R$ entonces $(b, a) in R$ (matriz simétrica)."),
    ("antisimétrica", antisymmetric, "*Antisimétrica*: si $(a, b)$ y $(b, a) in R$ entonces $a = b$."),
    ("transitiva", transitive, "*Transitiva*: si $(a, b)$ y $(b, c) in R$ entonces $(a, c) in R$."),
];

pub fn closure(r: &Rel) -> Rel {
    let mut w = r.clone();
    let n = w.len();
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                w[i][j] = w[i][j] || (w[i][k] && w[k][j]);
            }
        }
    }
    w
}

fn random_rel(rng: &mut Rng, n: usize, p: f64) -> Rel {
    (0..n).map(|_| (0..n).map(|_| rng.chance(p)).collect()).collect()
}

fn structured(rng: &mut Rng, n: usize) -> Rel {
    match rng.below(4) {
        0 => {
            let class: Vec<usize> = (0..n).map(|_| rng.below(2)).collect();
            (0..n).map(|i| (0..n).map(|j| class[i] == class[j]).collect()).collect()
        }
        1 => {
            let mut perm: Vec<usize> = (0..n).collect();
            rng.shuffle(&mut perm);
            let r: Rel = (0..n).map(|i| (0..n).map(|j| i == j || (perm[i] < perm[j] && rng.chance(0.5))).collect()).collect();
            closure(&r)
        }
        2 => {
            let upper = random_rel(rng, n, 0.35);
            (0..n).map(|i| (0..n).map(|j| if j < i { upper[j][i] } else { upper[i][j] }).collect()).collect()
        }
        _ => random_rel(rng, n, 0.4),
    }
}

pub fn rel_tx(r: &Rel) -> String {
    let mut pairs = Vec::new();
    for (i, row) in r.iter().enumerate() {
        for (j, b) in row.iter().enumerate() {
            if *b {
                pairs.push(format!("({}, {})", i + 1, j + 1));
            }
        }
    }
    format!("R = {{{}}}", pairs.join(", "))
}

fn bits_tx(r: &Rel) -> String {
    Grid::of_bits("", r).typst()
}

pub fn gen_property(rng: &mut Rng) -> Exercise {
    let n = 4;
    let mut r = structured(rng, n);
    if rng.chance(0.3) {
        let (i, j) = (rng.below(n), rng.below(n));
        r[i][j] = !r[i][j];
    }
    let p = rng.below(4);
    let (name, check, def) = PROPS[p];
    let res = check(&r);
    let verdict = match &res {
        Ok(()) => format!("Sí es {name}: se cumple para todos los pares."),
        Err(e) => format!("No es {name}: {e}."),
    };
    Exercise::choice(format!("Relación $R$ sobre ${{1, 2, 3, 4}}$ dada por su matriz. ¿Es $R$ {name}?"), &["Sí", "No"], usize::from(res.is_err()))
        .grid(Grid::of_bits("M_R", &r))
        .solution(format!("{def}\n\n$ {} $\n\n{verdict}", rel_tx(&r)))
}

pub fn gen_warshall(rng: &mut Rng) -> Exercise {
    let n = 4;
    let r = loop {
        let r = random_rel(rng, n, 0.25);
        let c = closure(&r);
        let full = c.iter().flatten().all(|b| *b);
        if c != r && !full && r.iter().flatten().filter(|b| **b).count() >= 3 {
            break r;
        }
    };
    let mut w = r.clone();
    let mut steps = vec![format!("W_0 = {}", bits_tx(&w))];
    for k in 0..n {
        let prev = w.clone();
        for i in 0..n {
            for j in 0..n {
                w[i][j] = w[i][j] || (w[i][k] && w[k][j]);
            }
        }
        let note = if prev == w { " quad \"(sin cambios)\"" } else { "" };
        steps.push(format!("W_{} = {}{note}", k + 1, bits_tx(&w)));
    }
    let ans: Vec<bool> = w.iter().flatten().copied().collect();
    let d = bits_distractors(&ans, n, rng);
    Exercise::new("Calcula el cierre transitivo de $R$ con el algoritmo de Warshall. Toca las casillas para poner 1.", Answer::Bits(ans))
        .grid(Grid::of_bits("M_R", &r))
        .cols(n)
        .solution(format!(
            "En el paso $k$: $w_(i j) <- w_(i j) or (w_(i k) and w_(k j))$, es decir, se añade $i -> j$ si hay camino $i -> k -> j$.\n\n$ {} $",
            steps.join(" \\ ")
        ))
        .distractors(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn properties_of_identity_and_order() {
        let id: Rel = (0..3).map(|i| (0..3).map(|j| i == j).collect()).collect();
        assert!(reflexive(&id).is_ok() && symmetric(&id).is_ok() && antisymmetric(&id).is_ok() && transitive(&id).is_ok());
        let lt: Rel = (0..3).map(|i| (0..3).map(|j| i < j).collect()).collect();
        assert!(reflexive(&lt).is_err() && symmetric(&lt).is_err() && antisymmetric(&lt).is_ok() && transitive(&lt).is_ok());
    }

    #[test]
    fn closure_is_transitive_and_contains_r() {
        for seed in 0..100 {
            let mut rng = Rng::new(seed);
            let r = random_rel(&mut rng, 4, 0.3);
            let c = closure(&r);
            assert!(transitive(&c).is_ok());
            assert!((0..4).all(|i| (0..4).all(|j| !r[i][j] || c[i][j])));
        }
    }
}
