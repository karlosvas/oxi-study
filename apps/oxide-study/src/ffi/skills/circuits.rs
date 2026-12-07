use std::f64::consts::PI;

use crate::exercise::{Exercise, approx_distractors};
use crate::rng::Rng;

use super::{n, nu, pick, u};

const MATERIALS: [(&str, f64); 4] = [("cobre", 1.71e-8), ("aluminio", 2.82e-8), ("wolframio", 5.6e-8), ("nicrom", 1.0e-6)];

pub fn gen_resistivity(rng: &mut Rng) -> Exercise {
    let (metal, rho) = MATERIALS[rng.below(MATERIALS.len())];
    let l = pick(rng, &[0.5, 1.0, 2.0, 5.0, 10.0, 50.0, 100.0]);
    let d_mm = pick(rng, &[0.2, 0.5, 1.0, 2.0]);
    let r_m = d_mm / 2000.0;
    let a = PI * r_m * r_m;
    let r = rho * l / a;
    Exercise::approx(format!("Calcula la resistencia de un hilo de {metal} de sección circular, en ohmios."), r, "R", "Ω")
        .math(format!("rho = {} upright(\"Ω\") dot upright(\"m\"), quad L = {} {}, quad diameter = {} {}", n(rho), n(l), u("m"), n(d_mm), u("mm")))
        .solution(format!(
            "Sección: radio $r = {} upright(\"m\")$, así que $A = pi r^2 = {} upright(\"m²\")$.\n$ R = rho L / A = ({} dot {})/({}) = {} upright(\"Ω\") $\nDoble de largo, doble de resistencia; doble de diámetro, la cuarta parte.",
            n(r_m),
            n(a),
            n(rho),
            n(l),
            n(a),
            n(r)
        ))
        .distractors(approx_distractors(r, "R", "Ω", &[0.25, 4.0, 1e6, 1e-6]))
}

fn par(a: f64, b: f64) -> f64 {
    a * b / (a + b)
}

pub fn gen_req(rng: &mut Rng) -> Exercise {
    let r1 = pick(rng, &[10.0, 22.0, 47.0, 100.0, 150.0]);
    let r2 = pick(rng, &[20.0, 30.0, 60.0, 120.0, 220.0]);
    let r3 = pick(rng, &[20.0, 40.0, 60.0, 180.0, 330.0]);
    let (shape, req, steps) = if rng.chance(0.5) {
        let p = par(r2, r3);
        (
            "R_1 + (R_2 parallel R_3)",
            r1 + p,
            format!(
                "Primero el paralelo: $R_2 parallel R_3 = (R_2 R_3)/(R_2 + R_3) = ({} dot {})/({} + {}) = {} upright(\"Ω\")$.\nLuego en serie con $R_1$: $R_\"eq\" = {} + {} = {} upright(\"Ω\")$.",
                n(r2),
                n(r3),
                n(r2),
                n(r3),
                n(p),
                n(r1),
                n(p),
                n(r1 + p)
            ),
        )
    } else {
        let s = r1 + r2;
        (
            "(R_1 + R_2) parallel R_3",
            par(s, r3),
            format!(
                "Primero la serie: $R_1 + R_2 = {} upright(\"Ω\")$.\nLuego en paralelo con $R_3$: $R_\"eq\" = ({} dot {})/({} + {}) = {} upright(\"Ω\")$.",
                n(s),
                n(s),
                n(r3),
                n(s),
                n(r3),
                n(par(s, r3))
            ),
        )
    };
    Exercise::approx("Calcula la resistencia equivalente de la asociación, en ohmios.", req, "R_\"eq\"", "Ω")
        .math(format!("{shape}, quad R_1 = {} upright(\"Ω\"), quad R_2 = {} upright(\"Ω\"), quad R_3 = {} upright(\"Ω\")", n(r1), n(r2), n(r3)))
        .solution(format!("*Serie:* se suman. *Paralelo:* se suman las inversas, $1/R_\"eq\" = 1/R_a + 1/R_b$.\n\n{steps}"))
        .distractors(approx_distractors(req, "R_\"eq\"", "Ω", &[(r1 + r2 + r3) / req, par(par(r1, r2), r3) / req, 0.5, 2.0]))
}

