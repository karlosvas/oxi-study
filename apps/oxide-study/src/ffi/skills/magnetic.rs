use crate::exercise::{Exercise, approx_distractors};
use crate::rng::Rng;

use super::{capital, MP, ME, MU0, QE, deg, n, nu, pick, u};

pub fn gen_sources(rng: &mut Rng) -> Exercise {
    let i = pick(rng, &[0.5, 1.0, 2.0, 3.0, 5.0, 10.0, 20.0]);
    if rng.chance(0.5) {
        let r_cm = pick(rng, &[1.0, 2.0, 5.0, 10.0, 20.0]);
        let r = r_cm / 100.0;
        let b = MU0 * i / (2.0 * std::f64::consts::PI * r);
        Exercise::approx("Calcula el campo magnético que crea un hilo recto e indefinido a esa distancia, en teslas.", b, "B", "T")
            .math(format!("I = {} {}, quad r = {} {}", n(i), u("A"), n(r_cm), u("cm")))
            .solution(format!(
                "Hilo indefinido (ley de Biot-Savart o de Ampère):\n$ B = (mu_0 I)/(2 pi r) = (4 pi dot 10^(-7) dot {})/(2 pi dot {}) = (2 dot 10^(-7) dot {})/({}) = {} $\nLas líneas de campo son circunferencias alrededor del hilo; el sentido lo da la *regla de la mano derecha* (pulgar en el sentido de $I$).",
                n(i),
                n(r),
                n(i),
                n(r),
                nu(b, "T")
            ))
            .distractors(approx_distractors(b, "B", "T", &[2.0 * std::f64::consts::PI, 0.5, 100.0, std::f64::consts::PI]))
    } else {
        let turns = pick(rng, &[100.0, 200.0, 500.0, 1000.0, 2000.0]);
        let l_cm = pick(rng, &[10.0, 20.0, 25.0, 40.0, 50.0]);
        let l = l_cm / 100.0;
        let b = MU0 * turns * i / l;
        Exercise::approx("Calcula el campo magnético en el interior del solenoide, en teslas.", b, "B", "T")
            .math(format!("N = {} \"espiras\", quad L = {} {}, quad I = {} {}", n(turns), n(l_cm), u("cm"), n(i), u("A")))
            .solution(format!(
                "Dentro de un solenoide largo el campo es uniforme y vale:\n$ B = mu_0 (N I)/L = 4 pi dot 10^(-7) dot ({} dot {})/({}) = {} $\nSolo depende de las espiras *por unidad de longitud*, $n = N/L$.",
                n(turns),
                n(i),
                n(l),
                nu(b, "T")
            ))
            .distractors(approx_distractors(b, "B", "T", &[1.0 / (4.0 * std::f64::consts::PI), 0.01, 100.0, 2.0]))
    }
}

pub fn gen_lorentz(rng: &mut Rng) -> Exercise {
    let electron = rng.chance(0.5);
    let v = pick(rng, &[1e5, 2e5, 5e5, 1e6, 2e6, 3e6]);
    let b = pick(rng, &[0.01, 0.05, 0.1, 0.2, 0.5, 1.0, 1.5]);
    let th = deg(rng);
    let f = QE * v * b * th.to_radians().sin();
    let who = if electron { "un electrón" } else { "un protón" };
    Exercise::approx(
        format!("Calcula el módulo de la fuerza magnética sobre {who} que entra en el campo con la velocidad indicada, en newtons."),
        f,
        "F",
        "N",
    )
    .math(format!("v = {} {}, quad B = {} {}, quad theta = {th} degree", n(v), u("m/s"), n(b), u("T")))
    .solution(format!(
        "*Fuerza de Lorentz:* $arrow(F) = q arrow(v) times arrow(B)$, de módulo\n$ F = |q| v B sin theta = \"1,6\" dot 10^(-19) dot {} dot {} dot sin {th} degree = {} $\nEs perpendicular a $arrow(v)$ y a $arrow(B)$, así que *no cambia la rapidez* de la partícula, solo su dirección. {}",
        n(v),
        n(b),
        nu(f, "N"),
        if electron { "Al ser negativa la carga, el sentido es el contrario al de $arrow(v) times arrow(B)$." } else { "" }
    ))
    .distractors(approx_distractors(f, "F", "N", &[1.0 / th.to_radians().sin().max(0.5), 0.5, 10.0, 0.1]))
}

