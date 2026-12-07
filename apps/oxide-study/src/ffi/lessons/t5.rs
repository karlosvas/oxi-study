use crate::subject::Block::*;
use crate::subject::Lesson;

pub const LESSONS: &[Lesson] = &[
    Lesson {
        key: "f4.faraday",
        topic: 5,
        title: "Flujo y ley de Faraday-Lenz",
        summary: "Flujo magnético, la fem inducida y el sentido de la corriente que se induce.",
        skills: &["ffi.ind.flux", "ffi.ind.faraday"],
        blocks: &[
            Def("Flujo magnético", "Cuántas líneas de campo atraviesan una superficie: $Phi = arrow(B) dot arrow(S) = B S cos theta$, con $theta$ el ángulo entre $arrow(B)$ y la normal. Se mide en webers (Wb = T·m²)."),
            P("Para una bobina de $N$ espiras el flujo total es $N$ veces el de una espira. Es máximo con el campo perpendicular a la espira ($theta = 0$) y nulo si el campo es paralelo a ella."),
            Def("Ley de Faraday-Lenz", "Si el flujo a través de un circuito cambia, se induce una fuerza electromotriz $epsilon = -N (d Phi)/(d t)$."),
            P("El flujo puede cambiar porque cambia $B$, el área o el ángulo (una espira que gira: así funcionan los generadores y los alternadores)."),
            Def("Ley de Lenz", "El signo menos: la corriente inducida crea un campo que se *opone a la variación* del flujo que la produce."),
            Ex("Bobina de 100 espiras y $50 upright(\"cm²\")$; $B$ pasa de 0 a $\"0,5\" upright(\"T\")$ en $\"0,1\" upright(\"s\")$", "$ Delta Phi = \"0,5\" dot 5 dot 10^(-3) = \"2,5\" dot 10^(-3) upright(\"Wb\") quad |epsilon| = 100 dot (\"2,5\" dot 10^(-3))/(\"0,1\") = \"2,5\" upright(\"V\") $"),
            Tip("Un imán quieto dentro de una bobina no induce nada: hace falta que el flujo *cambie*. Y si acercas el norte de un imán, la espira «se defiende» poniendo un norte enfrente."),
            Check("Una espira gira en un campo uniforme. ¿Cuándo es máximo el flujo?", ["Con $arrow(B)$ paralelo al plano de la espira", "Con $arrow(B)$ perpendicular al plano de la espira", "Nunca cambia"], 1, "Entonces $arrow(B)$ es paralelo a la normal y $cos 0 = 1$."),
        ],
    },
    Lesson {
        key: "f4.inductance",
        topic: 5,
        title: "Inductancia y circuitos LR",
        summary: "Autoinducción, inductancia mutua, cómo crece la corriente en una bobina y su energía.",
        skills: &["ffi.ind.lr", "ffi.ind.energy"],
        blocks: &[
            Def("Autoinductancia", "Una bobina con corriente crea un flujo sobre sí misma proporcional a esa corriente: $Phi = L I$. $L$ se mide en henrios (H)."),
            P("Si la corriente cambia, la bobina induce en sí misma una fem que se opone al cambio: $epsilon = -L (d I)/(d t)$. Es la «inercia» de la corriente."),
            Def("Inductancia mutua", "Si dos bobinas están cerca, el flujo de una atraviesa la otra: $Phi_2 = M I_1$. Es el principio del transformador."),
            H("Circuito LR"),
            P("Al conectar una bobina y una resistencia a una fuente, la corriente no salta de golpe: crece de forma exponencial hasta $V/R$."),
            Math("$ I(t) = V/R (1 - e^(-t slash tau)) quad quad tau = L / R $"),
            P("En un tiempo $tau$ la corriente llega al 63 % de su valor final; tras unos $5 tau$, prácticamente al 100 %. Al desconectar decae como $I_0 e^(-t slash tau)$."),
            Math("$ E = 1/2 L I^2 $"),
            Ex("$L = 100 upright(\"mH\")$, $R = 20 upright(\"Ω\")$, $V = 12 upright(\"V\")$", "$ tau = (\"0,1\")/20 = 5 upright(\"ms\") quad I_\"final\" = 12/20 = \"0,6\" upright(\"A\") quad E = 1/2 dot \"0,1\" dot \"0,6\"^2 = \"0,018\" upright(\"J\") $"),
            Tip("La bobina y el condensador son gemelos: en el LR, $tau = L slash R$; en el RC, $tau = R C$. Energías: $1/2 L I^2$ y $1/2 C V^2$."),
            Check("¿Qué pasa con $tau$ si se duplica $R$ en un circuito LR?", ["Se duplica", "Se reduce a la mitad", "No cambia"], 1, "$tau = L slash R$."),
        ],
    },
];
