use crate::exercise::{Exercise, approx_distractors};
use crate::rng::Rng;

use super::{C, H, QE, n, nu, pick, u};

const BANDS: [(&str, f64, f64); 7] = [
    ("Ondas de radio", 1e-1, 1e4),
    ("Microondas", 1e-3, 1e-1),
    ("Infrarrojo", 7.5e-7, 1e-3),
    ("Luz visible", 4e-7, 7.5e-7),
    ("Ultravioleta", 1e-8, 4e-7),
    ("Rayos X", 1e-11, 1e-8),
    ("Rayos gamma", 1e-14, 1e-11),
];

pub fn gen_lambda(rng: &mut Rng) -> Exercise {
    let cases: [(&str, f64, &str); 6] = [
        ("una emisora de FM", pick(rng, &[88e6, 95e6, 100e6, 104e6]), "MHz"),
        ("una red wifi", pick(rng, &[2.4e9, 5e9]), "GHz"),
        ("un horno microondas", 2.45e9, "GHz"),
        ("una emisora de AM", pick(rng, &[600e3, 900e3, 1.2e6]), "kHz"),
        ("un móvil 5G", pick(rng, &[3.5e9, 26e9]), "GHz"),
        ("un mando a distancia infrarrojo", pick(rng, &[3.2e14, 3.5e14]), "Hz"),
    ];
    let (what, f, unit) = cases[rng.below(cases.len())];
    let scale = match unit {
        "MHz" => 1e6,
        "GHz" => 1e9,
        "kHz" => 1e3,
        _ => 1.0,
    };
    let lambda = C / f;
    if rng.chance(0.6) {
        Exercise::approx(format!("Calcula la longitud de onda de la señal de {what} en el vacío, en metros."), lambda, "lambda", "m")
            .math(format!("f = {} {}", n(f / scale), u(unit)))
            .solution(format!(
                "Todas las ondas electromagnéticas viajan en el vacío a $c = 3 dot 10^8 upright(\"m/s\")$, y $c = lambda f$:\n$ lambda = c / f = (3 dot 10^8)/({}) = {} $",
                n(f),
                nu(lambda, "m")
            ))
            .distractors(approx_distractors(lambda, "lambda", "m", &[1e3, 1e-3, 1e6, 2.0]))
    } else {
        Exercise::approx(format!("La señal de {what} tiene la longitud de onda indicada. Calcula su frecuencia, en hercios."), f, "f", "Hz")
            .math(format!("lambda = {}", nu(lambda, "m")))
            .solution(format!("$ f = c / lambda = (3 dot 10^8)/({}) = {} = {} {} $", n(lambda), nu(f, "Hz"), n(f / scale), u(unit)))
            .distractors(approx_distractors(f, "f", "Hz", &[1e3, 1e-3, 1e6, 0.5]))
    }
}

pub fn gen_spectrum(rng: &mut Rng) -> Exercise {
    let i = rng.below(BANDS.len());
    let (name, lo, hi) = BANDS[i];
    let lambda = (lo.ln() + (hi.ln() - lo.ln()) * (0.3 + 0.4 * rng.below(3) as f64 / 2.0)).exp();
    let by_freq = rng.chance(0.5);
    let mut opts: Vec<String> = vec![name.to_string()];
    let mut others: Vec<usize> = (0..BANDS.len()).filter(|j| *j != i).collect();
    others.sort_by_key(|j| (*j as i64 - i as i64).abs());
    for j in others.into_iter().take(3) {
        opts.push(BANDS[j].0.to_string());
    }
    rng.shuffle(&mut opts);
    let idx = opts.iter().position(|o| o == name).unwrap_or(0);
    let data = if by_freq { format!("f = {}", nu(C / lambda, "Hz")) } else { format!("lambda = {}", nu(lambda, "m")) };
    let conv = if by_freq { format!("Primero $lambda = c/f = {}$. ", nu(lambda, "m")) } else { String::new() };
    Exercise::choice_owned("¿A qué zona del espectro electromagnético pertenece esta radiación?", opts, idx).math(data).solution(format!(
        "{conv}Ordenadas de mayor a menor longitud de onda (y de menor a mayor frecuencia y energía): radio ($> 10 upright(\"cm\")$), microondas ($1 upright(\"mm\") - 10 upright(\"cm\")$), infrarrojo, visible ($400 - 750 upright(\"nm\")$), ultravioleta, rayos X y gamma ($< 10^(-11) upright(\"m\")$).\n\nAsí que es: *{name}*."
    ))
}

pub fn gen_photo(rng: &mut Rng) -> Exercise {
    let metals: [(&str, f64); 4] = [("cesio", 2.1), ("potasio", 2.3), ("sodio", 2.28), ("zinc", 4.3)];
    let (metal, w_ev) = metals[rng.below(4)];
    let lambda_nm = pick(rng, &[150.0, 200.0, 250.0, 300.0, 350.0, 400.0]);
    let lambda_nm = if w_ev > 4.0 { lambda_nm.min(250.0) } else { lambda_nm };
    let e_j = H * C / (lambda_nm * 1e-9);
    let e_ev = e_j / QE;
    let k = e_ev - w_ev;
    Exercise::approx(
        format!("Sobre una placa de {metal} incide luz monocromática. Calcula la energía cinética máxima de los electrones arrancados, en electronvoltios."),
        k,
        "E_c",
        "eV",
    )
    .math(format!("lambda = {} {}, quad W_0 = {} {}, quad h = \"6,63\" dot 10^(-34) upright(\"J s\")", n(lambda_nm), u("nm"), n(w_ev), u("eV")))
    .solution(format!(
        "Einstein: la luz llega en fotones de energía $E = h f = (h c)/lambda$, y cada uno arranca un electrón si supera el trabajo de extracción $W_0$.\n$ E = (\"6,63\" dot 10^(-34) dot 3 dot 10^8)/({}) = {} = {} \\ E_c = E - W_0 = {} - {} = {} $\n($1 upright(\"eV\") = \"1,6\" dot 10^(-19) upright(\"J\")$.)",
        nu(lambda_nm * 1e-9, "m"),
        nu(e_j, "J"),
        nu(e_ev, "eV"),
        n(e_ev),
        n(w_ev),
        nu(k, "eV")
    ))
    .distractors(approx_distractors(k, "E_c", "eV", &[e_ev / k, (e_ev + w_ev) / k, 0.5, 2.0]))
}
