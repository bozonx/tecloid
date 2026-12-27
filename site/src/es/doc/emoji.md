---
title: Emojis, símbolos y frases cortas
description: Cómo configurar y abrir el menú para insertar emojis, símbolos y frases cortas.
---
# Emojis, símbolos y frases cortas

El menú de emojis no sirve solo para emojis: también puedes usarlo para insertar cualquier otro símbolo, incluidos kaomojis y fragmentos cortos de texto.

Configura el menú de emojis y símbolos en la página **Emoji** del mapa de teclas que tienes abierto para edición.

Los emojis y símbolos se insertan mediante un menú emergente, que puedes [asignar para abrir](#open-popup) con cualquier combinación de teclas.

![Menú emergente de emojis 5×3 de Tecloid](/media/feature-popups-poster.webp)

## Editar el menú de emojis y símbolos

En la página **Emoji** de tu mapa de teclas abierto puedes crear páginas de emojis u otros símbolos. Cada página tiene 15 celdas, y cada una está asociada a una tecla de letra del lado izquierdo de un teclado QWERTY.

Las pestañas de páginas están en la parte superior de la pantalla **Emoji**. Debajo hay dos columnas: a la izquierda está la cuadrícula de celdas de 5 columnas por 3 filas; a la derecha están los controles de la página y de la celda seleccionada, junto con una biblioteca de emojis, kaomojis, símbolos UTF y frases cortas de ejemplo.

### Gestión de páginas

- Para crear una página, haz clic en el botón [+] a la derecha de las pestañas de páginas. La nueva página comienza sin nombre
- Para renombrar una página, haz clic en su nombre en la columna derecha (o, si aún no tiene nombre, en el marcador «Sin título»)
- Para eliminar una página, haz clic en el botón de eliminar a la derecha del campo del nombre de la página
- Para reordenar páginas, toma una de las pestañas de página con el mouse y arrástrala hacia la izquierda o la derecha
- Para previsualizar cómo se verá la página actual en el menú emergente de emojis, haz clic en el botón de vista previa a la derecha del nombre de la página seleccionada

### Gestión de celdas

- Para asignar un valor a una celda, selecciónala primero y luego elige un elemento de la biblioteca de ejemplos —se colocará en el campo de valor de la celda— o escribe tu propio valor directamente en ese campo
- Para limpiar una celda, haz clic en el botón [Limpiar] a la derecha del campo de entrada del valor de la celda
- Reordena las celdas arrastrándolas con el mouse. También puedes arrastrar una celda hacia otra página: ambas celdas intercambiarán su lugar
- Haz clic derecho en una celda para abrir el menú contextual: **Copiar**, **Cortar**, **Pegar** y **Limpiar**. Las mismas acciones funcionan desde el teclado con `Ctrl+C`, `Ctrl+X`, `Ctrl+V` y `Delete` (consulta [navegación por teclado](./interface#keyboard-navigation)). Copiar, cortar y pegar funcionan tanto dentro de una misma página como entre páginas distintas. Pegar reemplaza el contenido de la celda de destino, y cortar también limpia la celda de origen

::: info ℹ️
Cada celda admite hasta 64 KiB de texto UTF-8. Un valor que contenga solo espacios no se guarda: una celda así se considera vacía.
:::

::: info ℹ️ No todos los emojis son multiplataforma
La biblioteca de celdas incluye en su mayoría emojis a color multiplataforma. Si pegas tus propios emojis, ten en cuenta que pueden no ser multiplataforma y quizá no se muestren en otros sistemas operativos.
:::

## Abrir el menú emergente de emojis {#open-popup}

Para mostrar el menú emergente de selección de emojis, asigna una acción para abrirlo en una regla, una tecla de capa o una celda de acciones rápidas. Estas acciones se encuentran en la categoría «Tecloid»:

- «Mostrar página N del menú de Emoji y símbolos»: abre la página número N
- «Mostrar menú de Emoji y símbolos en la última página usada»: abre el menú emergente en la última página que abriste o a la que cambiaste

Sus identificadores son `app:showEmojiMenuN` y `app:showEmojiMenuRecent` (consulta la [Referencia de acciones](./action-reference)).

::: info ℹ️ Vinculado a la posición de la página
Una acción con número de página abre la página de emojis en esa posición, no una página específica. Si reordenas las páginas —por ejemplo, intercambiando la página 1 y la página 2—, invocar el menú emergente para la página 1 mostrará la página que ahora esté en primer lugar. Al eliminar una página, las páginas siguientes se desplazan hacia abajo para cubrir el hueco.
:::

## El menú emergente de emojis

El menú emergente aparece en el centro de la pantalla. Su encabezado muestra el nombre de la página actual, el índice de la página actual y un botón para cerrar.

El área principal contiene una cuadrícula de botones de 5×3 para elegir un emoji de la página actual. Puedes seleccionar uno pulsando cualquiera de las 15 teclas —**Q W E R T**, **A S D F G**, **Z X C V B**— o haciendo clic con el mouse. Estas letras se refieren a las teclas físicas con etiquetas QWERTY. Las posiciones de las teclas no dependen de la distribución de teclado activa, así que no necesitas cambiar de distribución antes de abrir el menú.

En cuanto eliges una celda, su contenido se inserta en la ventana que estaba activa antes de abrir el menú emergente: un editor de texto, un navegador o cualquier otro programa.

La forma en que Tecloid escribe el texto elegido se configura en [Configuración → Mapeador → Entrada de texto](./settings#text-input); para más detalles, consulta [Entrada de texto](./advanced#text-input) en la página avanzada. Si un carácter no se inserta, consulta [Solución de problemas](./troubleshooting#text-input).

### Atajos del menú emergente

- `Esc`: cierra el menú emergente
- `Tab`/`Shift+Tab`, `PageUp`/`PageDown`: recorre las páginas
- Teclas `1`, `2`, `3`, `4`, `5`, `6`, `7`, `8`, `9`, `0`: salta a las páginas 1 a 10

::: info ℹ️ Cómo abrir el menú emergente en el mapa de teclas LHC
En el mapa de teclas [LHC](./lhc), el menú emergente de emojis se abre con `Edit+KeyA` (en el teclado corresponde a `CapsLock+KeyA`).
:::

### Pulsar de nuevo el atajo del menú emergente

Si el menú emergente ya está abierto y vuelves a pulsar la tecla que lo abrió —o una tecla asignada para abrir el menú en la última página usada—, cambia a la página siguiente, igual que al pulsar `Tab`. Una tecla asignada a otra página específica salta directamente a esa página.

## Ideas de uso

Más allá de emojis y kaomojis, el uso más evidente de este menú es insertar caracteres tipográficos y símbolos que normalmente no están en el teclado pero que se usan con frecuencia, por ejemplo `→`, `•`, `…`, `€`, `≤`, `≥`, `≠`, `½`, `¼`.

Si buscas ideas para completar tus páginas de emojis, echa un vistazo al [mapa de teclas LHC](./lhc#emoji-menu).

Ivan Key, autor de Tecloid y LHC, también recomienda probar el [método basado en emojis para trabajar con textos y listas de tareas](./markemo).