pub fn gen_radius(rng: &mut Rng) -> Exercise {
    let electron = rng.chance(0.5);
    let (m, who, mtx) = if electron { (ME, "un electrón", "\"9,11\" dot 10^(-31)") } else { (MP, "un protón", "\"1,67\" dot 10^(-27)") };
    let v = pick(rng, &[1e5, 5e5, 1e6, 2e6, 5e6]);
    let b = pick(rng, &[0.001, 0.005, 0.01, 0.05, 0.1, 0.5]);
    let r = m * v / (QE * b);
    Exercise::approx(
        format!("{} entra perpendicularmente en un campo magnético uniforme. Calcula el radio de la circunferencia que describe, en metros.", capital(who)),
        r,
        "r",
        "m",
    )
    .math(format!("v = {} {}, quad B = {} {}", n(v), u("m/s"), n(b), u("T")))
    .solution(format!(
        "La fuerza magnética hace de fuerza centrípeta:\n$ |q| v B = m v^2 / r quad => quad r = (m v)/(|q| B) = ({mtx} dot {})/(\"1,6\" dot 10^(-19) dot {}) = {} $\nEl periodo, $T = (2 pi m)/(|q| B)$, no depende de la velocidad (base del ciclotrón).",
        n(v),
        n(b),
        nu(r, "m")
    ))
    .distractors(approx_distractors(r, "r", "m", &[1836.0, 1.0 / 1836.0, 2.0, 0.5]))
}

pub fn gen_wire_force(rng: &mut Rng) -> Exercise {
    let i = pick(rng, &[1.0, 2.0, 4.0, 5.0, 8.0, 10.0]);
    let l_cm = pick(rng, &[5.0, 10.0, 20.0, 30.0, 50.0]);
    let b = pick(rng, &[0.05, 0.1, 0.2, 0.4, 0.5, 0.8]);
    let th = deg(rng);
    let l = l_cm / 100.0;
    let f = i * l * b * th.to_radians().sin();
    Exercise::approx("Un conductor recto por el que circula corriente está dentro de un campo magnético uniforme. Calcula la fuerza que sufre, en newtons.", f, "F", "N")
        .math(format!("I = {} {}, quad L = {} {}, quad B = {} {}, quad theta = {th} degree", n(i), u("A"), n(l_cm), u("cm"), n(b), u("T")))
        .solution(format!(
            "$arrow(F) = I arrow(L) times arrow(B)$, donde $arrow(L)$ apunta en el sentido de la corriente:\n$ F = I L B sin theta = {} dot {} dot {} dot sin {th} degree = {} $",
            n(i),
            n(l),
            n(b),
            nu(f, "N")
        ))
        .distractors(approx_distractors(f, "F", "N", &[100.0, 1.0 / th.to_radians().sin().max(0.5), 0.5, 2.0]))
}

pub fn gen_flux(rng: &mut Rng) -> Exercise {
    let b = pick(rng, &[0.02, 0.05, 0.1, 0.2, 0.5, 0.8]);
    let side_cm = pick(rng, &[5.0, 10.0, 20.0, 30.0]);
    let turns = pick(rng, &[1.0, 10.0, 50.0, 100.0]);
    let th = pick(rng, &[0.0, 30.0, 45.0, 60.0]);
    let s = (side_cm / 100.0).powi(2);
    let phi = turns * b * s * th.to_radians().cos();
    Exercise::approx(
        "Una bobina cuadrada está en un campo magnético uniforme; $theta$ es el ángulo entre $arrow(B)$ y la normal a la espira. Calcula el flujo total que la atraviesa, en webers.",
        phi,
        "Phi",
        "Wb",
    )
    .math(format!("B = {} {}, quad \"lado\" = {} {}, quad N = {}, quad theta = {th} degree", n(b), u("T"), n(side_cm), u("cm"), n(turns)))
    .solution(format!(
        "$S = {} upright(\"m²\")$.\n$ Phi = N arrow(B) dot arrow(S) = N B S cos theta = {} dot {} dot {} dot cos {th} degree = {} $\nEl flujo es máximo cuando $arrow(B)$ es perpendicular a la espira ($theta = 0$) y nulo si es paralelo a ella.",
        n(s),
        n(turns),
        n(b),
        n(s),
        nu(phi, "Wb")
    ))
    .distractors(approx_distractors(phi, "Phi", "Wb", &[1.0 / turns.max(2.0), 1e4, 0.5, 4.0]))
}

