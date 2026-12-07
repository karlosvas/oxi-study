use crate::exercise::{Exercise, int_distractors};
use crate::rng::Rng;

use super::draw;

const LABELS: [char; 8] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h'];

#[derive(Clone, Debug, PartialEq)]
pub struct Graph {
    pub n: usize,
    pub edges: Vec<(usize, usize)>,
}

impl Graph {
    fn new(n: usize) -> Graph {
        Graph { n, edges: Vec::new() }
    }

    fn has(&self, a: usize, b: usize) -> bool {
        self.edges.iter().any(|e| *e == (a.min(b), a.max(b)))
    }

    fn add(&mut self, a: usize, b: usize) -> bool {
        if a == b || self.has(a, b) {
            return false;
        }
        self.edges.push((a.min(b), a.max(b)));
        self.edges.sort();
        true
    }

    pub fn degrees(&self) -> Vec<usize> {
        let mut d = vec![0; self.n];
        for (a, b) in &self.edges {
            d[*a] += 1;
            d[*b] += 1;
        }
        d
    }

    fn adj(&self) -> Vec<Vec<bool>> {
        let mut m = vec![vec![false; self.n]; self.n];
        for (a, b) in &self.edges {
            m[*a][*b] = true;
            m[*b][*a] = true;
        }
        m
    }

    fn labels(&self) -> Vec<String> {
        LABELS[..self.n].iter().map(|c| c.to_string()).collect()
    }

    pub fn drawing(&self) -> String {
        draw::graph(self.n, &self.edges, &self.labels())
    }

    pub fn edges_tx(&self) -> String {
        let e: Vec<String> = self.edges.iter().map(|(a, b)| format!("{}{}", LABELS[*a], LABELS[*b])).collect();
        format!("E = {{{}}}", e.join(", "))
    }

    pub fn coloring(&self) -> Result<Vec<u8>, (usize, usize)> {
        let adj = self.adj();
        let mut color = vec![u8::MAX; self.n];
        for s in 0..self.n {
            if color[s] != u8::MAX {
                continue;
            }
            color[s] = 0;
            let mut queue = vec![s];
            while let Some(u) = queue.pop() {
                for w in 0..self.n {
                    if !adj[u][w] {
                        continue;
                    }
                    if color[w] == u8::MAX {
                        color[w] = 1 - color[u];
                        queue.push(w);
                    } else if color[w] == color[u] {
                        return Err((u, w));
                    }
                }
            }
        }
        Ok(color)
    }

    fn triangles(&self) -> usize {
        let a = self.adj();
        let mut t = 0;
        for i in 0..self.n {
            for j in i + 1..self.n {
                for k in j + 1..self.n {
                    if a[i][j] && a[j][k] && a[i][k] {
                        t += 1;
                    }
                }
            }
        }
        t
    }

    fn permuted(&self, p: &[usize]) -> Graph {
        let mut g = Graph::new(self.n);
        for (a, b) in &self.edges {
            g.add(p[*a], p[*b]);
        }
        g
    }
}

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for p in permutations(n - 1) {
        for i in 0..=p.len() {
            let mut q = p.clone();
            q.insert(i, n - 1);
            out.push(q);
        }
    }
    out
}

pub fn isomorphism(g: &Graph, h: &Graph) -> Option<Vec<usize>> {
    if g.n != h.n || g.edges.len() != h.edges.len() {
        return None;
    }
    let mut dg = g.degrees();
    let mut dh = h.degrees();
    dg.sort();
    dh.sort();
    if dg != dh {
        return None;
    }
    permutations(g.n).into_iter().find(|p| g.permuted(p) == *h)
}

fn random_graph(rng: &mut Rng, n: usize, m: usize) -> Graph {
    let mut g = Graph::new(n);
    let mut order: Vec<usize> = (0..n).collect();
    rng.shuffle(&mut order);
    for i in 1..n {
        let j = rng.below(i);
        g.add(order[i], order[j]);
    }
    while g.edges.len() < m {
        let (a, b) = (rng.below(n), rng.below(n));
        g.add(a, b);
    }
    g
}

