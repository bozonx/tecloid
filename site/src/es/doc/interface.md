---
title: Interfaz de la aplicación
description: Resumen de la ventana principal de Tecloid, la barra superior, la barra del editor de mapas de teclas, la bandeja del sistema, el inicio automático y la navegación por teclado.
---
# Interfaz de la aplicación

La interfaz de Tecloid consta de tres partes:

- **Ventana principal** — gestiona tu biblioteca de mapas de teclas, edita el mapa de teclas abierto y configura los ajustes generales de la aplicación
- **Icono en la bandeja del sistema** — mantiene la aplicación ejecutándose en segundo plano, permite iniciar o detener rápidamente el mapeador y cerrar la aplicación por completo
- **Paneles emergentes** — menús compactos en pantalla de 5×3 para insertar [emoji y símbolos](./emoji) y ejecutar [acciones rápidas](./quick-actions)

![Ventana principal y editor de mapas de teclas de Tecloid](/media/feature-editor.webp)

![Menú emergente en pantalla de 5×3 de Tecloid](/media/feature-popups-poster.webp)

## Barra superior {#top-bar}

La barra superior siempre está visible en la ventana principal y te da acceso a las secciones principales y al estado del mapeador:

- **Pestaña Mapas de teclas** — abre la biblioteca con todos tus [mapas de teclas](./keymaps), donde puedes crearlos, importarlos, exportarlos, activarlos, renombrarlos, reordenarlos, duplicarlos, eliminarlos y abrirlos para editar
- **Pestaña Configuración** — abre la [configuración general de la aplicación](./settings) (idioma, tema, inicio automático, selección de dispositivos, entrada de texto y tiempos)
- **Desplegable Mapa de teclas activo** — muestra el nombre del mapa de teclas activo que está usando el mapeador en ese momento. Haz clic en él para abrir la lista desplegable y cambiar el mapa de teclas activo
- **Botón [Iniciar] / [Detener]** — enciende o apaga el mapeador. El botón se habilita en cuanto se selecciona al menos un dispositivo de entrada en **Configuración → Mapeador → Dispositivos**

## Barra del editor de mapas de teclas {#keymap-editor}

La barra del editor aparece debajo de la barra superior siempre que hay un mapa de teclas abierto para su edición.

Contiene:

- El nombre del mapa de teclas abierto y el botón [Guardar] (`Ctrl+S`) con un menú [⌄] (**Guardar como…** (`Ctrl+Shift+S`) y **Restablecer los cambios actuales**)
- Las pestañas de sección del mapa de teclas: [Reglas](./rules), [Capas](./layers), [Emoji](./emoji) y [Acciones rápidas](./quick-actions) (un punto `•` junto al nombre de una pestaña indica cambios sin guardar)
- El botón de cierre `×` a la derecha — cierra el editor de mapas de teclas