pub fn gen_faraday(rng: &mut Rng) -> Exercise {
    let turns = pick(rng, &[10.0, 50.0, 100.0, 200.0, 500.0]);
    let a_cm2 = pick(rng, &[10.0, 20.0, 50.0, 100.0]);
    let (b0, b1) = (pick(rng, &[0.0, 0.1, 0.2]), pick(rng, &[0.4, 0.5, 0.8, 1.0]));
    let dt = pick(rng, &[0.01, 0.05, 0.1, 0.2, 0.5]);
    let a = a_cm2 * 1e-4;
    let dphi = (b1 - b0) * a;
    let emf = turns * dphi / dt;
    Exercise::approx(
        "El campo perpendicular a una bobina pasa de $B_0$ a $B_1$ de manera uniforme. Calcula el módulo de la fuerza electromotriz inducida, en voltios.",
        emf,
        "epsilon",
        "V",
    )
    .math(format!(
        "N = {}, quad S = {} {}, quad B_0 = {} {} -> B_1 = {} {}, quad Delta t = {} {}",
        n(turns),
        n(a_cm2),
        u("cm^2"),
        n(b0),
        u("T"),
        n(b1),
        u("T"),
        n(dt),
        u("s")
    ))
    .solution(format!(
        "*Ley de Faraday-Lenz:* $epsilon = -N (Delta Phi)/(Delta t)$.\n$ Delta Phi = (B_1 - B_0) S = {} dot {} = {} \\ |epsilon| = N (Delta Phi)/(Delta t) = {} dot ({})/({}) = {} $\nEl signo menos (Lenz) dice que la corriente inducida se *opone* al cambio de flujo.",
        n(b1 - b0),
        n(a),
        nu(dphi, "Wb"),
        n(turns),
        n(dphi),
        n(dt),
        nu(emf, "V")
    ))
    .distractors(approx_distractors(emf, "epsilon", "V", &[1.0 / turns, 1e4, b1 / (b1 - b0), dt]))
}

pub fn gen_lr(rng: &mut Rng) -> Exercise {
    let l_mh = pick(rng, &[10.0, 20.0, 50.0, 100.0, 200.0, 500.0]);
    let r = pick(rng, &[5.0, 10.0, 20.0, 50.0, 100.0]);
    let v = pick(rng, &[6.0, 9.0, 12.0, 24.0]);
    let l = l_mh / 1000.0;
    let tau = l / r;
    let data = format!("L = {} {}, quad R = {} upright(\"Ω\"), quad V = {} {}", n(l_mh), u("mH"), n(r), n(v), u("V"));
    if rng.chance(0.5) {
        Exercise::approx("Se cierra el interruptor de un circuito LR serie. Calcula la constante de tiempo, en segundos.", tau, "tau", "s")
            .math(data)
            .solution(format!(
                "$ tau = L / R = ({})/({}) = {} $\nLa corriente crece como $I(t) = V/R (1 - e^(-t slash tau))$: en un $tau$ llega al 63 % de su valor final y tras unos $5 tau$ se considera estable.",
                n(l),
                n(r),
                nu(tau, "s")
            ))
            .distractors(approx_distractors(tau, "tau", "s", &[r * r, 1000.0, 0.001, 2.0]))
    } else {
        let i = v / r * (1.0 - (-1.0f64).exp());
        Exercise::approx("Se cierra el interruptor de un circuito LR serie. ¿Qué corriente circula al cabo de un tiempo $t = tau$? En amperios.", i, "I", "A")
            .math(data)
            .solution(format!(
                "$ I(t) = V/R (1 - e^(-t slash tau)) quad => quad I(tau) = {} / {} dot (1 - e^(-1)) = {} dot \"0,632\" = {} $",
                n(v),
                n(r),
                n(v / r),
                nu(i, "A")
            ))
            .distractors(approx_distractors(i, "I", "A", &[1.0 / 0.632, 0.368 / 0.632, 0.5, 2.0]))
    }
}

pub fn gen_energy(rng: &mut Rng) -> Exercise {
    let l_mh = pick(rng, &[5.0, 10.0, 50.0, 100.0, 250.0, 500.0]);
    let i = pick(rng, &[0.5, 1.0, 2.0, 3.0, 4.0, 5.0]);
    let l = l_mh / 1000.0;
    let e = 0.5 * l * i * i;
    Exercise::approx("Calcula la energía almacenada en el campo magnético de la bobina, en julios.", e, "E", "J")
        .math(format!("L = {} {}, quad I = {} {}", n(l_mh), u("mH"), n(i), u("A")))
        .solution(format!(
            "$ E = 1/2 L I^2 = 1/2 dot {} dot {}^2 = {} $\nEs la expresión gemela de la del condensador, $E = 1/2 C V^2$.",
            n(l),
            n(i),
            nu(e, "J")
        ))
        .distractors(approx_distractors(e, "E", "J", &[2.0, 1.0 / i, 1000.0, 0.5]))
}
