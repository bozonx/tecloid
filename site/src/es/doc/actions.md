---
title: Acciones
description: Qué son las acciones en Tecloid, dónde asignarlas y cómo usar el selector de acciones.
---
# Acciones

Una acción puede ser la simulación de una pulsación de tecla o un atajo, una macro integrada, una acción del sistema, la inserción de texto o un comando de Tecloid.

Las acciones se asignan en el selector de acciones, prácticamente el mismo cuadro de diálogo que se usa para elegir teclas o combinaciones disparadoras, pero ampliado con categorías de acciones.

## Dónde se asignan las acciones

Puedes asignar acciones en:

- [**Reglas**](./rules) — para la pulsación corta (**Acción al pulsar**) y la **Acción de doble pulsación**
- [**Capas**](./layers) — para una tecla del teclado visual o una tecla adicional
- [**Acciones rápidas**](./quick-actions) — para una celda del menú emergente de acciones rápidas

## El selector de acciones

Repasemos los controles del selector de acciones:

### Sección «Comportamiento» {#behavior}

Según dónde estés asignando la acción, la sección **Comportamiento** muestra hasta tres opciones:

- **Sin asignar** — no hay ninguna acción específica asignada. No se realiza procesamiento adicional y el evento pasa normalmente
- **Bloquear** — la pulsación de la tecla se bloquea: ni el sistema ni la aplicación activa la reciben. Resulta práctico cuando quieres evitar que una tecla de capa escriba por accidente un carácter de la capa base
- **Ejecutar acción** — ejecuta la acción asignada

### Campo «Acción» {#action-field}

El campo **Acción** contiene el valor final que se guarda en la regla, capa o celda. Puedes elegirlo en las categorías de abajo o escribirlo manualmente, por ejemplo `ControlLeft+KeyC` o `sys:copy`.

Los distintos tipos de acciones usan prefijos: `builtin:`, `app:`, `sys:`, `kde:`, `xdg:`, `text:`. Las pulsaciones de tecla simuladas no llevan prefijo: basta con introducir el código de tecla o la combinación, como `KeyA` o `ControlLeft+ShiftLeft+KeyT`. Consulta [Códigos de teclas, modificadores y atajos](./key-codes) para más detalles.

### Capturar una combinación de teclas

El botón [Capturar] a la derecha del campo de acción registra pulsaciones desde tu teclado u otros dispositivos, evitando que tengas que escribir los códigos a mano. Para capturar:

1. Haz clic en [Capturar]
2. Pulsa la tecla o combinación en tu teclado, mouse u otro dispositivo
3. Suelta todas las teclas: la captura se detiene y la combinación queda escrita en el campo

Puedes cancelar la captura antes de tiempo haciendo clic en [Detener] o manteniendo pulsada `Escape` durante 2 segundos.

### Casilla «Mantener modificadores» {#hold-modifiers}

