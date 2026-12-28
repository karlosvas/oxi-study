# oxide::study

App para aprender las asignaturas de UNIR en el móvil (Nothing Phone 3) y en el escritorio, escrita en Rust con Slint. Ahora mismo trae **Álgebra y Matemática Discreta** y **Fundamentos Físicos de la Informática**; se cambia de una a otra desde el selector de la cabecera o en Ajustes. Diseño propio tipo cuaderno (Papel o Pizarra, cinco colores de rotulador). Las fórmulas se componen con **Typst** integrado (fracciones, matrices, vectores, unidades, tablas), como en un libro. Todo se guarda en local (SQLite) y, si inicias sesión, también en tu cuenta, para ver el mismo progreso en el PC y en el móvil.

## Qué hace

- **Aprender**: el temario en lecciones cortas (26 de Álgebra y 17 de Física) con definiciones, fórmulas, ejemplos resueltos, errores típicos y preguntas para comprobar que lo has entendido.
- **Practicar**: ejercicios generados sin fin y corregidos al momento, con **solución paso a paso**.
  - Álgebra: tablas de verdad, inducción, matrices, Gauss, Simplex, Euclides, congruencias, teorema chino del resto, relaciones, Warshall, grafos, ABB…
  - Física: vectores, Coulomb, campo y potencial, condensadores, Lorentz, Faraday, LR, ondas, efecto fotoeléctrico, Ohm, Kirchhoff, RC, alterna y RLC. Se responde en notación científica (tecla ·10ⁿ) con un 2 % de tolerancia.
  - Hay pistas (primero el método), acceso directo a la lección y repetición al final de lo que falles. La app elige más a menudo lo que peor llevas y el tema de la semana.
- **Simulacros**: tests de 10 preguntas como los de UNIR (teoría + ejercicios), o un examen de 20 con todo lo visto. Nota de 0 a 10 y repaso de fallos.
- **Test del manual**: los test de 10 preguntas que trae el manual al final de los temas 1 a 4 de Álgebra, en su orden y con la explicación de cada respuesta (el manual no trae las soluciones; están razonadas).
- **Cuenta**: inicia sesión en Ajustes y tu progreso se sincroniza solo entre el PC y el móvil a través de un Worker de Cloudflare (carpeta `cloud/`). Es una cuenta única, sin registro abierto: se crea con `node cloud/add-user.mjs`.
- **Tarjetas**: la teoría y las fórmulas con repetición espaciada (OTRA VEZ / BIEN / FÁCIL).
- **Mis clases** (solo en el PC): sube el vídeo de una clase grabada y vela con una línea de tiempo por temas, que se salta el relleno y se para a preguntarte. Los temas, los apuntes y las preguntas los escribe Claude con tu cuenta: la app copia las instrucciones y los subtítulos, abre Claude y luego importa el JSON que te devuelva. También hay búsqueda en lo que dice el profesor y repaso de preguntas de todas las clases. El modo cine (tecla T) pone el vídeo a todo el ancho y baja los apuntes. Los vídeos se quedan en tu PC. Necesita `mpv` instalado (usa `libmpv`).
- **Progreso**: dominio por tema y por habilidad, racha, puntos débiles y cuenta atrás a las entregas y exámenes de cada asignatura.

## Probar

```sh
cargo run -p oxide-study          # escritorio (también se puede responder con el teclado)
tools/apk.sh                      # APK en dist/oxide-study.apk; si hay móvil conectado, lo instala
```

Cada clase sale solo en su asignatura: la que tengas elegida al subirla, o la que diga su JSON en `"asignatura"` (`amd` o `ffi`).

Para cargar varias clases de una vez, con el vídeo, el JSON y los subtítulos llamados igual (`clase7.mp4`, `clase7.json`…):

```sh
cargo run -p oxide-study -- importar clase7.mp4 clase7.json clase8.mp4 clase8.json
```

En el móvil: copia `dist/oxide-study.apk` y ábrelo, o con cable `adb install -r dist/oxide-study.apk`.
