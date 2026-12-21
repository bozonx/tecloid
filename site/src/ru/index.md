---
title: Tecloid
layout: landing
description: Клавиатурный маппер со слоями, макросами, всплывающими меню и кроссплатформенными картами клавиш для Linux и Windows.

blocks:
  - type: hero
    variant: centered
    padding: lg
    glow: true
    eyebrow: Клавиатурный маппер · Linux и Windows
    title: 'Tecloid — <span class="ln-accent">пульт управления</span> компьютером с клавиатуры'
    text: Переназначение клавиш, слои, макросы, ввод любых символов, эмодзи и сниппетов. Работает с обычными клавиатурами и мышками, настраивается в нативном интерфейсе и переносится между ОС.
    note: Открытый исходный код (GPL-3.0) · без сети, телеметрии и логов нажатий
    actions:
      - text: Скачать
        link: /ru/doc/installation
        variant: brand
      - text: Документация
        link: /ru/doc
        variant: alt
      - text: GitHub
        link: https://github.com/bozonx/tecloid
        variant: ghost
        icon: fa6-brands:github

  - type: stats
    bg: inverse
    cols: 4
    items:
      - value: '0'
        label: Сетевых запросов
        text: без телеметрии и логов нажатий
      - value: Linux + Win
        label: Платформы
        text: KDE, GNOME, Cinnamon и Windows 11
      - value: '21 / 5'
        label: Языков и тем
        text: включая E-ink и высокий контраст
      - value: Rust + Slint
        label: Нативный стек
        text: лёгкий интерфейс и минимальная задержка

  - type: features
    id: features
    align: center
    eyebrow: Возможности
    title: Всё, что нужно для работы с клавиатурой
    text: Tecloid объединяет гибкость системного маппера, удобство графического интерфейса и инструменты для ежедневной продуктивности.
    cols: 3
    items:
      - icon: fa6-solid:layer-group
        title: Слои и гибкие триггеры
        text: Одиночное и двойное нажатие, удержание, долгое удержание, аккорды и тонкая настройка распознавания tap/hold.
      - icon: fa6-solid:language
        title: Символы без привязки к раскладке
        text: Точка, запятая, скобки и спецсимволы всегда на одних и тех же клавишах в любом языке — в том числе на Wayland.
      - icon: fa6-solid:bolt
        title: Попапы эмодзи и быстрых действий
        text: Визуальный выбор эмодзи, символов, текстовых сниппетов и системных команд с клавиатуры или мышкой.
      - icon: fa6-solid:sliders
        title: Контекстные правила
        text: Автоматическое переключение карт и правил по активному окну, заголовку, языковой раскладке и игровому режиму.
      - icon: fa6-solid:keyboard
        title: Встроенные текстовые макросы
        text: Копирование, вырезание и замена строк и слов в любом редакторе или браузере, плюс единые Ctrl+C и Ctrl+V в терминалах Linux.
      - icon: fa6-solid:file-code
        title: Кроссплатформенные карты
        text: Один файл карты клавиш в JSON даёт одинаковый опыт на Linux и Windows, на ноутбуке и на настольном ПК.

  - type: tabs
    id: highlights
    bg: soft
    variant: side
    align: center
    eyebrow: Ключевые идеи
    title: Больше, чем просто переназначение клавиш
    text: Tecloid задуман не только как универсальный маппер, но и как платформа для переосмысления работы за компьютером.
    items:
      - label: Left Hand Control
        icon: fa6-solid:hand
        badge: Авторская карта клавиш
        title: Всё управление — под левой рукой
        text: Встроенная карта Left Hand Control (LHC) переносит шорткаты, слои редактирования, символы и управление рабочими столами на левую сторону клавиатуры. Правая рука остаётся на мышке и переносится на клавиатуру только для набора текста.
        bullets:
          - Не более двух клавиш в любом сочетании — без неудобных «акробатических» комбинаций
          - Совместима со слепой печатью, Dvorak, Colemak и любыми языковыми раскладками
          - Пологая кривая обучения — можно осваивать постепенно, слой за слоем
        actions:
          - text: О карте Left Hand Control
            link: /ru/doc/lhc
            variant: brand
          - text: План изучения
            link: /ru/doc/lhc-recommendations
            variant: alt
      - label: Попапы и MarkEmo
        icon: fa6-solid:face-smile
        badge: Визуальные меню
        title: Эмодзи, сниппеты и быстрые действия без заучивания
        text: Всплывающие меню Tecloid открываются поверх активного окна и вставляют выбранный символ, сниппет или команду туда, где стоял курсор. Элементы выбираются клавишами под левой рукой или мышкой.
        bullets:
          - Быстрая вставка частых фраз и промптов для ИИ в пару нажатий
          - Готовая страница для метода MarkEmo — 15 семантических эмодзи для вычитки текстов и списков задач
          - Единое меню системных действий (громкость, яркость, микрофон, буфер обмена) на разных ОС
        actions:
          - text: Меню эмодзи
            link: /ru/doc/emoji
            variant: alt
          - text: Метод MarkEmo
            link: /ru/doc/markemo
            variant: alt
          - text: Быстрые действия
            link: /ru/doc/quick-actions
            variant: ghost
      - label: Интерфейс и JSON
        icon: fa6-solid:cubes
        badge: Удобство и переносимость
        title: Нативный редактор вместо ручной правки конфигов
        text: Все настройки, библиотека карт, слои, правила и задержки редактируются в лёгком приложении на Rust и Slint. При этом сами карты хранятся в прозрачном версионируемом JSON-формате.
        bullets:
          - Проверка корректности правил прямо в интерфейсе и опубликованные JSON-схемы
          - 21 язык интерфейса и 5 тем оформления, включая E-ink и высокий контраст
          - Удобно хранить карты в Git и делиться ими с другими пользователями
        actions:
          - text: Интерфейс приложения
            link: /ru/doc/interface
            variant: alt
          - text: Свои карты клавиш
            link: /ru/doc/custom-keymap
            variant: ghost

  - type: tabs
    id: scenarios
    variant: top
    align: center
    eyebrow: Сценарии
    title: Для каких задач используют Tecloid
    items:
      - label: Разработка и терминал
        icon: fa6-solid:terminal
        title: Скобки, навигация и терминалы без конфликтов
        text: Символы кода и стрелки навигации всегда под пальцами на домашнем ряду, вне зависимости от текущей языковой раскладки.
        bullets:
          - Открывающие и закрывающие скобки, <code>#</code>, <code>|</code>, <code>&amp;</code> и цифры на отдельном слое
          - Навигация по тексту как в Vim и встроенные макросы для операций со строками
          - Единое копирование и вставка в терминалах Linux через <code>sys:paste</code> без <code>Ctrl+Shift+V</code>
        actions:
          - text: Справочник действий
            link: /ru/doc/action-reference
            variant: alt
      - label: Тексты и заметки
        icon: fa6-solid:pen-nib
        title: Редактирование уровня IDE в любом поле ввода
        text: Встроенные макросы работают в браузере, мессенджерах и заметках так же, как в профессиональном редакторе.
        bullets:
          - Вырезание, копирование и замена части строки слева или справа от курсора в одно нажатие
          - Правила по языковой раскладке — например, удобная <code>ё</code> в русской или типографский апостроф <code>’</code> в английской
          - Быстрая вставка текстовых сниппетов и семантических меток MarkEmo
        actions:
          - text: Текстовые сниппеты
            link: /ru/doc/snippets
            variant: alt
      - label: Управление ОС
        icon: fa6-solid:desktop
        title: Скрытые возможности рабочего стола в одно нажатие
        text: Виртуальные рабочие столы, тайлинг окон и прямое переключение нужного языка ввода становятся естественной частью работы.
        bullets:
          - Переход на конкретный рабочий стол и перенос активного окна между столами
          - Прямое переключение на 1-ю, 2-ю или 3-ю раскладку вместо циклического перебора
          - Управление громкостью, яркостью, микрофоном, скриншотами и историей буфера обмена
        actions:
          - text: Поддержка Linux
            link: /ru/doc/linux-support
            variant: alt
      - label: Приложения и игры
        icon: fa6-solid:gamepad
        title: Свои правила для каждой программы
        text: Tecloid отслеживает активное окно и сам переключает нужную карту клавиш — или отключает лишние слои во время игры.
        bullets:
          - Автоматический выбор карты по имени приложения и заголовку окна
          - Перенос неудобных шорткатов IDE, DAW и графических редакторов под левую руку
          - Экспериментальное определение игрового режима (Steam, Lutris, Heroic, GameMode, fullscreen)
        actions:
          - text: Карты клавиш
            link: /ru/doc/keymaps
            variant: alt

  - type: compare
    id: compare
    bg: soft
    align: center
    eyebrow: Сравнение
    title: Чем Tecloid отличается от других мапперов
    text: Все ключевые возможности в одном приложении — без привязки к прошивке клавиатуры и без костылей для ввода символов на Wayland.
    rowsLabel: Возможность
    note: Сравнение основано на стандартных возможностях инструментов из коробки.
    columns:
      - title: Tecloid
        text: Универсальный маппер с UI
        featured: true
        badge: Выбор
      - title: Vial / QMK
        text: Прошивка клавиатуры
      - title: KMonad / Kanata
        text: Консольные мапперы
    rows:
      - group: Оборудование
        label: Обычные клавиатуры и ноутбуки
        values: [true, false, true]
      - group: Оборудование
        label: Кнопки мыши и доп. устройства
        values: [true, false, Частично]
      - group: Возможности
        label: Графический интерфейс настройки
        values: [true, true, false]
      - group: Возможности
        label: Ввод произвольных UTF-символов и эмодзи
        values: [true, false, Через внешние утилиты]
      - group: Возможности
        label: Всплывающие меню эмодзи и быстрых действий
        values: [true, false, false]
      - group: Возможности
        label: Условия по языковой раскладке и активному окну
        values: [true, false, false]
      - group: Платформы
        label: Символы на Wayland независимо от раскладки
        values: [true, false, Проблемы с точкой/запятой]
      - group: Платформы
        label: Кроссплатформенные карты (Linux + Windows)
        values: [true, true, Частично]

  - type: bento
    id: security
    align: center
    eyebrow: Безопасность и архитектура
    title: Приватность по дизайну
    text: Клавиатурный маппер работает на низком уровне ввода, поэтому открытость и минимальные полномочия — базовый принцип Tecloid.
    cols: 3
    items:
      - icon: fa6-solid:shield-halved
        title: Ноль сетевых запросов и ноль логов нажатий
        text: Открытый исходный код под лицензией GPL-3.0. В Tecloid нет телеметрии, нет встроенного ИИ, нет системы плагинов и нет лог-файлов — приложение читает и записывает только ваши настройки и карты клавиш.
        span: 2
      - icon: fa6-solid:microchip
        title: Нативный Linux
        text: Перехват через evdev/uinput, права через logind uaccess без добавления в группу input и нативные layer-shell попапы на Wayland.
      - icon: fa6-solid:box-archive
        title: Стабильный формат данных
        text: Версионируемые JSON-файлы и автоматические резервные копии при миграции. Обновление и удаление программы не трогают ваши карты.
      - icon: fa6-solid:keyboard
        title: Любые клавиатуры и мыши
        text: Работает с клавиатурами ноутбуков, полноразмерными, компактными и сплит-клавиатурами, а также с дополнительными кнопками мыши.
        span: 2

  - type: code
    id: install
    bg: soft
    align: center
    eyebrow: Установка
    title: Готовые пакеты для Linux и Windows
    text: Пакеты .deb и .rpm автоматически настраивают доступ к устройствам ввода — после установки всё работает сразу без перезагрузки.
    items:
      - label: Debian / Ubuntu / Mint
        lang: bash
        code: sudo apt install ./tecloid_*.deb
        caption: Поддерживаются Debian, Ubuntu, Kubuntu, Linux Mint, Pop!_OS, KDE neon и производные.
      - label: Fedora
        lang: bash
        code: sudo dnf install ./tecloid-*.rpm
        caption: Права доступа к /dev/uinput настраиваются автоматически.
      - label: openSUSE
        lang: bash
        code: sudo zypper install ./tecloid-*.rpm
      - label: Arch / архив
        lang: bash
        code: |
          ./install-linux.sh
          ./install-linux.sh permissions
        caption: Установка в ~/.local без sudo; команда permissions один раз добавит правило udev.
      - label: Windows
        lang: text
        code: Распакуйте ZIP-архив из GitHub Releases и запустите tecloid.exe
        caption: Портативная сборка для Windows 11 (требуется Visual C++ Redistributable v14 x64).
    actions:
      - text: Скачать последний релиз
        link: https://github.com/bozonx/tecloid/releases
        variant: brand
      - text: Подробная инструкция по установке
        link: /ru/doc/installation
        variant: alt

  - type: steps
    id: start
    align: center
    eyebrow: Старт
    title: Как начать за 5 минут
    variant: row
    items:
      - title: Установите Tecloid
        text: Скачайте пакет для вашего дистрибутива Linux или портативный архив для Windows.
      - title: Выберите карту клавиш
        text: Включите готовую карту Left Hand Control или создайте свою с нуля в редакторе.
      - title: Начните с малого
        text: Попробуйте пару действий — например, слой символов, копирование/вставку или меню эмодзи.
      - title: Подстройте под себя
        text: Добавьте сниппеты, быстрые действия и автопереключение карт для любимых приложений.

  - type: collection
    id: docs
    bg: soft
    align: center
    eyebrow: Документация
    title: С чего начать чтение
    cols: 4
    items:
      - title: Быстрый старт
        text: Первый запуск, выбор устройств и проверка работы слоёв.
        tags: [Гайд]
        link: /ru/doc/getting-started
        linkText: Открыть
      - title: Left Hand Control
        text: Подробный разбор всех слоёв и принципов авторской карты клавиш.
        tags: [Методика]
        link: /ru/doc/lhc
        linkText: Изучить
      - title: Метод MarkEmo
        text: 15 семантических эмодзи для вычитки текстов и управления списками задач.
        tags: [Тексты, Задачи]
        link: /ru/doc/markemo
        linkText: Читать
      - title: Поддержка Linux
        text: Матрица проверенных дистрибутивов, Wayland, X11 и окружений рабочего стола.
        tags: [Linux]
        link: /ru/doc/linux-support
        linkText: Смотреть

  - type: faq
    id: faq
    align: center
    eyebrow: FAQ
    title: Частые вопросы
    exclusive: true
    items:
      - question: Это безопасно? Почему антивирусы иногда настороженно относятся к мапперам?
        answer: Любой маппер перехватывает ввод с клавиатуры, поэтому защитные системы могут проверять его строже обычных программ. Исходный код Tecloid полностью открыт на GitHub, программа не делает сетевых запросов, не ведёт логов нажатий и не поддерживает плагины — это можно проверить напрямую в репозитории.
        open: true
      - question: Обязательно ли учить карту Left Hand Control?
        answer: Нет. Tecloid — универсальный клавиатурный маппер. Вы можете создать свою карту с нуля, переназначить всего пару клавиш или брать из LHC только отдельные слои и идеи.
      - question: Какие окружения Linux поддерживаются?
        answer: Проверены и поддерживаются <strong>KDE Plasma 6 на Wayland</strong>, <strong>GNOME на Wayland</strong> (с комплектным расширением) и <strong>Cinnamon на X11</strong> (Linux Mint), а также другие окружения на X11. Подробная матрица — на странице <a href="/ru/doc/linux-support">поддержки дистрибутивов Linux</a>.
      - question: Поддерживается ли macOS?
        answer: Пока нет — в текущем релизе поддерживаются Linux и Windows 11. Поддержка macOS рассматривается на будущее.
      - question: Сохранятся ли мои карты клавиш при обновлении или удалении?
        answer: Да. Формат конфигурации и карт клавиш версионируется, а обновление или удаление Tecloid никогда не удаляет пользовательские настройки и карты.
    actions:
      - text: Решение проблем
        link: /ru/doc/troubleshooting
        variant: alt
      - text: Все разделы документации
        link: /ru/doc
        variant: ghost

  - type: cta
    variant: banner
    bg: brand
    title: Настройте клавиатуру один раз — и работайте одинаково везде
    text: Установите Tecloid, попробуйте готовые слои и соберите свой идеальный пульт управления компьютером.
    note: Бесплатно и с открытым исходным кодом · GPL-3.0-or-later
    actions:
      - text: Установить Tecloid
        link: /ru/doc/installation
      - text: Читать документацию
        link: /ru/doc
        variant: alt
---
