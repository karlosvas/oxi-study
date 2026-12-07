use crate::subject::Block::*;
use crate::subject::Lesson;

pub const LESSONS: &[Lesson] = &[
    Lesson {
        key: "f5.waves",
        topic: 6,
        title: "Maxwell y las ondas electromagnéticas",
        summary: "Las cuatro ecuaciones de Maxwell, el espectro electromagnético y la energía que transportan las ondas.",
        skills: &["ffi.wave.lambda", "ffi.wave.spectrum"],
        blocks: &[
            P("Maxwell reunió en cuatro ecuaciones todo lo visto hasta ahora (Coulomb, Gauss, Ampère y Faraday), unificó electricidad y magnetismo en el *campo electromagnético* y dedujo que la luz es una onda electromagnética."),
            Math("#table(columns: 2, align: (left, left), stroke: none, [Gauss (eléctrico)], [$integral.cont arrow(E) dot d arrow(S) = Q slash epsilon_0$], [Gauss (magnético)], [$integral.cont arrow(B) dot d arrow(S) = 0$], [Faraday], [$integral.cont arrow(E) dot d arrow(l) = -(d Phi_B)/(d t)$], [Ampère-Maxwell], [$integral.cont arrow(B) dot d arrow(l) = mu_0 I + mu_0 epsilon_0 (d Phi_E)/(d t)$])"),
            P("Gauss magnético dice que no hay monopolos. Faraday y Ampère-Maxwell dicen que un campo eléctrico variable crea uno magnético y viceversa: se van regenerando y viajan juntos como una onda, *perpendiculares* entre sí y a la dirección de propagación."),
            Math("$ c = lambda f = 1/sqrt(mu_0 epsilon_0) = 3 dot 10^8 upright(\"m/s\") $"),
            H("Espectro electromagnético"),
            P("Todas las ondas electromagnéticas son lo mismo; solo cambian la longitud de onda y la frecuencia. De menor a mayor frecuencia (y energía):"),
            Math("#table(columns: 3, align: (left, center, left), table.header([Zona], [$lambda$], [Ejemplo]), [Radio], [$> 10 upright(\"cm\")$], [FM, AM, TV], [Microondas], [$1 upright(\"mm\") - 10 upright(\"cm\")$], [wifi, radar, horno], [Infrarrojo], [$750 upright(\"nm\") - 1 upright(\"mm\")$], [mandos, calor], [Visible], [$400 - 750 upright(\"nm\")$], [rojo → violeta], [Ultravioleta], [$10 - 400 upright(\"nm\")$], [bronceado], [Rayos X], [$\"0,01\" - 10 upright(\"nm\")$], [radiografías], [Gamma], [$< \"0,01\" upright(\"nm\")$], [núcleos])"),
            Ex("Wifi a $\"2,4\" upright(\"GHz\")$", "$ lambda = (3 dot 10^8)/(\"2,4\" dot 10^9) = \"0,125\" upright(\"m\") = \"12,5\" upright(\"cm\") $\nMicroondas, frontera con radio."),
            H("Energía"),
            Def("Vector de Poynting", "$arrow(S) = (arrow(E) times arrow(B))/mu_0$: apunta en la dirección de propagación y su módulo medio es la *intensidad*, potencia por unidad de área (W/m²)."),
            Tip("Mayor frecuencia = menor longitud de onda = más energía por fotón. Por eso el UV quema y la radio no."),
            Check("¿Cuál tiene mayor frecuencia?", ["Microondas", "Luz roja", "Luz violeta"], 2, "Dentro del visible, el violeta tiene la $lambda$ más corta."),
            Check("¿Qué dice la ley de Gauss para el campo magnético?", ["Que el flujo por una superficie cerrada es nulo", "Que $arrow(B)$ es nulo dentro de un conductor", "Que $arrow(B)$ depende de $1/r^2$"], 0, "No hay monopolos: todas las líneas que entran, salen."),
        ],
    },
    Lesson {
        key: "f5.photons",
        topic: 6,
        title: "Fotones y efecto fotoeléctrico",
        summary: "La luz también es partícula: energía del fotón, trabajo de extracción y energía cinética de los electrones.",
        skills: &["ffi.photo"],
        blocks: &[
            P("Al iluminar un metal pueden salir electrones. La física clásica no explicaba por qué solo pasa por encima de cierta frecuencia, aunque la luz sea muy intensa. Einstein lo explicó en 1905: la luz llega en paquetes, los *fotones*."),
            Math("$ E = h f = (h c)/lambda quad quad h = \"6,63\" dot 10^(-34) upright(\"J s\") $"),
            Def("Ecuación de Einstein", "Cada fotón cede su energía a un electrón. Si supera el trabajo de extracción del metal $W_0$, el electrón sale con energía cinética máxima $E_c = h f - W_0$."),
            P("La *frecuencia umbral* es $f_0 = W_0 slash h$: por debajo no sale ningún electrón, por mucha intensidad que haya. Más intensidad = más fotones = más electrones, pero no más rápidos."),
            Ex("Luz de $200 upright(\"nm\")$ sobre cinc ($W_0 = \"4,3\" upright(\"eV\")$)", "$ E = (\"6,63\" dot 10^(-34) dot 3 dot 10^8)/(2 dot 10^(-7)) = \"9,95\" dot 10^(-19) upright(\"J\") = \"6,22\" upright(\"eV\") $\n$ E_c = \"6,22\" - \"4,3\" = \"1,92\" upright(\"eV\") $"),
            Tip("Trabaja en eV: divide los julios entre $\"1,6\" dot 10^(-19)$. Atajo: $E [upright(\"eV\")] approx 1240 slash lambda [upright(\"nm\")]$."),
            Check("Si se duplica la intensidad de la luz (misma frecuencia), la energía cinética máxima de los electrones…", ["Se duplica", "No cambia", "Se reduce"], 1, "Solo depende de $h f - W_0$; la intensidad cambia cuántos electrones salen."),
        ],
    },
];
