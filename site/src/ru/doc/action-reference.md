---
title: Справочник действий
description: Полный список встроенных макросов, действий Tecloid и системных действий с их идентификаторами.
---
# Справочник действий

Здесь собраны все действия из категорий **Встроенные макросы**, **Tecloid** и **Системные действия** окна выбора действия. В первой колонке — значение, которое записывается в поле **Действие** и в файл карты клавиш. Во второй — название, под которым действие показано в окне выбора действий.

::: info ℹ️
Описание категорий и окна выбора действий смотрите на странице [Действия](./actions). Клавиши и сочетания описаны на странице [Коды клавиш, модификаторы и сочетания](./key-codes). Действия категорий **KDE** и **XDG** берутся из системы, поэтому их здесь нет.
:::

## Встроенные макросы

Префикс `builtin:`. Макросы для редактирования текста. Они работают в любых ОС, браузерах и текстовых редакторах, потому что используют стандартные клавиши редакторов и текстовых полей.

| Действие | Название в окне выбора |
| --- | --- |
| `builtin:insertEmptyLineAbove` | Пустая строка выше |
| `builtin:goToNextLineEnd` | В конец следующей строки |
| `builtin:goToPreviousLineEnd` | В конец предыдущей строки |
| `builtin:goTo5LinesUp` | Вверх на 5 строк |
| `builtin:duplicateLine` | Дублировать строку |
| `builtin:insertSpaceAfterNextChar` | Пробел после следующего символа |
| `builtin:insertEmptyLineBelow` | Пустая строка ниже |
| `builtin:cutWord` | Вырезать слово под курсором |
| `builtin:copyWord` | Копировать слово под курсором |
| `builtin:pasteOnNewLineAbove` | Вставить строкой выше |
| `builtin:replaceWordWithClipboard` | Заменить слово из буфера обмена |
| `builtin:goToNextLineStart` | В начало следующей строки |
| `builtin:goToPreviousLineStart` | В начало предыдущей строки |
| `builtin:goTo5LinesDown` | Вниз на 5 строк |
| `builtin:pasteOnNewLineBelow` | Вставить строкой ниже |
| `builtin:cutToLineStart` | Вырезать до начала строки |
| `builtin:cutToLineEnd` | Вырезать до конца строки |
| `builtin:cutLineText` | Вырезать текст строки |
| `builtin:cutLine` | Вырезать строку целиком |
| `builtin:select5LinesUp` | Выделить 5 строк вверх |
| `builtin:copyToLineStart` | Копировать до начала строки |
| `builtin:copyToLineEnd` | Копировать до конца строки |
| `builtin:copyLineText` | Копировать текст строки |
| `builtin:selectLineText` | Выделить текст строки |
| `builtin:selectWord` | Выделить слово под курсором |
| `builtin:replaceToLineStartWithClipboard` | Заменить до начала строки из буфера обмена |
| `builtin:replaceToLineEndWithClipboard` | Заменить до конца строки из буфера обмена |
| `builtin:replaceLineTextWithClipboard` | Заменить текст строки из буфера обмена |
| `builtin:select5LinesDown` | Выделить 5 строк вниз |

## Tecloid

