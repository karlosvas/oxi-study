use crate::exercise::{Exercise, approx_distractors};
use crate::rng::Rng;

use super::{capital, E0, G, K, n, nu, pick, u};

const MEDIA: [(&str, f64); 4] = [("el vacío", 1.0), ("el aire", 1.0), ("cuarzo", 4.5), ("papel", 3.7)];

fn charge(rng: &mut Rng) -> f64 {
    let v = rng.nonzero(-9, 9) as f64;
    if rng.chance(0.3) { v + 0.5 * v.signum() } else { v }
}

pub fn gen_coulomb(rng: &mut Rng) -> Exercise {
    let (q1, q2) = (charge(rng), charge(rng));
    let r_cm = pick(rng, &[5.0, 8.0, 10.0, 12.0, 15.0, 20.0, 25.0, 30.0, 40.0, 50.0]);
    let (medium, er) = if rng.chance(0.3) { MEDIA[rng.below(4)] } else { MEDIA[0] };
    let r = r_cm / 100.0;
    let f = K / er * (q1 * 1e-6).abs() * (q2 * 1e-6).abs() / (r * r);
    let kind = if q1 * q2 > 0.0 { "*repulsiva* (cargas del mismo signo)" } else { "*atractiva* (cargas de signo contrario)" };
    let keff = if er == 1.0 {
        "K = 9 dot 10^9 upright(\"N m\"^2 slash \"C\"^2)".to_string()
    } else {
        format!("K_\"ef\" = K / epsilon_r = (9 dot 10^9) / {} = {}", n(er), n(K / er))
    };
    Exercise::approx(format!("Calcula el módulo de la fuerza entre las dos cargas, situadas en {medium}, en newtons."), f, "F", "N")
        .math(format!("q_1 = {} {}, quad q_2 = {} {}, quad r = {} {}", n(q1), u("μC"), n(q2), u("μC"), n(r_cm), u("cm")))
        .solution(format!(
            "Pasa todo al SI: $q_1 = {} upright(\"C\")$, $q_2 = {} upright(\"C\")$, $r = {} upright(\"m\")$.\n\n${keff}$\n\n*Ley de Coulomb:*\n$ F = K (|q_1 q_2|)/r^2 = {} dot ({} dot {})/({})^2 = {} $\nLa fuerza es {kind}.",
            n(q1 * 1e-6),
            n(q2 * 1e-6),
            n(r),
            n(K / er),
            n((q1 * 1e-6).abs()),
            n((q2 * 1e-6).abs()),
            n(r),
            nu(f, "N")
        ))
        .distractors(approx_distractors(f, "F", "N", &[10.0, 0.1, 100.0, r]))
}

pub fn gen_field_point(rng: &mut Rng) -> Exercise {
    let q = charge(rng);
    let r = pick(rng, &[0.1, 0.2, 0.3, 0.5, 0.8, 1.0, 1.5, 2.0, 3.0]);
    let e = K * (q * 1e-9).abs() / (r * r);
    let dir = if q > 0.0 { "hacia fuera de la carga (es positiva)" } else { "hacia la carga (es negativa)" };
    Exercise::approx("Calcula el módulo del campo eléctrico que crea la carga a esa distancia, en N/C.", e, "E", "N/C")
        .math(format!("q = {} {}, quad r = {} {}", n(q), u("nC"), n(r), u("m")))
        .solution(format!(
            "$q = {} upright(\"C\")$.\n$ E = K (|q|)/r^2 = 9 dot 10^9 dot ({})/({})^2 = {} $\nEl campo apunta {dir}.",
            n(q * 1e-9),
            n((q * 1e-9).abs()),
            n(r),
            nu(e, "N/C")
        ))
        .distractors(approx_distractors(e, "E", "N/C", &[r, 1.0 / r, 10.0, 0.1]))
}