pub fn gen_ohm(rng: &mut Rng) -> Exercise {
    let v = pick(rng, &[1.5, 3.3, 5.0, 9.0, 12.0, 24.0, 230.0]);
    let r = pick(rng, &[10.0, 47.0, 100.0, 220.0, 470.0, 1000.0]);
    let i = v / r;
    let p = v * i;
    match rng.below(3) {
        0 => Exercise::approx("Calcula la intensidad que circula por la resistencia, en amperios.", i, "I", "A")
            .math(format!("V = {} {}, quad R = {} upright(\"Ω\")", n(v), u("V"), n(r)))
            .solution(format!("*Ley de Ohm:* $V = I R$.\n$ I = V / R = {} / {} = {} $", n(v), n(r), nu(i, "A")))
            .distractors(approx_distractors(i, "I", "A", &[r * r, 1000.0, 0.001, 2.0])),
        1 => Exercise::approx("Calcula la potencia que disipa la resistencia, en vatios.", p, "P", "W")
            .math(format!("V = {} {}, quad R = {} upright(\"Ω\")", n(v), u("V"), n(r)))
            .solution(format!(
                "$ P = V I = V^2 / R = {}^2 / {} = {} $\n(También $P = I^2 R$, con $I = {} upright(\"A\")$.)",
                n(v),
                n(r),
                nu(p, "W"),
                n(i)
            ))
            .distractors(approx_distractors(p, "P", "W", &[1.0 / v, r / v, 2.0, 0.5])),
        _ => Exercise::approx("Por una resistencia circula la corriente indicada y disipa la potencia dada. ¿Qué tensión hay entre sus extremos? En voltios.", v, "V", "V")
            .math(format!("I = {}, quad P = {}", nu(i, "A"), nu(p, "W")))
            .solution(format!("$ P = V I quad => quad V = P / I = ({})/({}) = {} $ \nY $R = V / I = {} upright(\"Ω\")$.", n(p), n(i), nu(v, "V"), n(r)))
            .distractors(approx_distractors(v, "V", "V", &[i, 1.0 / v, 2.0, 0.5])),
    }
}

pub fn gen_node(rng: &mut Rng) -> Exercise {
    let v1 = pick(rng, &[6.0, 9.0, 10.0, 12.0, 15.0]);
    let v2 = pick(rng, &[3.0, 4.5, 5.0, 6.0, 9.0]);
    let r1 = pick(rng, &[2.0, 4.0, 5.0, 10.0]);
    let r2 = pick(rng, &[2.0, 3.0, 6.0, 10.0]);
    let r3 = pick(rng, &[4.0, 5.0, 8.0, 10.0, 20.0]);
    let g = 1.0 / r1 + 1.0 / r2 + 1.0 / r3;
    let va = (v1 / r1 + v2 / r2) / g;
    let i3 = va / r3;
    let i1 = (v1 - va) / r1;
    let i2 = (v2 - va) / r2;
    Exercise::approx(
        "Entre los nudos $A$ y $B$ hay tres ramas en paralelo: la 1 con una fuente $V_1$ y $R_1$, la 2 con una fuente $V_2$ y $R_2$, y la 3 con solo $R_3$. Los polos positivos de las fuentes van a $A$. Calcula la corriente por $R_3$, en amperios.",
        i3,
        "I_3",
        "A",
    )
    .math(format!("V_1 = {} {}, quad R_1 = {} upright(\"Ω\"), quad V_2 = {} {}, quad R_2 = {} upright(\"Ω\"), quad R_3 = {} upright(\"Ω\")", n(v1), u("V"), n(r1), n(v2), u("V"), n(r2), n(r3)))
    .solution(format!(
        "Toma $V_B = 0$ y llama $V_A$ a la tensión del nudo $A$. Cada rama aporta $I_k = (V_k - V_A)/R_k$ y la 3 saca $I_3 = V_A / R_3$.\n\n*Ley de nudos* (lo que entra sale): $I_1 + I_2 = I_3$\n$ (V_1 - V_A)/R_1 + (V_2 - V_A)/R_2 = V_A / R_3 $\nDespejando:\n$ V_A = (V_1 slash R_1 + V_2 slash R_2)/(1 slash R_1 + 1 slash R_2 + 1 slash R_3) = {} $\n$ I_3 = V_A / R_3 = {} $\nY en las otras ramas, $I_1 = {}$ e $I_2 = {}$.\nUna corriente negativa significa que circula en sentido contrario al supuesto.",
        nu(va, "V"),
        nu(i3, "A"),
        nu(i1, "A"),
        nu(i2, "A")
    ))
    .distractors(approx_distractors(i3, "I_3", "A", &[(v1 + v2) / r3 / i3, v1 / r3 / i3, 0.5, 2.0]))
}

