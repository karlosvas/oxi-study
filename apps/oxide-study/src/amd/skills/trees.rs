use crate::exercise::{Answer, Exercise, int_distractors};
use crate::frac::Frac;
use crate::rng::Rng;

use super::draw;

#[derive(Default)]
struct Bst {
    nodes: Vec<(i64, Option<usize>, Option<usize>)>,
}

impl Bst {
    fn insert(&mut self, v: i64) {
        if self.nodes.is_empty() {
            self.nodes.push((v, None, None));
            return;
        }
        let mut i = 0;
        loop {
            let (key, l, r) = self.nodes[i];
            let next = if v < key { l } else { r };
            match next {
                Some(n) => i = n,
                None => {
                    let id = self.nodes.len();
                    self.nodes.push((v, None, None));
                    if v < key {
                        self.nodes[i].1 = Some(id);
                    } else {
                        self.nodes[i].2 = Some(id);
                    }
                    return;
                }
            }
        }
    }

    fn walk(&self, i: Option<usize>, order: u8, out: &mut Vec<i64>) {
        let Some(i) = i else { return };
        let (v, l, r) = self.nodes[i];
        if order == 0 {
            out.push(v);
        }
        self.walk(l, order, out);
        if order == 1 {
            out.push(v);
        }
        self.walk(r, order, out);
        if order == 2 {
            out.push(v);
        }
    }

    fn traversal(&self, order: u8) -> Vec<i64> {
        let mut out = Vec::new();
        self.walk((!self.nodes.is_empty()).then_some(0), order, &mut out);
        out
    }

    fn height(&self, i: Option<usize>) -> i64 {
        match i {
            None => -1,
            Some(i) => 1 + self.height(self.nodes[i].1).max(self.height(self.nodes[i].2)),
        }
    }

    fn depth_of(&self, target: usize) -> usize {
        let mut i = 0;
        let mut d = 0;
        while i != target {
            let (key, l, r) = self.nodes[i];
            let v = self.nodes[target].0;
            i = if v < key { l.unwrap_or(target) } else { r.unwrap_or(target) };
            d += 1;
        }
        d
    }

    fn picture(&self) -> String {
        let order = self.traversal(1);
        let n = self.nodes.len();
        let h = self.height(Some(0)).max(0) as usize;
        let step_x = 30.0;
        let step_y = 34.0;
        let w = step_x * n as f64 + 10.0;
        let height = step_y * h as f64 + 26.0;
        let pos: Vec<(f64, f64)> = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, (v, _, _))| {
                let x = order.iter().position(|k| k == v).unwrap_or(0) as f64 * step_x + step_x / 2.0 + 5.0;
                (x, self.depth_of(i) as f64 * step_y + 12.0)
            })
            .collect();
        let edges: Vec<(usize, usize)> = self
            .nodes
            .iter()
            .enumerate()
            .flat_map(|(i, (_, l, r))| [l, r].into_iter().flatten().map(move |c| (i, *c)))
            .collect();
        let labels: Vec<String> = self.nodes.iter().map(|(v, _, _)| v.to_string()).collect();
        format!("#align(center, {})", draw::picture(w, height, &pos, &edges, &labels, &[0]))
    }
}

fn sequence(rng: &mut Rng, n: usize) -> Vec<i64> {
    let mut pool: Vec<i64> = (1..=60).collect();
    rng.shuffle(&mut pool);
    pool[..n].to_vec()
}

const ORDERS: [(&str, &str); 3] = [
    ("preorden", "raíz $->$ subárbol izquierdo $->$ subárbol derecho"),
    ("inorden", "subárbol izquierdo $->$ raíz $->$ subárbol derecho (en un ABB sale ordenado)"),
    ("postorden", "subárbol izquierdo $->$ subárbol derecho $->$ raíz"),
];

fn seq_tx(v: &[i64]) -> String {
    format!("${}$", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "))
}

pub fn gen_traversal(rng: &mut Rng) -> Exercise {
    let n = rng.range(6, 8) as usize;
    let seq = sequence(rng, n);
    let mut t = Bst::default();
    for v in &seq {
        t.insert(*v);
    }
    let order = *rng.pick(&[0u8, 0, 2, 2, 1]);
    let res = t.traversal(order);
    let (name, rule) = ORDERS[order as usize];
    let others: Vec<String> = (0..3u8).filter(|o| *o != order).map(|o| seq_tx(&t.traversal(o))).chain([seq_tx(&seq)]).collect();
    Exercise::new(
        format!("Inserta los valores en orden en un árbol binario de búsqueda (ABB) vacío y escribe su recorrido en *{name}*."),
        Answer::Values(res.iter().map(|v| Frac::int(*v)).collect()),
    )
    .math(seq.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "))
    .solution(format!("Árbol resultante (menores a la izquierda):\n\n{}\n\n*{name}*: {rule}\n\n{}", t.picture(), seq_tx(&res)))
    .distractors(others)
}

pub fn gen_height(rng: &mut Rng) -> Exercise {
    let n = rng.range(6, 9) as usize;
    let seq = sequence(rng, n);
    let mut t = Bst::default();
    for v in &seq {
        t.insert(*v);
    }
    let h = t.height(Some(0));
    Exercise::value("Inserta los valores en orden en un ABB vacío. ¿Qué altura tiene el árbol? (la raíz está en el nivel 0)", h)
        .math(seq.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "))
        .solution(format!("{}\n\nAltura = nivel de la hoja más profunda = *{h}*.", t.picture()))
        .distractors(int_distractors(h, rng, &[h + 1, h - 1]))
}

pub fn gen_mary(rng: &mut Rng) -> Exercise {
    let m = rng.range(2, 5);
    let i = rng.range(3, 20);
    let n = m * i + 1;
    let l = (m - 1) * i + 1;
    let (q, ans, why) = match rng.below(4) {
        0 => (format!("Un árbol ${m}$-ario completo tiene ${i}$ vértices internos. ¿Cuántos vértices tiene en total?"), n, format!("n = m i + 1 = {m} dot {i} + 1")),
        1 => (format!("Un árbol ${m}$-ario completo tiene ${i}$ vértices internos. ¿Cuántas hojas tiene?"), l, format!("l = (m - 1) i + 1 = {} dot {i} + 1", m - 1)),
        2 => (format!("Un árbol ${m}$-ario completo tiene ${n}$ vértices. ¿Cuántos son internos?"), i, format!("i = (n - 1)/m = {}/{m}", n - 1)),
        _ => (format!("Un árbol tiene ${n}$ vértices. ¿Cuántas aristas tiene?"), n - 1, format!("|E| = n - 1 = {n} - 1")),
    };
    Exercise::value(q, ans)
        .solution(format!("$ {why} = {ans} $\n\nÁrbol $m$-ario completo: cada vértice interno tiene exactamente $m$ hijos."))
        .distractors(int_distractors(ans, rng, &[n, l, i, n - 1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bst_traversals() {
        let mut t = Bst::default();
        for v in [40, 25, 60, 10, 30, 70] {
            t.insert(v);
        }
        assert_eq!(t.traversal(0), vec![40, 25, 10, 30, 60, 70]);
        assert_eq!(t.traversal(1), vec![10, 25, 30, 40, 60, 70]);
        assert_eq!(t.traversal(2), vec![10, 30, 25, 70, 60, 40]);
        assert_eq!(t.height(Some(0)), 2);
    }
}
