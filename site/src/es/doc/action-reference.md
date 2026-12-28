---
title: Referencia de acciones
description: Lista completa de macros integradas, acciones de Tecloid y acciones del sistema con sus identificadores.
---
# Referencia de acciones

Esta página enumera todas las acciones de las categorías **Macros integradas**, **Tecloid** y **Acciones del sistema** del selector de acciones. La primera columna de cada tabla muestra el valor guardado en el campo **Acción** y en el archivo del mapa de teclas; la segunda columna muestra el nombre visible en el selector de acciones.

::: info ℹ️
Para ver un resumen de las categorías y del selector de acciones, consulta [Acciones](./actions). Las teclas y los atajos se explican en [Códigos de teclas, modificadores y atajos](./key-codes). Las acciones de **KDE** y **XDG** provienen directamente de tu sistema, por lo que no se enumeran aquí.
:::

## Macros integradas {#builtin-macros}

Prefijo: `builtin:`. Macros para edición de texto. Funcionan en distintos sistemas operativos, navegadores y editores de texto porque se basan en atajos estándar de edición.

| Acción                                    | Nombre                                                   |
| ----------------------------------------- | -------------------------------------------------------- |
| `builtin:goToPreviousLineStart`           | Ir al inicio de la línea anterior                        |
| `builtin:goToPreviousLineEnd`             | Ir al final de la línea anterior                         |
| `builtin:goToNextLineStart`               | Ir al inicio de la línea siguiente                       |
| `builtin:goToNextLineEnd`                 | Ir al final de la línea siguiente                        |
| `builtin:goTo5LinesUp`                    | Subir 5 líneas                                           |
| `builtin:goTo5LinesDown`                  | Bajar 5 líneas                                           |
| `builtin:insertEmptyLineAbove`            | Insertar línea vacía arriba                              |
| `builtin:insertEmptyLineBelow`            | Insertar línea vacía abajo                               |
| `builtin:duplicateLine`                   | Duplicar línea                                           |
| `builtin:pasteOnNewLineAbove`             | Pegar en una nueva línea arriba                          |
| `builtin:pasteOnNewLineBelow`             | Pegar en una nueva línea abajo                           |
| `builtin:insertSpaceAfterNextChar`        | Insertar espacio después del siguiente carácter          |
| `builtin:selectWord`                      | Seleccionar palabra                                      |
| `builtin:selectLineText`                  | Seleccionar texto de la línea                            |
| `builtin:select5LinesUp`                  | Seleccionar 5 líneas hacia arriba                        |
| `builtin:select5LinesDown`                | Seleccionar 5 líneas hacia abajo                         |
| `builtin:copyWord`                        | Copiar palabra                                           |
| `builtin:copyToLineStart`                 | Copiar hasta el inicio de la línea                       |
| `builtin:copyToLineEnd`                   | Copiar hasta el final de la línea                        |
| `builtin:copyLineText`                    | Copiar texto de la línea                                 |
| `builtin:cutWord`                         | Cortar palabra                                           |
| `builtin:cutToLineStart`                  | Cortar hasta el inicio de la línea                       |
| `builtin:cutToLineEnd`                    | Cortar hasta el final de la línea                        |
| `builtin:cutLineText`                     | Cortar texto de la línea                                 |
| `builtin:cutLine`                         | Cortar línea completa                                    |
| `builtin:replaceWordWithClipboard`        | Reemplazar palabra con el portapapeles                   |
| `builtin:replaceToLineStartWithClipboard` | Reemplazar texto hasta el inicio de la línea con el portapapeles |
| `builtin:replaceToLineEndWithClipboard`   | Reemplazar texto hasta el final de la línea con el portapapeles  |
| `builtin:replaceLineTextWithClipboard`    | Reemplazar texto de la línea con el portapapeles         |

::: info ℹ️ Notas sobre algunas macros

- `builtin:cutLineText` corta solo el texto y deja una línea vacía, mientras que `builtin:cutLine` también elimina el carácter de salto de línea
- `selectWord`, `copyWord`, `cutWord` y `replaceWordWithClipboard` saltan al final de la palabra y seleccionan hacia atrás: el cursor puede estar al principio o en medio de la palabra; si ya está justo al final, se seleccionará la palabra siguiente
- `builtin:insertSpaceAfterNextChar` mueve el cursor un carácter a la derecha e inserta un espacio, muy útil para salir de paréntesis, corchetes o comillas
:::