pub fn gen_bipartite(rng: &mut Rng) -> Exercise {
    let n = rng.range(5, 7) as usize;
    let want = rng.chance(0.5);
    let g = loop {
        let side: Vec<bool> = (0..n).map(|_| rng.chance(0.5)).collect();
        if side.iter().all(|s| *s) || side.iter().all(|s| !*s) {
            continue;
        }
        let mut g = Graph::new(n);
        for a in 0..n {
            for b in a + 1..n {
                if side[a] != side[b] && rng.chance(0.6) {
                    g.add(a, b);
                }
            }
        }
        if !want {
            let same: Vec<(usize, usize)> =
                (0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b))).filter(|(a, b)| side[*a] == side[*b]).collect();
            if same.is_empty() {
                continue;
            }
            let (a, b) = *rng.pick(&same);
            g.add(a, b);
        }
        if g.edges.len() >= n - 1 && g.coloring().is_ok() == want && g.degrees().iter().all(|d| *d > 0) {
            break g;
        }
    };
    let sol = match g.coloring() {
        Ok(c) => {
            let part = |k: u8| -> String { (0..n).filter(|i| c[*i] == k).map(|i| LABELS[i].to_string()).collect::<Vec<_>>().join(", ") };
            let hi: Vec<usize> = (0..n).filter(|i| c[*i] == 0).collect();
            let pos = draw::circle_layout(n, 48.0, 60.0, 60.0);
            let pic = draw::picture(120.0, 120.0, &pos, &g.edges, &g.labels(), &hi);
            format!(
                "Se puede colorear con 2 colores sin que dos vecinos compartan color:\n$ V_1 = {{{}}}, quad V_2 = {{{}}} $\n#align(center, {pic})\nTodas las aristas van de $V_1$ a $V_2$: *es bipartito*.",
                part(0),
                part(1)
            )
        }
        Err((a, b)) => format!(
            "Al colorear con 2 colores, ${}$ y ${}$ son vecinos y les toca el mismo color. Eso indica un ciclo de longitud impar: *no es bipartito*.",
            LABELS[a], LABELS[b]
        ),
    };
    Exercise::choice(format!("¿Es bipartito el grafo $G$?\n\n#align(center, {})", g.drawing()), &["Sí", "No"], usize::from(!want))
        .solution(format!("Un grafo es bipartito si y solo si no tiene ciclos de longitud impar.\n\n{sol}"))
}

pub fn gen_isomorphic(rng: &mut Rng) -> Exercise {
    let n = rng.range(5, 6) as usize;
    let m = rng.range(n as i64, n as i64 + 2) as usize;
    let g = random_graph(rng, n, m);
    let want = rng.chance(0.5);
    let h = loop {
        let mut p: Vec<usize> = (0..n).collect();
        rng.shuffle(&mut p);
        let mut h = g.permuted(&p);
        if want {
            break h;
        }
        let i = rng.below(h.edges.len());
        h.edges.remove(i);
        loop {
            let (a, b) = (rng.below(n), rng.below(n));
            if h.add(a, b) {
                break;
            }
        }
        if isomorphism(&g, &h).is_none() && h.degrees().iter().all(|d| *d > 0) {
            break h;
        }
    };
    let iso = isomorphism(&g, &h);
    let deg = |x: &Graph| {
        let mut d = x.degrees();
        d.sort_by(|a, b| b.cmp(a));
        d.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")
    };
    let sol = match &iso {
        Some(p) => {
            let map: Vec<String> = (0..n).map(|i| format!("{} |-> {}", LABELS[i], LABELS[p[i]])).collect();
            format!("*Sí*: esta biyección conserva las aristas:\n$ {} $", map.join(", quad "))
        }
        None => {
            let (dg, dh) = (deg(&g), deg(&h));
            if dg != dh {
                format!("*No*: las sucesiones de grados son distintas ($G$: ${dg}$; $H$: ${dh}$).")
            } else if g.triangles() != h.triangles() {
                format!(
                    "Mismos grados (${dg}$), pero $G$ tiene {} triángulo(s) y $H$ tiene {}. Un isomorfismo conserva los triángulos: *no son isomorfos*.",
                    g.triangles(),
                    h.triangles()
                )
            } else {
                format!(
                    "Mismos grados (${dg}$) y triángulos, pero ninguna de las {} biyecciones conserva las aristas: *no son isomorfos*.",
                    permutations(n).len()
                )
            }
        }
    };
    let pics = format!(
        "#align(center, grid(columns: 2, column-gutter: 18pt, row-gutter: 4pt, {}, {}, [$G$], [$H$]))",
        g.drawing(),
        h.drawing()
    );
    Exercise::choice(format!("¿Son isomorfos $G$ y $H$?\n\n{pics}"), &["Sí", "No"], usize::from(iso.is_none()))
        .solution(format!(
            "Primero se comparan invariantes: número de vértices, de aristas y grados.\n$ G: {} \"aristas, grados\" {} \\ H: {} \"aristas, grados\" {} $\n{sol}",
            g.edges.len(),
            deg(&g),
            h.edges.len(),
            deg(&h)
        ))
}

