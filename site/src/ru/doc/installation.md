---
title: Установка
description: Как скачать, установить, обновить и удалить Tecloid в Linux и Windows.
---
# Установка

Tecloid работает в **Linux** и **Windows** (macOS пока не поддерживается). Все файлы для установки доступны на [странице релизов GitHub](https://github.com/bozonx/tecloid/releases).

Быстрый переход:

- [Linux](#linux)
- [Windows](#windows)
- [Обновление и удаление](#update-uninstall)
- [Поддержка ОС и ограничения](./os-support)

## Linux {#linux}

### Репозиторий пакетов (рекомендуется, автоматические обновления)

Для Debian, Ubuntu, Fedora и openSUSE рекомендуется устанавливать Tecloid из [репозитория Bozonx Packages](https://bozonx.github.io/packages) — тогда новые версии будут приходить вместе с обычным обновлением системы:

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

### Ручная установка

Либо скачайте пакет под ваш дистрибутив со [страницы релизов](https://github.com/bozonx/tecloid/releases) и установите его:

| Дистрибутив | Файл | Команда установки |
| --- | --- | --- |
| Debian, Ubuntu, Kubuntu, Linux Mint, KDE neon, TUXEDO OS | `tecloid_*_amd64.deb` | `sudo apt install ./tecloid_*.deb` |
| Fedora | `tecloid-*.x86_64.rpm` | `sudo dnf install ./tecloid-*.rpm` |
| openSUSE | `tecloid-*.x86_64.rpm` | `sudo zypper install ./tecloid-*.rpm` |
| Arch Linux, EndeavourOS, CachyOS, Manjaro | `tecloid-*.pkg.tar.zst` | `sudo pacman -U ./tecloid-*.pkg.tar.zst` |
| Bazzite, Fedora Silverblue / Kinoite и другие | `tecloid-*-linux-x86_64.tar.gz` | См. [установку из архива](#archive) |

Пакеты `.deb`, `.rpm` и `.pkg.tar.zst` автоматически настраивают доступ к устройствам ввода — перезагрузка не требуется.

Для [GNOME](#gnome), а также для [X11](#x11) при установке из архива или из `.pkg.tar.zst` нужна дополнительная настройка, см. ниже.

Список проверенных дистрибутивов и окружений — на странице [Поддержка ОС и ограничения](./os-support).

### Установка из архива (.tar.gz) {#archive}

Распакуйте `tecloid-*-linux-x86_64.tar.gz` и выполните из распакованной папки:

```sh
./install-linux.sh
```

Скрипт установит Tecloid в `~/.local` без `sudo`. Чтобы разрешить доступ к `/dev/uinput`, выполните один раз:

```sh
./install-linux.sh permissions
```

Команда запросит пароль root, установит правило udev для активного локального сеанса и настроит загрузку модуля `uinput`. Перезагружаться не нужно.

Убедитесь, что в системе установлены порталы рабочего стола (обычно уже есть): `xdg-desktop-portal`, а также `xdg-desktop-portal-kde` (для KDE Plasma) или `xdg-desktop-portal-gnome` (для GNOME).

### Дополнительно для GNOME {#gnome}

В GNOME Tecloid использует расширение GNOME Shell, чтобы определять активное окно, раскладку и выполнять системные действия.

**При установке из пакета (`.deb`, `.rpm`, `.pkg.tar.zst`)** расширение устанавливается автоматически в систему (`/usr/share/gnome-shell/extensions/tecloid@bozonx.dev`) и обновляется вместе с пакетом:

1. Выйдите из сеанса и войдите снова
2. Включите расширение: `gnome-extensions enable tecloid@bozonx.dev` (или в приложении **«Расширения»**)

**При установке из архива (`.tar.gz`)** установите расширение вручную:

1. Выполните `./install-gnome-extension.sh` из распакованного архива
2. Выйдите из сеанса и войдите снова
3. Включите расширение: `gnome-extensions enable tecloid@bozonx.dev`

При обновлении из архива на версию с обновлённым расширением повторите шаг 1 и перезайдите в сеанс. Чтобы удалить расширение, установленное из архива, запустите тот же скрипт с аргументом `uninstall`.

#### Значок Tecloid в верхней панели GNOME {#gnome-tray-icon}

Значок Tecloid и его меню в GNOME отображает отдельное расширение **AppIndicator and KStatusNotifierItem Support**. Оно не ставится вместе с Tecloid; если оно уже установлено и включено, делать ничего не нужно.

Чтобы установить расширение:

- **Debian и Ubuntu** — `sudo apt install gnome-shell-extension-appindicator`
- **Fedora** — `sudo dnf install gnome-shell-extension-appindicator`
- **Через браузер** — откройте [страницу AppIndicator на GNOME Extensions](https://extensions.gnome.org/extension/615/appindicator-support/) и включите переключатель

Если вы ставили расширение через менеджер пакетов, включите его в приложении **«Расширения»** (если оно не появилось сразу, перезайдите в сеанс GNOME).

### Дополнительно для X11 {#x11}

При установке из `.deb` или `.rpm` утилита `xdotool` подтягивается автоматически. При установке из `.pkg.tar.zst` или архива `.tar.gz` для ввода текста (`text:`) в сеансе X11 установите `xdotool` вручную:

- **Debian, Ubuntu, Linux Mint** — `sudo apt install xdotool`
- **Fedora** — `sudo dnf install xdotool`
- **Arch Linux, EndeavourOS, Manjaro** — `sudo pacman -S xdotool`

## Windows {#windows}

Скачайте портативный архив `tecloid-*-windows-x86_64.zip` со [страницы релизов](https://github.com/bozonx/tecloid/releases), распакуйте его в любую папку и запустите `tecloid.exe`.

Что учесть при первом запуске:

- Требуется [Microsoft Visual C++ Redistributable v14](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist) (x64). Обычно он уже установлен; если при запуске появляется ошибка об отсутствии `VCRUNTIME140.dll`, установите его
- Исполняемый файл не подписан, поэтому **SmartScreen** может показать предупреждение. Нажмите **[Подробнее]** → **[Выполнить в любом случае]**, предварительно убедившись, что файл скачан с официальной страницы релизов Tecloid

Особенности и ограничения работы в Windows описаны на странице [Поддержка ОС и ограничения](./os-support#windows-limitations).

## Обновление и удаление {#update-uninstall}

- **Linux (`.deb`, `.rpm`, `.pkg.tar.zst`):** обновляются и удаляются обычным менеджером пакетов. При установке из репозитория пакетов обновления приходят автоматически через `sudo apt upgrade`, `sudo dnf upgrade` или `sudo zypper update`
- **Linux (`.tar.gz`):** для обновления закройте Tecloid и запустите `./install-linux.sh` из архива новой версии. Для удаления выполните

```sh
~/.local/lib/dev.bozonx.tecloid/install-linux.sh remove-permissions   # по желанию
~/.local/lib/dev.bozonx.tecloid/install-linux.sh uninstall
```

- **Windows:** для обновления замените файлы из нового ZIP-архива; для удаления просто удалите папку с `tecloid.exe`

::: info ℹ️
Ваши настройки и карты клавиш сохраняются и при обновлении, и при удалении приложения.
:::

После установки перейдите к разделу [Начало работы](./getting-started).

Если вы хотите собрать Tecloid из исходников, смотрите [docs/development.md](https://github.com/bozonx/tecloid/blob/main/docs/development.md) в репозитории.
