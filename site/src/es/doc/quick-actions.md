---
title: Menú de acciones rápidas
description: Cómo configurar y abrir el menú de acciones rápidas para ejecutar acciones, atajos de teclado y macros integradas.
---
# Menú de acciones rápidas

El menú de acciones rápidas te permite ejecutar cualquier acción disponible en el [selector de acciones](./actions), incluidas acciones del sistema e inserción de fragmentos de texto.

Configúralo en la página **Acciones rápidas** del mapa de teclas que tienes abierto para edición.

Las acciones rápidas se disparan mediante un menú emergente, que puedes [asignar para abrir](#open-popup) con cualquier combinación de teclas.

## Editar el menú de acciones rápidas

En la página **Acciones rápidas** de tu mapa de teclas abierto puedes crear páginas de celdas de acciones. Cada página tiene 15 celdas, y cada una está asociada a una tecla de letra del lado izquierdo de un teclado QWERTY.

Las pestañas de páginas están en la parte superior de la pantalla **Acciones rápidas**. Debajo hay dos columnas: a la izquierda está la cuadrícula de celdas de 5 columnas por 3 filas; a la derecha están los controles de la página y de la celda seleccionada.

### Gestión de páginas

- Para crear una página, haz clic en el botón [+] a la derecha de las pestañas de páginas. La nueva página comienza sin nombre
- Para renombrar una página, haz clic en su nombre en la columna derecha —o, si aún no tiene nombre, haz clic en el marcador «Sin título»
- Para eliminar una página, haz clic en el botón de eliminar a la derecha del campo del nombre de la página
- Para reordenar páginas, toma una de las pestañas de página con el mouse y arrástrala hacia la izquierda o la derecha
- Para previsualizar cómo se verá la página actual en el menú emergente de acciones rápidas, haz clic en el botón de vista previa a la derecha del nombre de la página seleccionada

### Gestión de celdas

- Para asignar una acción a una celda, selecciónala y abre el campo «Acción» en la columna derecha. Elige qué debe hacer la celda en el [selector de acciones](./actions)
- El campo «Etiqueta» se rellena automáticamente al asignar una acción. Conviene escribir aquí una descripción breve de lo que hace la acción. Si dejas este campo vacío, el menú emergente mostrará la acción asignada tal cual
- Para limpiar una celda, haz clic en el botón [Limpiar celda] a la derecha del nombre de la tecla seleccionada
- Reordena las celdas arrastrándolas con el mouse. También puedes arrastrar una celda hacia otra página: ambas celdas intercambiarán su lugar
- Haz clic derecho en una celda para abrir el menú contextual: **Copiar**, **Cortar**, **Pegar** y **Limpiar**. Las mismas acciones funcionan desde el teclado con `Ctrl+C`, `Ctrl+X`, `Ctrl+V` y `Delete` (consulta [navegación por teclado](./interface#keyboard-navigation)). Copiar, cortar y pegar funcionan tanto dentro de una misma página como entre páginas distintas, llevando consigo tanto la acción como su etiqueta. Pegar reemplaza el contenido de la celda de destino, y cortar también limpia la celda de origen

## Abrir el menú emergente de acciones rápidas {#open-popup}

Para mostrar el menú emergente de acciones rápidas, asigna una acción para abrirlo en una regla, una tecla de capa o una celda de acciones rápidas. Estas acciones se encuentran en la categoría «Tecloid»:

- «Mostrar página N del menú de Acciones rápidas» — abre la página número N
- «Mostrar menú de Acciones rápidas en la última página usada» — abre el menú emergente en la última página que abriste o a la que cambiaste

Sus identificadores son `app:showQuickMenuN` y `app:showQuickMenuRecent` (consulta la [Referencia de acciones](./action-reference)).

También puedes abrir el menú emergente de acciones rápidas desde el menú de la bandeja del sistema de Tecloid (el elemento «Acciones rápidas» abre la última página usada).

::: info ℹ️ Vinculado a la posición de la página
Una acción con número de página abre la página de acciones rápidas en esa posición, no una página específica. Si reordenas las páginas —por ejemplo, intercambiando la página 1 y la página 2—, invocar el menú emergente para la página 1 mostrará la página que ahora esté en primer lugar. Al eliminar una página, las páginas siguientes se desplazan hacia abajo para cubrir el hueco.
:::

## El menú emergente de acciones rápidas

El menú emergente aparece en el centro de la pantalla. Su encabezado muestra el nombre de la página actual, el índice de la página actual y un botón para cerrar.

El área principal contiene una cuadrícula de botones de 5×3 para elegir una acción de la página actual. Puedes seleccionar una pulsando cualquiera de las 15 teclas —**Q W E R T**, **A S D F G**, **Z X C V B**— o haciendo clic con el mouse. Estas letras se refieren a las teclas físicas con etiquetas QWERTY. Las posiciones de las teclas no dependen de la distribución de teclado activa, así que no necesitas cambiar de distribución antes de abrir el menú.

Cuando seleccionas una celda de acción, el menú emergente se cierra y a continuación se ejecuta la acción. Si la acción simula pulsaciones de teclas o inserta texto, se envían a la ventana que estaba activa antes de abrir el menú emergente. Puede haber una breve demora entre seleccionar la celda y que se pegue el texto.

### Atajos del menú emergente

- `Esc` — cierra el menú emergente
- `Tab`/`Shift+Tab`, `PageUp`/`PageDown` — recorre las páginas
- Teclas `1`, `2`, `3`, `4`, `5`, `6`, `7`, `8`, `9`, `0` — salta a las páginas 1 a 10

::: info ℹ️ Cómo abrir el menú emergente en el mapa de teclas LHC
En el mapa de teclas [LHC](./lhc), el menú emergente de acciones rápidas se abre en la página 1 con una pulsación corta de la tecla `App` — en el teclado, eso corresponde a la tecla Win izquierda (`MetaLeft`).
:::

### Pulsar de nuevo el atajo del menú emergente

Si el menú emergente ya está abierto y vuelves a pulsar la tecla que lo abrió —o una tecla asignada para abrir el menú en la última página usada—, cambia a la página siguiente, igual que al pulsar `Tab`. Una tecla asignada a otra página específica salta directamente a esa página.

## Ideas de uso

- El uso más evidente es una página para acciones del sistema como suspender, apagar la pantalla, alternar pantalla completa, tomar una captura de pantalla y demás. Puedes ver una página de ejemplo como esta en el [mapa de teclas LHC](https://github.com/bozonx/tecloid/blob/main/crates/tecloid-core/assets/lhc1.tecloid-keymap)
- Puedes armar una página de fragmentos de texto de uso frecuente para distintas situaciones, por ejemplo, al trabajar con agentes de IA. Revisa [esta página](./snippets) para ver ideas
- El menú de acciones rápidas también es excelente para guardar atajos de teclado de las aplicaciones que usas. Tiene más sentido colocar aquí los atajos que no pulsas tan a menudo: puedes ubicarlos visualmente en lugar de memorizarlos todos

- No tienes que organizar las páginas estrictamente por tipo (como «fragmentos» o «acciones del sistema»). También puedes agrupar acciones por flujo de trabajo: una página de acciones y fragmentos para el trabajo con clientes, para tu CRM o gestor de incidencias, para programar, para llamadas, etc.
- Si solo tienes unas pocas páginas, puedes llegar a la página 2 o incluso a la página 3 simplemente pulsando el atajo de la página 1 dos o tres veces. Cuando tengas más páginas, considera asignar teclas independientes a números de página específicos —o una tecla para la página 4, desde la cual las pulsaciones repetidas avanzan a las páginas 5 y 6