Al asignar una acción a una tecla de capa, aparece una casilla **Mantener modificadores** a la derecha del campo **Acción**. Está habilitada para combinaciones con modificadores (como `AltLeft+Tab` o la acción del sistema **Cambiar ventana** `sys:switchWindow`) y mantiene pulsados los modificadores del atajo desde la primera pulsación de esa tecla hasta que se suelte el disparador de la capa, igual que el cambio real de ventanas con `Alt+Tab`. Consulta [Capas](./layers#hold-modifiers) para más detalles.

### Categorías y búsqueda

Debajo del campo de acción hay dos columnas: a la izquierda, la lista de categorías y el cuadro de búsqueda; a la derecha, los elementos de la categoría seleccionada o los resultados de búsqueda.

Las categorías se dividen en dos grupos:

- **Teclas** — teclas que Tecloid puede simular: **Modificadores**, **Letras, dígitos y símbolos**, **Teclas de control**, **Navegación y teclado numérico**, **Multimedia y lanzamiento**, **Sistema**, **Mouse**, **Otras teclas**
- **Acciones** — **Macros integradas**, **Tecloid**, **Acciones del sistema**, **KDE**, **XDG**, **Texto**. **KDE** solo aparece en KDE Plasma, y **XDG** solo en Linux

La búsqueda abarca todas las categorías de ambos grupos a la vez, buscando coincidencias tanto en los nombres visibles como en los valores de acción. Haz clic en [Limpiar búsqueda] para volver a la vista normal.

## Teclas y combinaciones

La acción más habitual es simular otra tecla o combinación de teclas. Cuando se ejecuta, Tecloid indica al sistema que se pulsaron esas teclas, de modo que el sistema operativo y cada aplicación las reciben exactamente como si las hubieras pulsado tú mismo.

Para simular una pulsación de tecla, elige un código en alguna de las categorías bajo **Teclas**, o captura una combinación. Los códigos de teclas y las combinaciones siguen las mismas reglas que los disparadores de reglas (consulta [Códigos de teclas, modificadores y atajos](./key-codes)), con dos diferencias para las acciones:

- Los modificadores deben especificar el lado exacto del teclado, por ejemplo `ControlLeft`, `ShiftRight`. Aquí no se permiten los genéricos `Ctrl` ni `Shift`, a diferencia de los disparadores
- Solo pueden asignarse teclas de las listas de categorías. No se pueden usar códigos de tecla personalizados o no estándar como acciones, a diferencia de los disparadores, que pueden capturar cualquier tecla

## Categorías de acciones

### Macros integradas

Prefijo: `builtin:`

Macros de edición de texto listas para usar: copiar o cortar una línea, pegar en una línea nueva arriba, seleccionar una palabra, reemplazar parte de una línea con el contenido del portapapeles y más. Se basan en atajos estándar de edición, por lo que funcionan en cualquier sistema operativo, editor y navegador sin complementos.

Todas se utilizan en el mapa de teclas [Left Hand Control](./lhc), y también puedes asignarlas en tus propios mapas de teclas. Consulta la lista completa en la [Referencia de acciones](./action-reference#builtin-macros).

### Tecloid

Prefijo: `app:`

Acciones que controlan al propio Tecloid:

- Abrir el [menú de emoji y símbolos](./emoji) en la página 1…N o en la última página abierta
- Abrir el [menú de acciones rápidas](./quick-actions) en la página 1…N o en la última página abierta
- [Activar mapa de teclas](./keymaps#switch-by-key) 1…N según su posición en la lista
- Abrir la ventana de Configuración

### Acciones del sistema

Prefijo: `sys:`

Envoltorios multiplataforma para acciones del sistema operativo y del escritorio: copiar, pegar, deshacer, cerrar o minimizar una ventana, ajustar una ventana a un borde, cambiar de escritorio virtual, cambiar la distribución de teclado y más. Consulta la lista completa en la [Referencia de acciones](./action-reference#system-actions).

Algunos envoltorios incluyen lógica adicional: por ejemplo, `sys:copy` y `sys:paste` adaptan el atajo a tu distribución de teclado y a la ventana activa (enviando atajos seguros de terminal en lugar de `Ctrl+C`/`Ctrl+V` en terminales de Linux), y después de copiar, Tecloid espera a que el portapapeles se actualice antes de cambiar de ventana o pegar. Para editar texto, conviene asignar `sys:copy`, `sys:cut` y `sys:paste` en lugar de combinaciones de teclas directas (consulta [Cómo funcionan los envoltorios del sistema](./action-reference#system-wrappers) y [Copiar, cortar y pegar](./action-reference#clipboard-actions)).

::: info ℹ️ ¿Es realmente multiplataforma?
Los sistemas operativos y los entornos de escritorio de Linux varían bastante entre sí, así que no todas las acciones `sys:` funcionan en todas partes, pero la mayoría están disponibles en todas o casi todas las plataformas compatibles.
:::

### KDE

Prefijo: `kde:`

Disponible solo en KDE Plasma. Son acciones globales registradas por KWin, Plasma y las aplicaciones instaladas en el servicio de atajos globales de KDE. La acción elegida se invoca directamente como si se hubiera pulsado su atajo, incluso si actualmente no tiene ninguna tecla asignada.

La lista se lee desde la sesión activa de KDE, por lo que las acciones disponibles y su comportamiento dependen de tu versión de Plasma y de las aplicaciones instaladas.

::: info ℹ️
Estas acciones no son multiplataforma, así que siempre que sea posible conviene preferir **Acciones del sistema** o teclas multimedia y del sistema estándar.
:::

### XDG

Prefijo: `xdg:`

Disponible solo en Linux. Son acciones secundarias declaradas por las aplicaciones instaladas en sus archivos `.desktop` de freedesktop —por ejemplo, «Nueva ventana privada» de un navegador—. Se lanzan del mismo modo que desde el menú de aplicaciones. La lista disponible depende de lo que tengas instalado.

### Texto {#text}

Prefijo: `text:`

Aquí no hay lista, solo un cuadro de texto. Escribe cualquier texto y, cuando se dispare la acción, Tecloid lo insertará en la aplicación activa. El texto puede tener varias líneas y contener cualquier carácter, incluidos símbolos Unicode y emoji.

::: info ℹ️ Tamaño del texto
Puedes insertar fragmentos bastante largos, de hasta **64 KiB en UTF-8**. Según el sistema operativo, los textos largos pueden insertarse a través del portapapeles, lo que puede añadir una ligera demora, aunque Tecloid utiliza inserción directa con demora mínima siempre que es posible.
:::

## Puntos clave sobre las acciones

- No confundas el campo **Acción** con el cuadro de búsqueda: son campos distintos. Solo se guarda lo que está en el campo **Acción**
- Un error frecuente al intentar escribir una tecla de letra es poner `A` en lugar de `KeyA`
- Los modificadores que estés manteniendo pulsados físicamente se suman a la acción: si pulsas una tecla de capa que envía la flecha izquierda mientras mantienes `Shift`, el resultado es `Shift+ArrowLeft`. Consulta [Cómo se ejecutan las acciones](./advanced#actions) para más detalles
- Después de cambiar acciones, recuerda guardar el mapa de teclas (`Ctrl+S`), ya que los cambios no se guardan automáticamente
- Si una acción que quieres aparece en más de una categoría, consulta nuestra recomendación sobre [prioridad de acciones](./custom-keymap#action-priority)
