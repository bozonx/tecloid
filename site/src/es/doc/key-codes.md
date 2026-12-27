---
title: Códigos de teclas, modificadores y atajos
description: Cómo funcionan en Tecloid los códigos de teclas, los modificadores, los atajos de teclado y la captura de teclas no estándar.
---
# Códigos de teclas, modificadores y atajos

Los códigos de teclas se usan para especificar teclas y atajos en disparadores y en acciones que simulan combinaciones de teclas.

## Cómo funcionan los códigos de teclas en Tecloid

- La mayoría de los códigos en Tecloid siguen el estándar [W3C UI Events KeyboardEvent code Values](https://www.w3.org/TR/uievents-code/)
- Los disparadores también pueden usar [códigos no estándar](#custom-keys) enviados por los dispositivos conectados
- Un código en Tecloid es un nombre legible que reemplaza a un código numérico para indicar la posición física de una tecla. Los códigos de texto de Tecloid son universales y multiplataforma
- Las teclas de letras usan el prefijo `Key`: escribe `KeyA`, no `A`. Esto identifica la tecla situada en la posición de `A` en una distribución QWERTY en inglés, sin importar qué distribución de teclado esté activa en ese momento
- Las teclas numéricas de la fila superior usan el prefijo `Digit`: `Digit0`…`Digit9`

Para especificar una tecla que escribe un símbolo en un teclado QWERTY, introduce su código en lugar del símbolo en sí:


| Símbolo | Código         |
| ------- | -------------- |
| \`      | `Backquote`    |
| -       | `Minus`        |
| =       | `Equal`        |
| \[      | `BracketLeft`  |
| \]      | `BracketRight` |
| \\      | `Backslash`    |
| ;       | `Semicolon`    |
| '       | `Quote`        |
| ,       | `Comma`        |
| .       | `Period`       |
| /       | `Slash`        |


Las teclas adicionales también tienen sus propios códigos. `IntlBackslash` es la tecla situada entre `Shift` izquierdo y `Z` en teclados ISO. En teclados japoneses, `IntlYen` está junto a `Backspace`, e `IntlRo` está junto a `Shift` derecho. `IntlRo` también aparece en teclados brasileños.

## Cómo encontrar un código de tecla

- **Capturándola.** Haz clic en el botón [Capturar] en el selector de disparador o de acción y pulsa la tecla o mantén pulsada la combinación en tu teclado u otro dispositivo: el código se rellena en cuanto sueltas todas las teclas
- **Eligiéndola de la lista.** Selecciona la tecla en la categoría correspondiente del selector de teclas o acciones y su nombre se insertará en el campo

::: tip 💡 Cómo introducir un atajo manualmente si no conoces los códigos
En el selector de teclas o acciones, elige la primera tecla de tu atajo desde una categoría y copia su código. Luego elige la siguiente tecla, pega el código copiado delante y únelos con `+`.
:::

## Atajos de teclado

Algunos puntos importantes:

- Un disparador puede ser una sola tecla o una combinación de teclas. Lo mismo ocurre con las acciones que simulan pulsaciones de teclas. Separa las teclas de una combinación con `+`, por ejemplo `Ctrl+Shift+KeyA`
- Al pulsar un atajo en el teclado, mantén pulsados los modificadores antes de pulsar la tecla principal
- El orden de los modificadores no importa: `Ctrl+Shift+KeyA` y `Shift+Ctrl+KeyA` funcionan igual. La tecla principal siempre va al final

::: info ℹ️ Acordes
En la versión actual, los acordes como `KeyJ+KeyK` todavía no son totalmente compatibles.
:::

## Modificadores

Aspectos clave sobre los modificadores:

- En disparadores, puedes usar nombres genéricos de modificadores —`Ctrl`, `Shift`, `Alt`, `Meta`— cuando no importa qué lado del teclado mantengas pulsado. También puedes escribir `Control` en lugar de `Ctrl`: Tecloid lo normaliza automáticamente a `Ctrl`
- Si quieres que coincida con un lado específico, usa el nombre exacto de la tecla: `ControlLeft`, `ControlRight`, `ShiftLeft`, `ShiftRight`, `AltLeft`, `AltRight`, `MetaLeft`, `MetaRight`
- En acciones, usa siempre el nombre exacto de la tecla, ya que Tecloid simula la pulsación de una tecla física concreta
- El disparador de una [capa](./layers) no tiene que ser Ctrl, Alt, Shift o Meta: puede ser cualquier tecla, incluido un botón del mouse, una tecla de un macropad o una tecla de otro dispositivo

### Modificadores según el sistema operativo {#modifiers-across-os}

Como un código describe la ubicación física de la tecla en lugar de lo que está impreso en ella, la misma tecla recibe nombres distintos según el sistema operativo:


| Código Tecloid                            | Linux                               | Windows | macOS             |
| ----------------------------------------- | ----------------------------------- | ------- | ----------------- |
| `Ctrl` (`ControlLeft`, `ControlRight`)    | Ctrl                                | Ctrl    | ⌃ Control         |
| `Shift` (`ShiftLeft`, `ShiftRight`)       | Shift                               | Shift   | ⇧ Shift           |
| `Alt` (`AltLeft`, `AltRight`)             | Alt                                 | Alt     | ⌥ Option          |
| `AltRight`                                | AltGr                               | AltGr   | ⌥ Option derecho  |
| `Meta` (`MetaLeft`, `MetaRight`)          | Meta (KDE), Super (GNOME, Cinnamon) | ⊞ Win   | ⌘ Command         |
| `ContextMenu`                             | Menu                                | ≣ Menu  | —                 |


- `Meta` es la tecla con el logotipo de Windows en la mayoría de los teclados. En Linux se llama Meta o Super; en Mac corresponde a ⌘ Command
- En Mac, los atajos del sistema como copiar (⌘C) usan `Meta` en lugar de `Ctrl`
- En muchas distribuciones europeas y latinoamericanas, el `Alt` derecho actúa como `AltGr` para escribir caracteres adicionales. Tenlo en cuenta si asignas una acción personalizada a `AltRight`

## Teclas no estándar y otros dispositivos {#custom-keys}

Los disparadores no se limitan a teclados: pueden ser botones de un mouse, un macropad o cualquier otro dispositivo de entrada.

Si un dispositivo (como un mouse gaming) envía códigos de teclas no estándar, no aparecerán listados en el selector de disparadores.

En **Linux**, puedes capturar esa tecla directamente: al crear un disparador, haz clic en [Capturar] y pulsa el botón en el dispositivo; se escribirá en el campo un código como `Evdev0x290` y podrás usar ese botón como disparador.

En **Windows**, no se admite la captura de códigos no estándar arbitrarios (`Evdev0x…`).