## Tecloid

Prefijo: `app:`. Aquí `N` es el número de página de un menú o la [posición de un mapa de teclas en la biblioteca](./keymaps#switch-by-key).

| Acción                    | Nombre                                                       |
| ------------------------- | ------------------------------------------------------------ |
| `app:showEmojiMenuN`      | Mostrar la página N del menú de Emoji y símbolos             |
| `app:showEmojiMenuRecent` | Mostrar el menú de Emoji y símbolos en la última página usada |
| `app:showQuickMenuN`      | Mostrar la página N del menú de Acciones rápidas             |
| `app:showQuickMenuRecent` | Mostrar el menú de Acciones rápidas en la última página usada |
| `app:activateKeymapN`     | Activar mapa de teclas N                                     |
| `app:showAppWindow`       | Mostrar la ventana de la aplicación                          |

## Acciones del sistema {#system-actions}

Prefijo: `sys:`. Acciones del sistema multiplataforma. Tecloid las ejecuta mediante comandos del sistema o atajos de teclado. Debido a las diferencias entre sistemas operativos, algunas acciones pueden no estar disponibles; cuando eso ocurre, aparece un aviso debajo del nombre de la acción en el selector.

La tabla enumera las limitaciones para Windows, KDE Plasma, GNOME, Cinnamon y otros entornos que usan el backend genérico de X11. El soporte en otros entornos Wayland puede variar. También puedes consultar las limitaciones por sistema operativo en [Soporte de sistemas operativos y limitaciones](./os-support).

| Acción                                                | Nombre                                      | Limitaciones                                                                                              |
| ----------------------------------------------------- | ------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| `sys:copy`                                            | Copiar                                      |                                                                                                           |
| `sys:cut`                                             | Cortar                                      |                                                                                                           |
| `sys:paste`                                           | Pegar                                       |                                                                                                           |
| `sys:undo`                                            | Deshacer                                    |                                                                                                           |
| `sys:redo`                                            | Rehacer                                     |                                                                                                           |
| `sys:selectAll`                                       | Seleccionar todo                            |                                                                                                           |
| `sys:find`                                            | Buscar                                      |                                                                                                           |
| `sys:save`                                            | Guardar                                     |                                                                                                           |
| `sys:print`                                           | Imprimir                                    |                                                                                                           |
| `sys:newTab`                                          | Abrir nueva pestaña                         |                                                                                                           |
| `sys:closeTab`                                        | Cerrar pestaña                              |                                                                                                           |
| `sys:reopenClosedTab`                                 | Volver a abrir pestaña cerrada              |                                                                                                           |
| `sys:nextTab`                                         | Cambiar a la pestaña siguiente              |                                                                                                           |
| `sys:previousTab`                                     | Cambiar a la pestaña anterior               |                                                                                                           |
| `sys:zoomIn`                                          | Acercar                                     |                                                                                                           |
| `sys:zoomOut`                                         | Alejar                                      |                                                                                                           |
| `sys:zoomReset`                                       | Restablecer zoom                            |                                                                                                           |
| `sys:toggleComment`                                   | Alternar comentario                         |                                                                                                           |
| `sys:moveWordLeft`                                    | Ir a la palabra anterior                    |                                                                                                           |
| `sys:moveWordRight`                                   | Ir a la palabra siguiente                   |                                                                                                           |
| `sys:selectWordLeft`                                  | Seleccionar hasta la palabra anterior       |                                                                                                           |
| `sys:selectWordRight`                                 | Seleccionar hasta la palabra siguiente      |                                                                                                           |
| `sys:deleteWordBackward`                              | Eliminar palabra anterior                   |                                                                                                           |
| `sys:deleteWordForward`                               | Eliminar palabra siguiente                  |                                                                                                           |
| `sys:moveToLineStart`                                 | Ir al inicio de la línea                    |                                                                                                           |
| `sys:moveToLineEnd`                                   | Ir al final de la línea                     |                                                                                                           |
| `sys:selectToLineStart`                               | Seleccionar hasta el inicio de la línea     |                                                                                                           |
| `sys:selectToLineEnd`                                 | Seleccionar hasta el final de la línea      |                                                                                                           |
| `sys:moveToDocumentStart`                             | Ir al inicio del documento                  |                                                                                                           |
| `sys:moveToDocumentEnd`                               | Ir al final del documento                   |                                                                                                           |
| `sys:switchWindow`                                    | Cambiar de ventana                          |                                                                                                           |
| `sys:closeWindow`                                     | Cerrar ventana                              |                                                                                                           |
| `sys:minimizeWindow`                                  | Minimizar ventana                           |                                                                                                           |
| `sys:maximizeWindow`                                  | Maximizar ventana                           |                                                                                                           |
| `sys:maximizeWindowVertically`                        | Maximizar ventana verticalmente             |                                                                                                           |
| `sys:maximizeWindowHorizontally`                      | Maximizar ventana horizontalmente           |                                                                                                           |
| `sys:tileWindowLeft`                                  | Acoplar ventana a la izquierda              | No disponible con el backend genérico de X11.                                                             |
| `sys:tileWindowRight`                                 | Acoplar ventana a la derecha                | No disponible con el backend genérico de X11.                                                             |
| `sys:tileWindowTop`                                   | Acoplar ventana arriba                      | No disponible en GNOME ni en Windows. No disponible con el backend genérico de X11.                       |
| `sys:tileWindowBottom`                                | Acoplar ventana abajo                       | No disponible en GNOME ni en Windows. No disponible con el backend genérico de X11.                       |
| `sys:keepWindowAbove`                                 | Mantener ventana encima de las demás        |                                                                                                           |
| `sys:moveWindowToNextDesktop`                         | Mover ventana al escritorio siguiente       | No disponible en Windows.                                                                                 |
| `sys:moveWindowToPreviousDesktop`                     | Mover ventana al escritorio anterior        | No disponible en Windows.                                                                                 |
| `sys:moveWindowToNextScreen`                          | Mover ventana a la pantalla siguiente       | No disponible en Cinnamon ni con el backend genérico de X11.                                              |
| `sys:moveWindowToPreviousScreen`                      | Mover ventana a la pantalla anterior        | No disponible en Cinnamon ni con el backend genérico de X11.                                              |
| `sys:switchToNextDesktop`                             | Cambiar al escritorio siguiente             |                                                                                                           |
| `sys:switchToPreviousDesktop`                         | Cambiar al escritorio anterior              |                                                                                                           |
| `sys:showDesktop`                                     | Mostrar escritorio                          | No disponible en GNOME.                                                                                   |
| `sys:showOverview`                                    | Mostrar vista general de ventanas           | No disponible con el backend genérico de X11.                                                             |
| `sys:showAppLauncher`                                 | Abrir lanzador de aplicaciones              | No disponible con el backend genérico de X11.                                                             |
| `sys:showClipboardHistory`                            | Mostrar historial del portapapeles          | En GNOME, Cinnamon y con el backend genérico de X11 requiere un gestor de portapapeles asignado a Super+V. |
| `sys:turnOffScreen`                                   | Apagar la pantalla                          |                                                                                                           |
| `sys:lockSession`                                     | Bloquear la pantalla                        |                                                                                                           |
| `sys:switchToDesktopN` (en la lista: N = 1…10)        | Cambiar al escritorio N                     | No disponible en Windows.                                                                                 |
| `sys:switchToKeyboardLayoutN` (en la lista: N = 1…10) | Cambiar a la distribución de teclado N      | En KDE, Cinnamon y con el backend genérico de X11 solo están disponibles las distribuciones 1–4.          |
| `sys:moveWindowToDesktopN` (en la lista: N = 1…10)    | Mover ventana al escritorio N               | No disponible en Windows.                                                                                 |
| `sys:activateTaskManagerEntryN` (en la lista: N = 1…10) | Activar elemento N de la barra de tareas  | En GNOME están disponibles los elementos 1–9. No disponible en Cinnamon ni con el backend genérico de X11. |

### Cómo funcionan los envoltorios del sistema {#system-wrappers}

Los envoltorios sobre funciones del sistema están diseñados para ofrecer una experiencia consistente entre distintos sistemas operativos y aplicaciones y, en algunos casos, compensar las limitaciones de las funciones nativas del sistema.

#### Acciones de edición, pestañas y zoom

`sys:copy`, `sys:cut`, `sys:paste`, `sys:undo`, `sys:redo`, `sys:selectAll`, `sys:find`, `sys:save`, `sys:print`, `sys:newTab`, `sys:closeTab`, `sys:reopenClosedTab`, `sys:nextTab`, `sys:previousTab`, `sys:zoomIn`, `sys:zoomOut`, `sys:zoomReset` y `sys:toggleComment` eligen el atajo adecuado sobre la marcha, teniendo en cuenta el sistema operativo, la distribución de teclado activa y la ventana activa:

- **Distribuciones no estándar.** La tecla de letra o símbolo (`C`, `X`, `V`, `Z`, `A`, `F`, `S`, `/`, `=`, `-`, etc.) se adapta a tu distribución de teclado activa (por ejemplo, Dvorak o QWERTZ; `sys:zoomIn` busca `=` o `+`, algo importante en QWERTZ). Si la distribución activa no tiene letras latinas (por ejemplo, ruso o griego), Tecloid recurre a las teclas físicas estándar de QWERTY
- **Diferencias entre sistemas operativos.** Por ejemplo, `sys:redo` envía `Ctrl+Shift+Z` en Linux y `Ctrl+Y` en Windows; el cambio de pestañas (`sys:nextTab` / `sys:previousTab`) usa `Ctrl+PageDown` / `Ctrl+PageUp` en ventanas normales y terminales de Linux, y `Ctrl+Tab` / `Ctrl+Shift+Tab` en terminales de Windows
- **Terminales.** En las terminales, los atajos estándar con `Ctrl` controlan los programas en ejecución (`Ctrl+C` interrumpe un comando, `Ctrl+Z` lo suspende, `Ctrl+S` detiene la salida), por lo que Tecloid los sustituye por alternativas seguras:
  - **`sys:cut`, `sys:selectAll`, `sys:find`, `sys:newTab` y `sys:closeTab`:** envían `Ctrl+…` en ventanas normales y `Ctrl+Shift+…` en terminales
  - **`sys:undo`, `sys:redo`, `sys:save`, `sys:print`, `sys:reopenClosedTab` y `sys:toggleComment`:** se ignoran en terminales para no enviar señales de control ni disparar acciones no deseadas por error
  - **`sys:zoomIn`, `sys:zoomOut` y `sys:zoomReset`:** se envían igual en todas las ventanas
  - **`sys:copy` y `sys:paste`:** siguen reglas específicas de atajos (ver más abajo)
- **Terminales integradas en editores e IDE** (VS Code, IDE de JetBrains, etc.) pertenecen a la propia ventana del editor, por lo que Tecloid las ve como una ventana normal y envía los atajos estándar

#### Navegación de texto y cambio de ventana

`sys:moveWordLeft/Right`, `sys:selectWordLeft/Right`, `sys:deleteWordBackward/Forward`, `sys:moveToLineStart/End`, `sys:selectToLineStart/End`, `sys:moveToDocumentStart/End` y `sys:switchWindow` se resuelven en combinaciones estándar del sistema operativo (como `Ctrl+ArrowLeft` o `Alt+Tab`). Como funcionan igual que combinaciones normales, disponen de la opción **[Mantener modificadores](./layers#hold-modifiers)** (`holdModifiers`): cuando está activada en una tecla de capa, el modificador de la combinación se mantiene pulsado mientras sostienes el disparador de la capa; por ejemplo, `sys:switchWindow` mantiene pulsado `Alt` para que puedas recorrer las ventanas con pulsaciones repetidas, igual que con un `Alt+Tab` normal.

#### Acciones del gestor de ventanas y del escritorio

Las acciones de ventanas, escritorios virtuales, pantalla y distribuciones (`sys:closeWindow`, `sys:tileWindow*`, `sys:switchToDesktopN`, `sys:switchToKeyboardLayoutN`, `sys:showOverview`, `sys:lockSession`, etc.) se invocan directamente a través de las API del sistema operativo y del escritorio: D-Bus / `kglobalaccel` en KDE Plasma, la extensión de Shell en GNOME, EWMH/XKB en X11 y Win32 en Windows (recurriendo a atajos del sistema solo donde no existe una API directa). Gracias a esto, no dependen de la distribución de teclado activa y suelen funcionar aunque hayas reasignado o desactivado los atajos predeterminados del escritorio.

Una excepción es `sys:showClipboardHistory`: en entornos de escritorio sin un backend integrado de historial del portapapeles (GNOME, Cinnamon, X11 genérico), envía `Super+V`.

### Copiar, cortar y pegar {#clipboard-actions}

Las acciones del portapapeles (`sys:copy`, `sys:cut`, `sys:paste`) tienen dos comportamientos adicionales.

#### Selección de atajos en terminales y al pegar

- **`sys:copy`:** envía `Ctrl+C` en ventanas normales. En la mayoría de las terminales de Linux envía `Ctrl+Shift+C`, mientras que en Konsole, Yakuake (donde `Ctrl+Shift+C` sin selección interrumpe el programa en ejecución) y terminales de Windows envía `Ctrl+Insert`. Ese mismo atajo (`Ctrl+Insert`) se usa en Linux si no se puede detectar la ventana activa
- **`sys:cut`:** envía `Ctrl+X` en ventanas normales y `Ctrl+Shift+X` en terminales
- **`sys:paste`:** envía `Ctrl+V` en ventanas normales. En Linux, sigue la configuración de **Atajo para pegar** (**Configuración → Mapeador → Entrada de texto**): en modo **Automático**, las ventanas normales reciben `Ctrl+V` y las terminales reciben `Ctrl+Shift+V` (puedes establecer un atajo distinto para terminales si lo necesitas, como `Shift+Insert`). En terminales de Windows envía `Ctrl+V`

#### Espera de actualización del portapapeles tras copiar y cortar

Las aplicaciones suelen escribir el texto copiado en el portapapeles de forma asíncrona, decenas o cientos de milisegundos después de pulsar el atajo. Si cambias inmediatamente de ventana, pestaña o escritorio virtual, o pegas justo después de `sys:copy` o `sys:cut`, la ventana anterior puede perder el foco antes de escribir en el portapapeles y se pegará el contenido anterior.

Para evitarlo, Tecloid retiene brevemente las acciones que siguen a **`sys:copy`** o **`sys:cut`**:

- **Fuera de macros**, solo esperan las propias acciones envoltorio de Tecloid:
  - Acciones del sistema que cambian el foco, las ventanas, los escritorios virtuales o las pestañas (`sys:switchWindow`, `sys:switchToDesktopN`, `sys:moveWindowToDesktopN`, `sys:showOverview`, `sys:closeWindow`, `sys:minimizeWindow`, `sys:nextTab`/`sys:previousTab`/`sys:closeTab`/`sys:newTab`, `kde:`, `xdg:`, `app:`, etc.)
  - `sys:paste`
  - Ejecución de comandos (`cmd:`)
  - Entrada de texto (`text:`) cuando el método de entrada activo usa el portapapeles
- **Dentro de una macro**, **cualquier paso siguiente** tras `sys:copy` o `sys:cut` (salvo `pause:`) espera a que se actualice el portapapeles, sin intentar adivinar qué hace ese paso

Los atajos puros de teclado (`Ctrl+C`, `Ctrl+V`, `Ctrl+W`, `Ctrl+Tab`, `Alt+Tab`, etc.), así como la escritura normal y la navegación (flechas, `Enter`, letras), nunca se interpretan ni se retrasan: su significado varía según el sistema operativo y la aplicación (por ejemplo, `Ctrl+C` en una terminal interrumpe el proceso en ejecución).

En **KDE Plasma (Wayland)**, **GNOME (Wayland, con la extensión v6+)**, **X11 (Cinnamon, etc.)** y **Windows**, Tecloid detecta el propio cambio de propietario del portapapeles (sin leer su contenido) y libera la espera en cuanto la aplicación actualiza el portapapeles, normalmente en 10–40 ms, y nunca más de 200 ms (por ejemplo, si no había texto seleccionado y el portapapeles no cambió). En entornos sin esa señal se usa una pausa fija corta de 100 ms.