Префикс `app:`. Символ N означает номер страницы меню или [позиция карты клавиш в библиотеке](./keymaps#switch-by-key). 

| Действие | Название в окне выбора |
| --- | --- |
| `app:showEmojiMenuN` | Показать страницу N меню emoji и символов |
| `app:showEmojiMenuRecent` | Показать меню emoji и символов на последней открытой странице |
| `app:showQuickMenuN` | Показать страницу N быстрого меню действий |
| `app:showQuickMenuRecent` | Показать быстрое меню действий на последней открытой странице |
| `app:activateKeymapN` | Активировать Keymap N |
| `app:showSettings` | Показать окно настроек |

## Системные действия

Префикс `sys:`. Tecloid выполняет эти действия через системные команды или сочетания клавиш. Если Tecloid определяет, что действие недоступно в текущем окружении, под его названием в окне выбора появляется предупреждение.

::: info ℹ️
В таблице указаны ограничения для Windows, KDE Plasma, GNOME, Cinnamon и других окружений с универсальным бэкендом X11 (например, Xfce и MATE). Поддержка в других окружениях Wayland может отличаться. В macOS перехват клавиатуры пока недоступен. Подробнее на страницах [Установка](./installation) и [Поддержка Linux](./linux-support).
:::

| Действие | Название в окне выбора | Ограничения |
| --- | --- | --- |
| `sys:copy` | Копировать | |
| `sys:cut` | Вырезать | |
| `sys:paste` | Вставить | |
| `sys:undo` | Отменить | |
| `sys:redo` | Повторить | |
| `sys:selectAll` | Выделить всё | |
| `sys:toggleComment` | Закомментировать/раскомментировать | |
| `sys:moveWordLeft` | Перейти к предыдущему слову | |
| `sys:moveWordRight` | Перейти к следующему слову | |
| `sys:selectWordLeft` | Выделить до предыдущего слова | |
| `sys:selectWordRight` | Выделить до следующего слова | |
| `sys:deleteWordBackward` | Удалить предыдущее слово | |
| `sys:deleteWordForward` | Удалить следующее слово | |
| `sys:moveToDocumentStart` | Перейти в начало документа | |
| `sys:moveToDocumentEnd` | Перейти в конец документа | |
| `sys:switchWindow` | Переключить окно | |
| `sys:closeWindow` | Закрыть окно | |
| `sys:minimizeWindow` | Свернуть окно | |
| `sys:maximizeWindow` | Развернуть окно | |
| `sys:maximizeWindowVertically` | Развернуть окно по вертикали | |
| `sys:maximizeWindowHorizontally` | Развернуть окно по горизонтали | |
| `sys:tileWindowLeft` | Прикрепить окно слева | Недоступно с универсальным бэкендом X11. |
| `sys:tileWindowRight` | Прикрепить окно справа | Недоступно с универсальным бэкендом X11. |
| `sys:tileWindowTop` | Прикрепить окно сверху | Недоступно в GNOME. Недоступно с универсальным бэкендом X11. |
| `sys:tileWindowBottom` | Прикрепить окно снизу | Недоступно в GNOME. Недоступно с универсальным бэкендом X11. |
| `sys:keepWindowAbove` | Окно поверх остальных | |
| `sys:moveWindowToNextDesktop` | Переместить окно на следующий рабочий стол | Недоступно в Windows. |
| `sys:showOverview` | Обзор окон | Недоступно с универсальным бэкендом X11. |
| `sys:showAppLauncher` | Открыть меню запуска приложений | Недоступно с универсальным бэкендом X11. |
| `sys:showClipboardHistory` | Показать историю буфера обмена | В GNOME, Cinnamon и с универсальным бэкендом X11 нужен менеджер буфера обмена, назначенный на Super+V. |
| `sys:turnOffScreen` | Выключить экран | |
| `sys:switchToDesktopN` (N = 1…4) | Переключиться на рабочий стол N | Недоступно в Windows. |
| `sys:switchToKeyboardLayoutN` (N = 1…10) | Переключить раскладку клавиатуры на N | В Cinnamon и с универсальным бэкендом X11 доступны только раскладки 1–4. |
| `sys:activateTaskManagerEntryN` (N = 1…10) | Активировать задачу N на панели задач | Недоступно в Cinnamon и с универсальным бэкендом X11. В GNOME доступны только позиции 1–9. |


::: info ℹ️ Редактирование текста в терминалах  
Действия редактирования учитывают активное окно и раскладку. В терминалах Linux они используют варианты с `Ctrl+Shift` (например, `sys:copy` посылает `Ctrl+Shift+C`, а в Konsole и Yakuake — `Ctrl+Insert`), а в терминалах Windows копирование идёт через `Ctrl+Insert`. `sys:undo`, `sys:redo` и `sys:toggleComment` в терминале ничего не делают: их обычные сочетания там управляют самим терминалом.  
:::