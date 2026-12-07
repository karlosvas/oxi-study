use crate::subject::Block::*;
use crate::subject::Lesson;

pub const LESSONS: &[Lesson] = &[
    Lesson {
        key: "f3.sources",
        topic: 4,
        title: "Fuentes del campo magnético",
        summary: "Imanes, corrientes, la ley de Biot-Savart, el hilo, la espira y el solenoide.",
        skills: &["ffi.mag.wire"],
        blocks: &[
            P("Los campos magnéticos los crean los imanes y las *cargas en movimiento* (corrientes). Las líneas de campo son cerradas: salen del polo norte y entran por el sur, y no existen monopolos magnéticos."),
            Def("Campo magnético", "$arrow(B)$, medido en teslas (T). El campo terrestre es de unos $5 dot 10^(-5) upright(\"T\")$; un imán de nevera, unos $10^(-2) upright(\"T\")$."),
            Def("Ley de Biot-Savart", "Cada trozo de corriente $I d arrow(l)$ crea $d arrow(B) = mu_0 / (4 pi) (I d arrow(l) times hat(r))/r^2$, con $mu_0 = 4 pi dot 10^(-7) upright(\"T m/A\")$."),
            Math("#table(columns: 2, align: (left, center), stroke: none, [Hilo recto indefinido], [$B = (mu_0 I)/(2 pi r)$], [Centro de una espira], [$B = (mu_0 I)/(2 R)$], [Interior de un solenoide], [$B = mu_0 (N I)/L = mu_0 n I$])"),
            P("En el hilo, las líneas son circunferencias alrededor de la corriente; su sentido se obtiene con la *regla de la mano derecha*: el pulgar en el sentido de $I$ y los dedos indican $arrow(B)$."),
            Ex("Hilo con $10 upright(\"A\")$, a $5 upright(\"cm\")$", "$ B = (4 pi dot 10^(-7) dot 10)/(2 pi dot \"0,05\") = 4 dot 10^(-5) upright(\"T\") $\nDel orden del campo terrestre: por eso los cables desvían las brújulas."),
            Tip("Atajo útil: $mu_0 / (2 pi) = 2 dot 10^(-7)$, así que el hilo es $B = 2 dot 10^(-7) I / r$."),
            Check("Si se duplica la distancia a un hilo, el campo…", ["Se reduce a la cuarta parte", "Se reduce a la mitad", "No cambia"], 1, "En el hilo $B prop 1/r$, no $1/r^2$."),
        ],
    },
    Lesson {
        key: "f3.forces",
        topic: 4,
        title: "Fuerzas magnéticas",
        summary: "Fuerza de Lorentz, trayectorias circulares, fuerza sobre un conductor y efecto Hall.",
        skills: &["ffi.mag.lorentz", "ffi.mag.radius", "ffi.mag.wireforce"],
        blocks: &[
            Def("Fuerza de Lorentz", "Sobre una carga que se mueve en un campo magnético: $arrow(F) = q arrow(v) times arrow(B)$, de módulo $F = |q| v B sin theta$."),
            P("La fuerza es perpendicular a la velocidad: no hace trabajo y no cambia la rapidez, solo curva la trayectoria. Si $arrow(v)$ es paralela a $arrow(B)$, la fuerza es nula. Si además hay campo eléctrico, $arrow(F) = q (arrow(E) + arrow(v) times arrow(B))$."),
            H("Movimiento circular"),
            P("Si la carga entra perpendicular a un campo uniforme, describe una circunferencia. Igualando la fuerza magnética a la centrípeta:"),
            Math("$ |q| v B = m v^2 / r quad => quad r = (m v)/(|q| B) quad quad T = (2 pi m)/(|q| B) $"),
            Ex("Protón a $10^6 upright(\"m/s\")$ en $\"0,1\" upright(\"T\")$", "$ r = (\"1,67\" dot 10^(-27) dot 10^6)/(\"1,6\" dot 10^(-19) dot \"0,1\") = \"0,104\" upright(\"m\") $\nUn electrón con la misma velocidad giraría en un radio 1836 veces menor y en sentido contrario."),
            H("Fuerza sobre una corriente"),
            Math("$ arrow(F) = I arrow(L) times arrow(B) quad quad F = I L B sin theta $"),
            P("Es el principio de los motores eléctricos y de los altavoces. Dos hilos paralelos con corrientes del mismo sentido se *atraen*; de sentidos opuestos, se repelen."),
            Def("Efecto Hall", "En un conductor con corriente dentro de un campo $arrow(B)$, la fuerza de Lorentz acumula cargas en un lado y aparece una tensión transversal (tensión Hall). Permite medir campos y saber el signo de los portadores."),
            Tip("Para el sentido de $arrow(v) times arrow(B)$ usa la mano derecha (índice $arrow(v)$, corazón $arrow(B)$, pulgar $arrow(F)$) y *dale la vuelta si la carga es negativa*."),
            Check("Una carga se mueve paralela a $arrow(B)$. La fuerza magnética es…", ["Máxima", "Nula", "Perpendicular a $arrow(B)$ y máxima"], 1, "$sin 0 degree = 0$."),
            Check("¿Qué le hace la fuerza magnética a la energía cinética de una carga?", ["La aumenta", "No la cambia", "La disminuye"], 1, "Es perpendicular a $arrow(v)$: no hace trabajo."),
        ],
    },
];
