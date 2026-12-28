use crate::exercise::{Exercise, approx_distractors};
use crate::rng::Rng;

use super::{H, QE, n, nu, pick, u};

const PLANCK: &str = "h = \"6,63\" dot 10^(-34) upright(\"J s\")";

/// Work function in eV.
const METALS: [(&str, f64); 6] = [("cesio", 2.1), ("sodio", 2.28), ("potasio", 2.29), ("calcio", 2.87), ("aluminio", 4.08), ("cinc", 4.3)];

pub fn gen_photon(rng: &mut Rng) -> Exercise {
    let f = pick(rng, &[4.5e14, 5e14, 6e14, 7e14, 1e15, 1.5e15, 2e15]);
    let e = H * f / QE;
    if rng.chance(0.5) {
        Exercise::approx("Calcula la energía de un fotón de esta luz, en electronvoltios.", e, "E", "eV")
            .math(format!("f = {}, quad {PLANCK}", nu(f, "Hz")))
            .solution(format!(
                "$ E = h f = \"6,63\" dot 10^(-34) dot {} = {} $\nDe julios a eV se *divide* entre $\"1,6\" dot 10^(-19)$:\n$ E = {} $",
                n(f),
                nu(H * f, "J"),
                nu(e, "eV")
            ))
            .distractors(approx_distractors(e, "E", "eV", &[2.0, 0.5, 10.0, 0.1]))
    } else {
        Exercise::approx("Un fotón tiene esta energía. Calcula su frecuencia, en hercios.", f, "f", "Hz")
            .math(format!("E = {}, quad {PLANCK}", nu(H * f, "J")))
            .solution(format!("De $E = h f$ se despeja la frecuencia:\n$ f = E/h = ({})/(\"6,63\" dot 10^(-34)) = {} $", n(H * f), nu(f, "Hz")))
            .distractors(approx_distractors(f, "f", "Hz", &[2.0, 0.5, 10.0, 0.1]))
    }
}

pub fn gen_threshold(rng: &mut Rng) -> Exercise {
    let (metal, w) = METALS[rng.below(METALS.len())];
    let f0 = w * QE / H;
    if rng.chance(0.5) {
        return Exercise::approx(format!("Calcula la frecuencia umbral del {metal}, en hercios."), f0, "f_0", "Hz")
            .math(format!("W_0 = {}, quad {PLANCK}", nu(w, "eV")))
            .solution(format!(
                "Primero a julios: $W_0 = {} dot \"1,6\" dot 10^(-19) = {}$.\n\nEn el umbral el fotón trae justo lo que cuesta sacar el electrón, $h f_0 = W_0$:\n$ f_0 = W_0/h = {} $",
                n(w),
                nu(w * QE, "J"),
                nu(f0, "Hz")
            ))
            .distractors(approx_distractors(f0, "f_0", "Hz", &[2.0, 0.5, 1.0 / 1.6, 1.6]));
    }
    let k = pick(rng, &[0.6, 0.8, 1.25, 1.6]);
    let f = f0 * k;
    let bright = rng.chance(0.5);
    let light = if bright { "muy intensa" } else { "muy débil" };
    let ok = if k > 1.0 { 0 } else { 1 };
    Exercise::choice(
        format!("Sobre una placa de {metal} incide luz {light} de esta frecuencia. ¿Salen electrones?"),
        &["Sí", "No", "Solo si la luz es muy intensa", "Solo si se ilumina mucho rato"],
        ok,
    )
    .math(format!("f = {}, quad W_0 = {}, quad {PLANCK}", nu(f, "Hz"), nu(w, "eV")))
    .solution(format!(
        "La frecuencia umbral es $f_0 = W_0/h = {}$, y la luz tiene $f = {}$: está por {}.\n\nLa intensidad y el tiempo no deciden *si* salen: cada electrón se lleva un solo fotón. La intensidad solo cambia cuántos salen.",
        nu(f0, "Hz"),
        nu(f, "Hz"),
        if k > 1.0 { "encima, así que *salen*" } else { "debajo, así que *no sale ninguno*" }
    ))
}

