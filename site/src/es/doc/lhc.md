---
title: Mapa de teclas Left Hand Control
description: Introducción al mapa de teclas Left Hand Control de Ivan Key.
---
# Mapa de teclas Left Hand Control

Autor: Ivan Key.

El nombre Left Hand Control (LHC, por sus siglas en inglés) habla por sí solo: es un mapa de teclas diseñado en torno a la mano izquierda. Todo el control de la computadora y la edición de texto se realizan con la mano izquierda, mientras que la mano derecha descansa sobre el mouse de forma predeterminada y solo se mueve al teclado para escribir texto.

Left Hand Control es un replanteamiento completo de cómo trabajas con el teclado —en concreto, de todo aquello que *no* es escribir texto—. Ese es el límite de LHC: se encarga de los atajos, capas, símbolos, macros y acciones, no de las distribuciones para escribir texto. Por eso, Left Hand Control es totalmente compatible con la mecanografía al tacto, las distribuciones ergonómicas como Dvorak y Colemak, y cualquier distribución de teclado para cualquier idioma.

Te recomendamos leer los consejos para [empezar a usar LHC](./lhc-recommendations#getting-started). Esa misma página incluye un [plan de aprendizaje de LHC](./lhc-recommendations#learning-plan) sugerido. También puedes consultar el [JSON](https://github.com/bozonx/tecloid/blob/main/crates/tecloid-core/assets/lhc1.tecloid-keymap) de este mapa de teclas.

## Objetivos de Left Hand Control {#goals}

Left Hand Control es el resultado de un año y medio de investigación y experimentación por parte de Ivan Key para encontrar la ubicación óptima de cada elemento de un mapa de teclas: símbolos, macros, acciones y disparadores de capas.

Los objetivos principales fueron:

- **Reducir drásticamente la frecuencia con la que la mano derecha deja el mouse para ir al lado derecho del teclado** trasladando atajos y macros al lado izquierdo. Esto resuelve por fin el conflicto de la mano derecha (¿debería estar en el mouse o en el teclado?): en LHC, la posición base de la mano derecha es el mouse y solo pasa al teclado cuando necesitas escribir.
- **Replantear los atajos ineficientes de los sistemas operativos** que hacen que funciones modernas excelentes, como los escritorios virtuales, apenas se utilicen.
- **Ofrecer un conjunto de macros de edición de texto** que reemplacen los incómodos atajos estándar que te obligan a estirar la mano hacia las teclas de flecha. Mejor aún, estas macros de texto convierten incluso el editor más sencillo —o un simple campo de texto en el navegador— en un editor avanzado.
- **Estandarizar la ubicación de los símbolos** en capas dedicadas para que los símbolos estén siempre exactamente en el mismo lugar, sin importar la distribución de teclado activa.
- **Crear un mapa de teclas** que funcione bien tanto en **teclados tradicionales como en teclados divididos (split)**. LHC funciona muy bien en cualquier teclado, aunque la [máxima comodidad](./lhc-recommendations#keyboards) se consigue en teclados divididos o en teclados tradicionales con barra espaciadora corta.
- Hacer que los [**escritorios virtuales**](#virtual-desktops) sean sencillos y realmente útiles en el trabajo diario.

Todo esto aumenta la eficiencia. Igual de importante es que LHC reduce la fatiga que se acumula a lo largo de una larga jornada frente a la computadora por pequeñas fricciones cada vez que te topas con un obstáculo, como:

- Pulsar combinaciones de teclas innecesariamente incómodas o complejas
- Recordar atajos dispersos y arbitrarios por razones históricas repartidos entre capas
- Separar la mano de la fila guía para un atajo y luego tener que volver a ubicarla al tacto al mecanografiar
- Mover la mano derecha de un lado a otro porque ciertos atajos están en el lado derecho del teclado

Más allá de estos objetivos prácticos, existen metaobjetivos subjetivos:

- Eliminar la sensación de estar peleando constantemente con tu computadora
- Lograr una sensación de armonía entre persona y computadora
- Ayudarte a mantener el estado de flujo eliminando interrupciones que te sacan de él

En última instancia, la meta es que la computadora se sienta como una extensión de tu propio pensamiento. El autor de LHC cree que esto es alcanzable con la tecnología actual simplemente replanteando cómo controlamos y enviamos entradas a nuestras computadoras, sin tener que esperar a interfaces cerebro-computadora que nos permitan escribir a la velocidad del pensamiento.

## Principios fundamentales de Left Hand Control {#principles}

- **Menos desplazamientos de la mano derecha:** como indica su nombre, LHC prioriza la mano izquierda, de modo que la mano derecha permanece casi siempre en el mouse y solo va al teclado para escribir. También reduce los desplazamientos de la mano derecha al ofrecer navegación de texto en el lado derecho de la capa `Edit` y selección desde el teclado en la capa `Select`.
- **Independiente de la distribución de idioma**: cada símbolo y signo de puntuación permanece en el mismo lugar en todas las distribuciones de teclado.
- **Como máximo dos teclas por combinación**: LHC nunca usa combinaciones de más de dos teclas; cada combinación es una sola tecla o un disparador de capa más una tecla de esa capa.
- **Uso activo de los pulgares**: en los mapas de teclas estándar, los pulgares casi solo pulsan la barra espaciadora; en LHC hacen mucho más trabajo.
- **Sin teclas inalcanzables fuera de la fila guía.** La única excepción es `Escape`, que puede quedar demasiado lejos según tu teclado, aunque existen [recomendaciones para reasignarla](./lhc-recommendations#escape-key). Todo LHC cabe en solo 42 teclas (aparte de `Escape` y la fila numérica opcional): 3 teclas para el pulgar y 18 teclas para los demás dedos en cada mano.
- **La fila superior de números no se usa para escribir dígitos**, porque resulta difícil alcanzarla con la postura habitual en la que las muñecas descansan sobre el escritorio en lugar de flotar ergonómicamente sobre él. En LHC, los dígitos viven en la capa [Symbols](#layer-symbols), bajo las teclas de letras de la mano derecha.
- **Una curva de aprendizaje suave**: LHC es un complemento y no un reemplazo de tu mapa de teclas estándar, así que puedes adoptarlo de inmediato sin romper tu flujo de trabajo actual, incorporando nuevas funciones capa por capa.

### Posición estandarizada de manos y dedos {#hand-position}

- Tu mano derecha descansa sobre el mouse por defecto y se mueve al lado derecho del teclado solo cuando escribes texto. Tu mano izquierda permanece siempre en el lado izquierdo del teclado.
- Tu pulgar izquierdo descansa por defecto sobre la tecla `Desktop` (`AltLeft`, justo a la izquierda de `Space`); al escribir, ambos pulgares descansan sobre la barra espaciadora, uno a cada lado.
- Tus otros dedos permanecen siempre en la fila guía sin desplazarse, de modo que toda la escritura y el control de la computadora ocurren al alcance natural de los dedos.
- La numeración de los dedos y su ubicación en la fila guía coinciden con la mecanografía al tacto estándar. En una distribución QWERTY, por ejemplo:
  - Mano izquierda:
    - dedo 1 — `F`
    - dedo 2 — `D`
    - dedo 3 — `S`
    - dedo 4 — `A`
  - Mano derecha:
    - dedo 1 — `J`
    - dedo 2 — `K`
    - dedo 3 — `L`
    - dedo 4 — `'`

### 4 escritorios virtuales {#virtual-desktops}

LHC fomenta trabajar con cuatro escritorios virtuales, cada uno con un propósito específico y su propio conjunto de aplicaciones:

1. Escritorio 1 — **Notes**. Mantén aquí tu aplicación de notas y tareas: Obsidian, Zettel Notes, etc.
2. Escritorio 2 — **Browser**. Mantén aquí abierto tu navegador web principal.
3. Escritorio 3 — **Work**. Realiza aquí tu trabajo principal en aplicaciones como tu IDE, DAW, editor de video, etc.
4. Escritorio 4 — **Files**. Mantén aquí abierto tu gestor de archivos —idealmente uno con pestañas, como Dolphin— junto con cualquier otra aplicación que no encaje en los grupos principales.

## Teclas disparadoras y sus funciones {#trigger-keys}

En LHC, cada capa tiene un nombre y ese mismo nombre corresponde a su tecla [disparadora de capa](./glossary#layers). Vale la pena memorizar estos nombres, ya que cada tecla ocupa una posición fija en el teclado.

Aquí están todas las teclas disparadoras, en sentido contrario a las agujas del reloj:

### Select {#trigger-select}

- Ubicación: `Tab`
- Capa: [Select](#layer-select), con macros para seleccionar texto y edición avanzada
- Pulsación simple: escribe `Tab`

### Edit {#trigger-edit}

- Ubicación: `CapsLock`
- Capa: [Edit](#layer-edit), para edición de texto y navegación sin mouse
- Pulsación simple: **pega desde el portapapeles**

### `ShiftLeft` {#trigger-shiftleft}

- Mantener pulsada: actúa como un `Shift` normal
- Pulsación simple: escribe `Enter`

### App {#trigger-app}

- Ubicación: la tecla a la izquierda de `AltLeft`, normalmente `MetaLeft`
- Mantener pulsada: actúa como un `Control` normal (en mapas de teclas específicos por aplicación puedes reemplazar esta capa por una propia y colocar ahí los atajos de la aplicación)
- Pulsación simple: abre la **primera página del menú de acciones rápidas**

### Desktop {#trigger-desktop}

- Ubicación: `AltLeft`
- Capa: [Desktop](#layer-desktop), para la gestión del escritorio y las ventanas
- Pulsación simple: **copiar**
- Doble pulsación: **cortar**

### Symbols {#trigger-symbols}

- Ubicación: `AltRight`
- Capa: [Symbols](#layer-symbols), para símbolos y dígitos
- Pulsación simple: escribe `,`
- Doble pulsación: escribe `.`

### F-keys {#trigger-f-keys}

- Ubicación: la tecla a la derecha de `AltRight`, normalmente `ContextMenu` o `ControlRight`
- Capa: [F-keys](#layer-f-keys), para símbolos adicionales, emojis y `F1`–`F12`
- Pulsación simple: escribe `.`

### `ShiftRight` {#trigger-shiftright}

- Mantener pulsada: actúa como un `Shift` normal
- Pulsación simple: escribe un **signo menos** (`-`)

### Notas adicionales {#additional-keys}

- La barra espaciadora no tiene ninguna función adicional: simplemente escribe un espacio como siempre.
- `Escape` funciona de forma normal (puedes [reasignarla](./lhc-recommendations#escape-key) en teclados donde esté en una posición incómoda o no exista).
- La fila numérica no se usa para escribir dígitos, pero en la capa [Select](#layer-select) las teclas `1`–`9` cambian de distribución de teclado por índice, y en la capa [Desktop](#layer-desktop) las mismas teclas activan aplicaciones según su posición en la barra de tareas.
- Para conservar el acceso a `Alt`, recomendamos reasignar `AltLeft` a `ControlLeft` y `MetaLeft` a `ControlRight`.

## Capas {#layers}

Las capas no son tan difíciles de memorizar como podrían parecer: solo hay 5 y la mayoría de lo esencial está en el lado izquierdo. Memorizarlas resulta mucho más fácil porque las teclas están agrupadas de forma lógica dentro de cada capa y varios grupos se reflejan entre capas.

Explora las capas a continuación y elige lo que te ayude de inmediato para empezar por esas teclas. En general, comenzar por los lados izquierdos de las capas [Symbols](#layer-symbols) y [Desktop](#layer-desktop) es lo que ofrece mayor beneficio desde el primer momento.

## Capa Select {#layer-select}

Esta capa contiene macros para seleccionar texto y editarlo mediante copiar, cortar y pegar.

### Lado izquierdo {#select-left}

El grupo principal se ubica bajo los dedos 2 y 3. `W` y `E` funcionan como puntos cardinales: **W** de *west* (oeste / izquierda) y **E** de *east* (este / derecha):

| Dedo 3 (izquierda / oeste)                              | Dedo 2 (derecha / este)                                 |
| ------------------------------------------------------- | ------------------------------------------------------- |
| `KeyW` — cortar todo desde el cursor hasta el inicio de la línea | `KeyE` — cortar todo desde el cursor hasta el final de la línea |
| `KeyS` — copiar todo desde el cursor hasta el inicio de la línea | `KeyD` — copiar todo desde el cursor hasta el final de la línea |
| `KeyX` — reemplazar todo desde el cursor hasta el inicio de la línea | `KeyC` — reemplazar todo desde el cursor hasta el final de la línea |

#### Otras teclas {#select-other-keys}

- `KeyQ` — Deshacer (Undo)
- `KeyR` — `PageDown`
- `KeyT` — `PageUp`
- `KeyA` — envía `Ctrl+Slash`, usado habitualmente en los IDE para alternar comentarios de código
- `KeyF` — macro para cortar toda la línea incluyendo su salto de línea (ubicada en el mismo lugar que la eliminación de línea mediante `Ctrl+Shift+KeyK` en la capa Edit; usa esta macro si el atajo de la capa Edit no funciona en alguna aplicación)
- `KeyG` — seleccionar toda la línea
- `KeyZ` — Rehacer (Redo; también disponible con `Shift+Tab+KeyQ`). Tecloid envía `Ctrl+KeyY` en Windows o `Ctrl+Shift+KeyZ` en Linux
- `KeyV` — reemplazar toda la línea con el contenido del portapapeles
- `KeyB` — reemplazar la palabra actual con el contenido del portapapeles

### Lado derecho {#select-right}

El lado derecho refleja en gran medida el lado derecho de la capa [Edit](#layer-edit), lo que facilita recordarlo.

Grupos:

| Acción 1                                      | Acción 2                                     |
| --------------------------------------------- | -------------------------------------------- |
| `KeyY` — seleccionar hasta el inicio de línea | `KeyO` — seleccionar hasta el final de línea |
| `KeyN` — seleccionar palabra a la izquierda   | `Period` — seleccionar palabra a la derecha  |
| `KeyP` — seleccionar 5 líneas hacia arriba    | `Slash` — seleccionar 5 líneas hacia abajo   |
| `KeyU` — seleccionar una pantalla hacia abajo | `KeyI` — seleccionar una pantalla hacia arriba |

La fila guía también refleja la capa [Edit](#layer-edit):

- `KeyH` — seleccionar carácter a la izquierda
- `KeyJ` — seleccionar una línea hacia abajo
- `KeyK` — seleccionar una línea hacia arriba
- `KeyL` — seleccionar carácter a la derecha
- `Quote` — seleccionar la palabra bajo el cursor

Otras teclas:

- `1`, `2`, `3`, `4`, `5`, `6`, `7`, `8`, `9` — cambiar a la distribución de teclado en esa posición ordinal del sistema

## Capa Edit {#layer-edit}

Esta capa contiene macros de edición de texto y navegación.

### Lado izquierdo {#edit-left}

Los grupos principales aquí son acciones emparejadas en las filas superior e inferior.

| Fila superior                                                                                                                                             | Fila inferior                                                                                                                                         |
| --------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| `KeyQ` — insertar una línea en blanco encima de la línea actual y mover el cursor allí (funciona mejor desde la mitad o el final de la línea actual)      | `KeyZ` — insertar una línea en blanco debajo de la línea actual y mover el cursor allí                                                                |
| `KeyR` — pegar el contenido del portapapeles encima de la línea actual (funciona mejor desde la mitad o el final de la línea actual)                      | `KeyV` — pegar el contenido del portapapeles debajo de la línea actual (regla mnemotécnica: la `V` parece una flecha apuntando hacia abajo)           |
| `KeyT` — saltar al inicio del documento (regla mnemotécnica: **T**op, arriba)                                                                             | `KeyB` — saltar al final del documento (regla mnemotécnica: **B**ottom, abajo)                                                                        |

La fila guía contiene principalmente acciones sobre líneas:

- `KeyA` — abrir el menú emergente de emojis en su primera página (volver a pulsar avanza a la página siguiente de forma cíclica)
- `KeyS` — cortar la línea sin eliminar su salto de línea (regla mnemotécnica: **S**trip)
- `KeyD` — duplicar la línea (regla mnemotécnica: **D**uplicar / *Duplicate*)
- `KeyF` — eliminar toda la línea enviando `Ctrl+Shift+KeyK`. Algunos editores e IDE lo soportan de forma predeterminada; si el tuyo no, asigna `Ctrl+Shift+KeyK` a la eliminación de línea en su configuración
- `KeyG` — copiar toda la línea al portapapeles

Operaciones con palabras:

- `KeyW` — eliminar la parte izquierda de la palabra o la palabra anterior (regla mnemotécnica: **w**est: izquierda)
- `KeyE` — eliminar la parte derecha de la palabra o la palabra siguiente (regla mnemotécnica: **e**ast: derecha)
- `KeyX` — cortar la palabra (el cursor puede estar al principio o en medio de la palabra, no al final; regla mnemotécnica: el atajo estándar para cortar usa `KeyX`)
- `KeyC` — copiar la palabra al portapapeles (el cursor puede estar al principio o en medio de la palabra, no al final; regla mnemotécnica: el atajo estándar para copiar usa `KeyC`)

Otras teclas:

- `Space` — envía `Backspace`
- `AltLeft` (Desktop) — envía `Delete`
- `MetaLeft` (App) — cortar al portapapeles (útil si no te gusta hacer doble pulsación en `Desktop`)

::: tip 💡
Para recordar esta pareja, imagina que `Space` intenta comerse a `Desktop` y que `Desktop` intenta comerse a `Space`.
:::

### Lado derecho {#edit-right}

Grupos:

| Acción 1                                                        | Acción 2                                                       |
| --------------------------------------------------------------- | -------------------------------------------------------------- |
| `KeyY` — `Home`                                                 | `KeyO` — `End`                                                 |
| `KeyN` — saltar una palabra a la izquierda                      | `Period` — saltar una palabra a la derecha                     |
| `KeyP` — mover 5 líneas hacia arriba                            | `Slash` — mover 5 líneas hacia abajo                           |
| `KeyU` — mover el cursor al final de la línea inferior          | `KeyI` — mover el cursor al final de la línea superior         |
| `KeyM` — mover el cursor al inicio de la línea inferior         | `Comma` — mover el cursor al inicio de la línea superior       |

La fila guía ofrece navegación con flechas al estilo Vim:

- `KeyH` — izquierda
- `KeyJ` — abajo
- `KeyK` — arriba
- `KeyL` — derecha
- `Quote` — derecha + espacio (práctico para salir de paréntesis o comillas)

Observa que la columna bajo el dedo 1 se mueve hacia abajo, mientras que la columna bajo el dedo 2 se mueve hacia arriba.

## Capa Desktop {#layer-desktop}

Todo lo relacionado con la gestión del entorno de escritorio vive aquí.

### Lado izquierdo {#desktop-left}

Cambio de [escritorios virtuales](#virtual-desktops):

- `KeyF` — Escritorio 1 (Notes)
- `KeyD` — Escritorio 2 (Browser)
- `KeyS` — Escritorio 3 (Work)
- `KeyA` — Escritorio 4 (Files)

Cambio de distribuciones de teclado:

- `KeyV` — primera distribución de teclado
- `KeyC` — segunda distribución de teclado
- `KeyX` — tercera distribución de teclado

Otras teclas:

- `KeyW` — envía `Ctrl+KeyA` (seleccionar todo)
- `KeyT` — alternar «siempre encima» para la ventana activa
- `KeyG` — mover la ventana activa al siguiente escritorio virtual
- `KeyZ` — hacer una captura de pantalla (`PrintScreen`)
- `KeyB` — mostrar el historial del portapapeles
- `Tab` — carrusel selector de aplicaciones (el `Alt+Tab` estándar)
- `CapsLock` — cambiar directamente a la aplicación anterior
- `ShiftLeft` — envía `ShiftLeft+Enter`
- `Enter` — alternar Caps Lock
- `Backspace` — apagar la pantalla

::: info ℹ️
`KeyQ`, `KeyE`, `KeyR` y `MetaLeft` están reservadas para un asistente de IA para trabajo con texto y dictado por voz (una aplicación independiente, aún no publicada, del desarrollador de Tecloid).
:::

::: info ℹ️
`Desktop+CapsLock` cambia directamente a la aplicación anterior sin la animación del selector, a diferencia de `Desktop+Tab`, que recorre el selector animado de aplicaciones. Normalmente funciona tal cual, sin configuración adicional.
:::

### Lado derecho {#desktop-right}

Grupos:

| Acción 1                               | Acción 2                                |
| -------------------------------------- | --------------------------------------- |
| `KeyU` — minimizar ventana             | `KeyI` — maximizar ventana              |
| `KeyO` — alejar zoom                   | `KeyP` — acercar zoom                   |
| `KeyN` — bajar brillo de pantalla      | `KeyM` — subir brillo de pantalla       |
| `Comma` — bajar volumen de altavoces   | `Period` — subir volumen de altavoces   |

Teclas de la fila guía:

- `KeyH` — acoplar ventana a la izquierda
- `KeyJ` — acoplar ventana abajo
- `KeyK` — acoplar ventana arriba
- `L` — acoplar ventana a la derecha
- `Semicolon` — maximizar ventana verticalmente
- `Quote` — maximizar ventana horizontalmente

Otras teclas:

- `KeyY` — actúa como `Alt+F4`, cerrando la ventana activa
- `Slash` — silenciar/activar altavoces
- `ShiftRight` — silenciar/activar micrófono
- `1`, `2`, `3`, `4`, `5`, `6`, `7`, `8`, `9` — activar la aplicación en esa posición de la barra de tareas del sistema

## Capa Symbols {#layer-symbols}

### Lado izquierdo {#symbols-left}

```
< { [ ( |
# : ! ? &
$ ` ' " @
```

#### Fila superior: corchetes y paréntesis de apertura {#symbols-top-row}

- `KeyQ` — `<`
- `KeyW` — `{`
- `KeyE` — `[`
- `KeyR` — `(`
- `KeyT` — `|`

Los delimitadores siguen tres ideas:

- Los de apertura están en la capa Symbols y los de cierre en la capa [F-keys](#layer-f-keys), lo que los hace fáciles de recordar.
- `<>` se agrupa con los corchetes y paréntesis porque se usa así todo el tiempo, por ejemplo en etiquetas `<HTML>`.
- Para recordar el orden, mira `< { [ ( |`: hay una progresión visual. Imagina `|` como un paréntesis aplanado; a medida que te mueves hacia la izquierda, cada símbolo se curva más hacia afuera a la izquierda.

#### Fila guía {#symbols-home-row}

- `KeyA` — `#`
- `KeyS` — `:`
- `KeyD` — `!`
- `KeyF` — `?`
- `KeyG` — `&`

La lógica aquí es la siguiente:

- `: ! ?` son los signos de puntuación más frecuentes después del punto y la coma. Están ordenados de mayor a menor frecuencia de derecha a izquierda: el signo de interrogación es el más común de los tres, seguido de cerca por el de exclamación.
- `#` se memoriza rápido si escribes en Markdown, donde marca encabezados. De hecho, `#` originó la idea inicial de LHC: el autor se cansó de cambiar de distribución de teclado solo para escribir `#` mientras redactaba Markdown en su idioma nativo.
- `&` se encuentra justo debajo de `|` porque ambos son operadores booleanos en programación.

#### Fila inferior {#symbols-bottom-row}

- `KeyZ` — `$`
- `KeyX` — `` ` ``
- `KeyC` — `'`
- `KeyV` — `"`
- `KeyB` — `@`

Aquí:

- Los distintos tipos de comillas están agrupados. La comilla más «completa» —la comilla doble `"`— está bajo el dedo 1, la comilla simple `'` queda a su izquierda y el acento grave (backtick) `` ` `` más a la izquierda.
- `$` y `@` simplemente hay que memorizarlos; no hay una regla estricta detrás. Si te ayuda, fíjate en que en QWERTY `#` y `$` están uno al lado del otro; en LHC siguen juntos, solo que apilados verticalmente.

### Lado derecho {#symbols-right}

```
^ 7 8 9 + -
* 4 5 6 = %
0 1 2 3 / _
```

La mayor parte del lado derecho es un teclado numérico, muy fácil de aprender: imita el bloque numérico de un teclado completo, con el `1` en la esquina inferior izquierda y el `0` justo a su izquierda.

- `0` — `KeyN`
- `1` — `KeyM`
- `2` — `Comma`
- `3` — `Period`
- `4` — `KeyJ`
- `5` — `KeyK`
- `6` — `KeyL`
- `7` — `KeyU`
- `8` — `KeyI`
- `9` — `KeyO`

Los demás símbolos alrededor del teclado numérico son matemáticos, salvo `_`:

- `^` — `KeyY`
- `+` — `KeyP`
- `-` — `BracketLeft`: un signo menos duplicado para que puedas escribir expresiones matemáticas sin soltar el disparador Symbols
- `*` — `KeyH`
- `=` — `Semicolon`
- `%` — `Quote`
- `/` — `Slash`
- `_` — `ShiftRight`

Lamentablemente, no hay una regla mnemotécnica limpia para todos estos, así que simplemente toca aprenderlos. Un patrón orientativo: la esquina superior izquierda (`^ + *`) reúne operadores que suelen hacer los números más grandes, mientras que la esquina inferior derecha (`- % /`) reúne operadores que los hacen más pequeños.

## Capa F-keys {#layer-f-keys}

Esta capa refleja gran parte de la capa Symbols. También incluye emojis diseñados para [listas de tareas y toma de notas](./markemo).

### Lado izquierdo {#f-keys-left}

```
>  }  ]  )  ☝️
№  ;  ‼️ ❓ ❌
€  ~  ⏩ ✅ ℹ️
```

#### Fila superior {#f-keys-top-row}

Esta fila contiene los delimitadores de cierre, reflejando exactamente los de apertura de la capa [Symbols](#symbols-top-row).

- `KeyQ` — `>`
- `KeyW` — `}`
- `KeyE` — `]`
- `KeyR` — `)`
- `KeyT` — `☝️`

#### Fila guía {#f-keys-home-row}

- `KeyA` — `№`
- `KeyS` — `;`
- `KeyD` — `‼️`
- `KeyF` — `❓`
- `KeyG` — `❌`

`№` refleja `#` en la capa [Symbols](#layer-symbols), `;` refleja `:`, y los emojis `‼️` y `❓` reflejan `!` y `?`.

#### Fila inferior {#f-keys-bottom-row}

- `KeyZ` — `€`
- `KeyX` — `~`
- `KeyC` — `⏩`
- `KeyV` — `✅`
- `KeyB` — `ℹ️`

`€` ocupa el mismo lugar que `$` en la capa Symbols, y `~` comparte la posición de `` ` `` (igual que en QWERTY inglés, donde la virgulilla y el acento grave están en la misma tecla).

La marca de verificación `✅` se parece visualmente a la letra `V`, y `ℹ️` ocupa el mismo lugar que `@` en la capa [Symbols](#layer-symbols) (piensa en *internet* / *información*).

### Lado derecho {#f-keys-right}

```
F12 F7 F8 F9 ⬆️ ⬇️
F11 F4 F5 F6 ≠ ⚡
F10 F1 F2 F3 \ 👀
```

El lado derecho está compuesto principalmente por teclas de función: `F1`–`F9` coinciden con los dígitos `1`–`9` de la capa [Symbols](#layer-symbols), `F10` está en el lugar del `0`, y `F11` y `F12` continúan hacia arriba en orden ascendente sobre `F10`.

- `F1` — `KeyM`
- `F2` — `Comma`
- `F3` — `Period`
- `F4` — `KeyJ`
- `F5` — `KeyK`
- `F6` — `KeyL`
- `F7` — `KeyU`
- `F8` — `KeyI`
- `F9` — `KeyO`
- `F10` — `KeyN`
- `F11` — `KeyH`
- `F12` — `KeyY`

Símbolos y emojis:

- `⬆️` — `KeyP`
- `⬇️` — `BracketLeft`
- `≠` — `Semicolon`
- `⚡` — `Quote`
- `\` — `Slash`
- `👀` — `ShiftRight`

`≠` y `\` ocupan los mismos lugares que `=` y `/` en la capa Symbols.

## Menú de emojis {#emoji-menu}

El mapa de teclas LHC incluye 2 páginas de emojis:

La primera página contiene los emojis de [MarkEmo](./markemo) para trabajar con textos y listas de tareas:

```
☕ 🎯 👀 ⏰ ☝️
🪶 💪 ‼️ ❓️️️ ❌
⬇️ ⬆️ ⏩ ✅ ℹ️
```

La segunda página contiene un conjunto de emojis frecuentes para chats (en opinión del autor):

```
🔥 💯 🤝 👍 👌
😅 😉 😂 😁 😆
🤦 🤷‍♂️ 🤔 🤯 😘
```

Si este conjunto no se ajusta a ti, cámbialo por tus favoritos.

::: tip 💡
Pulsa `Edit+KeyA` para abrir la primera página, o pulsa `Edit+KeyA` dos veces para ir directamente a la segunda página.
:::

## Menú de acciones rápidas {#quick-actions-menu}

El mapa de teclas LHC incluye 2 páginas de acciones rápidas:

1. Fragmentos de texto de ejemplo. Te animamos a personalizar esta página según tu flujo de trabajo; consulta [Fragmentos de texto](./snippets) para más detalles.
2. Un conjunto de acciones del sistema. También puedes personalizarlas y reemplazar las que no uses; por ejemplo, cambiar `D` (Vista general) por otra acción como mostrar el escritorio (`sys:showDesktop`).

::: tip 💡
Pulsa `App` para abrir la primera página, o pulsa `App` dos veces para abrir la segunda página de acciones rápidas.
:::

---

A continuación, consulta las [recomendaciones de personalización de LHC y el plan de aprendizaje sugerido](./lhc-recommendations).