pub fn gen_rc(rng: &mut Rng) -> Exercise {
    let r_k = pick(rng, &[1.0, 2.2, 4.7, 10.0, 47.0, 100.0]);
    let c_uf = pick(rng, &[1.0, 2.2, 10.0, 47.0, 100.0, 470.0]);
    let v = pick(rng, &[5.0, 9.0, 12.0]);
    let r = r_k * 1e3;
    let c = c_uf * 1e-6;
    let tau = r * c;
    let data = format!("R = {} {}, quad C = {} {}, quad V = {} {}", n(r_k), u("kΩ"), n(c_uf), u("μF"), n(v), u("V"));
    match rng.below(3) {
        0 => Exercise::approx("Un condensador descargado se conecta a una fuente a través de una resistencia. Calcula la constante de tiempo del circuito, en segundos.", tau, "tau", "s")
            .math(data)
            .solution(format!(
                "$ tau = R C = {} dot {} = {} $\nEn $t = tau$ el condensador tiene el 63 % de su carga final; tras $5 tau$ se considera cargado.",
                nu(r, "Ω"),
                nu(c, "F"),
                nu(tau, "s")
            ))
            .distractors(approx_distractors(tau, "tau", "s", &[1e3, 1e-3, 1e6, 0.5])),
        1 => {
            let i0 = v / r;
            Exercise::approx("Un condensador descargado se conecta a una fuente a través de una resistencia. ¿Qué corriente circula justo al cerrar el interruptor? En amperios.", i0, "I_0", "A")
                .math(data)
                .solution(format!(
                    "En $t = 0$ el condensador descargado no tiene tensión: se comporta como un *cable*, y toda la tensión cae en la resistencia.\n$ I_0 = V / R = {} / {} = {} $\nLuego decae como $I(t) = I_0 e^(-t slash tau)$.",
                    n(v),
                    n(r),
                    nu(i0, "A")
                ))
                .distractors(approx_distractors(i0, "I_0", "A", &[1e3, 0.632, 0.368, 1e-3]))
        }
        _ => {
            let k = pick(rng, &[1.0, 2.0, 3.0]);
            let vc = v * (1.0 - (-k).exp());
            Exercise::approx(format!("Un condensador descargado se carga a través de una resistencia. ¿Qué tensión tiene al cabo de $t = {k} tau$? En voltios."), vc, "V_C", "V")
                .math(data)
                .solution(format!(
                    "$ V_C (t) = V (1 - e^(-t slash tau)) quad => quad V_C = {} dot (1 - e^(-{k})) = {} $",
                    n(v),
                    nu(vc, "V")
                ))
                .distractors(approx_distractors(vc, "V_C", "V", &[(v * (-k).exp()) / vc, v / vc, 0.632 / (1.0 - (-k).exp()), 0.5]))
        }
    }
}

pub fn gen_ceq(rng: &mut Rng) -> Exercise {
    let c1 = pick(rng, &[1.0, 2.0, 3.0, 4.0, 6.0, 10.0]);
    let c2 = pick(rng, &[2.0, 3.0, 5.0, 6.0, 12.0]);
    let series = rng.chance(0.5);
    let (ceq, how, wrong) = if series {
        (
            c1 * c2 / (c1 + c2),
            format!("*En serie* se suman las inversas (al revés que las resistencias):\n$ 1/C_\"eq\" = 1/C_1 + 1/C_2 quad => quad C_\"eq\" = (C_1 C_2)/(C_1 + C_2) = ({} dot {})/({} + {}) = {} upright(\"μF\") $\nTodos tienen la misma carga.", n(c1), n(c2), n(c1), n(c2), n(c1 * c2 / (c1 + c2))),
            c1 + c2,
        )
    } else {
        (
            c1 + c2,
            format!("*En paralelo* se suman (al revés que las resistencias):\n$ C_\"eq\" = C_1 + C_2 = {} + {} = {} upright(\"μF\") $\nTodos tienen la misma tensión.", n(c1), n(c2), n(c1 + c2)),
            c1 * c2 / (c1 + c2),
        )
    };
    let kind = if series { "en serie" } else { "en paralelo" };
    Exercise::approx(format!("Dos condensadores se asocian {kind}. Calcula la capacidad equivalente, en microfaradios."), ceq, "C_\"eq\"", "μF")
        .math(format!("C_1 = {} {}, quad C_2 = {} {}", n(c1), u("μF"), n(c2), u("μF")))
        .solution(how)
        .distractors(approx_distractors(ceq, "C_\"eq\"", "μF", &[wrong / ceq, 0.5, 2.0, 1e-6]))
}

