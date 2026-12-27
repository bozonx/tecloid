---
title: Comparación de Tecloid con KMonad, Kanata, keyd, Input Remapper, AutoHotkey y QMK / Vial / ZMK
description: "Comparación honesta del mapeador de teclado Tecloid con Kanata, keyd, KMonad, xremap, Input Remapper, AutoHotkey, PowerToys y QMK / Vial / ZMK: interfaz gráfica para Linux Wayland y Windows, capas, home row mods, entrada Unicode y fragmentos de texto."
---
# Comparación de Tecloid con KMonad, Kanata, keyd, Input Remapper, AutoHotkey y QMK / Vial / ZMK

Elegir un mapeador de teclado depende de tu sistema operativo, de si prefieres una interfaz visual o editar manualmente archivos de configuración de texto, de si necesitas un mapa de teclas multiplataforma y de qué tareas quieres resolver.

## Comparación rápida

| Característica | Tecloid | Kanata / KMonad | keyd | Input Remapper | QMK / Vial / ZMK |
| --- | --- | --- | --- | --- | --- |
| **Nivel de operación y dispositivos** | Nivel de SO: cualquier teclado, macropad o mouse | Nivel de SO: cualquier teclado, macropad o mouse | Nivel de SO: cualquier teclado, macropad o mouse | Nivel de SO: teclados, macropads, mouse, gamepads | Firmware: solo teclados y macropads compatibles |
| **Plataformas** | Linux (X11 y Wayland), Windows | Linux, Windows, macOS | Solo Linux | Solo Linux (X11 y Wayland) | Cualquier SO |
| **Editor visual (GUI)** | ✅ Sí (los cambios se aplican al instante) | ❌ No (archivo de configuración, recarga manual) | ❌ No (archivo de configuración, recarga manual) | ✅ Sí | ✅ Sí |
| **Modelo de privilegios y seguridad del mapa de teclas** | Sesión de usuario (`uaccess`), JSON puro sin comandos de shell | Sesión de usuario / servicio (`cmd` desactivado por defecto) | Servicio del sistema con `root` | Servicio del sistema con `root` (Polkit) | Dentro del microcontrolador del teclado |
| **Portabilidad de la configuración** | ✅ Un único archivo de mapa de teclas para Linux y Windows | ⚠️ Portable (con secciones específicas por plataforma) | ❌ Solo Linux | ❌ Solo Linux | ✅ Almacenado en la propia memoria del teclado |
| **Capas y teclas de doble función (tap-hold)** | ✅ Sí (pulsación corta, mantener pulsada, doble pulsación, pulsación tardía, protección contra escritura rápida) | ✅ Sí (tap-hold muy flexible, acordes, `fork`, `defoverrides`) | ✅ Sí (`overload`, capas, acordes, tiempos) | ⚠️ Sin capas visuales (solo macros de texto `if_tap`) | ✅ Sí (control total a nivel de firmware) |
| **Entrada de caracteres UTF y texto independiente de la distribución** | ✅ Sí (UTF-8 directo en Wayland en KDE/GNOME y en Windows; `xdotool` en X11) | ⚠️ Parcial (`unicode` en Windows/macOS; dependiente de la distribución en Wayland) | ❌ Sin motor UTF-8 integrado (scripts externos / XCompose) | ❌ No (solo códigos de tecla y macros de teclas) | ⚠️ Limitada (atajos frágiles de entrada Unicode del SO) |
| **Condiciones de reglas según la distribución de teclado** | ✅ Sí (integrado) | ❌ Sin seguimiento de idioma integrado | ❌ Sin seguimiento de idioma integrado | ❌ No | ❌ No (el firmware no ve el idioma del SO) |
| **Menús emergentes en pantalla** | ✅ Sí (menús de [Emoji](./emoji) y [Acciones rápidas](./quick-actions)) | ❌ No | ❌ No | ❌ No | ❌ No |
| **Integración con mouse y rueda de desplazamiento** | ✅ Botones del mouse + confirmación instantánea al mantener pulsada con clic o desplazamiento | ✅ Botones y desplazamiento en Linux/Windows + emulación de cursor | ⚠️ Parcial (botones del mouse) | ✅ Mouse, gamepads, joysticks | ❌ No |
| **Acciones del sistema, portapapeles y macros de texto** | ✅ Integradas (escritorios, idioma `1..N`, copiar/pegar inteligente, macros de texto) | ⚠️ Mediante comandos de shell arbitrarios | ⚠️ Mediante comandos de shell (`command`) | ⚠️ Solo macros de teclas | ❌ Sin acceso a funciones del SO |
| **Mapa de teclas ergonómico listo para usar** | ✅ Sí ([Left Hand Control](./lhc) en un clic) | ❌ No (configurar desde cero) | ❌ No (configurar desde cero) | ❌ No (configurar desde cero) | ❌ Solo matriz de fábrica |

## Análisis herramienta por herramienta

### Tecloid frente a Kanata y KMonad