pub fn havel_hakimi(seq: &[usize]) -> (bool, Vec<String>) {
    let mut s: Vec<usize> = seq.to_vec();
    let mut steps = Vec::new();
    loop {
        s.sort_by(|a, b| b.cmp(a));
        steps.push(format!("${}$", s.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")));
        if s.iter().all(|v| *v == 0) {
            return (true, steps);
        }
        let d = s.remove(0);
        if d > s.len() {
            steps.push(format!("Se quita ${d}$, pero solo quedan {} vértices: imposible.", s.len()));
            return (false, steps);
        }
        for v in s.iter_mut().take(d) {
            if *v == 0 {
                steps.push(format!("Se quita ${d}$ y habría que restar 1 a un 0: imposible."));
                return (false, steps);
            }
            *v -= 1;
        }
    }
}

pub fn gen_degree_seq(rng: &mut Rng) -> Exercise {
    let n = rng.range(5, 7) as usize;
    let want = rng.chance(0.5);
    let seq = loop {
        let m = rng.range(n as i64 - 1, (n * 2) as i64) as usize;
        let g = random_graph(rng, n, m);
        let mut s = g.degrees();
        if !want {
            let i = rng.below(n);
            let j = (i + 1 + rng.below(n - 1)) % n;
            match rng.below(3) {
                0 => s[i] += 1,
                1 => {
                    s[i] += 1;
                    s[j] += 1;
                }
                _ => s[i] = n,
            }
        }
        s.sort_by(|a, b| b.cmp(a));
        if havel_hakimi(&s).0 == want {
            break s;
        }
    };
    let sum: usize = seq.iter().sum();
    let (ok, steps) = havel_hakimi(&seq);
    let parity = if sum % 2 == 1 {
        format!("La suma de grados es ${sum}$, impar: no puede ser (la suma es $2 |E|$).")
    } else {
        format!("La suma de grados es ${sum}$, par: hay que comprobarlo con Havel-Hakimi.")
    };
    Exercise::choice("¿Existe un grafo simple con esta sucesión de grados?", &["Sí", "No"], usize::from(!ok))
        .math(seq.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", "))
        .solution(format!(
            "{parity}\n\n*Havel-Hakimi*: quita el mayor $d$ y resta 1 a los $d$ siguientes.\n\n{}\n\n{}",
            steps.join("\\\n"),
            if ok { "Se llega a todo ceros: *sí es gráfica*." } else { "*No es gráfica*." }
        ))
}

pub fn gen_count(rng: &mut Rng) -> Exercise {
    let (q, ans, why): (String, i64, String) = match rng.below(6) {
        0 => {
            let n = rng.range(4, 15);
            (format!("¿Cuántas aristas tiene el grafo completo $K_{n}$?"), n * (n - 1) / 2, format!("|E(K_n)| = (n(n-1))/2 = ({n} dot {})/2", n - 1))
        }
        1 => {
            let (a, b) = (rng.range(2, 8), rng.range(2, 8));
            (format!("¿Cuántas aristas tiene el bipartito completo $K_({a},{b})$?"), a * b, format!("|E| = {a} dot {b}"))
        }
        2 => {
            let n = rng.range(4, 12);
            (
                format!("¿Cuántas aristas tiene la rueda $W_{n}$ (ciclo de ${n}$ vértices más un centro)?"),
                2 * n,
                format!("{n} \"del ciclo\" + {n} \"radios\" = 2 dot {n}"),
            )
        }
        3 => {
            let n = rng.range(2, 6);
            (format!("¿Cuántas aristas tiene el hipercubo $Q_{n}$?"), n * (1 << (n - 1)), format!("|E(Q_n)| = n dot 2^(n-1) = {n} dot 2^({})", n - 1))
        }
        4 => {
            let n = rng.range(5, 9) as usize;
            let m = rng.range(n as i64, (2 * n) as i64) as usize;
            let g = random_graph(rng, n, m);
            let d = g.degrees();
            let s: usize = d.iter().sum();
            (
                format!("Un grafo tiene vértices de grados ${}$. ¿Cuántas aristas tiene?", d.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")),
                (s / 2) as i64,
                format!("\"Apretón de manos:\" sum \"grados\" = 2|E| => |E| = {s}/2"),
            )
        }
        _ => {
            let k = rng.range(2, 6);
            let n = 2 * rng.range(3, 8);
            (format!("Un grafo ${k}$-regular tiene ${n}$ vértices. ¿Cuántas aristas tiene?"), k * n / 2, format!("|E| = (sum \"grados\")/2 = ({k} dot {n})/2"))
        }
    };
    Exercise::value(q, ans).solution(format!("$ {why} = {ans} $")).distractors(int_distractors(ans, rng, &[ans * 2, (ans / 2).max(1)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn havel_hakimi_known() {
        assert!(havel_hakimi(&[3, 3, 2, 2, 2]).0);
        assert!(!havel_hakimi(&[4, 4, 4, 1, 1]).0);
        assert!(!havel_hakimi(&[3, 3, 1, 1]).0);
    }

    #[test]
    fn odd_cycle_not_bipartite() {
        let mut g = Graph::new(5);
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 0)] {
            g.add(a, b);
        }
        assert!(g.coloring().is_err());
        g.edges.pop();
        assert!(g.coloring().is_ok());
    }
}