pub fn gen_rms(rng: &mut Rng) -> Exercise {
    let vmax = pick(rng, &[10.0, 50.0, 100.0, 170.0, 311.0, 325.0]);
    let f = pick(rng, &[50.0, 60.0, 100.0, 400.0, 1000.0]);
    let w = 2.0 * PI * f;
    let signal = format!("v(t) = {} cos({} t) {}", n(vmax), n(w), u("V"));
    if rng.chance(0.5) {
        let vef = vmax / 2f64.sqrt();
        Exercise::approx("Calcula el valor eficaz de la tensión, en voltios.", vef, "V_\"ef\"", "V")
            .math(signal)
            .solution(format!(
                "Para una señal sinusoidal:\n$ V_\"ef\" = V_\"max\" / sqrt(2) = {} / sqrt(2) = {} $\nEs la tensión continua que disiparía la misma potencia media en una resistencia. Los 230 V de un enchufe son eficaces: el pico es $230 sqrt(2) approx 325 upright(\"V\")$.",
                n(vmax),
                nu(vef, "V")
            ))
            .distractors(approx_distractors(vef, "V_\"ef\"", "V", &[2f64.sqrt(), 2.0, 2f64.sqrt() / 2.0, 0.5]))
    } else {
        Exercise::approx("Calcula la frecuencia de la señal, en hercios.", f, "f", "Hz")
            .math(signal)
            .solution(format!("La forma es $V_\"max\" cos(omega t)$, con $omega = {} upright(\"rad/s\")$.\n$ f = omega / (2 pi) = {} / (2 pi) = {} $\nEl periodo es $T = 1/f = {}$.", n(w), n(w), nu(f, "Hz"), nu(1.0 / f, "s")))
            .distractors(approx_distractors(f, "f", "Hz", &[2.0 * PI, 1.0 / (2.0 * PI) * 2.0, PI, 0.5]))
    }
}

pub fn gen_reactance(rng: &mut Rng) -> Exercise {
    let f = pick(rng, &[50.0, 60.0, 100.0, 1000.0, 10000.0]);
    let w = 2.0 * PI * f;
    if rng.chance(0.5) {
        let l_mh = pick(rng, &[1.0, 10.0, 20.0, 50.0, 100.0, 500.0]);
        let x = w * l_mh / 1000.0;
        Exercise::approx("Calcula la reactancia inductiva de la bobina a esa frecuencia, en ohmios.", x, "X_L", "Ω")
            .math(format!("L = {} {}, quad f = {} {}", n(l_mh), u("mH"), n(f), u("Hz")))
            .solution(format!(
                "$omega = 2 pi f = {} upright(\"rad/s\")$.\n$ X_L = omega L = {} dot {} = {} upright(\"Ω\") $\nLa impedancia de la bobina es $Z_L = i X_L$: adelanta la tensión $90 degree$ respecto a la corriente. A más frecuencia, más se opone.",
                n(w),
                n(w),
                n(l_mh / 1000.0),
                n(x)
            ))
            .distractors(approx_distractors(x, "X_L", "Ω", &[1.0 / (2.0 * PI), 1000.0, 0.001, 2.0]))
    } else {
        let c_uf = pick(rng, &[0.1, 1.0, 2.2, 10.0, 47.0, 100.0]);
        let x = 1.0 / (w * c_uf * 1e-6);
        Exercise::approx("Calcula la reactancia capacitiva del condensador a esa frecuencia, en ohmios.", x, "X_C", "Ω")
            .math(format!("C = {} {}, quad f = {} {}", n(c_uf), u("μF"), n(f), u("Hz")))
            .solution(format!(
                "$omega = 2 pi f = {} upright(\"rad/s\")$.\n$ X_C = 1/(omega C) = 1/({} dot {}) = {} upright(\"Ω\") $\nLa impedancia del condensador es $Z_C = -i X_C = 1/(omega C i)$: retrasa la tensión $90 degree$. A más frecuencia, *menos* se opone.",
                n(w),
                n(w),
                n(c_uf * 1e-6),
                n(x)
            ))
            .distractors(approx_distractors(x, "X_C", "Ω", &[2.0 * PI, 1000.0, 0.001, 0.5]))
    }
}