**KMonad** popularizó las capas por software al estilo QMK y el mecanismo tap-hold para teclados convencionales, y **Kanata** llevó esas ideas a un servicio moderno y rápido en Rust para Linux, Windows y macOS.

- **Dónde destacan Kanata (y KMonad):** ejecución como servicio minimalista sin interfaz gráfica, soporte para macOS, acordes simultáneos de teclas (`defchords` en Kanata), bifurcaciones condicionales de bajo nivel (`fork`, `defoverrides`, macros dinámicas) y un servidor TCP para scripts externos
- **Por qué los usuarios eligen Tecloid**
  - **Interfaz gráfica nativa en lugar de expresiones S:** edición visual de [reglas](./rules), [capas](./layers) y menús con comprobación instantánea de errores; los cambios en el mapa de teclas activo entran en vigor al momento, incluso antes de pulsar `Ctrl+S`, sin editar manualmente archivos `.kbd`
  - **Entrada nativa de UTF-8 y puntuación en Wayland:** los mapeadores a nivel de `evdev` solo emiten códigos de tecla, de modo que cambiar la distribución de teclado rompe caracteres como `.`, `,`, `;`, corchetes, símbolos tipográficos y fragmentos multilínea. En X11 esto se sorteaba con `xdotool`, pero ese enfoque no funciona en Wayland y `ydotool` también depende de la distribución. Tecloid introduce UTF-8 directamente a través de las interfaces nativas del compositor (EIS en KDE Plasma 6 y `CommitText` en GNOME) preservando con cuidado el portapapeles (incluida la protección de contraseñas copiadas)
  - **Conciencia del contexto del sistema operativo lista para usar:** condiciones de reglas basadas en el idioma de entrada actual, [acciones inteligentes de copiar y pegar](./action-reference#clipboard-actions) (que se adaptan automáticamente a terminales de Linux y a distribuciones no QWERTY como Dvorak o Colemak, y esperan a que el portapapeles se actualice antes de cambiar de ventana)
  - **Selección visual de emojis y acciones rápidas** desde un menú emergente

### Tecloid frente a keyd y xremap (Linux)

**keyd** (un servicio en C a nivel de `evdev` para todo el sistema) y **xremap** (un mapeador en Rust con archivos YAML) son herramientas de línea de comandos muy populares para reasignar teclas en Linux.

- **Dónde destacan keyd y xremap:** funcionan muy bien en cualquier entorno Linux, incluidos gestores de ventanas en mosaico minimalistas (Sway, Hyprland, i3), y permiten vincular atajos a ventanas de aplicaciones concretas (mediante `keyd-application-mapper` en `keyd` y filtros integrados en `xremap`)
- **Por qué los usuarios eligen Tecloid**
  - **Funciona en la sesión de usuario sin `root`:** no hace falta editar configuraciones en `/etc/keyd/` como administrador ni reiniciar un servicio del sistema; Tecloid se ejecuta en la sesión del usuario mediante reglas `uaccess` y detecta automáticamente dispositivos Bluetooth y USB al reactivarse o reconectarse
  - **Un solo archivo de mapa de teclas para Linux y Windows:** `keyd` y `xremap` son exclusivos de Linux, mientras que un mapa de teclas de Tecloid puede llevarse de una portátil de trabajo con Windows a una computadora personal con Linux sin reescribir reglas ni capas
  - **Más que reasignación de códigos de tecla:** Tecloid es un editor visual con entrada directa de símbolos y fragmentos independiente de la distribución activa, condiciones por idioma de entrada, paneles emergentes de 5×3 y más

### Tecloid frente a Input Remapper

**Input Remapper** es una popular utilidad gráfica basada en GTK para reasignar dispositivos de entrada en Linux.

- **Dónde destaca Input Remapper:** soporte para gamepads, joysticks y ejes analógicos, además de reasignaciones simples uno a uno de botones individuales en cualquier entorno Linux
- **Por qué los usuarios eligen Tecloid**
  - **Un verdadero editor visual para capas y tap-hold:** Input Remapper no tiene matriz visual de capas; la lógica compleja debe armarse manualmente con macros de texto (`if_tap`, variables). Tecloid está diseñado desde cero para capas y manejo avanzado de pulsaciones, incluidos los modos ([*Al soltar*](./advanced#hold-threshold) y [*Pulsación tardía*](./advanced#late-tap)), mantener modificadores para teclas de capa, entre otros
  - **Sin servicio `root` en segundo plano ni solicitudes de contraseña de Polkit:** el servicio de Input Remapper se ejecuta como `root` y pide autorización mediante Polkit, mientras que Tecloid funciona por completo con los permisos del usuario actual, tanto en Linux como en Windows

### Tecloid frente a AutoHotkey y Microsoft PowerToys (Windows)

En Windows, los usuarios suelen elegir entre el sencillo **PowerToys Keyboard Manager** y el lenguaje de scripting **AutoHotkey (AHK)**.

- **Dónde destacan PowerToys y AutoHotkey:** PowerToys resulta muy práctico cuando solo necesitas intercambiar dos teclas en Windows; AutoHotkey ofrece un lenguaje de programación completo para cualquier tipo de automatización en Windows (trabajar con WinAPI, coordenadas del cursor, ventanas y píxeles)
- **Por qué los usuarios eligen Tecloid**
  - **El punto ideal sin escribir código:** PowerToys no ofrece capas, tap-hold (*home row mods*), condiciones de idioma ni menús en pantalla, mientras que AutoHotkey requiere escribir y depurar scripts. Tecloid te da la potencia de un teclado multicapa, macros integradas de edición de texto y fragmentos en una interfaz visual
  - **Libertad para alternar entre Windows y Linux:** los scripts de AHK están atados estrictamente a Windows, mientras que los mapas de teclas de Tecloid conservan tu memoria muscular en ambos sistemas operativos
  - **Seguridad y privacidad:** un script de AHK de terceros es un programa ejecutable con acceso total a tu sistema y a la red. Tecloid nunca se conecta a internet, no registra pulsaciones, no ejecuta complementos y guarda los mapas de teclas como archivos JSON declarativos puros ([más sobre seguridad](./about#security)). Al mismo tiempo, Tecloid no te impide ejecutar comandos externos: para ello ofrece el [desacoplamiento mediante códigos de tecla sin usar](./custom-keymap#decouple-with-f13)

### Tecloid frente a QMK / Vial / ZMK (firmware de teclado)

**QMK**, **Vial** y **ZMK** se ejecutan en el microcontrolador de un teclado mecánico programable.

- **Dónde destacan QMK / Vial / ZMK:** no requieren software en la computadora; la configuración vive dentro del propio teclado y funciona en BIOS/UEFI, en la pantalla de inicio de sesión, en equipos corporativos donde está restringida la instalación de programas, en macOS, tabletas y teléfonos inteligentes
- **Por qué los usuarios eligen Tecloid**
  - **Cualquier hardware sin comprar un teclado personalizado:** todas las funciones de Tecloid sirven en cualquier teclado, incluidos los teclados integrados de portátiles, teclados para juegos, macropads y botones del mouse
  - **El firmware es ciego al sistema operativo, mientras que Tecloid ve el contexto:** un teclado solo envía códigos de tecla USB/BLE sin procesar y no sabe qué idioma del sistema está activo ni si hay una terminal abierta. Tecloid tiene en cuenta la distribución activa, copia y pega en terminales de Linux con la misma facilidad que en cualquier otra aplicación, escribe cualquier carácter UTF y fragmento sin frágiles secuencias Unicode del SO, y muestra menús visuales de 5×3 en pantalla para elegir símbolos UTF, emojis y fragmentos

### Herramientas relacionadas: Espanso (fragmentos de texto y emojis)

Quienes necesitan tanto capas de teclado como expansión de texto suelen tener que combinar varias utilidades (`Kanata` o `keyd` + el expansor de texto **Espanso** + scripts de escritorio). Tecloid cubre ambas necesidades en una sola aplicación: puedes insertar [fragmentos](./snippets), prompts para agentes de IA, símbolos especiales y [emojis](./emoji) con una sola pulsación desde una capa de teclas (sin tener que escribir una abreviatura disparadora) o visualmente mediante un menú de 5×3.

## ¿Qué herramienta elegir? {#choose}

Elige **Tecloid** si necesitas:

- **Un editor visual nativo** con cambios instantáneos en vivo y archivos de mapa de teclas seguros y portables
- **Capas, tap-hold (home row mods) y macros de edición de texto** en una portátil o en cualquier teclado en **Linux (KDE Plasma 6, GNOME 46+, Cinnamon X11) y Windows**
- **Puntuación, símbolos, emojis y fragmentos de texto** que se escriban igual en cualquier distribución de teclado sin sobrescribir el portapapeles
- **Condiciones por idioma de entrada, menús emergentes de 5×3** y el sistema ergonómico [Left Hand Control](./lhc) listo para usar desde el primer momento

Elige otra herramienta si:

- **Necesitas soporte para macOS ahora mismo** → **Kanata** o **Karabiner-Elements** (el soporte para macOS en Tecloid está previsto, pero aún no se ha publicado)
- **Necesitas trabajar sin un mapeador** en la BIOS o en un equipo corporativo muy restringido. En ese caso, **QMK / Vial / ZMK** en un teclado programable es la opción adecuada
- **Usas un gestor de ventanas en mosaico sin entorno de escritorio completo** (Sway, Hyprland, i3) o necesitas atajos por ventana, un servicio de consola o acordes → **Kanata**, **keyd** o **xremap**
- **Necesitas un lenguaje de automatización general exclusivo para Windows** (clics por coordenadas, lectura de píxeles, scripts WinAPI arbitrarios) → **AutoHotkey**
- **Tu objetivo principal es reasignar gamepads y joysticks en Linux** → **Input Remapper**