pub fn gen_superposition(rng: &mut Rng) -> Exercise {
    let (q1, q2) = (charge(rng), charge(rng));
    let d = pick(rng, &[10.0, 20.0, 30.0, 40.0]);
    let x = if rng.chance(0.5) { d * pick(rng, &[0.25, 0.5, 0.75]) } else { d + pick(rng, &[5.0, 10.0, 20.0]) };
    let contrib = |q: f64, xi: f64| -> f64 {
        let dx = (x - xi) / 100.0;
        K * q * 1e-9 * dx.signum() / (dx * dx)
    };
    let (e1, e2) = (contrib(q1, 0.0), contrib(q2, d));
    let total = e1 + e2;
    let sign = |v: f64| if v >= 0.0 { "hacia $+x$" } else { "hacia $-x$" };
    let sum = if e2 < 0.0 { format!("{} - {}", n(e1), n(-e2)) } else { format!("{} + {}", n(e1), n(e2)) };
    Exercise::approx(
        "Dos cargas están sobre el eje $x$: $q_1$ en el origen y $q_2$ en $x = d$. Calcula la componente $E_x$ del campo total en el punto $P$ (con su signo), en N/C.",
        total,
        "E_x",
        "N/C",
    )
    .math(format!("q_1 = {} {}, quad q_2 = {} {}, quad d = {} {}, quad x_P = {} {}", n(q1), u("nC"), n(q2), u("nC"), n(d), u("cm"), n(x), u("cm")))
    .solution(format!(
        "*Superposición*: el campo total es la suma vectorial de los campos de cada carga, $arrow(E) = arrow(E)_1 + arrow(E)_2$.\n\nDistancias: $r_1 = {} upright(\"m\")$, $r_2 = {} upright(\"m\")$.\n$ E_1 = K (|q_1|)/r_1^2 = {} $\n{}.\n$ E_2 = K (|q_2|)/r_2^2 = {} $\n{}.\n\nUna carga positiva empuja hacia fuera de ella y una negativa tira hacia ella. Sumando con signo:\n$ E_x = {sum} = {} $",
        n((x / 100.0).abs()),
        n(((x - d) / 100.0).abs()),
        nu(e1.abs(), "N/C"),
        capital(sign(e1)),
        nu(e2.abs(), "N/C"),
        capital(sign(e2)),
        nu(total, "N/C")
    ))
    .distractors(approx_distractors(total, "E_x", "N/C", &[-1.0, (e1 - e2) / total, e1 / total, e2 / total]))
}

pub fn gen_balance(rng: &mut Rng) -> Exercise {
    let m_mg = pick(rng, &[0.5, 1.0, 2.0, 2.5, 4.0, 5.0, 8.0, 10.0]);
    let q_uc = pick(rng, &[0.5, 1.0, 2.0, 3.0, 4.0, 5.0]);
    let m = m_mg * 1e-6;
    let q = q_uc * 1e-6;
    let e = m * G / q;
    Exercise::approx(
        "Una partícula cargada positivamente queda en reposo en un campo eléctrico vertical hacia arriba. ¿Qué módulo tiene el campo, en N/C? Usa $g = \"9,8\" upright(\"m/s²\")$.",
        e,
        "E",
        "N/C",
    )
    .math(format!("m = {} {}, quad q = {} {}", n(m_mg), u("mg"), n(q_uc), u("μC")))
    .solution(format!(
        "En equilibrio la fuerza eléctrica compensa al peso (segunda ley de Newton con $sum F = 0$):\n$ q E = m g quad => quad E = (m g)/q = ({} dot \"9,8\")/({}) = {} $",
        nu(m, "kg"),
        nu(q, "C"),
        nu(e, "N/C")
    ))
    .distractors(approx_distractors(e, "E", "N/C", &[1.0 / G, 1000.0, 0.001, 10.0]))
}

pub fn gen_potential(rng: &mut Rng) -> Exercise {
    let (q1, q2) = (charge(rng), charge(rng));
    let (r1, r2) = (pick(rng, &[0.1, 0.2, 0.3, 0.5, 1.0]), pick(rng, &[0.15, 0.25, 0.4, 0.6, 1.2]));
    let (v1, v2) = (K * q1 * 1e-9 / r1, K * q2 * 1e-9 / r2);
    let v = v1 + v2;
    Exercise::approx("Calcula el potencial eléctrico total en el punto $P$, en voltios.", v, "V", "V")
        .math(format!(
            "q_1 = {} {} \"a\" {} {} \"de\" P, quad q_2 = {} {} \"a\" {} {} \"de\" P",
            n(q1),
            u("nC"),
            n(r1),
            u("m"),
            n(q2),
            u("nC"),
            n(r2),
            u("m")
        ))
        .solution(format!(
            "El potencial es un *escalar*: se suman los potenciales de cada carga *con su signo*.\n$ V_1 = K q_1 / r_1 = (9 dot 10^9 dot ({}))/({}) = {} \\ V_2 = K q_2 / r_2 = (9 dot 10^9 dot ({}))/({}) = {} \\ V = V_1 + V_2 = {} $",
            n(q1 * 1e-9),
            n(r1),
            nu(v1, "V"),
            n(q2 * 1e-9),
            n(r2),
            nu(v2, "V"),
            nu(v, "V")
        ))
        .distractors(approx_distractors(v, "V", "V", &[(v1.abs() + v2.abs()) / v, (v1 - v2) / v, -1.0]))
}

