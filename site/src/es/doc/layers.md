---
title: Capas
description: Cómo crear una capa de mapa de teclas, asignar una tecla para activarla y configurar las teclas en la capa.
---
# Capas

Las capas en Tecloid funcionan del mismo modo que en cualquier otro mapeador de teclado.

Puede que no lo hayas pensado así antes, pero ya usas capas en una distribución de teclado estándar: la capa que se abre al mantener pulsada `Shift` te da las letras mayúsculas, y las capas que se abren con `Ctrl` o `Meta` disparan atajos en las aplicaciones y en el sistema operativo.

Una capa permanece activa mientras mantienes pulsada su tecla o combinación disparadora. Durante ese tiempo, cada otra tecla usa la asignación definida en esa capa. Al soltar el disparador, la capa se desactiva y las teclas vuelven a su comportamiento normal (la capa base).

Los términos básicos —modificador, capa, disparador de capa y capa base— se explican en el [Glosario](./glossary#layers).

## Interfaz de la página Capas

En la parte superior están las pestañas de capas y el botón [+] para crear una nueva capa. Al crear una capa se abre un cuadro de diálogo para indicar su nombre y una descripción opcional.

Debajo se encuentra la barra de herramientas de la capa, donde puedes editar el nombre y la descripción o abrir su menú para:

- **Duplicar** — crear una copia de la capa con todas sus asignaciones (un diálogo te pedirá el nuevo nombre)
- **Eliminar capa** — eliminar la capa junto con todas sus asignaciones de teclas, incluidas las teclas adicionales. Cualquier regla que activara esta capa quedará con su campo **Al mantener pulsada** vacío

Debajo de la barra de herramientas está el teclado visual con las teclas principales. No muestra todas las teclas de un teclado completo, sino solo las que suelen usarse en capas, es decir, las teclas al alcance cómodo de ambas manos sin desplazar las muñecas.

::: info ℹ️ La forma del teclado no importa
El teclado visual de la página **Capas** tiene aspecto de teclado dividido, pero eso no significa que debas usar uno. Está dispuesto así únicamente por claridad. Tecloid funciona con cualquier teclado.
:::

Debajo del teclado visual se encuentra la sección [Teclas adicionales](#extra-keys), donde puedes asignar cualquier otra tecla que no aparezca en el esquema visual.

## Cómo activar una capa

Una capa no hace nada por sí sola hasta que se asigna a una [regla](./rules). Para asignar una tecla que abra una capa:

1. Abre la pestaña **Reglas** y crea una regla cuyo disparador sea la tecla que desees, por ejemplo `CapsLock`
2. En el campo **Al mantener pulsada**, selecciona la capa. También puedes crear una nueva capa directamente desde ese menú desplegable
3. De forma opcional, define una **Acción al pulsar** para una pulsación corta del disparador: por ejemplo, pulsar `CapsLock` puede enviar `Escape` mientras que mantenerla pulsada abre tu capa

### Disparadores y capas: puntos clave

- Un disparador puede ser cualquier tecla, combinación de teclas, botón de macropad o botón adicional del mouse (aparte de los botones principales izquierdo, derecho y central). Consulta [Códigos de teclas, modificadores y atajos](./key-codes). Esto significa que puedes abrir una capa desde cualquier dispositivo, no solo desde un teclado: por ejemplo, un botón lateral del mouse puede disparar una capa que contenga teclas del teclado
- Varias reglas pueden abrir la misma capa (la regla más arriba en la lista tiene prioridad)
- Las capas en sí no tienen condiciones. Si quieres que distintas distribuciones de teclado activen capas diferentes, establece [condiciones](./rules#condition) en las reglas que las abren

## Asignar acciones y gestionar teclas de la capa

Haz clic en una tecla del teclado visual para elegir qué hace mientras la capa está abierta:

- **Sin asignar** (tecla transparente) — la tecla no tiene asignación en esta capa. Cualquier otra regla coincidente en tu mapa de teclas sigue ejecutándose para ella y, si ninguna coincide, recurre a la [capa base](./glossary#layers)
- **Bloquear** — la tecla no hace nada. Resulta útil para evitar escritura accidental desde la capa base o para impedir que otras reglas procesen esa tecla
- **Acción** — cualquier [acción](./actions) del selector de acciones: simular una tecla o atajo, insertar texto, ejecutar una macro integrada, disparar una acción del sistema, etc. Cada tecla de la capa almacena una acción

### Mover, copiar y borrar teclas

- Arrastra una tecla sobre otra con el mouse para intercambiar sus asignaciones
- Haz clic derecho en una tecla de la capa para abrir su menú contextual:
  - **Copiar** — recuerda la asignación de la tecla (incluida la casilla **Mantener modificadores**)
  - **Cortar** — marca la tecla para moverla; al pegarla sobre otra tecla, mueve allí la asignación (reemplazando lo que había) y limpia la tecla original
  - **Pegar** — pega la tecla copiada o cortada. Funciona tanto dentro de la misma capa como entre capas diferentes
  - **Limpiar** — restablece la tecla a **Sin asignar**
- Las mismas operaciones funcionan desde el teclado sobre la tecla de capa seleccionada: `Ctrl+C`, `Ctrl+X`, `Ctrl+V` y `Delete` / `Backspace` (`Esc` cancela una copia o corte activo); consulta también [navegación por teclado](./interface#keyboard-navigation)

### Casilla «Mantener modificadores» {#hold-modifiers}

Normalmente, los modificadores de un atajo asignado a una tecla de capa (como `ControlLeft+KeyC`) se pulsan y se sueltan inmediatamente junto con esa tecla. Pero para un selector de ventanas como `Alt+Tab`, eso no funcionaría: el selector solo permanece abierto mientras `Alt` está pulsada, y soltar `Alt` confirma tu selección.

En casos así, activa la casilla **Mantener modificadores** a la derecha del campo **Acción** en el selector de acciones. Está disponible siempre que **Acción** sea un atajo con modificadores (como `AltLeft+Tab`, `Ctrl+Tab` o `Ctrl+Shift+ArrowLeft`) o una acción del sistema que utilice modificadores (como `sys:switchWindow`). Las teclas con esta opción activada se marcan con un punto en el teclado visual.

La primera vez que pulsas esa tecla mientras la capa está abierta, Tecloid mantiene pulsados los modificadores del atajo hasta que la capa se cierra, mientras que la tecla principal se pulsa normalmente cada vez que la tocas.

::: tip 💡 En qué se diferencia de las opciones de pulsación larga de una regla
- **Mantener modificadores** (en una tecla de capa) mantiene el modificador del atajo **solo después de pulsar esa tecla en la capa** y lo conserva pulsado hasta que se suelte la capa: hasta que la pulses, las demás teclas de la capa funcionan sin ese modificador
- **[Mantener también una tecla con la capa](./rules#hold-key-on-layer)** (en las opciones avanzadas de una regla) mantiene el modificador elegido **desde el momento en que se abre la capa** para toda la capa: resulta útil cuando quieres que `Alt+clic`, `Ctrl+rueda del mouse` o las teclas transparentes con un modificador funcionen de inmediato
- **[Detección de pulsación larga al pulsar otra tecla](./rules#hold-timing)** (en las opciones avanzadas de una regla) no mantiene ningún modificador; en su lugar, controla cuándo el propio disparador cuenta como mantenido (abriendo la capa) si pulsas otra tecla justo después
:::

Para más detalles sobre cómo usar varios atajos de este tipo en la misma capa (por ejemplo, `Alt+Tab` y `Alt+Shift+Tab`), consulta [Mantener modificadores pulsados en una capa](./advanced#key-simulation).

## Selector «QWERTY» y «Códigos de Tecloid»

Con **QWERTY** seleccionado, las etiquetas del teclado coinciden con una distribución QWERTY estadounidense estándar, lo que facilita ver dónde se ubica físicamente cada tecla en tu teclado.

Con **Códigos de Tecloid** seleccionado, el teclado muestra los códigos internos de tecla que Tecloid usa para disparadores y acciones (consulta [Códigos de teclas, modificadores y atajos](./key-codes)).

::: warning ⚠️
Seleccionar **QWERTY** **no** significa que la capa solo funcione cuando la distribución QWERTY en inglés está activa. Es únicamente un modo de visualización para el teclado visual de la página **Capas**.

Como la mayoría de los teclados del mundo llevan grabadas etiquetas QWERTY en las teclas, es una forma cómoda de identificar a qué tecla física corresponde cada posición.
:::

## Teclas adicionales {#extra-keys}

Más allá de las teclas mostradas en el teclado visual, puedes asignar acciones a cualquier otra tecla. Haz clic en [+ Agregar] en el panel **Teclas adicionales** en la parte inferior de la página y elige una acción.

Si quieres que una tecla adicional de la capa no haga nada, elige **Bloquear**: pulsarla mientras la capa está abierta no tendrá ningún efecto.

Para quitar una tecla adicional, haz clic en [Eliminar]: esa tecla volverá a su comportamiento predeterminado.

::: info ℹ️ Las teclas adicionales no son una categoría especial
Las teclas adicionales aparecen por separado por un único motivo: no figuran en el diagrama del teclado visual. En todo lo demás, todas las teclas de una capa son iguales y se comportan del mismo modo.
:::

::: tip 💡
Las teclas adicionales de una capa pueden ser tanto teclas del teclado como botones del mouse (incluidos los clics izquierdo, derecho y central), botones de macropad o botones de cualquier otro dispositivo de entrada conectado.
:::

## Puntos clave sobre las capas

- Los modificadores siguen aplicándose: mantener pulsada `Shift`, `Ctrl` o `Alt` junto con una tecla de capa añade ese modificador a su acción. Por ejemplo, si `H` envía la flecha izquierda en tu capa, `Shift` + `H` selecciona el carácter a la izquierda del cursor
- Las capas no se apilan ni se combinan. Si mantienes pulsado el disparador de otra capa mientras ya hay una capa activa, solo la segunda capa queda activa hasta que se suelte su disparador. Consulta [Cómo funcionan las capas](./advanced#layers)
