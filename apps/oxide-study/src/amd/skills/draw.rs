const R: f64 = 9.5;

pub fn circle_layout(n: usize, radius: f64, cx: f64, cy: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let t = -std::f64::consts::FRAC_PI_2 + i as f64 * std::f64::consts::TAU / n as f64;
            (cx + radius * t.cos(), cy + radius * t.sin())
        })
        .collect()
}

fn edge(a: (f64, f64), b: (f64, f64), color: &str) -> String {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    let (ux, uy) = (dx / len * R, dy / len * R);
    format!(
        "#place(line(start: ({:.1}pt, {:.1}pt), end: ({:.1}pt, {:.1}pt), stroke: 0.9pt + {color}))",
        a.0 + ux,
        a.1 + uy,
        b.0 - ux,
        b.1 - uy
    )
}

fn node(p: (f64, f64), label: &str, color: &str) -> String {
    format!(
        "#place(dx: {:.1}pt, dy: {:.1}pt, circle(radius: {R}pt, stroke: 0.9pt + {color}, inset: 0pt, align(center + horizon, text(size: 0.85em)[${label}$])))",
        p.0 - R,
        p.1 - R
    )
}

pub fn picture(w: f64, h: f64, pos: &[(f64, f64)], edges: &[(usize, usize)], labels: &[String], highlight: &[usize]) -> String {
    let mut parts: Vec<String> = edges.iter().map(|(a, b)| edge(pos[*a], pos[*b], "ink")).collect();
    for (i, p) in pos.iter().enumerate() {
        parts.push(node(*p, &labels[i], if highlight.contains(&i) { "accent" } else { "ink" }));
    }
    format!("box(width: {w:.0}pt, height: {h:.0}pt)[\n{}\n]", parts.join("\n"))
}

pub fn graph(n: usize, edges: &[(usize, usize)], labels: &[String]) -> String {
    let pos = circle_layout(n, 48.0, 60.0, 60.0);
    picture(120.0, 120.0, &pos, edges, labels, &[])
}