pub fn gen_energy(rng: &mut Rng) -> Exercise {
    let (q1, q2) = (charge(rng), charge(rng));
    let r_cm = pick(rng, &[2.0, 5.0, 10.0, 20.0, 30.0]);
    let r = r_cm / 100.0;
    let uu = K * q1 * 1e-6 * q2 * 1e-6 / r;
    let sign = if uu > 0.0 {
        "Es positiva: cargas del mismo signo, hay que hacer trabajo para acercarlas."
    } else {
        "Es negativa: cargas de signo contrario, el sistema está «ligado»."
    };
    Exercise::approx("Calcula la energía potencial electrostática del par de cargas, en julios (con su signo).", uu, "U", "J")
        .math(format!("q_1 = {} {}, quad q_2 = {} {}, quad r = {} {}", n(q1), u("μC"), n(q2), u("μC"), n(r_cm), u("cm")))
        .solution(format!(
            "$ U = K (q_1 q_2)/r = 9 dot 10^9 dot (({}) dot ({}))/({}) = {} $\n{sign} Es también el trabajo que hace falta para traer una carga desde el infinito hasta esa distancia de la otra.",
            n(q1 * 1e-6),
            n(q2 * 1e-6),
            n(r),
            nu(uu, "J")
        ))
        .distractors(approx_distractors(uu, "U", "J", &[-1.0, 1.0 / r, r, 1000.0]))
}

pub fn gen_capacitor(rng: &mut Rng) -> Exercise {
    let a_cm2 = pick(rng, &[10.0, 25.0, 50.0, 100.0, 200.0, 400.0]);
    let d_mm = pick(rng, &[0.1, 0.2, 0.5, 1.0, 2.0]);
    let (medium, er) = if rng.chance(0.5) { ("aire", 1.0) } else { MEDIA[2 + rng.below(2)] };
    let v = pick(rng, &[5.0, 9.0, 12.0, 24.0, 100.0]);
    let a = a_cm2 * 1e-4;
    let d = d_mm * 1e-3;
    let c = E0 * er * a / d;
    let data = format!("A = {} {}, quad d = {} {}, quad epsilon_r = {} \"({medium})\", quad V = {} {}", n(a_cm2), u("cm^2"), n(d_mm), u("mm"), n(er), n(v), u("V"));
    let base = format!(
        "Pasa al SI: $A = {} upright(\"m²\")$, $d = {} upright(\"m\")$.\n$ C = epsilon_0 epsilon_r A / d = (\"8,85\" dot 10^(-12) dot {} dot {})/({}) = {} $",
        n(a),
        n(d),
        n(er),
        n(a),
        n(d),
        nu(c, "F")
    );
    match rng.below(3) {
        0 => Exercise::approx("Calcula la capacidad del condensador plano, en faradios.", c, "C", "F")
            .math(data)
            .solution(base)
            .distractors(approx_distractors(c, "C", "F", &[1e-4, 1e3, 1.0 / er, 1e2])),
        1 => {
            let q = c * v;
            Exercise::approx("Calcula la carga que almacena el condensador plano, en culombios.", q, "Q", "C")
                .math(data)
                .solution(format!("{base}\n$ Q = C V = {} dot {} = {} $", n(c), n(v), nu(q, "C")))
                .distractors(approx_distractors(q, "Q", "C", &[1.0 / v, 1e-4, 1e3, 0.5]))
        }
        _ => {
            let w = 0.5 * c * v * v;
            Exercise::approx("Calcula la energía almacenada en el condensador plano, en julios.", w, "E", "J")
                .math(data)
                .solution(format!("{base}\n$ E = 1/2 C V^2 = 1/2 dot {} dot {}^2 = {} $", n(c), n(v), nu(w, "J")))
                .distractors(approx_distractors(w, "E", "J", &[2.0, 1.0 / v, 0.5, 1e3]))
        }
    }
}
