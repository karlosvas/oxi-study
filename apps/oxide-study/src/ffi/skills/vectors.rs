use crate::exercise::{Answer, Exercise, approx_distractors, int_distractors};
use crate::frac::Frac;
use crate::rng::Rng;

fn vec_tx(v: [i64; 3]) -> String {
    format!("({}, {}, {})", v[0], v[1], v[2])
}

fn p(v: i64) -> String {
    if v < 0 { format!("({v})") } else { v.to_string() }
}

fn random_vec(rng: &mut Rng) -> [i64; 3] {
    loop {
        let v = [rng.range(-5, 6), rng.range(-5, 6), rng.range(-4, 5)];
        if v.iter().filter(|x| **x != 0).count() >= 2 {
            return v;
        }
    }
}

pub fn gen_modulus(rng: &mut Rng) -> Exercise {
    const QUADS: [[i64; 4]; 8] = [[1, 2, 2, 3], [2, 3, 6, 7], [1, 4, 8, 9], [4, 4, 7, 9], [2, 6, 9, 11], [6, 6, 7, 11], [3, 4, 12, 13], [2, 10, 11, 15]];
    let q = *rng.pick(&QUADS);
    let mut v = [q[0], q[1], q[2]];
    rng.shuffle(&mut v);
    for x in v.iter_mut() {
        if rng.chance(0.4) {
            *x = -*x;
        }
    }
    let m = q[3];
    Exercise::value("Calcula el módulo del vector.", m)
        .math(format!("arrow(v) = {}", vec_tx(v)))
        .solution(format!(
            "Teorema de Pitágoras en tres dimensiones:\n$ |arrow(v)| = sqrt(v_x^2 + v_y^2 + v_z^2) = sqrt({}^2 + {}^2 + {}^2) = sqrt({}) = {m} $\nSu vector unitario es $hat(v) = arrow(v) / (|arrow(v)|) = ({}/{m}, {}/{m}, {}/{m})$.",
            p(v[0]),
            p(v[1]),
            p(v[2]),
            m * m,
            v[0],
            v[1],
            v[2]
        ))
        .distractors(int_distractors(m, rng, &[m * m, v.iter().map(|x| x.abs()).sum()]))
}

pub fn gen_dot(rng: &mut Rng) -> Exercise {
    let (a, b) = (random_vec(rng), random_vec(rng));
    let d: i64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let terms: Vec<String> = a.iter().zip(b).map(|(x, y)| format!("{} dot {}", p(*x), p(y))).collect();
    let note = if d == 0 { " Como da 0, los vectores son *perpendiculares*." } else { "" };
    Exercise::value("Calcula el producto escalar $arrow(u) dot arrow(v)$.", d)
        .math(format!("arrow(u) = {}, quad arrow(v) = {}", vec_tx(a), vec_tx(b)))
        .solution(format!(
            "Se multiplican las componentes una a una y se suman:\n$ arrow(u) dot arrow(v) = u_x v_x + u_y v_y + u_z v_z = {} = {d} $\n{note}",
            terms.join(" + ")
        ))
        .distractors(int_distractors(d, rng, &[-d]))
}

