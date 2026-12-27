---
title: Cómo funciona Tecloid
description: Cómo funcionan los procesos de Tecloid, cómo intercepta el mapeador las teclas físicas, selecciona una regla, distingue entre pulsación corta y prolongada, gestiona las capas y ejecuta acciones.
---

# Cómo funciona Tecloid

Esta página está pensada para quienes desean comprender en mayor profundidad cómo funciona Tecloid por dentro: cómo operan la aplicación y el mapeador, por qué una tecla se dispara de inmediato o tras una breve pausa, cómo interactúan las reglas, las capas y los modificadores, y cómo llega el texto a distintas aplicaciones. No necesitas conocer estos detalles para empezar: los conceptos básicos se cubren en [Mapas de teclas](./keymaps), [Reglas y disparadores](./rules), [Capas](./layers) y [Acciones](./actions).

## La aplicación, el modo en segundo plano y el mapeador

En cada sesión de usuario se ejecuta una única instancia de Tecloid, mientras que la ventana de configuración y la interceptación de teclas se mantienen separadas:

- **Ventana de configuración y modo en segundo plano.** Cerrar la ventana de configuración no cierra Tecloid ni desactiva tus remapeos: la aplicación sigue ejecutándose en la [bandeja del sistema](./interface#tray). Volver a abrir la aplicación simplemente muestra la ventana de la instancia ya activa. Para salir por completo, usa el menú del icono en la bandeja del sistema.
- **Iniciar y detener el mapeador.** Tecloid no interviene en tu teclado hasta que el **mapeador** esté en ejecución (mediante el botón [Iniciar] en la barra superior, desde el menú de la bandeja del sistema o de forma automática al iniciar la aplicación). Mientras el mapeador está detenido, todos los dispositivos funcionan directamente como de costumbre. Aún puedes abrir las [Acciones rápidas](./quick-actions) desde el menú de la bandeja, aunque ejecutar acciones desde allí (e insertar texto en Linux) requiere que el mapeador esté en ejecución.
- **Cambios en vivo.** Puedes cambiar el mapa de teclas activo, editar sus reglas y capas o ajustar los tiempos mientras el mapeador está en ejecución. Los cambios surten efecto de inmediato —sin reiniciar el mapeador e incluso antes de pulsar [Guardar] (`Ctrl+S`)—, de modo que puedes probar cualquier ajuste al instante y revertirlo si es necesario. El mapeador solo se reinicia automáticamente cuando cambias la configuración de los dispositivos interceptados.
- **Desconexión y reconexión de dispositivos.** Si un teclado o mouse seleccionado se desconecta temporalmente (por ejemplo, un teclado Bluetooth entra en reposo o se desconecta un cable), el mapeador no se detiene con error. El resto de tus dispositivos seleccionados sigue funcionando y el mapeador vuelve a detectar el dispositivo desconectado automáticamente en cuanto reaparece.

### Línea de comandos {#cli}

Ejecutar `tecloid` sin argumentos abre la ventana de configuración de una instancia en ejecución o de una nueva. También están disponibles las siguientes opciones:

- `tecloid --minimized`: inicia la aplicación en la bandeja del sistema (se usa para el inicio automático). La ventana de configuración se abrirá igualmente si es necesaria la configuración inicial o si no hay bandeja del sistema disponible.
- `tecloid --version`: muestra la versión de la aplicación.
- `tecloid --help`: muestra un breve resumen de uso.

## De la pulsación de tecla a la acción

El mapeador intercepta las pulsaciones y liberaciones a nivel de **códigos de tecla físicos** —antes de que el sistema operativo aplique tu distribución de teclado (QWERTY, Dvorak, Colemak, etc.)— y emite los eventos resultantes mediante dispositivos de entrada virtuales. En Linux, solo se interceptan los dispositivos que selecciones. En Windows, los teclados (y los botones del mouse, si están habilitados) se interceptan dentro de la sesión de usuario, mientras que la entrada sintética de otras herramientas de automatización pasa sin volver a interceptarse.

Las teclas que no tienen ninguna asignación coincidente en el mapa de teclas activo pasan directamente al sistema sin cambios. Cuando sí existe una asignación, el resultado de cada pulsación se decide en cuatro pasos:

1. Si hay una [capa](#layers) mantenida activa en ese momento, Tecloid comprueba primero la asignación de la tecla en esa capa.
2. Si no hay ninguna capa activa (o la tecla está configurada como **Sin asignar** en la capa), Tecloid busca una [regla](#rule-selection) coincidente y verifica sus condiciones.
3. Según cómo se pulse la tecla, Tecloid determina si fue una [pulsación corta, pulsación larga o doble pulsación](#tap-hold).
4. Se ejecuta la [acción seleccionada](#actions): simular pulsaciones de teclas, ejecutar una macro integrada, una acción del sistema, un comando de Tecloid o escribir texto.

Gracias a esto, una misma tecla física puede escribir un carácter, mover el cursor o disparar un comando del sistema sin importar tu distribución de teclado activa, según cuándo y cómo la pulses. Por ejemplo, en el mapa de teclas [Left Hand Control](./lhc), una pulsación corta de `CapsLock` pega desde el portapapeles, mientras que mantener pulsada `CapsLock` activa la capa `edit`, donde la tecla física `KeyH` envía la flecha izquierda. Suelta `CapsLock` y `KeyH` vuelve a escribir la letra de tu distribución actual.

### Por qué el mapeador quiere tu mouse y touchpad {#mouse-and-touchpad}

Seleccionar tu mouse y touchpad en la [configuración de dispositivos](./settings#linux-devices) (o activar la interceptación de botones del mouse en Windows) resulta útil incluso si no remapeas sus botones:

- **Combinaciones instantáneas con el puntero.** Un clic o desplazamiento de la rueda confirma de inmediato una pulsación larga pendiente. Combinaciones como `Ctrl`+rueda, `Shift`+rueda o `Alt`+clic reaccionan sin retraso en teclas de doble función.
- **Sin pulsaciones tardías accidentales.** Un clic, desplazamiento o toque en el touchpad marca la capa mantenida como usada, lo que evita una [pulsación tardía](#late-tap) al soltar el disparador.
- **Remapeo seguro en capas.** Los tres botones principales del mouse (izquierdo, derecho y central) no se pueden usar como disparador de regla en la capa base, para que no puedas quedarte sin control del sistema por accidente, pero sí puedes asignarles acciones en las [capas](./layers#extra-keys).

## Cómo se selecciona una regla {#rule-selection}

Cuando pulsas una tecla (o combinación de teclas), el mapeador la compara con las reglas habilitadas del mapa de teclas activo. El orden de las reglas, sus condiciones y la especificidad del disparador deciden qué regla se ejecuta.

### Prioridad de las reglas {#rule-priority}

Si un mapa de teclas contiene varias reglas habilitadas con el mismo disparador, Tecloid las evalúa **de arriba abajo** en el orden en que aparecen en la pestaña [Reglas](./rules) y aplica la **primera** cuyas condiciones coincidan. Si una regla queda completamente oculta por otra y nunca puede dispararse, el editor lo señala en la tarjeta de la regla.

Existen dos excepciones al orden estricto de arriba abajo:

- **Un lado específico del modificador tiene prioridad sobre el genérico.** Una regla con `ControlLeft` siempre tiene prioridad sobre una regla con el `Ctrl` genérico, sin importar su posición en la lista.
- **Las combinaciones más largas tienen prioridad sobre las más cortas.** Si tienes reglas para `A+S` y para `A+S+D`, pulsar las tres teclas juntas dispara `A+S+D` sin importar su orden en la lista.

La evaluación de arriba abajo te ofrece dos patrones útiles:

- **Lo específico encima de lo general.** Coloca una regla condicional (por ejemplo, restringida a una distribución de teclado concreta) **encima** de una regla general con la condición configurada en **Siempre** para el mismo disparador; de lo contrario, la regla general coincidirá primero.
- **Reglas de excepción (paso directo).** Para *desactivar* una regla general en una distribución específica, coloca encima una regla para el mismo disparador con esa condición de distribución y deja sus acciones en **Sin asignar**. En esa distribución, la tecla pasará al sistema sin cambios y sin llegar a la regla inferior.

### Condiciones

La condición de una regla comprueba la distribución de teclado actual del sistema en el momento en que se pulsa el disparador. Si la distribución no coincide, la regla se omite y Tecloid comprueba la siguiente regla coincidente (o deja pasar la tecla física sin cambios si no coincide ninguna otra regla). Consulta [Reglas → Condición](./rules#condition) para ver cómo configurarlo.

### Disparadores de varias teclas {#trigger-chords}

El disparador de una regla puede ser una combinación de varias teclas, no solo una tecla individual:

- **Atajos con modificadores** (por ejemplo, `Ctrl+KeyC`). Coinciden únicamente cuando están mantenidos **exactamente** los modificadores especificados. Por tanto, una regla en `Ctrl+KeyC` no impide que `Ctrl+Shift+C` llegue a la aplicación.
- **Teclas normales simultáneas (acordes).** Las teclas deben pulsarse casi al mismo tiempo, dentro de una breve ventana de combinación. Si el acorde no se completa, las teclas pulsadas se envían como entrada normal.
- **Limitaciones.** La [doble pulsación](#double-tap) y la [pulsación tardía](#late-tap) no están disponibles para disparadores de varias teclas.

## Pulsación corta, mantener pulsada y doble pulsación {#tap-hold}

Cuando una regla solo define una **pulsación corta** (mantener pulsada no activa una capa ni mantiene una tecla, y no hay doble pulsación asignada), el mapeador no tiene nada que esperar: la acción se dispara **de inmediato al presionar la tecla**. Solo hay una pausa o espera cuando una misma tecla cumple más de una función.

### Umbral de pulsación larga y modos de detección {#hold-threshold}

Cuando una tecla tiene tanto una pulsación corta como una acción o capa al mantenerla pulsada, Tecloid no puede saber en el instante en que la presionas cuál de las dos deseas:

- si sueltas la tecla antes del **umbral de pulsación larga** (200 ms por defecto) sin pulsar otras teclas, la pulsación corta se dispara al soltar;
- si sigues manteniéndola pulsada hasta que vence el umbral, se activa la acción de mantener pulsada.

Al escribir rápido, los dedos suelen solaparse: la siguiente tecla se presiona una fracción de segundo antes de soltar la anterior. Lo que hace el mapeador cuando se pulsa **otra tecla** antes de que venza el umbral depende del modo de detección de pulsación larga (configurado globalmente en [Configuración → Tiempos](./settings#timing) o por regla en las [opciones avanzadas de la regla](./rules#hold-timing)).

Imagina que mantener pulsada `Space` abre una capa de navegación donde `KeyH` es la flecha izquierda:

| Escenario antes de vencer el umbral | Al soltar (por defecto) | Al pulsar inmediatamente |
| --- | --- | --- |
| **Solapamiento al escribir:** mantienes `Space` → pulsas `KeyH` → sueltas `Space` → sueltas `KeyH` | `Space` corto y luego `KeyH` (el mapeador retiene brevemente la entrada para preservar el orden de los caracteres) | Se activa la capa, envía flecha izquierda |
| **Pulsación anidada:** mantienes `Space` → pulsas y sueltas `KeyH` → sueltas `Space` | Se activa la capa, envía flecha izquierda | Se activa la capa, envía flecha izquierda |
| **Solo modificador:** mantienes `Space` → pulsas `Shift` | Espera la siguiente tecla normal | Espera la siguiente tecla normal |

**Al soltar** protege las teclas de escritura (`Space`, letras, puntuación) contra activaciones accidentales al mantenerlas pulsadas. **Al pulsar inmediatamente** ofrece la respuesta más rápida para teclas dedicadas a capas o modificadores, pero cualquier pulsación solapada al escribir rápido también activará la pulsación larga.

Hacer clic con un botón del mouse o girar la rueda en un dispositivo señalador seleccionado mientras la decisión está pendiente confirma de inmediato la pulsación larga en ambos modos. Para consejos prácticos sobre cómo ajustar el umbral, consulta [Solución de problemas](./troubleshooting#accidental-layer).

::: info ℹ️ Ajustes integrados de reconocimiento
Para que las capas y los modificadores se sientan naturales sin tener que ajustar cada regla a mano, Tecloid aplica tres heurísticas integradas:

- **Tecla transparente al escribir.** En el modo **Al soltar**, si un disparador de capa escribe un carácter en pulsación corta y la primera tecla normal que se pulsa después es transparente (**Sin asignar**) en esa capa, Tecloid reconoce la escritura normal y lo resuelve como entrada de texto incluso si ya venció el umbral de pulsación larga.
- **Liberación rápida de un disparador que no escribe.** Si la pulsación corta de un disparador de capa no escribe un carácter (por ejemplo, `CapsLock` envía `Escape` o Pegar), solaparlo brevemente con una tecla mapeada de la capa sigue contando como uso de la capa, incluso si sueltas el disparador un poco antes que la tecla de la capa.
- **Tecla modificadora individual.** Cuando el modo de detección de una regla se deja en **Por defecto**, Tecloid usa automáticamente **Al pulsar inmediatamente** para una tecla modificadora individual que al mantenerse pulsada actúa como ese mismo modificador u otro modificador individual (por ejemplo, `ShiftLeft` con una acción de pulsación corta). Esto te permite soltar `Shift` un poco antes que la letra y obtener igualmente la mayúscula. Un modo elegido explícitamente en las opciones de la regla siempre tiene prioridad.
:::

### Doble pulsación {#double-tap}

Cuando un disparador de una sola tecla tiene asignada una **Acción de doble pulsación**, tras la primera liberación corta Tecloid espera durante la **ventana de doble pulsación** (200 ms por defecto) para ver si llega una segunda pulsación. Por ello, una pulsación simple en esa tecla se dispara tras una breve pausa al soltarla; si no necesitas doble pulsación, deja el campo en **Sin asignar**.

Aun así, el mapeador no frena las teclas vecinas: si pulsas *otra* tecla mientras espera la segunda pulsación, la pulsación simple pendiente se dispara de inmediato antes que esa tecla para mantener intacto el orden de los caracteres. Si vuelves a pulsar el disparador dentro de la ventana y lo *mantienes pulsado* (cuando la regla también tiene una capa o tecla al mantener), se activa la pulsación larga en lugar de la doble pulsación. La doble pulsación no está disponible para disparadores de varias teclas.

### Pulsación tardía {#late-tap}

La casilla [Pulsación tardía](./rules#hold-timing) actúa como una red de seguridad para teclas de escritura (como `Space` o signos de puntuación) que abren una capa al mantenerse pulsadas. Si mantienes el disparador un poco más de la cuenta y la capa ya se activó, pero sueltas la tecla **dentro del doble del umbral de pulsación larga** (por ejemplo, en menos de 400 ms con un umbral de 200 ms) sin haber [usado la capa](#layer-used), Tecloid igualmente ejecuta la pulsación corta.

Esta opción solo está disponible para un disparador de capa de una sola tecla cuando no se mantiene pulsada ninguna tecla adicional junto con la capa y la pulsación corta no está bloqueada. Si la regla también tiene configurada una doble pulsación y la pulsación larga comenzó en la segunda pulsación dentro de la ventana de doble pulsación, la pulsación tardía no volverá a dispararse al soltar (la primera pulsación ya se envió antes de entrar en la capa).

### Disparador de capa justo después de escribir letras {#after-typing}

Cuando un disparador de capa es una tecla con la que también escribes (como `Space`), pulsarla justo después de una letra casi siempre significa que sigues escribiendo, no que quieras abrir una capa.

Por eso, en el modo **Al soltar** (para un disparador de capa simple sin tecla adicional mantenida junto con ella, sin doble pulsación y sin modificadores mantenidos), pulsar el disparador inmediatamente después de una letra normal `A–Z` (dentro de unos 135 ms) la dispara al instante como pulsación corta sin interrumpir tu ritmo de escritura. Para abrir esa capa justo después de escribir una palabra, haz una breve pausa antes de mantener pulsado el disparador.

## Cómo funcionan las capas {#layers}

Para saber cómo crear una capa, vincularla a una regla y asignar teclas, consulta [Capas](./layers). Aquí se explica cómo resuelve el mapeador las pulsaciones mientras una capa está mantenida.

### Orden de búsqueda

Una capa se activa cuando el mapeador reconoce una pulsación larga en su disparador y permanece activa hasta que sueltas el disparador. Mientras está activa, cada pulsación se evalúa en este orden:

1. **Capa activa.** Si la tecla tiene asignada una acción o **Bloquear** en la capa, la capa determina por completo el resultado.
2. **Reglas del mapa de teclas (capa base).** Si la tecla está configurada como **Sin asignar** en la capa (tecla transparente), se aplican sus reglas normales de la pestaña **Reglas** con todas sus condiciones, prioridades y tipos de pulsación.
3. **La propia tecla física.** Si tampoco coincide ninguna regla, la tecla pasa al sistema tal cual.

Una consecuencia importante: cualquier asignación explícita (o **Bloquear**) en la capa activa prevalece sobre las reglas de esa tecla en la pestaña **Reglas**, incluida una regla que habría abierto otra capa.

### Varias capas a la vez

Las capas en Tecloid **no se apilan ni se combinan**: en cada momento solo está activa una capa superior. Si mantienes una capa y pulsas una tecla dejada transparente en ella cuya regla abre una segunda capa, la segunda capa pasa a ser la activa. Las teclas dejadas en **Sin asignar** en la segunda capa recurren a la capa base (reglas o tecla física), no a la primera capa.

Ejemplo: mantener pulsada `Space` abre la capa `nav` (`KeyJ` → Flecha izquierda, `KeyK` → Flecha abajo), y mantener pulsada `Tab` abre la capa `sym` (`KeyJ` → `X`, `KeyK` → **Sin asignar**).

| Disparadores mantenidos | `KeyJ` | `KeyK` |
| --- | --- | --- |
| `Space` | Flecha izquierda (`nav`) | Flecha abajo (`nav`) |
| `Space`, luego `Tab` | `X` (`sym`) | `K` normal (de la capa base, ya que no está asignada en `sym`) |
| `Space` (`Tab` liberada) | Flecha izquierda (`nav`) | Flecha abajo (`nav`) |

- La capa activa es siempre aquella cuyo disparador se pulsó en último lugar.
- Soltar un disparador desactiva únicamente su propia capa: si el disparador de la capa anterior sigue mantenido, el control vuelve a ella de inmediato.
- Si la misma capa se abre con dos disparadores distintos a la vez, permanece activa hasta que se suelta el último de ellos.

### Cuándo se considera usada una capa {#layer-used}

Una capa se marca como usada si, mientras su disparador está mantenido, pulsas cualquier otra tecla o (cuando hay un dispositivo señalador seleccionado en la configuración del mapeador) haces clic con un botón del mouse, giras la rueda o tocas el touchpad. Una vez marcada como usada, la [pulsación tardía](#late-tap) no se disparará al soltar su disparador.

## Cómo se ejecutan las acciones {#actions}

Para una vista general de los tipos de acción y del diálogo de selección, consulta [Acciones](./actions). Aquí se describe cómo las ejecuta el mapeador en la práctica.

### Simulación de teclas: modificadores y liberación {#key-simulation}

- **Combinación de modificadores.** Los modificadores que mantienes físicamente pulsados (así como los modificadores de la opción [Mantener pulsada también una tecla con la capa](./rules#hold-key-on-layer) de la regla) se combinan con la acción asignada. Si `KeyH` en una capa envía `ArrowLeft`, mantener pulsada `Shift` al mismo tiempo envía `Shift+ArrowLeft` a la aplicación.
- **Liberación limpia de teclas.** El mapeador registra qué tecla virtual presionó por cada tecla física y suelta exactamente esa tecla cuando la liberas. Si pulsas `KeyH` (`ArrowLeft`) en una capa, sueltas primero el disparador de la capa y luego sueltas `KeyH`, la flecha izquierda se libera correctamente sin teclas atascadas.
- **Extender modificadores en una capa.** La casilla [Mantener modificadores](./layers#hold-modifiers) en una tecla de capa presiona los modificadores de esa tecla en la primera pulsación y los mantiene pulsados hasta que sueltas el disparador de la capa. A diferencia de la opción de regla [Mantener pulsada también una tecla con la capa](./rules#hold-key-on-layer), no se mantiene ningún modificador por adelantado al abrir la capa. Mientras el disparador de la capa sigue mantenido:
  - pulsar la misma tecla de nuevo envía solo la tecla principal sin volver a presionar el modificador ni añadir retraso adicional;
  - pulsar otra tecla en la misma capa **con la misma casilla habilitada** actualiza el conjunto de modificadores mantenidos sin soltar los compartidos; por ejemplo, pasar de `AltLeft+ShiftLeft+Tab` a `AltLeft+Tab` suelta `ShiftLeft` manteniendo `AltLeft` de forma continua para que el selector de ventanas no se cierre;
  - los modificadores mantenidos así permanecen activos en el sistema hasta que se cierra la capa (por lo que las teclas de flecha normales también funcionan dentro de un selector `Alt+Tab` abierto), y los modificadores que mantienes físicamente no se reinician.

### Macros integradas {#builtin-macros}

Una macro integrada (`builtin:`) ejecuta una secuencia de pasos de edición y navegación de texto. Tecloid espera la **pausa entre pasos** (20 ms por defecto) entre pasos consecutivos y el **retraso de modificador** (5 ms por defecto) antes de pulsar la tecla principal en una combinación con modificadores. Si una aplicación pesada pierde pasos individuales o recibe ocasionalmente una combinación sin su modificador, prueba subir ligeramente estos valores en [Configuración → Tiempos](./settings#timing).

Una macro que tarde más que el **límite de tiempo de macro** (10 s por defecto) se detiene de forma forzada y se liberan todos los modificadores que mantenía. Si disparas una macro mientras la anterior aún está ejecutándose, la nueva ejecución se pone en cola (hasta tres ejecuciones en espera; las llamadas adicionales por encima de ese límite se descartan) para que dos secuencias de edición no se mezclen entre sí.

### Acciones del sistema, KDE y XDG

A diferencia de una simulación directa de atajo como `ControlLeft+KeyC`, una acción del sistema (`sys:`) describe una *intención*, y Tecloid elige la forma adecuada de ejecutarla para el sistema operativo y entorno de escritorio actuales en el momento en que se dispara:

- **Edición y navegación de texto** (`sys:copy`, `sys:paste`, `sys:undo`, moverse por palabras, etc.). Se traducen sobre la marcha en las pulsaciones adecuadas, teniendo en cuenta las convenciones del sistema operativo, tu distribución de teclado actual (para que se envíe la letra correcta incluso en distribuciones no QWERTY como Dvorak o QWERTZ) y la clase de la ventana activa (las terminales de Linux reciben automáticamente atajos de terminal). Justo después de Copiar o Cortar, Tecloid también retiene brevemente los cambios de foco, Pegar y la inserción de texto mediante portapapeles hasta que este se actualiza (consulta [Cómo funcionan los envoltorios del sistema](./action-reference#system-wrappers) y [Copiar, cortar y pegar](./action-reference#clipboard-actions)).
- **Ventanas, escritorios y sesión.** Se invocan mediante mecanismos nativos del sistema operativo y del entorno de escritorio (o atajos estándar del escritorio cuando no existe una API directa). Las acciones no compatibles con el entorno actual aparecen marcadas en el selector; consulta [Compatibilidad con sistemas operativos y limitaciones](./os-support#known-limitations) para ver el resumen de limitaciones.

Las acciones de **KDE** (`kde:`, disponibles en KDE Plasma) invocan directamente acciones globales registradas en la sesión por Plasma, KWin y las aplicaciones, incluso si no tienen ningún atajo asignado en la configuración de KDE. Las acciones **XDG** (`xdg:`, disponibles en Linux) lanzan acciones adicionales definidas en los archivos `.desktop` de las aplicaciones instaladas (por ejemplo, «Nueva ventana privada» de un navegador).

### Entrada de texto {#text-input}

La acción **Pegar** (`sys:paste`) simplemente indica a la ventana activa que pegue lo que ya está en tu portapapeles. Una [acción de texto](./actions#text) (`text:`) y las celdas del [menú de emojis](./emoji) cumplen otro propósito: insertar una cadena específica (de hasta 64 KiB) o un carácter sin importar tu distribución de teclado actual.

Cuando eliges un carácter o fragmento desde un menú emergente (menú de emojis o acciones rápidas), Tecloid recuerda en qué ventana estabas trabajando antes de abrir el menú y espera una fracción de segundo a que el foco vuelva exactamente a esa ventana tras cerrar el menú emergente. Si el foco no regresa o cambia a otra ventana, la escritura se cancela para evitar que el texto caiga en el campo equivocado.

En **Windows**, no hay ningún método de entrada de texto que configurar:

- Las acciones `text:` cortas de una sola línea desde reglas y capas envían los caracteres directamente mediante la entrada Unicode del sistema, sin tocar la distribución de teclado ni el portapapeles.
- Las cadenas de 32 o más caracteres, el texto multilínea y los paneles emergentes de emojis o acciones rápidas pegan el texto completo de una sola vez mediante el portapapeles, guardando y restaurando su contenido anterior.
- Debido a las protecciones de seguridad de Windows, un proceso estándar (sin privilegios elevados) de Tecloid no puede enviar teclas ni texto a ventanas ejecutadas como administrador, ni a la pantalla de bloqueo o los avisos de UAC.

#### Métodos de entrada de texto (Linux) {#text-input-methods}

En **Linux**, elige cómo se entrega el texto en [Configuración → Mapeador → Entrada de texto](./settings#text-input). La lista solo muestra los métodos compatibles con tu sesión gráfica actual, y la mejor opción aparece marcada como predeterminada:

| Método | Predeterminado en | Portapapeles | Notas y limitaciones |
| --- | --- | --- | --- |
| **EIS (ei_text.utf8)** | KDE Plasma 6 en Wayland (KWin 6.8+) | No se usa | Envía texto UTF-8 y emojis directamente al campo de texto activo. Para aplicaciones sin un campo de texto estándar de Wayland, usa un método basado en portapapeles |
| **GNOME CommitText** | GNOME en Wayland (con la extensión de Tecloid) | No se usa | Inserta de inmediato toda la cadena en aplicaciones nativas de Wayland. Para ventanas XWayland, usa un método basado en portapapeles |
| **XTest (xdotool)** | Sesiones X11 (como Cinnamon) | No se usa | Escribe mediante `xdotool` sin avisos de permisos. Hace pausas entre caracteres no ASCII, por lo que las frases largas se escriben notablemente más lento |
| **libei + portapapeles** | Wayland sin entrada directa de texto | Cuando es necesario | Escribe frases cortas de una sola línea mediante simulación de teclas cuando todos los caracteres existen en la distribución activa; si falta algún carácter (como un emoji) o el texto tiene 32+ caracteres o varias líneas, pega **todo el texto** mediante el portapapeles |
| **Pegar desde el portapapeles** | — | Siempre | Pega siempre todo el texto mediante el portapapeles en Wayland. Ideal para fragmentos largos y aplicaciones que no manejan bien la escritura rápida carácter por carácter |

Tecloid respeta estrictamente el método que elijas: el respaldo automático al portapapeles solo ocurre dentro del modo **libei + portapapeles**. Si el método seleccionado falla, Tecloid muestra una notificación.

**Seguridad del portapapeles.** Siempre que pega a través del portapapeles, Tecloid primero guarda el contenido actual del portapapeles, coloca allí tu texto, envía el atajo de pegado y luego restaura los datos previos (si copias algo nuevo durante ese instante, tu nueva copia se conserva). Si el portapapeles contiene una contraseña marcada como secreta por un gestor de contraseñas o datos demasiado grandes para guardarlos de forma segura, Tecloid cancela el pegado en lugar de arriesgar el contenido de tu portapapeles.

**Permisos del portal de Wayland.** Los métodos que pasan por un portal de escritorio de Wayland solicitan permiso para acceder al teclado y (en los modos con portapapeles) al portapapeles en el primer uso. Tecloid recuerda el token concedido. Si rechazaste el aviso por accidente o la entrada deja de funcionar, haz clic en [Restablecer permisos guardados] en la configuración del mapeador: el sistema volverá a pedir permiso en la siguiente entrada.

#### Atajo de pegado {#paste-shortcut}

El ajuste **Atajo de pegado** ([Configuración → Mapeador → Entrada de texto](./settings#text-input)) controla qué atajo envía Tecloid para la inserción de texto mediante portapapeles en Linux y para la acción del sistema **Pegar** (`sys:paste`).

En modo **Automático**, Tecloid detecta las terminales (Konsole, GNOME Terminal, kitty, Alacritty, etc.) por la clase de la ventana activa y les envía `Ctrl+Shift+V`, mientras que las ventanas normales reciben `Ctrl+V`. Una terminal integrada dentro de un IDE o editor de código pertenece a la ventana del editor, por lo que su clase de ventana coincide con la del editor; consulta [Solución de problemas](./troubleshooting#terminal-paste) para ver cómo manejar esos casos.
