---
title: Configuración
description: Qué puedes configurar en Tecloid — idioma y tema, inicio automático, dispositivos, entrada de texto, tiempos de teclas y accesibilidad.
---
# Configuración

Abre Configuración con el botón [Configuración] en la [barra superior de la aplicación](./interface#top-bar) (o mediante **Configuración** en el menú de la bandeja del sistema). Los cambios en los campos de configuración se guardan automáticamente.

## Pestaña Principal

- **Idioma** — el idioma de la interfaz. **Automático** usa el idioma de tu sistema
- **Tema** — **Sistema**, **Claro** u **Oscuro**. **Sistema** sigue la configuración de tu sistema operativo. Esta sección también incluye las opciones de accesibilidad **Alto contraste** y **Reducir movimiento**, que por defecto siguen la configuración del sistema
- **Iniciar al iniciar sesión** — cuando está activada, Tecloid se inicia automáticamente al iniciar sesión

### Rutas {#paths}

Las carpetas donde Tecloid guarda su configuración y sus mapas de teclas. Cada ruta tiene botones para copiarla o abrir la carpeta en tu administrador de archivos.

- **Directorio de configuración** — guarda el archivo de configuración de la aplicación
- **Carpeta de mapas de teclas** — guarda tus mapas de teclas

Puedes cambiar la carpeta de mapas de teclas haciendo clic en [Elegir carpeta…] y seleccionando una nueva ubicación. Tecloid no mueve allí tus mapas de teclas existentes, así que tendrás que copiarlos o moverlos tú mismo. Después de elegir una nueva carpeta, Tecloid carga de inmediato los mapas de teclas que contiene, cierra cualquier mapa de teclas que esté abierto para edición y activa el primer mapa de teclas que encuentre en la nueva carpeta (si hay alguno).

## Pestaña Mapeador

El mapeador es el núcleo de Tecloid: intercepta y simula pulsaciones de teclas.

La parte superior de la página del Mapeador muestra su estado actual: cuando está en ejecución, muestra el tiempo de actividad desde el último inicio; cuando está detenido, muestra el motivo de cualquier error. Usa el botón de la barra superior de la ventana de la aplicación para iniciar y detener el mapeador.

La casilla **Iniciar el mapeador al abrir la aplicación** inicia el mapeador automáticamente en cuanto se abre Tecloid.

### Dispositivos

La selección de dispositivos funciona de forma distinta según tu sistema operativo:

#### Cómo elegir dispositivos en Linux {#linux-devices}

En **Configuración → Mapeador → Dispositivos**, haz clic en [Seleccionar dispositivos…] y marca los teclados, macropads, mouse o touchpads cuyos botones quieras reasignar.

Un mismo dispositivo físico puede aparecer como varias entradas. Por ejemplo, la interfaz **Consumer Control** de un teclado envía teclas multimedia, y puede aparecer una interfaz etiquetada como **Mouse** incluso en un teclado sin puntero. Marca las entradas que envíen los eventos que necesitas, o simplemente selecciona todas las entradas que lleven el nombre de tu dispositivo; seleccionar entradas adicionales no causa ningún problema.

Aunque no planees reasignar botones del mouse, sigue siendo buena idea seleccionar tu mouse —y también tu touchpad, si lo usas con regularidad—. Esto ayuda al mapeador a funcionar mejor en situaciones en las que necesita tener en cuenta clics o eventos de la rueda de desplazamiento, no solo la reasignación de teclas.

#### En Windows

Windows no permite elegir dispositivos individuales porque el sistema operativo no distingue teclados ni mouse específicos a nivel de interceptación de entrada. En su lugar, hay dos casillas: **Interceptar todos los teclados** e **Interceptar botones de todos los mouse**.

::: info ℹ️
El mapeador de Tecloid no está pensado para dispositivos gaming, y no se garantiza una latencia mínima en juegos.
:::

### Entrada de texto (solo Linux) {#text-input}

Estas opciones controlan cómo Tecloid envía texto a las aplicaciones para las [acciones de texto (`text:`)](./actions#text) y las celdas elegidas en el [menú de emoji](./emoji), así como para la acción del sistema **Pegar** ([`sys:paste`](./action-reference#system-actions)) (que usa **Atajo para pegar**).

- **Método de escritura** — el mecanismo utilizado para enviar texto a la ventana activa. En la lista solo aparecen los métodos disponibles en tu entorno actual; por lo general, conviene dejar el valor predeterminado. Para más detalles, consulta [Métodos de entrada de texto](./advanced#text-input-methods)
- **Restablecer permisos guardados** — aparece en los métodos que pasan por el portal del sistema de Wayland. La primera vez que Tecloid escribe texto, el sistema solicita permiso y Tecloid recuerda tu respuesta. Si rechazaste el aviso por accidente o la entrada de texto dejó de funcionar, restablece los permisos y el sistema volverá a preguntar la próxima vez
- **Atajo para pegar** — la combinación de teclas que Tecloid envía para pegar desde el portapapeles (usada por los métodos de escritura basados en el portapapeles y por `sys:paste`). En modo **Automático**, las ventanas normales reciben `Ctrl+V` y las terminales reciben `Ctrl+Shift+V`. Para más detalles, consulta [Atajo para pegar](./advanced#paste-shortcut)
- **Usar un atajo de pegado distinto en terminales** — te permite establecer manualmente un atajo para pegar diferente en terminales respecto al resto de las ventanas
- **Ruta de xdotool** — aparece cuando está seleccionado **XTest (xdotool)**. Déjalo vacío si `xdotool` está instalado en una ubicación estándar

## Tiempos {#timing}

Esta pestaña configura los intervalos globales del mapeador y los valores predeterminados. Cualquier campo modificado puede devolverse a su valor predeterminado mediante el botón de restablecimiento.

### Configuración general

Se aplica a todo el mapa de teclas activo y no se puede sobrescribir en reglas individuales:

| Ajuste | Valor predeterminado | Qué hace |
| --- | --- | --- |
| [Límite de tiempo de macro](./advanced#builtin-macros) | 10 s | Duración máxima que puede ejecutarse una macro integrada antes de detenerse de forma forzada |

### Valores predeterminados

Establecen los valores predeterminados globales para las reglas y las macros integradas. Para una regla específica, puedes sobrescribir los tiempos de pulsación y de mantener pulsada en sus [opciones avanzadas](./rules#advanced):

| Ajuste | Valor predeterminado | Qué hace |
| --- | --- | --- |
| [Ventana de doble pulsación](./advanced#double-tap) | 200 ms | Cuánto tiempo esperar una segunda pulsación después de soltar la primera (para reglas con una acción de doble pulsación asignada) |
| [Detección de pulsación larga al presionar otra tecla](./advanced#hold-threshold) | Al soltar | Cuándo tratar un disparador de una sola tecla como pulsación larga si se presiona otra tecla antes de que expire el umbral: **Al soltar** esa otra tecla (protege contra activaciones accidentales al escribir rápido) o **Al instante al pulsar** (respuesta más rápida para teclas dedicadas de capa y modificadores) |
| [Umbral de pulsación larga](./advanced#hold-threshold) | 200 ms | Cuánto tiempo debe mantenerse pulsado un disparador sin presionar otras teclas antes de activar una acción de mantener pulsada o una capa en lugar de una pulsación corta |
| [Pausa entre pasos](./advanced#builtin-macros) | 20 ms | Intervalo entre pasos consecutivos de una macro integrada |
| [Retraso de modificador](./advanced#builtin-macros) | 5 ms | Pausa entre presionar un modificador (`Ctrl`, `Shift`, etc.) y la tecla principal en un paso de macro |

Si notas retraso en las teclas o una capa se activa por accidente al escribir rápido, consulta [Solución de problemas](./troubleshooting#accidental-layer).
