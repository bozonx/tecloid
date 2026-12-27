---
title: Solución de problemas
description: Cómo diagnosticar y resolver problemas con el inicio del mapeador, mapas de teclas, capas, tiempos y entrada de texto en Tecloid.
---

# Solución de problemas

## Mapeador y dispositivos

### Las teclas siguen reasignadas después de cerrar la ventana {#remapped-after-close}

- **Cerrar la ventana principal no cierra Tecloid.** Hacer clic en el botón de cierre de la ventana (`×`) solo la oculta en la [bandeja del sistema](./interface#tray), mientras Tecloid y el mapeador siguen funcionando en segundo plano
- Para **restaurar temporalmente el comportamiento normal del teclado**, haz clic en [Detener] en la barra superior (o en **Mapeador activado / desactivado** en el menú de la bandeja)
- Para **salir completamente de la aplicación**, elige **Salir** en el menú del icono de la bandeja

### No aparece el icono en la bandeja del sistema en GNOME

- En GNOME, los iconos de la bandeja del sistema los muestra una extensión independiente llamada **AppIndicator and KStatusNotifierItem Support** — consulta [Icono de Tecloid en la barra superior de GNOME](./installation#gnome-tray-icon) para ver cómo instalarla y activarla
- Para abrir la ventana de una instancia que ya está en ejecución, vuelve a abrir Tecloid desde tu menú de aplicaciones o ejecuta `tecloid` [desde una terminal](./advanced#cli)

### El mapeador no se inicia automáticamente al iniciar sesión o al abrir la aplicación {#autostart}

Para que Tecloid y la interceptación de teclas se inicien por sí solos, comprueba dos opciones distintas (consulta [Configuración del inicio automático](./interface#autostart)):

- **Configuración → Principal → Iniciar al iniciar sesión** — inicia la aplicación en segundo plano en la bandeja del sistema
- **Configuración → Mapeador → Iniciar el mapeador al abrir la aplicación** — activa la interceptación de teclas en cuanto arranca Tecloid

### Un teclado o mouse no aparece en la lista de dispositivos o dice «Sin acceso» {#device-list}

En Windows no se seleccionan dispositivos individuales: usa las casillas **Interceptar todos los teclados** e **Interceptar botones de todos los mouse** en **Configuración → Mapeador → Dispositivos**.

En Linux, abre **Configuración → Mapeador → Dispositivos → Seleccionar dispositivos…**:

- Si el dispositivo no aparece en la lista principal, despliega **Otros dispositivos** al final de la pestaña **Todos los dispositivos** (abierta por defecto; si estás en **Teclados** o **Mouse**, cambia primero a **Todos los dispositivos**). Las pantallas táctiles, tabletas gráficas y mandos de juego no son interceptados por el mapeador
- **Sin acceso · Instalar reglas** — los permisos de udev no están configurados. Si instalaste desde el archivo comprimido, ejecuta `./install-linux.sh permissions`; si instalaste desde `.deb`, `.rpm` o `.pkg.tar.zst`, reinstala el paquete
- **Sin acceso · Revisar sesión** — la regla de udev está instalada, pero el acceso solo se concede a una sesión gráfica local activa (mediante `uaccess`), no a una conexión remota ni a la sesión de otro usuario
- **Sin acceso · Fuera de las reglas de Tecloid** — Linux no identificó este dispositivo como teclado, mouse ni touchpad (suele ser una interfaz auxiliar, un control remoto o un macropad no estándar), por lo que los permisos predeterminados de Tecloid no se le aplican. Si no lo necesitas, simplemente déjalo sin marcar; si lo necesitas, añade tu propia regla de udev para él (con `TAG+="uaccess"`)

### Hay un dispositivo seleccionado, pero el mapeador no inicia o se detiene constantemente {#mapper-start}

Abre **Configuración → Mapeador** y revisa la tarjeta de estado en la parte superior de la página, así como cualquier aviso que aparezca sobre ella:

- **El botón [Iniciar] está desactivado** («Selecciona un teclado abajo para iniciar el mapeador») — elige un dispositivo en **Dispositivos**. Si migraste tu archivo de configuración desde otro sistema operativo, vuelve a seleccionar tus dispositivos: las rutas de dispositivos de Linux no sirven en Windows y viceversa
- **Falta `/dev/uinput`** (Linux) — el módulo del kernel para crear un teclado virtual no está cargado. Ejecuta `sudo modprobe uinput` o `./install-linux.sh permissions` (que además habilita la carga automática del módulo al arrancar)
- **Sin acceso a `/dev/uinput` o al teclado** (Linux) — ejecuta `./install-linux.sh permissions` (en instalaciones desde el archivo comprimido) o reinstala el paquete `.deb` / `.rpm` / `.pkg.tar.zst`, y asegúrate de estar en una sesión local activa
- **El teclado seleccionado no está conectado** — el dispositivo está desconectado en este momento (por ejemplo, un teclado Bluetooth en reposo o desenchufado). Si el mapeador ya estaba iniciado, no necesitas detenerlo: permanece en estado **En ejecución** y detecta el dispositivo automáticamente en cuanto vuelve a conectarse
- **Error en el mapa de teclas activo** — si un archivo de mapa de teclas se editó a mano y contiene un código de tecla inválido, una acción incorrecta o una referencia a una capa inexistente, aparece un aviso de error en la parte superior de la ventana y el mapeador no arrancará hasta corregirlo
- **No se puede iniciar el mapeador. Consulta el registro de la aplicación** — revisa el [registro de la aplicación](#logs) (por ejemplo, si otro proceso del mapeador tiene tomado el dispositivo o el bloqueo de interceptación)

### No funcionan las teclas multimedia, la rueda de desplazamiento o modificador + rueda {#media-and-mouse}

- **Teclas multimedia y botones adicionales del teclado (Linux).** Un mismo dispositivo físico suele exponer varias interfaces (`Consumer Control`, `System Control`, `Mouse`, etc.). En **Configuración → Mapeador → Dispositivos → Seleccionar dispositivos…**, marca todo el grupo de tu dispositivo: marcar interfaces adicionales no causa problemas
- **Modificador al mantener pulsada + clic o rueda del mouse.** Si una tecla combina una pulsación corta y una pulsación larga (por ejemplo, `Ctrl` o una capa al mantenerla pulsada), combinaciones como `Ctrl`+rueda o `Ctrl`+clic responderán **sin pausa** solo si tu mouse o touchpad también está seleccionado en **Configuración → Mapeador → Dispositivos** (en Windows, con **Interceptar botones de todos los mouse** activado). De lo contrario, el mapeador no ve la entrada del mouse y activa la pulsación larga solo cuando expira el umbral (consulta [Por qué el mapeador necesita tu mouse y touchpad](./advanced#mouse-and-touchpad))
- **Capturar un botón no estándar en el editor (Linux).** Si la captura de teclas no responde a un botón adicional de un mouse o macropad, selecciona primero el dispositivo en la configuración del mapeador, **inicia el mapeador** e intenta capturar de nuevo. Si aparece un aviso sobre un código desconocido del sistema (`KEY_UNKNOWN`), asigna primero ese código de escaneo a una tecla mediante `udev hwdb`. Los botones de cambio de DPI o perfil que el dispositivo gestiona internamente sin enviar eventos al sistema operativo no se pueden interceptar

---

## Mapas de teclas y reglas

### Desaparecieron todos los mapas de teclas o se abrió la lista equivocada {#missing-keymaps}

Comprueba la ruta en **Configuración → Principal → Rutas → Carpeta de mapas de teclas**:

- Cambiar la carpeta de mapas de teclas no mueve automáticamente los archivos existentes: Tecloid lee de inmediato los mapas de teclas de la nueva carpeta elegida. Vuelve a la carpeta anterior (consulta [Dónde se guardan los mapas de teclas](./keymaps#folder) para ver las rutas predeterminadas) o copia manualmente tus archivos `.tecloid-keymap` a la nueva carpeta
- Si añadiste archivos de mapas de teclas manualmente, comprueba sus nombres y extensión: Tecloid solo carga archivos `.tecloid-keymap` con nombres válidos (sin caracteres de control y que no empiecen por un punto). Tecloid nunca sobrescribe un archivo JSON dañado, así que corrige su sintaxis antes de cargarlo

### Los cambios en un mapa de teclas no surten efecto {#changes-not-applied}

Revisa las causas más frecuentes:

1. **Estás editando un mapa de teclas mientras otro está activo (o ninguno está activo).** Abrir un mapa de teclas en el editor no lo activa. Si debajo de la barra de pestañas aparece un aviso que dice *«Estás editando "...", pero "..." está activo.»* (o *«...no hay ningún mapa de teclas activo.»*), haz clic en [Activar] en ese aviso o elige el mapa de teclas en la barra superior ([detalles](./keymaps#activate))
2. **El mapeador está detenido o estás pulsando una tecla en otro dispositivo.** Cuando el mapeador está en ejecución, el botón superior derecho dice [Detener]. En Linux, asegúrate de estar pulsando la tecla en el dispositivo físico seleccionado en **Configuración → Mapeador → Dispositivos**
3. **Se descartaron cambios sin guardar.** Mientras el mapa de teclas activo está abierto en el editor, las ediciones se aplican al instante incluso antes de guardar. Al cerrar el editor o salir de Tecloid, el programa te pregunta si quieres guardar los cambios pendientes, pero si eliges **Descartar** (o si el proceso se cierra de forma inesperada), el mapa de teclas vuelve a la versión guardada en disco: pulsa **Guardar** (`Ctrl+S`) siempre que aparezca un punto `•` en una pestaña del editor
4. **La regla está desactivada, incompleta o tapada por otra regla.** En la pestaña **Reglas**, comprueba que la tarjeta de la regla no esté atenuada (desactivada), que tenga asignada una acción o capa y que no muestre advertencias. Las reglas que comparten el mismo disparador se evalúan **de arriba abajo** hasta la primera coincidencia: coloca una regla condicionada por distribución de idioma **por encima** de una regla con la condición **Siempre** ([prioridad de reglas](./advanced#rule-priority))
5. **Orden incorrecto al pulsar un disparador combinado (o un acorde de dos teclas normales).** Al pulsar un disparador con modificadores, mantén pulsados los modificadores **antes** de pulsar la tecla principal. Los acordes de dos teclas normales (como `KeyJ+KeyK`) no son compatibles (consulta [Códigos de teclas, modificadores y atajos](./key-codes))
6. **La acción se escribió en el campo equivocado o con un código incorrecto.** El selector de acciones guarda el campo **Acción**, no el cuadro de búsqueda que aparece debajo. Al escribir códigos manualmente, usa `KeyA` y `Digit1` (no `A` ni `1`) y especifica el lado del modificador en las acciones (`ControlLeft`, no `Ctrl`)
7. **El archivo del mapa de teclas se modificó fuera de Tecloid.** Después de actualizar un archivo mediante un administrador de archivos o una herramienta de sincronización (como Syncthing), haz clic en [Actualizar] en la página **Mapas de teclas** — consulta [Cambios externos en archivos de mapas de teclas](./keymaps#external-changes)

### No funcionan `F-keys` ni `Edit+D` en Left Hand Control {#lhc-issues}

- **No se activa la capa de la fila inferior (`F-keys`).** Muchas laptops y teclados compactos tienen `Ctrl` o `Fn` en lugar de `ContextMenu` a la derecha de la barra espaciadora: actualiza el disparador de esa regla para adaptarlo a tu teclado
- **No funciona eliminar línea (`Edit+D`).** Asegúrate de que `Ctrl+Shift+K` esté asignado a eliminar línea en tu editor de código

Consulta [Recomendaciones de LHC](./lhc-recommendations#getting-started) para más detalles.

### Al reordenar mapas de teclas o páginas de menú se abre el elemento equivocado {#reordered-slots}

Las acciones **Activar mapa de teclas N**, **Mostrar la página N del menú de Emoji y símbolos** y **Mostrar la página N del menú de Acciones rápidas** hacen referencia a la **posición** del elemento en la lista, no a su nombre:

- Después de reordenar o eliminar tarjetas en la página **Mapas de teclas** (o pestañas de página en **Emoji** y **Acciones rápidas**), actualiza los números `N` en esas acciones de cambio
- Si no existe ningún elemento en la posición `N`, Tecloid muestra una notificación y no realiza ningún cambio

### Un menú emergente se abre, pero sus acciones o inserciones no se ejecutan {#popup-not-running}

Puedes abrir el menú emergente de acciones rápidas desde el menú de la bandeja del sistema (y cualquiera de los dos menús emergentes desde la línea de comandos) incluso con el mapeador detenido. Sin embargo, ejecutar la acción elegida o insertar un carácter pasa por el mapeador: haz clic en [Iniciar] en la barra superior de Tecloid.

### Una asignación funciona en una ventana, pero no en otra {#per-window}

- **Aplicaciones como administrador en Windows.** Cuando la ventana activa se ejecuta como administrador (o hay abierto un aviso de UAC o la pantalla de bloqueo) mientras Tecloid se ejecuta con privilegios normales, Windows impide que las teclas reasignadas y el texto lleguen a ella (protección UIPI — consulta [Limitaciones en Windows](./os-support#windows-limitations))
- **Extensión de Tecloid no activada en GNOME.** Sin la extensión `tecloid@bozonx.dev`, GNOME no informa sobre la ventana ni la distribución activa y algunas acciones del sistema no están disponibles. Tras la instalación, cierra sesión, vuelve a iniciarla y activa la extensión — consulta [Paso adicional para GNOME](./installation#gnome)
- **`sys:copy` en terminales de Linux y atajos del entorno de escritorio:**
  - La acción **Copiar** (`sys:copy`, incluida una pulsación simple de `Desktop` en LHC) envía el atajo de copia (`Ctrl+Shift+C`) en las terminales de Linux, por lo que **no interrumpe** un comando en ejecución (`SIGINT`). Para interrumpir un comando, envía un `Ctrl+C` explícito (en LHC, pulsa `App+C` — consulta [Recomendaciones de LHC](./lhc-recommendations#unused-ctrl-keys))
  - Las acciones de acoplamiento de ventanas y de historial del portapapeles (`sys:showClipboardHistory`) en GNOME y Cinnamon envían los atajos estándar del escritorio y dependen de su configuración de teclas — consulta [Limitaciones conocidas](./os-support#known-limitations)

---

## Capas, tiempos y macros

### Una capa no se activa en absoluto {#layer-not-activating}

Una capa en la pestaña **Capas** no hace nada por sí sola hasta que al menos una regla la active. En la pestaña **Reglas**, crea una regla activada con tu tecla disparadora y elige la capa en **Al mantener pulsada** ([detalles](./layers#how-to-activate-a-layer)). Si eliminaste la capa y volviste a crearla, selecciónala de nuevo en la regla.

### Se activa una capa en lugar de escribir una letra al teclear rápido {#accidental-layer}

- Si la capa se activa incluso en una pulsación aislada, aumenta el **Umbral de pulsación larga** (en **Configuración → Tiempos** o en las opciones avanzadas de esa regla). Si solo mantienes pulsado el disparador demasiado tiempo de forma ocasional sin pulsar otras teclas, activa **Pulsación tardía** en las opciones avanzadas de la regla
- Si la capa solo se activa cuando dos teclas se solapan al escribir rápido (se pulsa la siguiente tecla antes de soltar el disparador), cambia **Detección de pulsación larga** de **Al instante al pulsar** a **Al soltar**. Consulta [Umbral de pulsación larga y modos de detección](./advanced#hold-threshold) para una explicación completa

### Una capa no se activa justo después de escribir letras {#typing-streak}

Cuando una tecla de escritura (como `Space`) activa una capa en modo **Al soltar**, pulsarla en los 135 ms posteriores a una letra `A–Z` se interpreta como continuación de la escritura y dispara de inmediato la pulsación corta. Haz una breve pausa tras la última letra antes de mantener pulsado el disparador — consulta [Disparador de capa justo después de escribir letras](./advanced#after-typing).

### Una tecla en una capa hace algo inesperado {#unexpected-layer-key}

Revisa la tecla en la pestaña **Capas** (y en **Teclas adicionales** debajo del teclado visual):

- **Configurada como «No establecido» en lugar de «Bloquear».** Una tecla transparente (**No establecido**) deja pasar la pulsación a la capa base (a su regla o a la tecla física). Para que una tecla no haga nada en una capa, selecciona **Bloquear** ([detalles](./layers#assigning-actions-and-managing-layer-keys))
- **El selector «QWERTY / Códigos Tecloid»** solo cambia las etiquetas mostradas en pantalla: las teclas de capa siempre corresponden a posiciones físicas de tecla, sin importar la distribución de teclado activa
- **Se están combinando modificadores.** Cualquier modificador mantenido físicamente, la opción de regla [Mantener pulsada también la tecla con la capa](./rules#hold-key-on-layer) y una tecla pulsada previamente en la misma capa con [Mantener modificadores](./layers#hold-modifiers) activado se combinan todos con la acción de la tecla
- **Hay dos disparadores de capa mantenidos a la vez.** Las capas no se mezclan: solo está activa la capa activada más recientemente, y sus teclas en estado **No establecido** recurren a la capa base, no a la capa anterior que sigues sosteniendo — consulta [Cómo funcionan las capas](./advanced#layers)

### Una pulsación simple se dispara con un retraso notable {#tap-delay}

Dos opciones de regla pueden retrasar una pulsación corta:

1. **Hay asignada una «Acción de doble pulsación».** Una pulsación simple espera la **Ventana de doble pulsación** (200 ms por defecto) a menos que se pulse otra tecla antes. Déjala en **No establecido** si no necesitas doble pulsación, o acorta el intervalo en las opciones avanzadas de la regla ([detalles](./advanced#double-tap))
2. **La pulsación corta y la pulsación larga comparten la misma tecla.** Cuando una tecla tiene tanto una pulsación corta como una acción o capa al mantenerla pulsada, el mapeador no puede saber en el instante de presionarla si la soltarás de inmediato o seguirás manteniéndola. Por eso la pulsación corta se dispara **cuando sueltas la tecla** en lugar de al presionarla: el retraso corresponde únicamente al tiempo que mantienes presionada la tecla, no al umbral de pulsación larga (esto aplica en todos los modos de reconocimiento de pulsación larga; [detalles](./advanced#hold-threshold))

### Una macro integrada omite pasos o se ejecuta sin su modificador {#macro-timing}

Algunas aplicaciones no logran procesar una ráfaga muy rápida de pulsaciones. En **Configuración → Tiempos**, aumenta ligeramente la **Pausa entre pasos** (si se pierden pasos individuales) o el **Retraso de modificador** (si una combinación como `Shift+Home` llega sin su modificador).

---

## Entrada de texto y emoji

### El texto o los emoji no se escriben en absoluto {#text-input}

Para ver cómo funciona cada mecanismo de envío de texto, consulta [Entrada de texto](./advanced#text-input). Si una acción `text:` o una celda del menú de emoji no inserta caracteres, revisa las causas más comunes:

- **Permiso del portal del escritorio denegado (Linux, Wayland).** La primera vez que usas métodos basados en el portal, tu escritorio solicita acceso al teclado y/o al portapapeles (`xdg-desktop-portal` y el backend del portal de tu escritorio deben estar instalados — consulta [Instalación en Linux](./installation#archive)). Si cerraste o rechazaste el cuadro de diálogo, abre **Configuración → Mapeador → Entrada de texto**, haz clic en [Restablecer permisos guardados], vuelve a disparar la entrada de texto y aprueba la solicitud
- **Limitación del método de entrada seleccionado en Linux** (**Configuración → Mapeador → Entrada de texto**):
  - **EIS (ei_text.utf8)** (KDE Wayland) y **GNOME CommitText** (GNOME Wayland con la extensión de Tecloid activada) no funcionan en ventanas sin un contexto estándar de entrada de texto de Wayland (incluidas las aplicaciones XWayland en GNOME): cambia a **libei + portapapeles** o **Pegar desde el portapapeles**
  - **XTest (xdotool)** (sesiones X11 como Cinnamon) requiere tener instalado `xdotool` (consulta [Paso adicional para X11](./installation#x11)). En cadenas con caracteres no ASCII, `xdotool` hace una pausa de 100 ms entre caracteres, por lo que los textos largos se escriben despacio; las teclas pulsadas en el teclado durante una inserción lenta se descartan con una notificación
- **La ventana activa cambió al elegir en un menú emergente.** Un menú emergente registra la ventana que tenía el foco antes de abrirse y espera a que el foco vuelva a ella (hasta 0,5 s en Linux). Coloca el cursor de texto en el campo de destino de antemano y no hagas clic en otra ventana
- **El portapapeles contiene una contraseña o datos demasiado grandes (al pegar desde el portapapeles en Linux y Windows).** Para proteger tu portapapeles, Tecloid guarda una copia temporal y restaura su contenido anterior. Si contiene un secreto de un gestor de contraseñas (marcado como confidencial), datos demasiado grandes (como una imagen pesada) o la aplicación de origen no responde a tiempo, Tecloid cancela el pegado con una notificación: copia algún texto plano breve e inténtalo de nuevo
- **Ventana ejecutándose como administrador (Windows).** Un proceso de Tecloid sin privilegios elevados no puede enviar texto a programas ejecutados como administrador

### Pegar funciona en mi editor, pero no en mi terminal {#terminal-paste}

Esto aplica a la acción **Pegar** (`sys:paste`) y siempre que el texto se pega a través del portapapeles (**libei + portapapeles** y **Pegar desde el portapapeles** en Linux, así como menús emergentes, texto multilínea y cadenas `text:` de 32 o más caracteres en Windows — consulta [Entrada de texto](./advanced#text-input)). Los métodos directos (**EIS**, **GNOME CommitText**, **XTest (xdotool)** y `text:` corto de una sola línea en Windows) no usan el atajo para pegar.

En el modo **Atajo para pegar → Automático** (**Configuración → Mapeador → Entrada de texto**), Tecloid detecta terminales (Konsole, GNOME Terminal, kitty, Alacritty, etc.) por la clase de ventana y les envía `Ctrl+Shift+V`, mientras que al resto envía `Ctrl+V` (si la aplicación de destino no lee el portapapeles, una notificación avisa de que no se detectó ninguna transferencia desde el portapapeles):

1. **Una terminal integrada en un IDE o editor** (VS Code, IDE de JetBrains, etc.) pertenece a la ventana del editor, por lo que recibe `Ctrl+V`. Configura el pegado con `Ctrl+V` / `Ctrl+Shift+V` en el propio editor o elige un atajo para pegar adecuado
2. **Un atajo no estándar en tu terminal.** Activa **Usar un atajo de pegado distinto en terminales** en **Configuración → Mapeador → Entrada de texto** y elige la combinación necesaria en **Atajo para pegar en terminales** (`Ctrl+Shift+V`, `Shift+Insert`, etc.)

---

## Cómo ver detalles de errores (registros) {#logs}

Si una notificación o tarjeta de estado indica *«Consulta el registro de la aplicación»* / *«Los detalles están en el registro de la aplicación»*, ejecuta Tecloid desde una terminal:

1. Cierra completamente la instancia de Tecloid en ejecución mediante **Salir** en el menú del icono de la bandeja del sistema
2. Inicia Tecloid desde una terminal con el registro de depuración activado y reproduce el problema:
   - **Linux:**
     ```sh
     RUST_LOG=debug tecloid
     ```
   - **Windows (PowerShell, desde la carpeta que contiene `tecloid.exe`):**
     ```powershell
     $env:RUST_LOG = "debug"; .\tecloid.exe
     ```
3. Si no logras resolver el problema, adjunta la salida de la terminal junto con tu versión de sistema operativo y entorno de escritorio en un [issue de GitHub](https://github.com/bozonx/tecloid/issues)
