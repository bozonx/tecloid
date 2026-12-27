---
title: Compatibilidad con sistemas operativos y limitaciones
description: Compatibilidad de Tecloid con distribuciones Linux, entornos de escritorio Wayland y X11, y limitaciones conocidas en Linux y Windows.
---
# Compatibilidad con sistemas operativos y limitaciones

Tecloid es compatible con **Linux** (Wayland y X11) y **Windows**. macOS aún no es compatible.

## Compatibilidad con distribuciones y entornos de escritorio de Linux

En Linux, lo que más importa no es la distribución en sí, sino el entorno de escritorio y el servidor gráfico (Wayland o X11).

Como las distribuciones de Linux incluyen muchos entornos de escritorio y particularidades distintas, resulta difícil probar cada combinación posible. Incluso si la tuya no figura como probada, es posible que Tecloid funcione bien: la reasignación básica de teclas (mediante `evdev` y `uinput`) suele funcionar en cualquier distribución Linux. Sin embargo, la escritura de caracteres UTF, emojis o texto (la parte más delicada), la detección de la ventana activa y algunas funciones menores pueden funcionar de forma limitada o no funcionar.

### Leyenda

- ✅ **Probado.** Todas las funciones se han verificado con pruebas automatizadas y manuales
- 🟢 **Debería funcionar.** No se ha probado directamente, pero usa un entorno de escritorio probado y una pila de sistema similar, por lo que se espera compatibilidad completa
- ❌ **No compatible.** Sin soporte oficial: o bien los desarrolladores no han probado esta distribución o entorno de escritorio, o existen incompatibilidades conocidas (consulta las notas de la tabla)

### Distribuciones