pub fn gen_cross(rng: &mut Rng) -> Exercise {
    let (a, b) = loop {
        let (a, b) = (random_vec(rng), random_vec(rng));
        let c = cross(a, b);
        if c.iter().any(|x| *x != 0) {
            break (a, b);
        }
    };
    let c = cross(a, b);
    let ans: Vec<Frac> = c.iter().map(|x| Frac::int(*x)).collect();
    Exercise::new("Calcula el producto vectorial $arrow(u) times arrow(v)$.", Answer::Values(ans))
        .math(format!("arrow(u) = {}, quad arrow(v) = {}", vec_tx(a), vec_tx(b)))
        .labels(&["x", "y", "z"])
        .cols(3)
        .solution(format!(
            "Es el determinante:\n$ arrow(u) times arrow(v) = mat(delim: \"|\", hat(i), hat(j), hat(k); {}, {}, {}; {}, {}, {}) $\n$ x &= u_y v_z - u_z v_y = {} dot {} - {} dot {} = {} \\ y &= u_z v_x - u_x v_z = {} dot {} - {} dot {} = {} \\ z &= u_x v_y - u_y v_x = {} dot {} - {} dot {} = {} $\nEl resultado es perpendicular a $arrow(u)$ y a $arrow(v)$.",
            a[0], a[1], a[2], b[0], b[1], b[2],
            p(a[1]), p(b[2]), p(a[2]), p(b[1]), c[0],
            p(a[2]), p(b[0]), p(a[0]), p(b[2]), c[1],
            p(a[0]), p(b[1]), p(a[1]), p(b[0]), c[2]
        ))
        .distractors(vec![
            format!("$x = {}, quad y = {}, quad z = {}$", -c[0], -c[1], -c[2]),
            format!("$x = {}, quad y = {}, quad z = {}$", c[0], -c[1], c[2]),
            format!("$x = {}, quad y = {}, quad z = {}$", a[0] * b[0], a[1] * b[1], a[2] * b[2]),
        ])
}

fn cross(a: [i64; 3], b: [i64; 3]) -> [i64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn gen_angle(rng: &mut Rng) -> Exercise {
    let (a, b) = (random_vec(rng), random_vec(rng));
    let d: i64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: i64 = a.iter().map(|x| x * x).sum();
    let nb: i64 = b.iter().map(|x| x * x).sum();
    let cos = d as f64 / ((na as f64).sqrt() * (nb as f64).sqrt());
    let ang = cos.clamp(-1.0, 1.0).acos().to_degrees();
    Exercise::approx("Calcula el ángulo que forman los dos vectores, en grados.", ang, "alpha", "°")
        .math(format!("arrow(u) = {}, quad arrow(v) = {}", vec_tx(a), vec_tx(b)))
        .solution(format!(
            "De $arrow(u) dot arrow(v) = |arrow(u)| |arrow(v)| cos alpha$:\n$ cos alpha = (arrow(u) dot arrow(v)) / (|arrow(u)| |arrow(v)|) = {d} / (sqrt({na}) dot sqrt({nb})) = {} $\n$ alpha = arccos({}) = {} degree $",
            crate::exercise::sci(cos),
            crate::exercise::sci(cos),
            crate::exercise::sci(ang)
        ))
        .distractors(approx_distractors(ang, "alpha", "°", &[0.5, 1.5, (180.0 - ang) / ang.max(1.0)]))
}

pub fn gen_derivative(rng: &mut Rng) -> Exercise {
    let a = rng.range(2, 12);
    let w = *rng.pick(&[2, 3, 5, 10, 50, 100]);
    let phase = *rng.pick(&["", " + pi/3", " + pi/2", " - pi/4"]);
    let is_cos = rng.chance(0.5);
    let arg = format!("{w} t{phase}");
    let (f, good, wrong) = if is_cos {
        (
            format!("{a} cos({arg})"),
            format!("$-{} sin({arg})$", a * w),
            [format!("${} sin({arg})$", a * w), format!("$-{a} sin({arg})$"), format!("${} cos({arg})$", a * w)],
        )
    } else {
        (
            format!("{a} sin({arg})"),
            format!("${} cos({arg})$", a * w),
            [format!("$-{} cos({arg})$", a * w), format!("${a} cos({arg})$"), format!("$-{} sin({arg})$", a * w)],
        )
    };
    let mut opts: Vec<String> = wrong.to_vec();
    opts.push(good.clone());
    rng.shuffle(&mut opts);
    let idx = opts.iter().position(|o| *o == good).unwrap_or(0);
    Exercise::choice_owned("¿Cuál es la derivada $f'(t)$?", opts, idx).math(format!("f(t) = {f}")).solution(format!(
        "Las dos derivadas que hay que saber:\n$ (A cos(omega t + phi))' = -A omega sin(omega t + phi) \\ (A sin(omega t + phi))' = A omega cos(omega t + phi) $\nAquí $A = {a}$ y $omega = {w}$, así que $f'(t) = $ {good}."
    ))
}