pub fn gen_kinetic(rng: &mut Rng) -> Exercise {
    let (metal, w) = METALS[rng.below(METALS.len())];
    let f = if w > 4.0 { pick(rng, &[1.2e15, 1.5e15, 2e15]) } else { pick(rng, &[8e14, 9e14, 1e15, 1.2e15]) };
    let (e, wj) = (H * f, w * QE);
    let k = e - wj;
    Exercise::approx(format!("Sobre una placa de {metal} incide luz de esta frecuencia. Calcula la energía cinética máxima de los electrones, en *julios*."), k, "E_c", "J")
        .math(format!("f = {}, quad W_0 = {}, quad {PLANCK}", nu(f, "Hz"), nu(w, "eV")))
        .solution(format!(
            "+ Trabajo de extracción, a julios: $W_0 = {} dot \"1,6\" dot 10^(-19) = {}$.\n+ Energía del fotón: $E = h f = {}$.\n+ Lo que sobra es la energía cinética:\n$ E_c = h f - W_0 = {} $\nPara restar, deja las dos con la *misma potencia de 10*.",
            n(w),
            nu(wj, "J"),
            nu(e, "J"),
            nu(k, "J")
        ))
        .distractors(approx_distractors(k, "E_c", "J", &[(e + wj) / k, e / k, 10.0, 1.0 / QE]))
}

pub fn gen_spice(rng: &mut Rng) -> Exercise {
    let k = rng.range(1, 9);
    let (stmt, opts, why): (String, [String; 4], &str) = match rng.below(6) {
        0 => (
            format!("¿Qué línea describe una resistencia de {k} kΩ entre los nodos 1 y 2?"),
            [format!("`R1 1 2 {k}k`"), format!("`R1 {k}k 1 2`"), format!("`1 2 R1 {k}k`"), format!("`R1 1 2 {k}m`")],
            "El orden es nombre, nodo, nodo y valor. `m` es mili, no kilo.",
        ),
        1 => (
            format!("¿Cómo se escribe en SPICE una resistencia de {k} MΩ (megaohmios)?"),
            [format!("`R1 1 0 {k}MEG`"), format!("`R1 1 0 {k}M`"), format!("`R1 1 0 {k}m`"), format!("`R1 1 0 {k}k`")],
            "SPICE no distingue mayúsculas: `M` y `m` son *mili*. Mega se escribe `MEG`.",
        ),
        2 => (
            "Quieres ver cómo se carga un condensador con el tiempo. ¿Qué comando usas?".into(),
            ["`.tran`".into(), "`.op`".into(), "`.dc`".into(), "`.end`".into()],
            "`.tran` simula en el tiempo; `.op` da solo el estado estable y `.dc` barre el valor de una fuente.",
        ),
        3 => (
            format!("¿Qué hace la línea `.dc V1 0 {} {k}`?", k * 10),
            [
                format!("Cambia V1 de 0 a {} V, de {k} en {k}", k * 10),
                format!("Cambia V1 de 0 a {} V en {k} pasos", k * 10),
                format!("Simula {} segundos", k * 10),
                format!("Pone V1 a {k} V"),
            ],
            "Los números son inicio, fin e *incremento*. El último no es el número de pasos.",
        ),
        4 => (
            "¿Qué comando da las tensiones y corrientes con el circuito ya estable?".into(),
            ["`.op`".into(), "`.tran`".into(), "`.dc`".into(), "`.ic`".into()],
            "`.op` calcula el punto de operación: un solo valor por nodo y por elemento.",
        ),
        _ => (
            format!("En `C{k} 3 0 10u IC=0`, ¿qué significa `IC=0`?"),
            ["El condensador empieza descargado".into(), "Está conectado a tierra".into(), "No pasa corriente por él".into(), "Su capacidad es 0".into()],
            "`IC` es la condición inicial: su tensión al empezar la simulación. Los nodos son el 3 y el 0.",
        ),
    };
    let right = opts[0].clone();
    let mut opts = opts.to_vec();
    rng.shuffle(&mut opts);
    let at = opts.iter().position(|o| *o == right).unwrap_or(0);
    Exercise::choice_owned(stmt, opts, at).solution(why)
}