La siguiente tabla muestra distribuciones populares de Linux y los entornos de escritorio que incluyen por defecto. Si usas un entorno de escritorio distinto en alguna de estas distribuciones, consulta la tabla de entornos de escritorio [más abajo](#desktop-environments).

| Distribución | Escritorio | Compatibilidad | Notas |
| --- | --- | --- | --- |
| Arch Linux | GNOME | 🟢 | |
| Arch Linux | KDE Plasma 6 | 🟢 | |
| Bazzite | KDE Plasma 6 | 🟢 | Se recomienda la instalación desde el archivo comprimido |
| Bazzite | GNOME | 🟢 | Se recomienda la instalación desde el archivo comprimido |
| CachyOS | KDE Plasma 6 | 🟢 | |
| CachyOS | GNOME | 🟢 | |
| Debian | GNOME | 🟢 | Requiere GNOME Shell 46+ (Debian 13 y posteriores) |
| Debian | KDE Plasma 6 | ✅ | Debian 13 y posteriores |
| Elementary OS | Pantheon | ❌ | |
| EndeavourOS | Cinnamon (X11) | 🟢 | Solo sesión X11 |
| EndeavourOS | GNOME | 🟢 | |
| EndeavourOS | KDE Plasma 6 | 🟢 | |
| Fedora | GNOME | 🟢 | |
| Fedora | Cinnamon (X11) | 🟢 | Fedora Cinnamon Spin, solo sesión X11 |
| Fedora | KDE Plasma 6 | ✅ | |
| Fedora Kinoite | KDE Plasma 6 | 🟢 | Se recomienda la instalación desde el archivo comprimido |
| Fedora Silverblue | GNOME | 🟢 | Se recomienda la instalación desde el archivo comprimido |
| KDE neon | KDE Plasma 6 | 🟢 | |
| Kubuntu | KDE Plasma 6 | 🟢 | 25.04 y posteriores |
| Linux Mint | Cinnamon (X11) | ✅ | |
| Linux Mint | MATE (X11) | ❌ | |
| Linux Mint | XFCE (X11) | ❌ | |
| Manjaro | GNOME | 🟢 | |
| Manjaro | KDE Plasma 6 | ✅ | |
| Manjaro | XFCE (X11) | ❌ | |
| MX Linux | XFCE (X11) | ❌ | Usa SysVinit por defecto (sin systemd) |
| MX Linux | Fluxbox (X11) | ❌ | |
| MX Linux | KDE Plasma 6 | ❌ | Usa SysVinit por defecto (sin systemd) |
| NixOS | Cualquiera | ❌ | Rutas no FHS y udev declarativo; no hay paquete Nix y el instalador del archivo comprimido no funciona |
| openSUSE Leap 16 | GNOME | 🟢 | |
| openSUSE Leap 16 | KDE Plasma 6 | 🟢 | |
| openSUSE Tumbleweed | GNOME | 🟢 | |
| openSUSE Tumbleweed | KDE Plasma 6 | 🟢 | |
| Pop!\_OS | COSMIC | ❌ | |
| SteamOS (Steam Deck) | KDE Plasma 6 | 🟢 | Solo sesión Wayland; el modo escritorio usa X11 por defecto |
| TUXEDO OS | KDE Plasma 6 | 🟢 | |
| Ubuntu | GNOME | ✅ | Requiere GNOME Shell 46+ (Ubuntu 24.04 y posteriores) |
| Zorin OS | GNOME | ❌ | GNOME muy modificado/desactualizado; Zorin OS Lite usa XFCE |

### Entornos de escritorio {#desktop-environments}

Las configuraciones mejor probadas son **KDE Plasma 6** en Wayland (a partir de KWin 6.8.0, que añade entrada directa de UTF‑8 mediante EIS), **GNOME** en Wayland (versión 46+, donde la entrada de texto usa `CommitText`) y **Cinnamon** en X11.

| Escritorio | Sesión | Compatibilidad | Notas |
| --- | --- | --- | --- |
| Budgie | Wayland | ❌ | Sesión experimental |
| Budgie | X11 | ❌ | |
| Cinnamon | Wayland | ❌ | Sesión experimental |
| Cinnamon | X11 | ✅ | |
| COSMIC | Wayland | ❌ | |
| Deepin (DDE) | Wayland | ❌ | Sesión experimental (Treeland) |
| Deepin (DDE) | X11 | ❌ | |
| GNOME | Wayland | ✅ | |
| Hyprland | Wayland | ❌ | |
| i3 | X11 | ❌ | |
| KDE Plasma 5 | Wayland | 🟢 | Versión desactualizada (por ejemplo, Kubuntu 24.04 y Debian 12) |
| KDE Plasma 5 | X11 | 🟢 | Versión desactualizada (por ejemplo, Kubuntu 24.04 y Debian 12) |
| KDE Plasma 6 | Wayland | ✅ | Mejor experiencia con entrada directa de UTF‑8 mediante EIS a partir de KWin 6.8.0 |
| KDE Plasma 6 | X11 | 🟢 | Es probable que funcione sin problemas |
| LXQt | Wayland | ❌ | Sesión experimental |
| LXQt | X11 | ❌ | |
| MATE | Wayland | ❌ | Sesión experimental (Wayfire) |
| MATE | X11 | ❌ | |
| Niri | Wayland | ❌ | |
| Openbox / Fluxbox / IceWM | X11 | ❌ | |
| Pantheon | Wayland | ❌ | |
| Pantheon | X11 | ❌ | |
| Sway | Wayland | ❌ | |
| XFCE | Wayland | ❌ | Sesión experimental |
| XFCE | X11 | ❌ | |

## Limitaciones conocidas {#known-limitations}

### Permisos para escribir texto y emojis en Wayland

Al escribir texto o emojis mediante el método de entrada del portal, el portal de escritorio remoto pide permiso para controlar el teclado. Si el método elegido también usa el portal para acceder al portapapeles, pedirá permiso de portapapeles igualmente. La escritura mediante `CommitText` en GNOME y `xdotool` en X11 funciona sin estos avisos.

### KDE Plasma 6 (Wayland)

- La entrada directa de UTF-8 mediante EIS requiere KWin 6.8 o posterior con soporte para EIS y un portal de escritorio remoto compatible. En versiones anteriores de KWin, elige **libei + portapapeles** en **Método de escritura** dentro de la configuración del mapeador: las frases cortas de una sola línea con caracteres de la distribución actual se escriben simulando pulsaciones de teclas, mientras que los textos más largos se pegan a través del portapapeles, lo que introduce ligeros retrasos

### GNOME (Wayland)

- Acciones no disponibles: «Mostrar escritorio» y acoplar una ventana al borde superior o inferior de la pantalla. Para acoplar a la izquierda (`sys:tileWindowLeft`) y a la derecha (`sys:tileWindowRight`), Tecloid envía `Super+←` y `Super+→`; para activar los elementos 1–9 de la barra de tareas, envía `Super+1…9`. Si cambias esos atajos en la configuración de GNOME, las acciones correspondientes pueden dejar de funcionar
- «Mostrar el historial del portapapeles» (`sys:showClipboardHistory`) envía `Super+V`. Por defecto, GNOME asigna ese atajo a la lista de notificaciones. Para abrir en su lugar el historial del portapapeles, desasigna ese atajo en la configuración de GNOME y asígnalo a un gestor de portapapeles de terceros
- La escritura directa mediante `CommitText` solo funciona en aplicaciones Wayland. Para aplicaciones XWayland, elige otro método de escritura disponible

### Cinnamon (X11)

- Las acciones del sistema para mover una ventana al monitor siguiente o anterior no están disponibles en Tecloid
- La activación de elementos de la barra de tareas por número no está disponible
- Para acoplar ventanas a los bordes, Tecloid envía `Super+←`, `Super+→`, `Super+↑` y `Super+↓`. Si cambias estas combinaciones en Cinnamon, las acciones correspondientes de Tecloid pueden dejar de funcionar
- «Mostrar el historial del portapapeles» (`sys:showClipboardHistory`) envía `Super+V`. Para abrir el historial del portapapeles con este atajo, asígnalo en un gestor de portapapeles de terceros
- Al escribir mediante `xdotool`, Tecloid añade un intervalo de 100 ms entre caracteres siempre que el texto contenga al menos un carácter no ASCII. En cadenas largas, el retraso puede resultar perceptible
- XKB admite hasta cuatro distribuciones de teclado en una sesión X11
- Escribir texto (`text:`) en una sesión X11 requiere `xdotool` (los paquetes `.deb` y `.rpm` lo instalan automáticamente; las instalaciones desde archivo comprimido requieren instalarlo manualmente; consulta [Paso adicional para X11](./installation#x11)). Las condiciones de ventana activa (incluidos el título y el estado de pantalla completa) y la acción «Apagar la pantalla» funcionan directamente a través de X11 sin herramientas adicionales

### Windows {#windows-limitations}

- No es posible seleccionar teclados y mouse individualmente: las reasignaciones se aplican a todos los teclados y mouse a la vez
- Las reasignaciones no funcionan en las pantallas de inicio de sesión o bloqueo, en la pantalla de `Ctrl+Alt+Del` ni en los avisos de Control de cuentas de usuario (UAC) del escritorio seguro. Cuando Tecloid no se ejecuta como administrador, Windows le impide enviar teclas reasignadas y texto a aplicaciones con privilegios elevados
- Tecloid deja pasar sin reasignar los eventos de teclado y mouse que Windows marca como generados por programa (incluida la entrada de herramientas de automatización)
- Puedes cambiar al escritorio virtual siguiente o anterior, pero Windows no permite saltar a un escritorio virtual concreto ni mover una aplicación entre escritorios virtuales
- Acoplar una ventana al borde superior o inferior (`sys:tileWindowTop`, `sys:tileWindowBottom`) no está disponible en Windows

Si encuentras un problema que no aparezca aquí, por favor [abre una incidencia](https://github.com/bozonx/tecloid/issues).
