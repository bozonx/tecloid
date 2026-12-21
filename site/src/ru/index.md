---
title: Tecloid
layout: landing
description: Нативный клавиатурный маппер со слоями, макросами, всплывающими меню 5×3 и переносимыми картами клавиш для Linux (Wayland и X11) и Windows 11.

blocks:
  - type: hero
    id: top
    variant: split
    padding: lg
    glow: true
    eyebrow: Клавиатурный маппер · Linux и Windows 11
    title: 'Tecloid — <span class="ln-accent">пульт управления</span> компьютером с клавиатуры'
    text: Переназначайте клавиши и кнопки мыши, собирайте слои и макросы, вводите любые символы, эмодзи и сниппеты независимо от раскладки. Настраивается в лёгком нативном интерфейсе на Rust и Slint — без возни с текстовыми конфигами.
    note: GPL-3.0 · KDE Wayland, GNOME Wayland, Cinnamon X11 и Windows 11 · 0 сетевых запросов
    image:
      src: /media/mascot.webp
      alt: Маскот Tecloid — клавиатурная рука с клавишами и трекболами
      fit: contain
      width: 563
      height: 642
    actions:
      - text: Скачать
        link: '#install'
        variant: brand
        icon: fa6-solid:download
      - text: Документация
        link: /ru/doc
        variant: alt
      - text: GitHub
        link: https://github.com/bozonx/tecloid
        variant: ghost
        icon: fa6-brands:github

  - type: features
    id: features
    bg: soft
    align: center
    eyebrow: Возможности
    title: Всё нужное — в одном системном приложении
    text: Гибкость низкоуровневого маппера, удобство графического редактора и готовые инструменты для кода, текстов и управления рабочим столом.
    cols: 3
    items:
      - icon: fa6-solid:layer-group
        title: Слои и гибкие триггеры
        text: Одиночное и двойное нажатие, удержание, долгое удержание, аккорды, retro tap и точная настройка распознавания tap/hold для каждой клавиши.
      - icon: fa6-solid:language
        title: Символы без привязки к раскладке
        text: Скобки, точка, запятая, <code>#</code>, <code>|</code> и любые UTF-8 символы остаются на одних и тех же клавишах в любом языке — в том числе на Wayland.
      - icon: fa6-solid:pen-nib
        title: Редактирование уровня IDE везде
        text: Встроенные макросы для копирования, вырезания и замены строк и слов в любом поле ввода, плюс единые <code>Ctrl+C</code> и <code>Ctrl+V</code> в терминалах Linux.
      - icon: fa6-solid:sliders
        title: Контекст окна, языка и игр
        text: Автопереключение карт по активному приложению и заголовку окна, правила для конкретной раскладки (<code>ё</code>, <code>’</code>, <code>¿</code>) и учёт игрового режима.
      - icon: fa6-solid:desktop
        title: Управление рабочим столом
        text: Прямой переход на нужный виртуальный рабочий стол и конкретную языковую раскладку (1-ю, 2-ю, 3-ю) вместо циклического перебора, тайлинг окон и звук.
      - icon: fa6-solid:keyboard
        title: Любые клавиатуры и кнопки мыши
        text: Работает со встроенными клавиатурами ноутбуков, обычными и сплит-клавиатурами, а также с доп. кнопками и колесом мыши для активации слоёв.

  - type: feature-split
    id: spotlight
    align: center
    eyebrow: В деталях
    title: Три идеи, которые выделяют Tecloid
    text: Никаких скрытых вкладок и компромиссов между мощностью и удобством ежедневной работы.
    mediaRatio: '16/10'
    items:
      - badge: Нативный UI и чистый JSON
        title: Визуальный редактор вместо ручной правки конфигов
        text: Управляйте библиотекой карт, правилами, слоями и таймингами в быстром нативном окне. Правки в активной карте применяются к работающему мапперу на лету — можно сразу проверить клавишу и только потом сохранить.
        bullets:
          - Мгновенная проверка правил в интерфейсе и строгие версионируемые JSON-схемы
          - Один файл карты даёт одинаковую раскладку слоёв на Linux и Windows 11 — удобно хранить в Git и делиться
          - 21 язык интерфейса и 5 тем оформления, включая E-ink и высокий контраст, плюс полное управление с клавиатуры
        image:
          src: /media/feature-editor.svg
          alt: Карточки правил Tap/Hold в редакторе Tecloid и переносимый JSON-файл карты клавиш
          fit: contain
        actions:
          - text: Обзор интерфейса
            link: /ru/doc/interface
            variant: alt
          - text: Создание своих карт
            link: /ru/doc/custom-keymap
            variant: ghost
      - badge: Экранные меню 5×3
        title: Эмодзи, ИИ-промпты и быстрые действия без заучивания
        text: Всплывающие панели открываются поверх активного окна и возвращают выбранный символ, сниппет или команду точно туда, где стоял курсор. Все 15 ячеек страницы выбираются одной клавишей под левой рукой (<code>Q…B</code>) или кликом мыши.
        bullets:
          - Вставка частых фраз, шаблонов ответов и промптов для ИИ-агентов за два нажатия
          - Готовая страница семантических эмодзи MarkEmo для быстрой вычитки черновиков и ведения списков задач в Markdown
          - Единое меню системных команд (громкость, яркость, микрофон, скриншот, буфер обмена) на разных ОС и ноутбуках
        image:
          src: /media/feature-popups.svg
          alt: Всплывающие меню 5×3 для быстрых действий, текстовых сниппетов и эмодзи MarkEmo
          fit: contain
        actions:
          - text: Эмодзи и фразы
            link: /ru/doc/emoji
            variant: alt
          - text: Быстрые действия
            link: /ru/doc/quick-actions
            variant: alt
          - text: Метод MarkEmo
            link: /ru/doc/markemo
            variant: ghost
      - badge: Готовая методика в комплекте
        title: Left Hand Control — всё управление под левой рукой
        text: Встроенная авторская карта Left Hand Control (LHC) переносит шорткаты, навигацию, символы и переключение 4 рабочих столов на левую сторону клавиатуры. Правая рука спокойно остаётся на мышке и переходит на клавиши только для набора текста.
        bullets:
          - Не более двух клавиш в любом сочетании — без растяжки пальцев и потери домашнего ряда
          - 'Не меняет раскладку букв: полностью совместима со слепой печатью, QWERTY, ЙЦУКЕН, Dvorak и Colemak'
          - Полностью опциональна — осваивайте по одному слою или соберите в Tecloid собственную карту с нуля
        image:
          src: /media/feature-lhc.svg
          alt: Схема работы в Left Hand Control — управление под левой рукой и мышь под правой
          fit: contain
        actions:
          - text: О карте Left Hand Control
            link: /ru/doc/lhc
            variant: brand
          - text: План постепенного освоения
            link: /ru/doc/lhc-recommendations
            variant: alt

  - type: compare
    id: compare
    bg: soft
    align: center
    eyebrow: Сравнение
    title: Чем Tecloid отличается от других решений
    text: Все инструменты в одном приложении — без привязки к программируемому железу и без внешних костылей для ввода текста на Wayland.
    stickyHead: false
    rowsLabel: Возможность
    note: Сравнение отражает штатные возможности инструментов «из коробки» без сторонних скриптов и демонов.
    columns:
      - title: Tecloid
        text: Десктопный маппер с GUI
        featured: true
        badge: Всё в одном
      - title: Vial / QMK
        text: Прошивка клавиатуры
      - title: KMonad / Kanata
        text: Консольные мапперы
    rows:
      - group: Оборудование
        label: Встроенные клавиатуры ноутбуков и любые обычные клавиатуры
        values: [true, false, true]
      - group: Оборудование
        label: Кнопки и колесо мыши в правилах и слоях
        values: [true, false, Частично]
      - group: Удобство и функции
        label: Нативный графический редактор правил и слоёв
        values: [true, true, false]
      - group: Удобство и функции
        label: Ввод произвольных UTF-8 символов, эмодзи и сниппетов
        values: [true, false, Через внешние утилиты]
      - group: Удобство и функции
        label: Всплывающие экранные меню эмодзи и быстрых действий
        values: [true, false, false]
      - group: Удобство и функции
        label: Автовыбор карты по активному окну, раскладке и играм
        values: [true, false, Через внешние утилиты]
      - group: Платформы
        label: Пунктуация и символы на Wayland независимо от раскладки
        values: [true, false, Зависят от раскладки ОС]
      - group: Платформы
        label: Единый формат карт клавиш для Linux и Windows 11
        values: [true, true, Частично]

  - type: features
    id: security
    variant: bordered
    cols: 3
    align: start
    eyebrow: Безопасность и архитектура
    title: Приватность на уровне архитектуры
    text: Клавиатурный маппер работает с низкоуровневым вводом, поэтому прозрачность, минимальные привилегии и сохранность данных — жёсткие инженерные правила Tecloid.
    items:
      - icon: fa6-solid:shield-halved
        title: Ноль сети и ноль логов нажатий
        text: Код открыт под GPL-3.0. В приложении нет сетевых запросов, телеметрии, плагинов или лог-файлов — Tecloid обращается только к вашим файлам настроек и карт клавиш.
      - icon: fa6-solid:microchip
        title: Нативная интеграция с Linux
        text: Работает через <code>evdev</code>/<code>uinput</code>, получает доступ через <code>logind uaccess</code> только для активной локальной сессии (без группы <code>input</code>) и использует прямую вставку UTF-8 (EIS / CommitText).
      - icon: fa6-solid:box-archive
        title: Строгий контракт совместимости
        text: Формат конфига и карт заморожен и версионируется с авто-бэкапами при миграции. Обновление или удаление пакета никогда не перезаписывает и не удаляет ваши карты.

  - type: code
    id: install
    bg: soft
    variant: split
    width: default
    eyebrow: Установка
    title: Готов к работе сразу после установки
    text: Пакеты .deb, .rpm и .pkg.tar.zst для Linux сами настраивают правила доступа к устройствам ввода — перезагрузка и ручная правка групп не требуются. Для Windows 11 доступна портативная сборка, не требующая установки.
    items:
      - label: Debian / Ubuntu / Mint
        lang: bash
        code: sudo apt install ./tecloid_*.deb
        caption: Debian 13+, Ubuntu 24.04+, Kubuntu 25.04+, Linux Mint (Cinnamon X11), KDE neon, TUXEDO OS.
      - label: Fedora
        lang: bash
        code: sudo dnf install ./tecloid-*.rpm
        caption: Автоматически настраивает доступ к /dev/uinput для текущей локальной сессии.
      - label: openSUSE
        lang: bash
        code: sudo zypper install ./tecloid-*.rpm
        caption: Поддерживаются openSUSE Tumbleweed и Leap 16 (KDE Plasma 6 и GNOME).
      - label: Arch / Manjaro
        lang: bash
        code: sudo pacman -U ./tecloid-*.pkg.tar.zst
        caption: Arch Linux, EndeavourOS, CachyOS, Manjaro. Автоматически настраивает доступ к /dev/uinput для текущей локальной сессии.
      - label: Другие / .tar.gz
        lang: bash
        code: |
          ./install-linux.sh
          ./install-linux.sh permissions
        caption: "Для Bazzite, атомарных сборок и других дистрибутивов: ставит бинарник в ~/.local без sudo; команда permissions один раз добавляет правило udev."
      - label: Windows 11
        lang: text
        code: Распакуйте ZIP-архив из GitHub Releases и запустите tecloid.exe
        caption: Портативная сборка для Windows 11 x64 (использует системный Microsoft Visual C++ Redistributable v14).
    actions:
      - text: Скачать из GitHub Releases
        link: https://github.com/bozonx/tecloid/releases
        variant: brand
        icon: fa6-brands:github
      - text: Инструкция по установке
        link: /ru/doc/installation
        variant: alt

  - type: faq
    id: faq
    align: center
    eyebrow: Частые вопросы
    title: Коротко о главном
    exclusive: true
    items:
      - question: Безопасно ли использовать маппер? Почему защитные системы иногда проверяют такие программы?
        answer: Любой маппер перехватывает события клавиатуры, поэтому антивирусы и SmartScreen относятся к таким утилитам строже обычного. Исходный код Tecloid полностью открыт под лицензией GPL-3.0, приложение не делает сетевых запросов, не записывает нажатия на диск и не загружает сторонние плагины — это легко проверить в репозитории самостоятельно или с помощью ИИ-агента.
        open: true
      - question: Обязательно ли учить карту Left Hand Control, чтобы пользоваться Tecloid?
        answer: Совсем нет. Tecloid — универсальный клавиатурный маппер. Вы можете создать чистую карту за пару секунд, переназначить всего две-три неудобные клавиши или подсмотреть в LHC только отдельные идеи (например, слой символов или меню сниппетов).
      - question: Какие окружения рабочего стола Linux поддерживаются?
        answer: Официально проверены и поддерживаются <strong>KDE Plasma 6 на Wayland</strong> (основная платформа, прямой ввод UTF-8 через EIS с KWin 6.8+), <strong>GNOME 46+ на Wayland</strong> (с комплектным расширением Tecloid) и <strong>Cinnamon на X11</strong> (Linux Mint). Базовый перехват клавиш через <code>evdev</code>/<code>uinput</code> работает почти везде — подробности смотрите в <a href="/ru/doc/linux-support">матрице дистрибутивов и окружений</a>.
      - question: Какие особенности есть у версии для Windows 11 и что с macOS?
        answer: На Windows 11 работают слои, триггеры, макросы, ввод Unicode-текста, условия по окну и языку, а также попапы; при этом перехват действует сразу на все клавиатуры сеанса (без выбора отдельного USB-устройства) и не работает в окнах с правами администратора без запуска от имени администратора. Поддержка macOS в текущий релиз не входит и рассматривается на будущее.
    actions:
      - text: Быстрый старт после установки
        link: /ru/doc/getting-started
        variant: alt
      - text: Решение проблем
        link: /ru/doc/troubleshooting
        variant: ghost

  - type: cta
    variant: card
    bg: brand
    surface: soft
    id: cta
    title: Настройте клавиатуру один раз — и работайте с комфортом везде
    text: Скачайте Tecloid, попробуйте готовый слой символов или соберите свою карту клавиш за пару минут.
    note: Бесплатно и с открытым исходным кодом · GPL-3.0-or-later
    actions:
      - text: Скачать релиз
        link: https://github.com/bozonx/tecloid/releases
      - text: Открыть документацию
        link: /ru/doc
        variant: alt
---