pub fn gen_transformer(rng: &mut Rng) -> Exercise {
    let n1 = pick(rng, &[500.0, 1000.0, 2000.0]);
    let ratio = pick(rng, &[0.05, 0.1, 0.2, 2.0, 5.0]);
    let n2 = n1 * ratio;
    let v1 = pick(rng, &[110.0, 220.0, 230.0]);
    let v2 = v1 * ratio;
    Exercise::approx("Calcula la tensión a la salida del transformador, en voltios.", v2, "V_2", "V")
        .math(format!("V_1 = {}, quad N_1 = {}, quad N_2 = {}", nu(v1, "V"), n(n1), n(n2)))
        .solution(format!(
            "$ V_1/V_2 = N_1/N_2 quad => quad V_2 = V_1 N_2/N_1 = {} dot {}/{} = {} $\n{}",
            n(v1),
            n(n2),
            n(n1),
            nu(v2, "V"),
            if ratio < 1.0 { "Menos vueltas a la salida: la tensión *baja*." } else { "Más vueltas a la salida: la tensión *sube*." }
        ))
        .distractors(approx_distractors(v2, "V_2", "V", &[1.0 / (ratio * ratio), 1.0 / ratio, 2.0, 0.5]))
}

pub fn gen_coil(rng: &mut Rng) -> Exercise {
    const SETS: [(f64, f64); 6] = [(80.0, 200.0), (30.0, 50.0), (60.0, 100.0), (40.0, 85.0), (12.0, 20.0), (100.0, 260.0)];
    let (r, z) = SETS[rng.below(SETS.len())];
    let f = pick(rng, &[50.0, 60.0, 400.0, 1000.0]);
    let w = 2.0 * std::f64::consts::PI * f;
    let x = (z * z - r * r).sqrt();
    let l = x / w * 1000.0;
    Exercise::approx("Una bobina tiene resistencia propia. Calcula su inductancia, en milihenrios.", l, "L", "mH")
        .math(format!("R = {} {}, quad |Z| = {} {}, quad f = {} {}", n(r), u("Ω"), n(z), u("Ω"), n(f), u("Hz")))
        .solution(format!(
            "No hay condensador, así que $|Z|^2 = R^2 + X_L^2$:\n$ X_L = sqrt({}^2 - {}^2) = {} upright(\"Ω\") $\nY como $X_L = 2 pi f L$:\n$ L = X_L/(2 pi f) = {}/{} = {} $\n$R$ y $X_L$ *no* se restan sin más: son los catetos de un triángulo.",
            n(z),
            n(r),
            n(x),
            n(x),
            n(w),
            nu(l, "mH")
        ))
        .distractors(approx_distractors(l, "L", "mH", &[(z - r) / x, 2.0 * std::f64::consts::PI, z / x, 0.5]))
}

pub fn gen_amplitude(rng: &mut Rng) -> Exercise {
    let e0 = pick(rng, &[30.0, 60.0, 150.0, 300.0, 600.0, 1200.0]);
    let b0 = e0 / super::C;
    if rng.chance(0.5) {
        Exercise::approx("Una onda electromagnética viaja por el vacío. Calcula la amplitud de su campo magnético, en teslas.", b0, "B_0", "T")
            .math(format!("E_0 = {}", nu(e0, "V/m")))
            .solution(format!("En el vacío $E_0 = c B_0$:\n$ B_0 = E_0/c = {}/(3 dot 10^8) = {} $", n(e0), nu(b0, "T")))
            .distractors(approx_distractors(b0, "B_0", "T", &[10.0, 0.1, 9.0, 2.0]))
    } else {
        let i = e0 * b0 / (2.0 * super::MU0);
        Exercise::approx("Calcula la intensidad media de esta onda electromagnética en el vacío, en vatios por metro cuadrado.", i, "I", "W/m²")
            .math(format!("E_0 = {}, quad B_0 = {}, quad mu_0 = 4 pi dot 10^(-7) upright(\"T m/A\")", nu(e0, "V/m"), nu(b0, "T")))
            .solution(format!(
                "Es la media del vector de Poynting:\n$ I = (E_0 B_0)/(2 mu_0) = {} $\nEl 2 sale de la media: $E_0 B_0 slash mu_0$ es solo el valor máximo.",
                nu(i, "W/m²")
            ))
            .distractors(approx_distractors(i, "I", "W/m²", &[2.0, 0.5, 4.0, 10.0]))
    }
}