pub fn gen_impedance(rng: &mut Rng) -> Exercise {
    const SETS: [(f64, f64, f64); 8] = [(30.0, 60.0, 20.0), (40.0, 50.0, 20.0), (60.0, 100.0, 20.0), (80.0, 40.0, 100.0), (120.0, 200.0, 40.0), (5.0, 15.0, 3.0), (12.0, 30.0, 14.0), (24.0, 3.0, 10.0)];
    let (r, xl, xc) = SETS[rng.below(SETS.len())];
    let x = xl - xc;
    let z = (r * r + x * x).sqrt();
    let phi = x.atan2(r).to_degrees();
    let vef = pick(rng, &[10.0, 50.0, 100.0, 230.0]);
    let data = format!("R = {} upright(\"Ω\"), quad X_L = {} upright(\"Ω\"), quad X_C = {} upright(\"Ω\"), quad V_\"ef\" = {} {}", n(r), n(xl), n(xc), n(vef), u("V"));
    let base = format!(
        "En serie: $Z = R + i (X_L - X_C) = {} + i ({})$ Ω.\n$ |Z| = sqrt(R^2 + (X_L - X_C)^2) = sqrt({}^2 + ({})^2) = {} upright(\"Ω\") $",
        n(r),
        n(x),
        n(r),
        n(x),
        n(z)
    );
    match rng.below(3) {
        0 => Exercise::approx("Calcula el módulo de la impedancia del circuito RLC serie, en ohmios.", z, "|Z|", "Ω")
            .math(data)
            .solution(base)
            .distractors(approx_distractors(z, "|Z|", "Ω", &[(r + xl + xc) / z, (r + x.abs()) / z, (r * r + (xl + xc).powi(2)).sqrt() / z])),
        1 => {
            let i = vef / z;
            Exercise::approx("Calcula la intensidad eficaz en el circuito RLC serie, en amperios.", i, "I_\"ef\"", "A")
                .math(data)
                .solution(format!("{base}\n*Ley de Ohm en alterna:* $ I_\"ef\" = V_\"ef\" / |Z| = {} / {} = {} $", n(vef), n(z), nu(i, "A")))
                .distractors(approx_distractors(i, "I_\"ef\"", "A", &[z / r, 2f64.sqrt(), 1.0 / 2f64.sqrt(), z / (r + xl + xc)]))
        }
        _ => Exercise::approx("Calcula el desfase $phi$ entre la tensión y la corriente del circuito RLC serie, en grados (con signo).", phi, "phi", "°")
            .math(data)
            .solution(format!(
                "{base}\n$ phi = arctan((X_L - X_C)/R) = arctan({} / {}) = {} degree $\n{}",
                n(x),
                n(r),
                n(phi),
                if phi > 0.0 { "Positivo: domina la bobina, la tensión *adelanta* a la corriente (circuito inductivo)." } else { "Negativo: domina el condensador, la tensión *retrasa* respecto a la corriente (circuito capacitivo)." }
            ))
            .distractors(approx_distractors(phi, "phi", "°", &[-1.0, (90.0 - phi.abs()) / phi.abs(), 0.5, 1.5])),
    }
}

pub fn gen_resonance(rng: &mut Rng) -> Exercise {
    let l_mh = pick(rng, &[1.0, 2.0, 10.0, 25.0, 100.0]);
    let c_nf = pick(rng, &[1.0, 10.0, 47.0, 100.0, 220.0]);
    let l = l_mh / 1000.0;
    let c = c_nf * 1e-9;
    let w0 = 1.0 / (l * c).sqrt();
    let f0 = w0 / (2.0 * PI);
    Exercise::approx("Calcula la frecuencia de resonancia del circuito RLC serie, en hercios.", f0, "f_0", "Hz")
        .math(format!("L = {} {}, quad C = {} {}", n(l_mh), u("mH"), n(c_nf), u("nF")))
        .solution(format!(
            "En resonancia $X_L = X_C$, es decir $omega_0 L = 1/(omega_0 C)$:\n$ omega_0 = 1/sqrt(L C) = 1/sqrt({} dot {}) = {} upright(\"rad/s\") \\ f_0 = omega_0 / (2 pi) = {} $\nAhí la impedancia es mínima ($|Z| = R$), la corriente máxima y el desfase cero. Así se sintoniza una emisora de radio.",
            n(l),
            n(c),
            n(w0),
            nu(f0, "Hz")
        ))
        .distractors(approx_distractors(f0, "f_0", "Hz", &[2.0 * PI, 1.0 / (2.0 * PI), 1000f64.sqrt(), 0.5]))
}
