---
title: Instalación
description: Cómo descargar, instalar, actualizar y desinstalar Tecloid en Linux y Windows.
---
# Instalación

Tecloid funciona en **Linux** y **Windows** (macOS aún no es compatible). Todos los archivos de instalación están disponibles en la [página de lanzamientos de GitHub](https://github.com/bozonx/tecloid/releases).

Acceso rápido:

- [Linux](#linux)
- [Windows](#windows)
- [Actualización y desinstalación](#update-uninstall)
- [Compatibilidad con sistemas operativos y limitaciones](./os-support)

## Linux {#linux}

### Repositorio de paquetes (recomendado, actualizaciones automáticas)

En Debian, Ubuntu, Fedora y openSUSE, instala Tecloid desde el [repositorio Bozonx Packages](https://bozonx.github.io/packages) para recibir nuevas versiones automáticamente con las actualizaciones del sistema:

```sh
# Debian 12+, Ubuntu 22.04+, Kubuntu, Linux Mint, KDE neon, TUXEDO OS
sudo curl -fsSL https://bozonx.github.io/packages/bozonx.sources -o /etc/apt/sources.list.d/bozonx.sources
sudo apt update && sudo apt install tecloid

# Fedora / RHEL
sudo curl -fsSL https://bozonx.github.io/packages/bozonx.repo -o /etc/yum.repos.d/bozonx.repo
sudo dnf install tecloid

# openSUSE Tumbleweed / Leap 16
sudo rpm --import https://bozonx.github.io/packages/gpg.key
sudo zypper addrepo --refresh https://bozonx.github.io/packages/rpm bozonx
sudo zypper refresh && sudo zypper install tecloid
```

### Descarga manual

Alternativamente, descarga el paquete para tu distribución desde la [página de lanzamientos](https://github.com/bozonx/tecloid/releases) e instálalo:

| Distribución | Archivo | Comando de instalación |
| --- | --- | --- |
| Debian, Ubuntu, Kubuntu, Linux Mint, KDE neon, TUXEDO OS | `tecloid_*_amd64.deb` | `sudo apt install ./tecloid_*.deb` |
| Fedora | `tecloid-*.x86_64.rpm` | `sudo dnf install ./tecloid-*.rpm` |
| openSUSE | `tecloid-*.x86_64.rpm` | `sudo zypper install ./tecloid-*.rpm` |
| Arch Linux, EndeavourOS, CachyOS, Manjaro | `tecloid-*.pkg.tar.zst` | `sudo pacman -U ./tecloid-*.pkg.tar.zst` |
| Bazzite, Fedora Silverblue / Kinoite y otras | `tecloid-*-linux-x86_64.tar.gz` | Consulta [Instalación desde el archivo comprimido](#archive) |

Los paquetes `.deb`, `.rpm` y `.pkg.tar.zst` configuran automáticamente los permisos de los dispositivos de entrada; no hace falta reiniciar.

Para [GNOME](#gnome), así como para [X11](#x11) al instalar desde el archivo comprimido o `.pkg.tar.zst`, se requiere un paso adicional de configuración; consulta los detalles más abajo.

Para ver la lista de distribuciones y entornos de escritorio probados, consulta [Compatibilidad con sistemas operativos y limitaciones](./os-support).

### Instalación desde el archivo comprimido (.tar.gz) {#archive}

Extrae `tecloid-*-linux-x86_64.tar.gz` y ejecuta desde la carpeta extraída:

```sh
./install-linux.sh
```

Esto instala Tecloid en `~/.local` sin necesidad de `sudo`. Para conceder acceso a `/dev/uinput`, ejecuta una vez:

```sh
./install-linux.sh permissions
```

El comando solicitará tu contraseña de administrador, instalará una regla udev para la sesión local activa y configurará la carga del módulo `uinput`. No hace falta reiniciar.

Asegúrate de tener instalados los portales de escritorio (la mayoría de los sistemas ya los incluyen): `xdg-desktop-portal`, además de `xdg-desktop-portal-kde` (para KDE Plasma) o `xdg-desktop-portal-gnome` (para GNOME).

### Paso adicional para GNOME {#gnome}

En GNOME, Tecloid utiliza una extensión de GNOME Shell para detectar la ventana activa y la distribución de teclado, así como para ejecutar acciones del sistema.

**Al instalar desde un paquete (`.deb`, `.rpm`, `.pkg.tar.zst`)**, la extensión se instala automáticamente para todo el sistema (`/usr/share/gnome-shell/extensions/tecloid@bozonx.dev`) y se actualiza junto con el paquete:

1. Cierra sesión y vuelve a iniciar sesión
2. Activa la extensión: `gnome-extensions enable tecloid@bozonx.dev` (o desde la aplicación **Extensiones**)

**Al instalar desde el archivo comprimido (`.tar.gz`)**, instala la extensión manualmente:

1. Ejecuta `./install-gnome-extension.sh` desde el archivo comprimido extraído
2. Cierra sesión y vuelve a iniciar sesión
3. Activa la extensión: `gnome-extensions enable tecloid@bozonx.dev`

Al actualizar desde un archivo comprimido a una versión que incluya cambios en la extensión, vuelve a ejecutar el paso 1 y cierra y vuelve a iniciar sesión. Para eliminar la extensión instalada desde el archivo comprimido, ejecuta el mismo script con `uninstall`.

#### Icono de Tecloid en la barra superior de GNOME {#gnome-tray-icon}

En GNOME, el icono de Tecloid en la bandeja del sistema y su menú se muestran mediante una extensión independiente: **AppIndicator and KStatusNotifierItem Support**. No se instala automáticamente con Tecloid; si ya la tienes instalada y activada, no necesitas hacer nada más.

Para instalarla:

- **Debian y Ubuntu:** `sudo apt install gnome-shell-extension-appindicator`
- **Fedora:** `sudo dnf install gnome-shell-extension-appindicator`
- **Desde el navegador:** abre la [página de AppIndicator en GNOME Extensions](https://extensions.gnome.org/extension/615/appindicator-support/) y activa el interruptor

Si la instalaste con el gestor de paquetes, actívala en la aplicación **Extensiones** (si todavía no aparece, cierra sesión en GNOME y vuelve a iniciarla).

### Paso adicional para X11 {#x11}

Al instalar desde `.deb` o `.rpm`, `xdotool` se instala automáticamente. Si instalaste desde `.pkg.tar.zst` o el archivo comprimido `.tar.gz` y quieres escribir texto (`text:`) en una sesión X11, instala `xdotool` manualmente:

- **Debian, Ubuntu, Linux Mint:** `sudo apt install xdotool`
- **Fedora:** `sudo dnf install xdotool`
- **Arch Linux, EndeavourOS, Manjaro:** `sudo pacman -S xdotool`

## Windows {#windows}

Descarga el archivo portátil `tecloid-*-windows-x86_64.zip` desde la [página de lanzamientos](https://github.com/bozonx/tecloid/releases), extráelo en cualquier carpeta y ejecuta `tecloid.exe`.

Qué tener en cuenta al iniciar por primera vez:

- **Visual C++ Redistributable:** requiere [Microsoft Visual C++ Redistributable v14](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist) (x64). La mayoría de los equipos ya lo tienen instalado; si aparece un error indicando que falta `VCRUNTIME140.dll`, instálalo.
- **Windows SmartScreen:** el ejecutable no está firmado, por lo que SmartScreen puede mostrar una advertencia. Haz clic en **[Más información]** → **[Ejecutar de todas formas]** tras confirmar que descargaste el archivo desde la página oficial de lanzamientos de Tecloid.

Para ver los detalles y limitaciones en Windows, consulta [Compatibilidad con sistemas operativos y limitaciones](./os-support#windows-limitations).

## Actualización y desinstalación {#update-uninstall}

- **Linux (`.deb`, `.rpm`, `.pkg.tar.zst`):** actualiza y desinstala con tu gestor de paquetes habitual. Si instalaste desde el repositorio de paquetes, las nuevas versiones llegan automáticamente con `sudo apt upgrade`, `sudo dnf upgrade` o `sudo zypper update`.
- **Linux (`.tar.gz`):** para actualizar, cierra Tecloid y ejecuta `./install-linux.sh` desde el archivo comprimido de la nueva versión. Para desinstalar, ejecuta:

```sh
~/.local/lib/dev.bozonx.tecloid/install-linux.sh remove-permissions   # opcional
~/.local/lib/dev.bozonx.tecloid/install-linux.sh uninstall
```

- **Windows:** para actualizar, reemplaza los archivos con los del nuevo archivo ZIP; para desinstalar, simplemente elimina la carpeta que contiene `tecloid.exe`.

::: info ℹ️
Tu configuración y tus mapas de teclas se conservan al actualizar o desinstalar Tecloid.
:::

Siguiente paso: sigue la guía de [Primeros pasos](./getting-started).

Si prefieres compilar Tecloid desde el código fuente, consulta [docs/development.md](https://github.com/bozonx/tecloid/blob/main/docs/development.md) en el repositorio.
