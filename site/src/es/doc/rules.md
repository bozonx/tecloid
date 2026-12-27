---
title: Reglas y disparadores
description: Cómo configurar disparadores, condiciones, acciones y opciones avanzadas en las reglas de un mapa de teclas de Tecloid.
---
# Reglas y disparadores

Las reglas son la forma en que programas el comportamiento del mapeador. Una regla se dispara cuando se activa su disparador (una tecla o combinación de teclas pulsada), luego comprueba sus condiciones y ejecuta sus acciones. Las reglas se configuran en la pestaña **Reglas** del mapa de teclas que tienes abierto para edición.

Cada regla aparece como su propia tarjeta en la lista de reglas:

- **En el encabezado de la tarjeta**, el lado izquierdo tiene el tirador de arrastre (para reordenar las reglas) y el botón de [condición](#condition); el lado derecho muestra un breve resumen de las opciones distintas de las predeterminadas y el botón para abrir las [opciones avanzadas de la regla](#advanced)
- **En el área principal de la tarjeta**, eliges el [disparador](#trigger) y el comportamiento para la pulsación corta, mantener pulsada y la doble pulsación

::: info ℹ️
Para consultar las definiciones de términos clave como disparador, condición y acción, consulta el [Glosario](./glossary#keymap-and-rules).
:::

## Cómo crear una regla

Como ejemplo, hagamos que una pulsación corta de `Caps Lock` actúe como `Escape`:

1. Abre tu mapa de teclas para edición y, en la pestaña **Reglas**, haz clic en [Agregar regla] en la esquina superior derecha de la página
2. En el campo **Disparador**, selecciona `CapsLock` en el cuadro de diálogo «Elegir una tecla o combinación de teclas» dentro de **Modificadores**
3. En el campo **Acción al pulsar**, selecciona `Escape` (Esc) en el selector de acciones dentro de **Teclas de control**
4. Haz clic en [Guardar] (`Ctrl+S`) para escribir el cambio en el archivo del mapa de teclas
5. Asegúrate de que tu mapa de teclas esté activo y de que el mapeador esté en ejecución. Abre cualquier menú contextual y pulsa `Caps Lock`: el menú se cierra, igual que si hubieras pulsado `Escape`

## Disparador {#trigger}

Un disparador es una tecla o combinación de teclas pulsada en un teclado u otro dispositivo de entrada seleccionado que tenga botones, como un mouse o un macropad.

El valor del disparador es un código de tecla o una combinación de códigos de tecla unidos con `+`. Consulta [Códigos de teclas, modificadores y atajos](./key-codes) para ver los detalles sobre los códigos de teclas y la sintaxis de combinaciones.

## Condición {#condition}

En el encabezado de la tarjeta de la regla está el botón de condición, que abre el selector de condiciones. De forma predeterminada muestra **Siempre**, lo que significa que no se ejecuta ninguna comprobación antes de que se dispare la regla. Una vez que agregas condiciones, el encabezado muestra **Si:** seguido de la lista de condiciones activas.

Una condición de regla comprueba la distribución de teclado actual del sistema. Por ejemplo, puedes hacer que ciertos caracteres se escriban o que determinadas acciones se disparen solo cuando la distribución en inglés está activa.

::: tip 💡
Si dos reglas comparten el mismo disparador, coloca la regla específica de la distribución por encima de la regla **Siempre**. Consulta [Prioridad de reglas](./advanced#rule-priority) para más detalles.
:::

## Acciones {#actions}

A la derecha del disparador en la tarjeta de la regla hay tres campos de acción:

- **Acción al pulsar** — se ejecuta cuando pulsas y sueltas el disparador brevemente sin mantenerlo pulsado. Es el comportamiento clásico de un mapeador: pulsas una tecla y obtienes otra tecla, un atajo o una acción. En la sección **Comportamiento** del selector de acciones también puedes elegir **Bloquear**, que hace que la pulsación no haga nada en absoluto. De forma predeterminada este campo está en **Sin asignar**, lo que significa que no se ejecuta ninguna acción y los eventos de la tecla disparadora pasan al sistema sin cambios
- **Al mantener pulsada** — define qué ocurre mientras mantienes pulsado el disparador. El desplegable ofrece:
  - **El propio disparador** — mantener pulsada envía la propia tecla disparadora al sistema. Cuando está disponible, es la opción predeterminada. Por ejemplo, una pulsación corta de `ShiftLeft` puede enviar `Enter` mientras que mantenerla pulsada sigue funcionando como un `ShiftLeft` normal
  - **Bloquear** — no se envía nada al sistema mientras se mantiene pulsada
  - **Otra tecla o combinación…** — mantiene pulsada cualquier tecla o combinación hasta que sueltes el disparador. Resulta útil para reasignar un modificador al mantener pulsada una tecla
  - **Capas** — activa la [capa](./layers) elegida hasta que se suelte el disparador; también puedes crear una nueva capa aquí mismo con [Crear nueva capa…]
- **Acción de doble pulsación** — se ejecuta cuando pulsas rápidamente un disparador de una sola tecla dos veces dentro del intervalo de doble pulsación (configurable en las opciones avanzadas de la regla o globalmente en Configuración → Tiempos). La doble pulsación no está disponible para combinaciones de varias teclas

Consulta [Acciones](./actions) para ver qué puedes asignar y cómo usar el selector de acciones.

::: tip 💡 Ejemplos de reasignación de modificadores al mantener pulsada una tecla
Puedes hacer que una pulsación corta de `CapsLock` envíe `Escape` mientras que mantenerla pulsada actúe como `ControlLeft`. Las demás teclas se comportarán como si estuviera pulsado el modificador `ControlLeft` real: así, mantener `CapsLock + ShiftLeft` y pulsar `V` pega texto sin formato desde el portapapeles, igual que un `ControlLeft + ShiftLeft + V` habitual.

Tampoco estás limitado a un solo modificador. Puedes mantener pulsados dos modificadores a la vez desde una única tecla: por ejemplo, mantener pulsada `CapsLock` puede mantener `ShiftLeft+ControlLeft` para que resulte más fácil pulsar combinaciones en una capa abierta por esos modificadores juntos.
:::

## Opciones avanzadas de la regla {#advanced}

El botón en la esquina superior derecha de la tarjeta de la regla abre el cuadro de diálogo **Opciones avanzadas de la regla**. Si alguna opción difiere de la predeterminada, aparece un breve resumen junto al botón. Todo lo configurado en este diálogo se aplica únicamente a esa regla específica.

### Mantener también una tecla con la capa {#hold-key-on-layer}

Esta opción aparece **solo en las reglas que seleccionan una capa en «Al mantener pulsada»**. Permite mantener pulsada una tecla o combinación de teclas (normalmente un modificador) junto con la capa mientras esta permanezca abierta, incluso antes de pulsar cualquier tecla de la capa. De ese modo, acciones como `Alt+clic`, `Ctrl+rueda del mouse` o teclas transparentes con un modificador funcionan de inmediato. Las opciones son:

- **Nada** (predeterminado) — cuando se detecta una pulsación larga, Tecloid solo activa la capa sin mantener ningún modificador en el sistema. Por ejemplo, si el disparador es `AltLeft`, `Alt` en sí no se mantiene pulsada
- **Otra tecla o combinación…** — Tecloid activa la capa y mantiene pulsadas las teclas elegidas hasta que se suelte el disparador. El modificador mantenido se aplica tanto a las asignaciones de la capa como a las teclas transparentes. La **pulsación tardía** no está disponible con esta opción

::: tip 💡 En qué se diferencia de «Mantener modificadores» en una capa
La opción de regla **Mantener también una tecla con la capa** mantiene un modificador pulsado desde el momento en que se abre la capa y se aplica a toda la capa. Si solo necesitas mantener un modificador para combinaciones concretas dentro de una capa mixta (por ejemplo, `Alt` en `Alt+Tab` para cambiar de ventana, sin añadir `Alt` a las demás teclas de la capa), deja esta opción en **Nada** y activa en su lugar **Mantener modificadores** en esa tecla de la capa: consulta [Capas](./layers#hold-modifiers).
:::

### Detección de pulsación larga y tiempos {#hold-timing}

Aquí puedes anular el modo global de detección de pulsación larga y los valores de tiempo de [Configuración → Tiempos](./settings#timing) solo para esta regla. Un campo de tiempo vacío hereda el ajuste global, y el botón de restablecer borra cualquier valor anulado.

- **Detección de pulsación larga al pulsar otra tecla** — para un disparador de una sola tecla con doble función, determina cuándo se reconoce una pulsación larga (activando la capa o manteniendo una tecla) si se pulsa otra tecla antes de que venza el **umbral de pulsación larga**:
  - **Predeterminado** — usa el modo global de la configuración de Tiempos
  - **Al soltar** — la pulsación larga se activa solo si la otra tecla se pulsa **y se suelta** mientras el disparador sigue pulsado. El solapamiento accidental de dedos al escribir rápido sigue siendo una pulsación normal: elige este modo para teclas de escritura (`Space`, letras, puntuación) que activan una capa al mantenerlas pulsadas
  - **Al pulsar inmediatamente** — la pulsación larga se activa en el instante en que se pulsa la siguiente tecla, sin esperar a que se suelte ni a que venza el umbral. Se siente más ágil y funciona bien para teclas dedicadas a capas o modificadores (como `CapsLock`), aunque en teclas de escritura puede activarse por error al teclear rápido

  Para un desglose detallado con ejemplos y excepciones automáticas, consulta [Umbral de pulsación larga y modos de detección](./advanced#hold-threshold).
- **Umbral de pulsación larga, ms** — cuántos milisegundos tras pulsar el disparador se considera mantenido por sí solo si no se pulsa ninguna otra tecla
- **Pulsación tardía** — si un disparador de capa se mantiene pulsado más allá del umbral pero se suelta dentro del **doble del umbral de pulsación larga** sin [ninguna otra entrada](./advanced#layer-used), la acción al pulsar sigue ejecutándose (útil para `Space` y signos de puntuación con una capa). Desactivada por defecto; disponible para un disparador de capa de una sola tecla cuando no se mantiene ninguna tecla junto con la capa y la acción al pulsar no está bloqueada
- **Intervalo de doble pulsación, ms** — pausa máxima entre la primera liberación y la segunda pulsación de un disparador de una sola tecla para considerarse doble pulsación

## Activar, desactivar y eliminar una regla

Haz clic derecho en la tarjeta de una regla para abrir su menú contextual:

- **Desactivar** / **Activar** — desactiva o vuelve a activar temporalmente una regla. Una regla desactivada aparece atenuada visualmente, deja de dispararse y no tiene efecto en Tecloid, pero permanece en el mapa de teclas para que puedas editarla o volver a activarla más adelante
- **Eliminar regla** — elimina permanentemente la regla del mapa de teclas actual tras confirmar

La casilla **Activada** y el botón [Eliminar regla] también están disponibles en la parte inferior del diálogo **Opciones avanzadas de la regla**.
