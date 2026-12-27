---
title: Glosario
description: Conceptos fundamentales y terminología de Tecloid.
---
# Glosario

## Mapa de teclas y reglas {#keymap-and-rules}

- **Mapa de teclas** — conjunto de reglas, capas, páginas de emoji y acciones rápidas guardado en un archivo de mapa de teclas. Consulta [¿Qué es un mapa de teclas?](./keymaps#overview)
- **Mapa de teclas activo** — el mapa de teclas que está utilizando el mapeador en ese momento. Solo puede haber un mapa de teclas activo a la vez
- **Regla** — define qué ocurre cuando pulsas una tecla o un atajo. Toda regla tiene un disparador, una condición y acciones. Consulta [Reglas y disparadores](./rules)
- **Disparador** — la tecla o combinación de teclas que activa una regla
- **Condición** — comprobación que se realiza tras activarse el disparador de una regla para decidir si sus acciones deben ejecutarse (por ejemplo, si está activa una distribución de teclado concreta)
- **Acción** — lo que se ejecuta cuando se activa un disparador, se pulsa una tecla de capa o se elige un elemento del menú de acciones rápidas. Una acción puede pulsar una tecla o atajo, escribir texto, ejecutar una macro integrada, lanzar una acción del sistema y más. Consulta [Acciones](./actions)
- **Pulsación corta, mantener pulsada, doble pulsación** — las acciones que puedes asignar a un mismo disparador en una regla. Al mantener pulsada la tecla puedes sostener otra tecla o atajo, o bien activar una capa. Consulta [Acciones en una tarjeta de regla](./rules#actions)
- **Bloquear** — opción en la sección **Comportamiento** del selector de acciones. Cuando está seleccionada, la tecla no hace nada: ni el sistema operativo ni la aplicación reciben la pulsación. Consulta [La sección Comportamiento](./actions#behavior)

## Capas {#layers}

- **Capa** — conjunto de asignaciones de teclas que se activa mientras se mantiene pulsado su disparador de capa y que reemplaza temporalmente las teclas definidas en dicha capa. Funciona de forma similar a las capas que se abren al mantener modificadores como `Ctrl` o `Meta (Win)`. Consulta [Capas](./layers)
- **Capa base** — la capa predeterminada (cero) que se aplica cuando no hay ninguna otra capa abierta
- **Disparador de capa** — la tecla o combinación de teclas que mantienes pulsada para abrir una capa en Tecloid. No tiene por qué ser `Ctrl` ni `Alt`: puede ser cualquier tecla, botón del ratón o botón de un macropad. Mientras lo mantienes pulsado, las demás teclas ejecutan las acciones de la capa; al soltarlo, todo vuelve a la normalidad
- **Abrir una capa** — lo que ocurre en cuanto mantienes pulsado un disparador de capa. Mientras la capa permanezca abierta, todas las teclas de tu teclado y otros dispositivos (excepto el propio disparador de capa) siguen las asignaciones de esa capa. Al soltar el disparador de capa, esta se cierra
- **Tecla transparente** (el comportamiento **No establecido** en el selector de acciones) — tecla sin asignación en la capa actual. La capa la ignora: si existe una regla para esa tecla en el mapa de teclas, la regla se ejecuta con normalidad; en caso contrario, la tecla funciona igual que en la capa base. Consulta [Cómo funcionan las capas](./advanced#layers)

## Teclas

- **Modificador** — tecla del sistema que cambia el significado de otras teclas mientras se mantiene pulsada: `Ctrl`, `Shift`, `Alt`, `Meta`. No la confundas con un disparador de capa, que puede ser cualquier tecla (ni siquiera necesariamente del teclado). Los nombres de los modificadores varían según el sistema operativo; consulta [Modificadores en los distintos sistemas operativos](./key-codes#modifiers-across-os)
- **Código de tecla** — el nombre de una tecla física, como `KeyA` o `ShiftLeft`. La mayoría de los nombres siguen el estándar W3C. Para encontrar un código de tecla o escribir un atajo, consulta [Códigos de tecla, modificadores y atajos](./key-codes)
