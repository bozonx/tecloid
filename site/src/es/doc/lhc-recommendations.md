---
title: Guía de uso, personalización y aprendizaje de Left Hand Control
description: Consejos de configuración, elección de teclado, adaptación de LHC a distintas distribuciones de teclado y aprendizaje paso a paso del mapa de teclas Left Hand Control.
---
# Guía de uso, personalización y aprendizaje de Left Hand Control

Para una descripción general del propio mapa de teclas, consulta [Mapa de teclas Left Hand Control](./lhc).

## Primeros pasos {#getting-started}

Para añadir el mapa de teclas Left Hand Control (LHC) a Tecloid, abre la página **Mapas de teclas**, haz clic en [+ Left Hand Control] y luego haz clic en [Crear] en el cuadro de diálogo.

A continuación, comprueba la disposición de las teclas de la fila inferior de tu teclado como se describe más abajo.

### Reasigna las teclas de la fila inferior

LHC asume el orden estándar de la fila inferior alrededor de la barra espaciadora: `[MetaLeft] [AltLeft] [Space] [AltRight] [ContextMenu]`. Si tu teclado usa un orden diferente, tendrás que reasignar esos disparadores.

Empieza comprobando el [disparador de la capa F-keys](./lhc#trigger-f-keys). Si la segunda tecla a la derecha de la barra espaciadora no es la tecla de menú contextual —por ejemplo, si es [Ctrl], algo habitual en portátiles—, edita tu nuevo mapa de teclas, ve a la página **Reglas**, busca la regla con el disparador `ContextMenu` y cámbialo por `ControlRight` (o la tecla física que esté en segunda posición a la derecha de tu barra espaciadora).

Haz lo mismo con la segunda tecla a la izquierda de la barra espaciadora: si no es [Win], reasigna la regla con el disparador `MetaLeft`.

Por último, comprueba las teclas situadas inmediatamente a la izquierda y a la derecha de la barra espaciadora. Suelen ser teclas Alt; si no es así, reasigna las reglas con los disparadores `AltLeft` y `AltRight`.

### Asigna la eliminación de línea en tus editores de texto

Con el mapeador activado y LHC activo, prueba si `Edit+D` elimina toda la línea actual en tu editor de texto. Si no lo hace, abre la configuración de tu editor o IDE y asigna `Ctrl + Shift + K` a la acción de eliminar línea.

::: info ℹ️
`Ctrl + Shift + K` es el atajo predeterminado para eliminar líneas en algunos editores, pero por desgracia no en todos, por lo que puede que tengas que asignarlo manualmente. Ese es el atajo que envía Tecloid cuando pulsas `Edit+D` con LHC activo.
:::

### Añade atajos en la capa `Ctrl` si lo necesitas {#ctrl-recommendations}

Por defecto, LHC deja intacta la capa `Ctrl` para no romper hábitos existentes, pero hay algunas funciones que Ivan Key (el autor de LHC) recomienda añadir:

| Disparador          | Acción            | Descripción                                                                         |
| ------------------- | ----------------- | ----------------------------------------------------------------------------------- |
| `MetaLeft+KeyQ`     | `sys:closeWindow` | Cerrar la ventana, igual que hacer clic en el botón de cierre [×] de la barra de título |
| `MetaLeft+KeyA`     | `sys:nextTab`     | Cambiar a la pestaña siguiente                                                      |
| `MetaLeft+CapsLock` | `sys:previousTab` | Cambiar a la pestaña anterior                                                       |

::: tip 💡
Si reemplazaste la capa `Ctrl` en la tecla `App` por tu propia capa, simplemente coloca estas acciones en tu capa.
:::

## Recomendaciones de teclado {#keyboards}

LHC funciona en cualquier teclado, pero algunas decisiones de hardware te darán una experiencia mucho mejor.

### Teclados tradicionales (de una sola pieza)

Los teclados tradicionales son los de portátil y los teclados independientes de una sola pieza con filas escalonadas.

En general, para trabajar en serio es mejor un teclado independiente que el de un portátil. Busca teclas de tamaño estándar, interruptores duraderos, buena respuesta táctil y suficiente fuerza de actuación para que las teclas no se activen por accidente bajo el peso de los dedos en reposo.

Aún mejor: como LHC hace un uso intensivo de los pulgares, un teclado con barra espaciadora corta marca una gran diferencia en comodidad.

#### Barra espaciadora corta

El problema en muchos teclados regionales es que la barra espaciadora es excesivamente ancha. Alcanzar las teclas a ambos lados sin mover la mano obliga a curvar mucho los pulgares hacia adentro —en especial para la segunda tecla desde el espacio: [Win] a la izquierda y [Menu] a la derecha—.

A medida que LHC gane popularidad, es posible que los teclados con barra espaciadora corta sean más fáciles de encontrar. Mientras tanto, considera un teclado con distribución japonesa, que suele incluir una barra espaciadora estrecha de 2.5u–4u (1u es el ancho de una tecla estándar de letra o número).

### Teclados divididos (split)

Los teclados divididos separan la mitad izquierda y la derecha para cada mano. Eliminan por completo el problema de la barra espaciadora: el espacio suele tener el mismo ancho que las demás teclas y hay dos o más teclas cómodas para el pulgar en cada lado.

Su contrapartida es que tienen menos teclas en total: a menudo omiten el bloque junto a `Enter`, la fila de funciones y, en algunos modelos minimalistas, incluso la fila numérica y `Escape`.

La falta de teclas no es un problema para LHC, porque concentra todo lo de una distribución estándar —y mucho más— en las teclas que tus dedos ya alcanzan sin salir de la fila guía. Todo LHC cabe en 42 teclas, así que incluso los teclados minimalistas funcionan genial. El único inconveniente real es la ausencia de la tecla `Escape`; consulta las soluciones abajo.

## Cómo resolver la tecla `Escape` {#escape-key}

En los teclados estándar, `Escape` está en la esquina superior izquierda para que puedas pulsarla sin miedo a fallar.

En los teclados divididos que incluyen fila numérica, `Escape` suele estar cómodamente situada a la izquierda del `1`. Es un lugar excelente, así que no hace falta moverla.

Si tu teclado tiene una fila adicional por encima de los números (fila de teclas F), alcanzar `Escape` resulta menos cómodo. Depende de ti dejarla ahí o moverla a un sitio más cercano (ver más abajo).

Si usas un teclado minimalista sin ninguna fila por encima de las letras, definitivamente necesitarás ubicar `Escape` en otro lugar.

No hay una única respuesta correcta, sino varias buenas opciones —elige una o inventa la tuya—:

- Si rara vez abres el menú de acciones rápidas, coloca `Escape` en la tecla [App](./lhc#trigger-app). Puedes mover las acciones rápidas a la [capa Ctrl estándar](#unused-ctrl-keys), por ejemplo a `Ctrl + A`, lo que te deja una pareja muy cómoda: `App + A` para acciones rápidas y `Edit + A` para emojis.
- Coloca la propia tecla `Escape` en la capa `Ctrl` estándar —por ejemplo, en `Ctrl + A`—. Como `Escape` no se pulsa constantemente, ponerla detrás de un modificador puede funcionar bien, aunque al principio se sienta inusual.
- Coloca `Escape` en la doble pulsación de `Desktop` si no usas ese gesto para cortar (cortar también está disponible en `Edit + App`).
- En teclados divididos sin fila numérica, coloca `Escape` en una de las teclas adicionales para el pulgar que suelen incluir estos modelos.

## Reutilizar teclas sin uso en la capa `Ctrl` estándar {#unused-ctrl-keys}

Como LHC asume muchos atajos estándar, varias teclas de la capa `Ctrl` habitual quedan libres para reutilizar.

Puedes reasignar estas con tranquilidad:

- `A`: seleccionar todo. Movido a `Desktop + W`.
- `Z`: Deshacer (Undo). Movido a `Select + Q`.
- `X`: cortar. Movido a la doble pulsación de `Desktop` y a `Edit + App`.
- `V`: pegar. Movido a la pulsación simple de `Edit`.
- `Caps Lock`: una excelente candidata para reasignar, ya que `Ctrl + CapsLock` normalmente no se usa.

También puedes reasignar estas si ves que no las usas:

- `Q`: salir de la aplicación desde la propia aplicación. `Ctrl + Q` se comporta de forma inconsistente entre aplicaciones y sistemas operativos, lo que limita su utilidad. Si quieres que las aplicaciones se cierren igual que al hacer clic en el botón [×] de la barra de título, asigna aquí `sys:closeWindow`, o asígnale cualquier otra cosa.
- `W`: cerrar pestaña. Libre para reasignar si no la usas.
- `S`: normalmente guardar documento. Libre para reasignar si no la usas.
- `D`: elimina o duplica una línea en algunos editores. Libre para reasignar si no la usas.
- `C`: copiar ya está en una pulsación simple de `Desktop`, pero usa `sys:copy`, que solo copia y no cancela un comando en ejecución en una terminal de Linux. Si prefieres una sola tecla que tanto copie como interrumpa comandos en la terminal, cambia la acción de pulsación simple de `Desktop` de `sys:copy` a `ControlLeft+KeyC`; así `Ctrl + C` queda libre para lo que prefieras.

::: tip 💡
Para reasignar estas teclas, puedes añadir reglas individuales en la página **Reglas**, o bien crear tu propia capa, asignarla a la tecla `App` y llenarla tanto con tus nuevas acciones como con atajos estándar como `Ctrl+KeyF`, `Ctrl+KeyR`, etc.
:::

::: warning ⚠️
Al reasignar, ten en cuenta que la tecla `App` está en la tecla física `MetaLeft`, por lo que los disparadores tendrán este formato: `MetaLeft+KeyQ`.
:::

Consulta también las [recomendaciones para la capa `Ctrl`](#ctrl-recommendations) del autor de LHC.

## Recomendaciones para la distribución en inglés {#english-layout}

En la distribución QWERTY en inglés, el apóstrofo `'` está en una posición incómoda para lo mucho que se usa. Además, la comilla recta no es el carácter de apóstrofo recomendado oficialmente.

En la tipografía inglesa, el apóstrofo recomendado es la comilla simple de cierre: `’` (`U+2019`).

Como LHC mueve el punto y coma y los dos puntos a la capa [Symbols](./lhc#layer-symbols), la tecla bajo tu meñique derecho queda completamente libre: un lugar ideal para el apóstrofo. Ya no tendrás que estirar el meñique para contracciones como *aren’t*, *don’t*, *John’s* o *’90*.

Para colocar el apóstrofo correcto bajo tu meñique derecho, crea una regla en tu mapa de teclas:

- Disparador: `Semicolon`
- Condición: distribución en inglés
- Acción al pulsar: `text:’`

## Recomendaciones para la distribución en español {#spanish-layout}

En la distribución en español, `¿`, `¡` y `ü` ocupan posiciones incómodas.

Aunque `¿` y `¡` suelen omitirse en chats informales, son importantes en textos destinados a publicación. Por supuesto, revisar los textos con un LLM reduce la frecuencia con la que necesitas escribirlos manualmente, pero si quieres tenerlos a mano, la fila inferior ofrece lugares ideales: coloca `¡` en `Period` y `¿` en `Slash`.

Eso deja una tecla sin uso más en la fila inferior, `Comma`, que es un sitio excelente para `ü`, con `Ü` en `Shift+Comma`.

Crea las siguientes reglas, cada una con la condición de distribución de idioma español:

| Disparador    | Acción   |
| ------------- | -------- |
| `Comma`       | `text:ü` |
| `Shift+Comma` | `text:Ü` |
| `Period`      | `text:¡` |
| `Slash`       | `text:¿` |

## Recomendaciones para la distribución en ruso {#russian-layout}

La distribución rusa JCUKEN (ЙЦУКЕН) tiene dos teclas incómodas: `ё` y el signo duro `ъ`.

Como `ё` queda muy apartada, la gente rara vez la escribe y usa `е` en su lugar —aceptable en mensajes informales, pero menos adecuado en textos publicados (aunque, de nuevo, la corrección con un LLM ayuda aquí)—.

El signo duro es un problema mayor: no se puede sustituir por nada, está muy a la derecha por lo que el meñique suele fallar al pulsarlo, y los teclados divididos a menudo ni siquiera tienen esa columna.

Hay dos maneras de resolverlo:

### Mover solo el signo duro

En LHC, el punto se escribe con una doble pulsación de `Symbols` o una pulsación simple de `F-keys`, lo que deja libre la tecla `Slash` en la distribución rusa. Coloca `ъ` ahí, con la mayúscula `Ъ` en `Shift+Slash`.

Crea estas reglas, cada una con la condición de distribución de idioma ruso:

| Disparador    | Acción   |
| ------------- | -------- |
| `Slash`       | `text:ъ` |
| `Shift+Slash` | `text:Ъ` |

### Mover tanto `ё` como `ъ`

Coloca `ё` en `Slash` (y la mayúscula `Ё` en `Shift+Slash`), y mueve el signo duro `ъ` a `Shift+KeyM` —la misma tecla que el signo blando `ь`—. Ambos signos comparten una sola tecla, renunciando a sus versiones en mayúscula, que casi nunca se necesitan.

Crea estas reglas, cada una con la condición de distribución de idioma ruso:

| Disparador    | Acción   |
| ------------- | -------- |
| `Slash`       | `text:ё` |
| `Shift+Slash` | `text:Ё` |
| `Shift+KeyM`  | `text:ъ` |

### ¿Qué hacer con la antigua tecla del signo duro?

Déjala tal como está o bloquéala para no escribir un signo duro por accidente al intentar pulsar `х`.

Para bloquearla, crea una regla con el disparador `BracketRight` y establece **Acción al pulsar** en **Bloquear**.

## Consejos sobre las teclas `Alt`

Hoy en día, los usuarios de idiomas distintos del inglés rara vez usan `AltLeft` directamente: abre la barra de menú de una aplicación, pero activar elementos de ese menú requiere cambiar al idioma de la aplicación, lo cual resulta incómodo.

En lugar de usar `AltLeft` directamente, [crea un mapa de teclas separado para tus aplicaciones principales de trabajo](./custom-keymap#app-keymaps) (como un editor de video) y coloca ahí las acciones que más utilizas, incluidos atajos que envíen `Alt` internamente.

### Consejos sobre `AltGr`

Varias distribuciones de teclado europeas tienen una capa `AltGr` en la tecla `Alt` derecha llena de símbolos adicionales. La mayoría de las personas solo usan un puñado de ellos.

LHC no usa `AltGr`. En su lugar, toma solo los símbolos que realmente necesitas y [colócalos en la capa F-keys](#f-keys) en lugar de los emojis, o añade una página al [menú de emojis y símbolos](./emoji) para poder elegir visualmente los símbolos poco frecuentes sin tener que memorizar dónde están.

## Consejos sobre atajos complejos del sistema

LHC cubre las funciones principales del sistema, aunque los sistemas operativos siguen teniendo acciones vinculadas a `Meta`, `Shift + Meta`, `Alt + Shift + Meta` y combinaciones similares.

Siguiendo la filosofía de LHC, lo mejor es abandonar por completo esas incómodas combinaciones con múltiples modificadores. Algunas opciones:

- Reasignarlos a [teclas sin uso en la capa `Control`](#unused-ctrl-keys)
- Colocarlos en la capa [Desktop](./lhc#layer-desktop) en lugar de teclas que no uses
- Lo mejor de todo: crear una página de [acciones rápidas](./quick-actions) y lanzar los atajos poco frecuentes desde el menú emergente de acciones rápidas

## Evitar pulsaciones accidentales de `Enter`

En mapas de teclas que usan mucho la tecla situada justo a la izquierda de `Enter`, quienes mecanografían al tacto suelen pulsar `Enter` por error al escribir rápido.

Los teclados tradicionales concentran demasiadas teclas en la zona del meñique derecho, y el meñique simplemente no es lo bastante preciso para acertar siempre con limpieza.

Como LHC mueve `Enter` a `ShiftLeft`, puedes desactivar sin problema la tecla `Enter` habitual.

Crea una regla con el disparador `Enter` y establece **Acción al pulsar** en **Bloquear**.

## Personalización de la capa F-keys {#f-keys}

Además de teclas de función y símbolos, la capa [F-keys](./lhc#layer-f-keys) incluye emojis, todos los cuales también están disponibles desde el menú emergente de emojis y símbolos.

Si escribes con frecuencia símbolos Unicode especializados (matemáticos, científicos, financieros, tipográficos o símbolos de la capa `AltGr` de tu idioma), considera reemplazar los emojis de la capa F-keys por esos símbolos en lugar de añadir otra capa.

Mantén en la propia capa solo los símbolos que uses a menudo, ya que tendrás que recordar sus posiciones. Para símbolos poco frecuentes, es mejor crear una página en el [menú de emojis y símbolos](./emoji) y seleccionarlos visualmente.

## Plan de aprendizaje de LHC {#learning-plan}

Para aprender LHC sin esfuerzo, avanza con pasos pequeños y constantes. Las etapas siguientes están ordenadas según el beneficio que aportan, así que aprenderás lo más útil primero.

### Etapa 1

Acostúmbrate a la fila inferior reorganizada —en especial a tener `ControlLeft` bajo el pulgar izquierdo, donde normalmente está `MetaLeft` (`Win`)—. Fíjate bien en dónde están ahora `Alt` y `Meta` (`Win`): `Alt | App(Ctrl) Desktop Space Symbols F-keys | Win`.

### Etapa 2

Empieza a usar los [disparadores de capas](./lhc#trigger-keys) cuyas pulsaciones simples ejecutan acciones o escriben signos de puntuación:

- Pegar: pulsación simple de `Edit`
- `Enter`: `ShiftLeft`
- Copiar: `Desktop`
- Cortar: doble pulsación de `Desktop` o `Edit+App`
- Coma: `Symbols`
- Punto: doble pulsación de `Symbols` o pulsación simple de `F-keys`
- Signo menos: `ShiftRight`

Aprende también desde el principio cómo abrir los dos menús emergentes:

- Emojis: `Edit+A`
- Acciones rápidas: `App`

Memoriza además cómo cambiar de distribución de teclado con `Desktop + V, C, X, Z`.

Y prueba a trabajar con los [cuatro escritorios virtuales](./lhc#virtual-desktops), cambiando entre ellos con `Desktop + F, D, S, A`.

### Etapa 3

Memoriza los [dígitos](./lhc#symbols-right) y las correspondientes [teclas F](./lhc#f-keys-right), junto con los símbolos matemáticos: no son muchos.

### Etapa 4

Aprende el resto de símbolos en los lados izquierdos de las capas [Symbols](./lhc#symbols-left) y [F-keys](./lhc#layer-f-keys).

### Etapa 5

Aprende el lado izquierdo de la capa [Edit](./lhc#edit-left). Las macros están organizadas de forma lógica, así que la mayoría se retienen rápido.

### Etapa 6

Revisa la capa [Select](./lhc#layer-select). Puede que no necesites todas las macros que contiene; elige las que te resulten útiles y practícalas mientras editas texto.

### Etapa 7

Explora el resto de la capa [Desktop](./lhc#layer-desktop) para ver qué más te resulta práctico aparte de lo que ya conoces.

### ¡A celebrar!

¡Felicidades 🥳, ya dominas el mapa de teclas Left Hand Control!
