---
title: Mapas de teclas
description: Cómo crear, editar, activar y transferir un mapa de teclas de Tecloid.
---
# Mapas de teclas

## Qué es un mapa de teclas {#overview}

Cada mapa de teclas se guarda en su propio archivo JSON, `<nombre del mapa>.tecloid-keymap`. Contiene tus [reglas](./rules), [capas](./layers), [páginas de emoji](./emoji) y [páginas de acciones rápidas](./quick-actions): todo lo que configuras al editar un mapa de teclas en la aplicación.

::: info ℹ️
La [configuración de la aplicación](./settings) —como los dispositivos de entrada seleccionados, los tiempos de pulsación, el idioma y el tema— se guarda por separado y no se incluye en los archivos de mapa de teclas.
:::

## Dónde se guardan los mapas de teclas {#folder}

De forma predeterminada, los archivos de mapa de teclas se encuentran en la carpeta `keymaps`:

- **Linux** — `~/.local/share/dev.bozonx.tecloid/keymaps/` (si `XDG_DATA_HOME` está definida, se usa `$XDG_DATA_HOME/dev.bozonx.tecloid/keymaps/`)
- **Windows** — `%APPDATA%\dev.bozonx.tecloid\keymaps\`

Puedes ver la ruta actual o elegir otra carpeta en **Configuración → General → Rutas → Carpeta de mapas de teclas** (consulta [Rutas en Configuración](./settings#paths)).

## Interfaz de la página Mapas de teclas

### Barra de nuevo mapa de teclas {#create}

En la parte superior de la página se encuentra la barra para agregar un nuevo mapa de teclas:

- **En blanco** — crea un mapa de teclas vacío desde cero
- **Left Hand Control** — crea el mapa de teclas predefinido [Left Hand Control de Ivan Key](./lhc) (LHC)
- **Importar** — abre un menú con **Desde archivo…** (importa un archivo `.tecloid-keymap`) y **Pegar JSON…** (si alguien compartió un mapa de teclas como texto)

Al crear un mapa de teclas, ingresas un nombre y una descripción opcional, y el nuevo mapa de teclas se abre de inmediato en el editor en la pestaña [Reglas](./rules). Si tu biblioteca estaba vacía, el mapa de teclas recién creado pasa a estar activo al instante.

### Tarjetas de mapas de teclas en la biblioteca {#library-card}

Debajo aparece una lista numerada de los mapas de teclas cargados desde la carpeta `keymaps`. Cada tarjeta muestra:

- **Número de posición y tirador de arrastre** — arrastra las tarjetas para ordenarlas según cómo quieras alternar entre ellas mediante las [acciones de cambio por número](#switch-by-key)
- **Nombre** — haz clic en el nombre para renombrar el mapa de teclas
- **Descripción** — tu nota personal, editable directamente en la tarjeta. Haz clic sobre ella para editarla
- **Resumen de contenido** — cantidad de reglas, capas, páginas de emoji y páginas de acciones rápidas
- **Botón [Activar]** / insignia **Activo** — activa el mapa de teclas para que el mapeador lo utilice
- **Editar** (o doble clic en la tarjeta) — abre el mapa de teclas en el editor y muestra la insignia **Abierto para edición** en la tarjeta
- **Menú `…`** — contiene **Duplicar…**, **Exportar…** (guarda una copia del mapa de teclas en un archivo `.tecloid-keymap` en la ubicación elegida) y **Eliminar…** (elimina el archivo del mapa de teclas del disco tras confirmar)

### Barra del editor de mapas de teclas {#editor}

Mientras un mapa de teclas está abierto para edición, la barra de herramientas del editor aparece debajo de la barra superior y muestra:

- Su nombre
- El botón de guardar con un menú desplegable que contiene **Guardar como…** y **Restablecer cambios actuales**
- Las pestañas **Reglas**, **Capas**, **Emoji** y **Acciones rápidas** (un punto en una pestaña indica cambios sin guardar en esa sección)
- El botón de cerrar (`×`) a la derecha para cerrar el editor de mapas de teclas

## Aspectos a tener en cuenta al trabajar con mapas de teclas

### Conceptos básicos del editor

- Solo se puede abrir un mapa de teclas para edición a la vez
- Abrir un mapa de teclas en el editor no lo activa

### Activar un mapa de teclas e iniciar el mapeador {#activate}

El mapeador solo utiliza un mapa de teclas a la vez; para que surta efecto, debes activarlo.

- **No confundas el mapa de teclas en edición con el mapa activo.** Un error común es tener un mapa de teclas activo mientras editas otro y preguntarte por qué tus cambios no funcionan. Haz clic en [Activar] en la tarjeta del mapa de teclas que desees (aparecerá la insignia **Activo**), o elígelo desde el menú del mapa de teclas activo en la barra superior
- **Recuerda iniciar el mapeador.** Incluso con el mapa de teclas correcto activado, no ocurrirá nada si el mapeador está detenido: haz clic en [Iniciar] en la barra superior
- **No hace falta reiniciar el mapeador** al cambiar de mapa de teclas activo ni al editarlo: todo se actualiza en vivo, y los cambios en el mapa de teclas activo se aplican de inmediato incluso antes de guardar. También puedes iniciar el mapeador sin un mapa de teclas activo (siempre que haya al menos un dispositivo de entrada seleccionado): en cuanto crees o actives un mapa de teclas, empezará a funcionar al instante

Si algo no funciona, revisa las causas frecuentes en [Los cambios del mapa de teclas no surten efecto](./troubleshooting#changes-not-applied).

### Guardar, experimentar y duplicar {#save}

- **Recuerda guardar tu trabajo** usando el botón de guardar o `Ctrl+S`. A diferencia de la configuración de la aplicación, que se guarda automáticamente, los mapas de teclas usan guardado manual a propósito para que puedas deshacer experimentos. No perderás tu trabajo por accidente: si cambias a otro mapa de teclas o cierras la aplicación con cambios sin guardar, un cuadro de diálogo te pregunta si deseas guardarlos o descartarlos
- **Controla el guardado mientras experimentas.** El lado derecho del botón de guardar [⌄] abre un menú desplegable:
  - **Guardar como…** (`Ctrl+Shift+S`) — guarda la versión actual con tus cambios como un nuevo mapa de teclas y cambia el editor a este
  - **Restablecer cambios actuales** — revierte todos los cambios sin guardar a la última versión guardada
- **Duplica los mapas de teclas desde la interfaz, no copiando archivos.** Si quieres crear un nuevo mapa de teclas a partir de uno existente, no copies manualmente el archivo JSON en tu gestor de archivos: elige **Duplicar…** en el menú `…` de la tarjeta y dale un nombre al nuevo mapa de teclas

## Cambiar de mapa de teclas desde el teclado {#switch-by-key}

Puedes mantener varios mapas de teclas y alternar entre ellos cuando lo necesites pulsando una tecla o un atajo. Para configurarlo:

- En tu primer mapa de teclas, crea una [regla](./rules), asigna una tecla en una [capa](./layers) o agrega una celda en el [menú de acciones rápidas](./quick-actions) para cambiar al otro mapa de teclas
- En el selector de acciones, abre la categoría **Tecloid** y elige **Activar mapa de teclas 2**
- En el segundo mapa de teclas, asigna **Activar mapa de teclas 1** para volver al primero

::: warning ⚠️
Si reordenas los mapas de teclas en la página **Mapas de teclas**, recuerda actualizar la acción para que siga apuntando al número de mapa de teclas correcto.
:::

::: tip 💡
No tienes por qué limitarte a dos mapas de teclas. Junto a tu mapa de teclas principal, resulta práctico tener mapas dedicados para edición de video, modelado 3D, DAW y demás. Consulta [Mapas de teclas para aplicaciones de trabajo](./custom-keymap#app-keymaps) para ver ideas sobre cómo organizarlos.
:::

## Transferencia de mapas de teclas y copias de seguridad {#transfer}

Para llevar un mapa de teclas a otra computadora o compartirlo con amigos:

- **En la computadora de origen** — guarda el mapa de teclas en el editor si tiene cambios sin guardar y luego elige **Exportar…** en el menú `…` de su tarjeta (o copia el archivo `.tecloid-keymap` directamente desde la [carpeta de mapas de teclas](#folder))
- **En la computadora de destino** — haz clic en **Importar** en la página **Mapas de teclas** y elige **Desde archivo…** (o **Pegar JSON…** si el mapa de teclas se compartió como texto). También puedes colocar el archivo manualmente en la [carpeta de mapas de teclas](#folder) y hacer clic en [Actualizar]

Si el mapa de teclas usa acciones **Activar mapa de teclas N**, comprueba el orden de los mapas en la nueva biblioteca.

Al transferir un mapa de teclas a otro sistema operativo, verifica qué acciones asignadas son compatibles en el sistema de destino. Las acciones **KDE** solo están disponibles en KDE Plasma, y las acciones **XDG** solo en Linux.

Si planeas reinstalar tu sistema operativo, recuerda respaldar tus mapas de teclas en un lugar seguro de antemano, mediante **Exportar…** o copiando la carpeta `keymaps`.

::: tip 💡
Para mantener tus mapas de teclas respaldados o sincronizados fácilmente entre varias computadoras, cambia la ruta de la carpeta de mapas de teclas en Configuración a una carpeta gestionada por una herramienta de sincronización de archivos como Syncthing o similar.
:::

### Cambios externos en los archivos de mapa de teclas {#external-changes}

Tecloid no supervisa automáticamente la carpeta `keymaps`, pero no necesitas reiniciar la aplicación ni el mapeador después de copiar o sincronizar archivos:

- Haz clic en [Actualizar] (el ícono de flechas) en la barra superior de la página **Mapas de teclas**. Tecloid recarga la lista de mapas de teclas desde el disco, actualiza el mapa de teclas activo en el mapeador y recarga el mapa abierto en el editor (si no tiene cambios sin guardar)
- Si tienes cambios sin guardar en el editor y el archivo de ese mapa de teclas cambió en el disco, tus ediciones no se sobrescribirán. Al guardar, el diálogo **El mapa de teclas cambió en el disco** te permite elegir **Cargar desde disco**, **Guardar como nuevo…** o **Sobrescribir**
