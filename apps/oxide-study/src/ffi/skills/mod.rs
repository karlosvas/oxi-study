pub mod circuits;
pub mod electric;
pub mod magnetic;
pub mod optics;
pub mod vectors;
pub mod waves;

use crate::exercise::sci;
use crate::rng::Rng;
use crate::subject::Skill;

pub const K: f64 = 9e9;
pub const E0: f64 = 8.85e-12;
pub const MU0: f64 = 4.0 * std::f64::consts::PI * 1e-7;
pub const QE: f64 = 1.6e-19;
pub const C: f64 = 3e8;
pub const G: f64 = 9.8;
pub const H: f64 = 6.63e-34;
pub const ME: f64 = 9.11e-31;
pub const MP: f64 = 1.67e-27;

pub fn n(v: f64) -> String {
    sci(v)
}

pub fn u(unit: &str) -> String {
    format!("upright(\"{}\")", unit.replace("^2", "²").replace("^3", "³"))
}

pub fn nu(v: f64, unit: &str) -> String {
    format!("{} {}", sci(v), u(unit))
}

pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

pub fn pick(rng: &mut Rng, v: &[f64]) -> f64 {
    v[rng.below(v.len())]
}

pub fn deg(rng: &mut Rng) -> f64 {
    pick(rng, &[30.0, 45.0, 60.0, 90.0, 120.0, 150.0])
}

pub const SKILLS: &[Skill] = &[
    Skill { key: "ffi.vec.mod", topic: 1, name: "Módulo de un vector", generate: vectors::gen_modulus },
    Skill { key: "ffi.vec.dot", topic: 1, name: "Producto escalar", generate: vectors::gen_dot },
    Skill { key: "ffi.vec.cross", topic: 1, name: "Producto vectorial", generate: vectors::gen_cross },
    Skill { key: "ffi.vec.angle", topic: 1, name: "Ángulo entre vectores", generate: vectors::gen_angle },
    Skill { key: "ffi.deriv", topic: 1, name: "Derivadas de seno y coseno", generate: vectors::gen_derivative },
    Skill { key: "ffi.coulomb", topic: 2, name: "Ley de Coulomb", generate: electric::gen_coulomb },
    Skill { key: "ffi.field.point", topic: 2, name: "Campo de una carga puntual", generate: electric::gen_field_point },
    Skill { key: "ffi.field.super", topic: 2, name: "Superposición de campos", generate: electric::gen_superposition },
    Skill { key: "ffi.field.balance", topic: 2, name: "Equilibrio en un campo", generate: electric::gen_balance },
    Skill { key: "ffi.pot.point", topic: 3, name: "Potencial de cargas puntuales", generate: electric::gen_potential },
    Skill { key: "ffi.pot.energy", topic: 3, name: "Energía potencial y trabajo", generate: electric::gen_energy },
    Skill { key: "ffi.cap.plane", topic: 3, name: "Condensador plano", generate: electric::gen_capacitor },
    Skill { key: "ffi.mag.wire", topic: 4, name: "Campo de un hilo y de un solenoide", generate: magnetic::gen_sources },
    Skill { key: "ffi.mag.lorentz", topic: 4, name: "Fuerza de Lorentz", generate: magnetic::gen_lorentz },
    Skill { key: "ffi.mag.radius", topic: 4, name: "Radio de la trayectoria", generate: magnetic::gen_radius },
    Skill { key: "ffi.mag.wireforce", topic: 4, name: "Fuerza sobre un conductor", generate: magnetic::gen_wire_force },
    Skill { key: "ffi.ind.flux", topic: 5, name: "Flujo magnético", generate: magnetic::gen_flux },
    Skill { key: "ffi.ind.faraday", topic: 5, name: "Ley de Faraday-Lenz", generate: magnetic::gen_faraday },
    Skill { key: "ffi.ind.lr", topic: 5, name: "Circuitos LR", generate: magnetic::gen_lr },
    Skill { key: "ffi.ind.energy", topic: 5, name: "Energía en una bobina", generate: magnetic::gen_energy },
    Skill { key: "ffi.wave.lambda", topic: 6, name: "Longitud de onda y frecuencia", generate: waves::gen_lambda },
    Skill { key: "ffi.wave.spectrum", topic: 6, name: "Espectro electromagnético", generate: waves::gen_spectrum },
    Skill { key: "ffi.dc.resistivity", topic: 7, name: "Resistencia y resistividad", generate: circuits::gen_resistivity },
    Skill { key: "ffi.dc.req", topic: 7, name: "Resistencia equivalente", generate: circuits::gen_req },
    Skill { key: "ffi.dc.ohm", topic: 7, name: "Ley de Ohm y potencia", generate: circuits::gen_ohm },
    Skill { key: "ffi.dc.node", topic: 7, name: "Leyes de Kirchhoff", generate: circuits::gen_node },
    Skill { key: "ffi.dc.rc", topic: 7, name: "Circuitos RC", generate: circuits::gen_rc },
    Skill { key: "ffi.dc.ceq", topic: 7, name: "Condensadores en serie y paralelo", generate: circuits::gen_ceq },
    Skill { key: "ffi.ac.rms", topic: 8, name: "Valor eficaz y frecuencia", generate: circuits::gen_rms },
    Skill { key: "ffi.ac.react", topic: 8, name: "Reactancias", generate: circuits::gen_reactance },
    Skill { key: "ffi.ac.impedance", topic: 8, name: "Impedancia de un RLC", generate: circuits::gen_impedance },
    Skill { key: "ffi.ac.resonance", topic: 8, name: "Resonancia", generate: circuits::gen_resonance },
    Skill { key: "ffi.photo", topic: 9, name: "Fotoeléctrico con longitud de onda", generate: waves::gen_photo },
    Skill { key: "ffi.photo.photon", topic: 9, name: "Energía de un fotón", generate: optics::gen_photon },
    Skill { key: "ffi.photo.threshold", topic: 9, name: "Frecuencia umbral", generate: optics::gen_threshold },
    Skill { key: "ffi.photo.kinetic", topic: 9, name: "Energía cinética del electrón", generate: optics::gen_kinetic },
    Skill { key: "ffi.wave.amplitude", topic: 6, name: "Amplitudes e intensidad de una onda", generate: optics::gen_amplitude },
    Skill { key: "ffi.ac.transformer", topic: 8, name: "Transformadores", generate: optics::gen_transformer },
    Skill { key: "ffi.ac.coil", topic: 8, name: "Inductancia de una bobina real", generate: optics::gen_coil },
    Skill { key: "ffi.spice", topic: 8, name: "SPICE", generate: optics::gen_spice },
];