Para más detalles sobre el uso del editor, el guardado y otros aspectos, consulta [Mapas de teclas](./keymaps#editor).

## Notificaciones y errores {#notifications}

Las notificaciones emergentes breves en la esquina inferior derecha informan de las acciones completadas y de errores puntuales, mientras que los problemas persistentes (como una regla dañada o permisos de dispositivo faltantes) aparecen como una barra destacada en la parte superior de la página actual y en la tarjeta de estado de **Configuración → Mapeador**.

## Bandeja del sistema y funcionamiento en segundo plano {#tray}

Tecloid está diseñado para ejecutarse de forma continua en segundo plano. Así funciona la bandeja del sistema:

- **Cerrar la ventana minimiza la aplicación a la bandeja.** Hacer clic en el botón de cierre de la ventana principal simplemente la oculta en la bandeja del sistema: Tecloid y el mapeador siguen funcionando
- **Indicador de estado.** El icono de Tecloid en la bandeja muestra el estado actual de la interceptación: un icono brillante normal indica que el mapeador está en ejecución, y un icono atenuado en pausa indica que está detenido
- **Hacer clic en el icono de la bandeja** muestra u oculta la ventana principal

El menú contextual del icono de la bandeja tiene cuatro elementos:

- **Abrir Tecloid** — abre la ventana principal de la aplicación
- **Acciones rápidas** — abre el menú emergente de [acciones rápidas](./quick-actions) en la última página abierta
- **Mapeador activado/desactivado** — inicia o detiene rápidamente el mapeador sin abrir la ventana
- **Salir** — detiene el mapeador y cierra Tecloid por completo (si tienes cambios sin guardar en el editor, aparece un aviso para guardar antes de salir)

::: info ℹ️ Icono en la bandeja en GNOME
En GNOME, es posible que la bandeja del sistema no funcione de serie; consulta [Icono de Tecloid en la barra superior de GNOME](./installation#gnome-tray-icon) para ver cómo activarla.
:::

### Configuración del inicio automático {#autostart}

Al arrancar Tecloid, se activa automáticamente el mapa de teclas que estaba activo antes del cierre anterior. Para que Tecloid se inicie y arranque el mapeador automáticamente al iniciar sesión, activa estas opciones:

1. **Configuración → Principal → Iniciar al iniciar sesión** — inicia Tecloid automáticamente en segundo plano en la bandeja del sistema
2. **Configuración → Mapeador → Iniciar el mapeador al abrir la aplicación** — comienza la interceptación de teclas en cuanto se abre Tecloid

## Navegación por teclado {#keyboard-navigation}

Puedes manejar tanto la ventana principal de Tecloid como el editor de mapas de teclas por completo desde el teclado, sin necesidad de ratón.

### Navegación general, guardado y reordenación

| Atajo | Qué hace |
| --- | --- |
| `Ctrl+S` | Guarda el mapa de teclas abierto actualmente en el editor |
| `Ctrl+Shift+S` | Guarda el mapa de teclas abierto como uno nuevo (**Guardar como…**) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab`, `Ctrl+PageDown` / `Ctrl+PageUp` | Cambia a la pestaña siguiente o anterior del editor de mapas de teclas (**Reglas**, **Capas**, **Emoji**, **Acciones rápidas**) |
| `Tab` / `Shift+Tab` | Se desplaza entre secciones, paneles, grupos de controles y campos de entrada |
| Teclas de flecha (`←`, `→`, `↑`, `↓`) | Se desplaza dentro de pestañas, listas, el teclado visual de capas y las cuadrículas de celdas de los menús |
| `Home` / `End` | Salta al primer o al último elemento del grupo actual |
| `Enter` / `Space` | Pulsa un botón, cambia de pestaña, abre un aviso de información ( i ) o abre la edición de la tecla o celda seleccionada |
| `Esc` | Cierra un diálogo o menú emergente abierto, o cancela un arrastre o copia |
| `Alt+←` / `Alt+→` | Mueve hacia la izquierda o la derecha la pestaña de capa o de página de menú seleccionada |
| `Alt+↑` / `Alt+↓` | Mueve una tarjeta o fila hacia arriba o hacia abajo en una lista |

Ten en cuenta que la navegación por teclado solo funciona cuando un elemento tiene el foco.

### Edición de teclas de capa y celdas de menú

Estas acciones solo funcionan cuando el foco está en una tecla del teclado visual en la pestaña [Capas](./layers), o en una celda del editor de [Emoji](./emoji) o [Acciones rápidas](./quick-actions):

| Atajo | Qué hace |
| --- | --- |
| `Ctrl+C` | Copia la asignación de la tecla o celda |
| `Ctrl+X` | Corta (marca la tecla o celda para moverla) |
| `Ctrl+V` | Pega la asignación en la tecla o celda actual (reemplaza el valor anterior; funciona entre distintas capas o páginas de menú, y limpia la ranura original tras `Ctrl+X`) |
| `Delete` / `Backspace` | Borra la asignación de la tecla o celda |
