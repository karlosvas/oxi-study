use crate::subject::Block::*;
use crate::subject::Lesson;

pub const LESSONS: &[Lesson] = &[
    Lesson {
        key: "f7.signals",
        topic: 8,
        title: "Corriente alterna, resistencia, condensador y bobina",
        summary: "Señales sinusoidales, valores eficaces y cómo responde cada componente en alterna.",
        skills: &["ffi.ac.rms", "ffi.ac.react"],
        blocks: &[
            P("La red eléctrica es alterna porque se genera con alternadores (una espira que gira en un campo: Faraday) y porque los transformadores permiten subir la tensión para transportarla con pocas pérdidas."),
            Math("$ v(t) = V_\"max\" cos(omega t + phi) quad quad omega = 2 pi f = (2 pi)/T $"),
            Def("Valor eficaz", "La tensión continua que disiparía la misma potencia media: $V_\"ef\" = V_\"max\" slash sqrt(2)$ (igual para la corriente). Los 230 V del enchufe son eficaces; el pico es de 325 V, a 50 Hz."),
            H("Impedancia"),
            P("En alterna, la «resistencia» de cada componente es la *impedancia* $Z$, un número complejo: su módulo dice cuánto se opone y su argumento, el desfase entre tensión y corriente. En el temario la unidad imaginaria se escribe $i$."),
            Math("#table(columns: 3, align: (left, center, left), table.header([], [Impedancia], [Desfase]), [Resistencia], [$Z_R = R$], [en fase], [Bobina], [$Z_L = omega L i$], [$V$ adelanta $90 degree$], [Condensador], [$Z_C = 1/(omega C i) = -i/(omega C)$], [$V$ retrasa $90 degree$])"),
            P("$X_L = omega L$ y $X_C = 1 slash (omega C)$ son las *reactancias*, en ohmios. La bobina frena más las frecuencias altas; el condensador, las bajas (en continua, $omega = 0$, es un circuito abierto)."),
            Ex("$L = 50 upright(\"mH\")$ y $C = 10 upright(\"μF\")$ a $50 upright(\"Hz\")$", "$ omega = 100 pi = 314 upright(\"rad/s\") quad X_L = 314 dot \"0,05\" = \"15,7\" upright(\"Ω\") quad X_C = 1/(314 dot 10^(-5)) = 318 upright(\"Ω\") $"),
            Tip("Regla para recordar el desfase: en la bobina (L) la tensión va delante de la corriente; en el condensador (C), detrás."),
            Check("Si se duplica la frecuencia, la reactancia de un condensador…", ["Se duplica", "Se reduce a la mitad", "No cambia"], 1, "$X_C = 1 slash (omega C)$."),
            Check("Una tensión de pico $100 upright(\"V\")$ tiene un valor eficaz de…", ["$141 upright(\"V\")$", "$\"70,7\" upright(\"V\")$", "$50 upright(\"V\")$"], 1, "$100 slash sqrt(2)$."),
        ],
    },
    Lesson {
        key: "f7.rlc",
        topic: 8,
        title: "Circuito RLC y resonancia",
        summary: "Impedancia total, ley de Ohm en alterna, desfase y frecuencia de resonancia.",
        skills: &["ffi.ac.impedance", "ffi.ac.resonance"],
        blocks: &[
            P("Las impedancias se asocian igual que las resistencias (serie: se suman; paralelo: se suman las inversas), pero operando con complejos. En un RLC serie:"),
            Math("$ Z = R + i (X_L - X_C) quad quad |Z| = sqrt(R^2 + (X_L - X_C)^2) quad quad phi = arctan((X_L - X_C)/R) $"),
            Math("$ I_\"ef\" = V_\"ef\" / (|Z|) $"),
            P("Si $phi > 0$ domina la bobina (circuito *inductivo*); si $phi < 0$, el condensador (*capacitivo*)."),
            Ex("$R = 30 upright(\"Ω\")$, $X_L = 60 upright(\"Ω\")$, $X_C = 20 upright(\"Ω\")$ a $100 upright(\"V\")$ eficaces", "$ |Z| = sqrt(30^2 + 40^2) = 50 upright(\"Ω\") quad I_\"ef\" = 100 / 50 = 2 upright(\"A\") quad phi = arctan(40/30) = \"53,1\" degree $"),
            H("Resonancia"),
            P("Como $X_L$ crece con la frecuencia y $X_C$ disminuye, hay una frecuencia en la que se igualan y se anulan: la impedancia es mínima ($|Z| = R$), la corriente máxima y el desfase cero."),
            Math("$ omega_0 = 1/sqrt(L C) quad quad f_0 = 1/(2 pi sqrt(L C)) $"),
            Tip("Así se sintoniza una radio: un RLC deja pasar sobre todo la frecuencia de resonancia. Cuidado con no olvidar el $2 pi$ al pasar de $omega_0$ a $f_0$."),
            Check("En resonancia, la impedancia de un RLC serie vale…", ["$0$", "$R$", "$X_L + X_C$"], 1, "$X_L - X_C = 0$ y queda solo la parte real."),
        ],
    },
];
