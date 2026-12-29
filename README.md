# <img src="crates/shell/res/brand-avatar.png" width="40" alt="Creative Relab"> Smooth · Creative Relab

[Другие программы Creative Relab](https://tools.crrl.ru/software/)

[Скачать мод для Windows x64](https://github.com/upe4d/smooth/releases/tag/relab-0.6.0-mods.1.5.0) · [Инструкция](docs/CREATIVE_RELAB.md) · [English guide](docs/layout-flags-app-priority.md) · [Авторы идей и кода](docs/MOD_CREDITS.md)

## 1.5.0 · Умная раскладка и Мультитул / Smart layout and Multitool

**Умная раскладка.** Исправили запуск помощника после обновления. Он оставляет без изменений `.kz`, `index.html` и `test.tar.gz`, а следующее слово снова проверяет. Автозамена работает в поддерживаемых полях Windows при включённом модуле RU/EN.

**Моды → Мультитул.** Выберите инструменты для окна отдельно от избранного в Пуске.

- **Валюты.** Выберите любую пару из списка Банка России. Под ответом виден курс, над формой — дата. Для расчёта по курсу своего банка нажмите «Свой курс».
- **Передать картинку.** Вставьте изображение через Ctrl+V или перетащите файл. Проверьте превью и нажмите «Создать ссылку». Она действует пять минут.
- **Заметка по ссылке.** Можно задать пароль и срок хранения. Передавайте пароль отдельно. Если сокращатель недоступен, используйте полную ссылку.
- **Справочник кода.** Откройте отдельное окно и выберите русский, английский или оба языка. Убрали отдельный «Блокнот» и обновили прокрутку меню.

![Курс валют и дата обновления](docs/desk-rates-150.jpg)

**English.** The RU/EN helper now starts correctly after upgrades and skips domain suffixes and filenames such as `.kz` and `index.html`. In **Mods → Multitool**, pick tools independently of Start favourites. Convert between currencies using dated Bank of Russia rates or a custom rate. Paste an image and create a five-minute link. Share notes with an optional password and expiry. Send the password separately. The code reference opens in its own window with Russian, English and bilingual views.

![Note editor with password and expiry](docs/desk-notes-150.jpg)

[Предложить мод или обсудить обновление / Discuss the release](https://github.com/upe4d/smooth/discussions)

## 1.4.0 · Отдельное окно Мультитула / Multitool window

Откройте **Моды → Мультитул**, включите окно и выберите инструменты. Щёлкните правой кнопкой по панели и нажмите **Мультитул** под «Модами». Перетащите окно за заголовок, измените размер или включите «Поверх окон». Избранное в Пуске настраивается отдельно.

**Пример.** Выберите «Конвертер единиц», введите 100, выберите сантиметры и метры. Нажмите «Копировать», чтобы забрать ответ.

![100 сантиметров в метрах](docs/desk-ru.jpg)

**English.** Enable the window under **Mods → Multitool**, pick your tools, then right-click the bar and choose **Multitool**. Use RU or EN to switch languages. Start favourites are independent. The window requires Microsoft Edge WebView2 Runtime.

![Reclip video and audio](docs/desk-reclip.jpg)


Reclip, короткие ссылки и заметки по ссылке требуют интернета. Reclip получает адрес видео при нажатии «Скачать». Ссылку на заметку передавайте только тем, кому разрешаете её читать. С версии 1.5.0 курс загружается автоматически.

Reclip, short links and shared notes require an internet connection. Clicking Download sends the video URL to Reclip. Without a password, anyone with the link can read the note. Version 1.5.0 fetches rates automatically.

## 1.3.0 · Мультитул / Multitool

**Как посчитать.** Откройте Пуск Smooth. Введите `1 км`, выберите нужную строку и нажмите Enter. Ответ скопируется. Можно сразу написать `1 км в милях` или `100 см в метры`. Для площади укажите квадратные единицы с обеих сторон, например `100 кв м в кв см`. Если расчёты выключены, откройте **Моды → Мультитул** и прокрутите до «Длина, площадь и вес».

![Варианты для одного километра](docs/multi-search-choices.png)

**Как выбрать сайты.** В разделе **Моды → Мультитул** нажмите «В избранное» справа на карточке. Введите `мультитул` в Пуске Smooth. Щёлкните по названию сайта, чтобы открыть его в браузере. Кнопка «Открыть сайт» работает и без добавления в избранное.

![Мультитул и выбор сайтов](docs/multi-ru.png)
![Избранные сайты в Пуске](docs/multi-search-tools.png)

**Как посмотреть другое окно.** Потяните заголовок, чтобы сдвинуть настройки. Нажмите «Поверх окон», чтобы оставить их на экране. Кнопка «−» сворачивает настройки, Alt+Tab возвращает их, крестик закрывает. Пока настройки открыты, Alt+Tab обслуживает Windows. Это относится к настройкам Smooth и модов.

[Мили](docs/multi-search-miles.png) · [Подсказка для площади](docs/multi-bad-area.png) · [Кнопки окна](docs/multi-mod.png)

**English.** In Smooth Start, type `1 km` for several results or `1 km to miles` for one. Enter copies the answer. In **Mods → Multitool**, enable unit conversion and choose favourite websites. Type `multitool` in Start to open them. Drag the settings title, pin the window or minimize and return with Windows Alt+Tab. Website shortcuts open in your browser. The catalog request sends no search terms.

![Multitool in English](docs/multi-en.png)

## Приглашаем разработчиков · Build a mod with us

Хотите изменить поведение панели или добавить свой инструмент? Предложите идею или пришлите мод в **Creative Relab**. Начните с одной функции, которую можно отключить. В руководстве есть рабочий пример «Скрыть дату».

[Предложить мод](https://github.com/upe4d/smooth/issues/new?template=mod-ru.md) · [Инструкция на русском](docs/MODS.ru.md) · [Пример кода](docs/examples/hide-date.patch)

Have an idea for the bar? Build a small, optional feature with us. You can start with a sketch or send a pull request to **upe4d/smooth**. Try the “Hide date” example to see how a setting reaches the bar.

[Propose a mod](https://github.com/upe4d/smooth/issues/new?template=mod-en.md) · [English developer guide](docs/MODS.en.md) · [Browse proposals](https://github.com/upe4d/smooth/issues)

## О сборке · About this fork

Это независимая сборка [Smooth 0.6.0](https://github.com/fursonek/smooth/releases/tag/v0.6.0). Нажмите правой кнопкой на панель и выберите **Моды**. Внутри шесть разделов. В «Функциях» можно по отдельности переключить 14 доработок. В «Панели» настраиваются раскладка, приветствие, буфер и приоритет программ. В «Расположении» выбирается место каждого блока. В «Цветах» можно оформить всю панель или отдельные элементы.

## Mods 1.2.2 · Умная раскладка / Smart layout

В Telegram Desktop проверены оба направления в поиске и пустом черновике «Избранного». Набор `ghbdtn vbh` даёт «привет мир», а `руддщ цщкдв` даёт «hello world». Для замены оставьте курсор в поле и сделайте короткую паузу.

**Моды → Умная раскладка** исправляет текст в поддерживаемых полях Windows. Например, `ghbdtn` превращается в «привет», а `руддщ` в «hello». Включите модуль вручную после установки. Выберите нужные команды и исключения.

| Русский | English |
| --- | --- |
| ![Умная раскладка](docs/images/smart-ru.png) | ![Smart layout](docs/images/smart-en.png) |
| ![Флаги и раскладки](docs/images/mods-bar-ru.png) | ![Keyboard layout indicators](docs/images/mods-bar-en.png) |

> Только для русской ЙЦУКЕН и английской QWERTY. Установите обе раскладки в Windows. Флаги предусмотрены для России, США и Великобритании. Остальные раскладки обозначаются буквами.
>
> Smart layout supports Russian and English only. Enable it under **Mods → Smart layout**. Password fields and unsupported editors are skipped. [Compatibility and shortcuts](docs/layout-flags-app-priority.md).

![Меню «Моды» с четырнадцатью переключателями](docs/images/mods-ru.png)

## Mods 1.1 · Цвета и прозрачность

![Пример панели с синим фоном, зелёным акцентом и жёлтыми часами](docs/images/bar-idle-colors-ru.png)

Откройте **Моды → Цвета**. Выберите «Вся панель», чтобы задать общий фон. Затем выберите **Часы и состояние → Время**, чтобы изменить только цвет часов. Прозрачность от 0 до 100% меняет фон, текст и значки остаются видимыми.

![Редактор цветов с палитрой, каналами RGB и вставкой HEX](docs/images/settings-modcolors-colors-ru.png)

В блоке «Приложения» можно отдельно оформить «Пуск», счётчики уведомлений и отметки активных и открытых программ. Чтобы временно вернуться к стандартной теме, выключите «Свои цвета». Палитра сохранится.

## Что можно включить в «Модах»

В **Моды → Функции** у каждой доработки свой переключатель. В таблице показаны начальные настройки нового профиля.

| Включено сразу | Что изменится |
| --- | --- |
| Умная раскладка | Включите автозамену или используйте ручные команды. |
| Смена раскладки | Щелчок по флагу или буквам меняет язык ввода в активном окне. |
| Счётчики на значках | На значках программ появляются доступные счётчики уведомлений. |
| Папки в «Пуске» | Перетащите один закреплённый значок на другой, чтобы собрать папку. |
| Просмотр буфера | Выберите запись и нажмите пробел, когда строка поиска пуста. |
| Текст со снимков | Нажмите «Скопировать текст» на снимке и выделите слова. Для распознавания нужен языковой пакет OCR Windows. |
| QR для ссылок | Выберите ссылку в буфере, чтобы открыть её на телефоне. Smooth создаёт QR-код на компьютере. |
| Экономия ресурсов | Smooth пропускает лишние перерисовки, когда данные не меняются или блок скрыт. |

| Включается по желанию | Что изменится |
| --- | --- |
| Положение блоков | Блоки можно перетаскивать в левую, центральную или правую часть панели. |
| Значки по рабочим столам | На каждом виртуальном рабочем столе можно закрепить свой набор программ. |
| Готовые загрузки | Завершённую загрузку можно перетащить с панели в нужную папку. |
| Видеокарта | Видны загрузка и память GPU. Дополнительные показания зависят от драйвера. |
| Ответы Codex | Панель сообщает о готовом ответе. Нажатие открывает чат в Codex. |
| Свежие лимиты Codex | Панель запрашивает лимиты через локальный Codex CLI. Нужны вход в аккаунт и доступ к сети. |

## Команды умной раскладки

| Ctrl + Alt + клавиша | Действие |
| --- | --- |
| J | Исправить последнее слово |
| K | Исправить выделение |
| U | Отменить последнюю замену в том же поле в течение 15 секунд |
| T | Транслитерация выделения или слова, например `privet` → «привет» |
| L | Сменить регистр выделения или слова |

[Словарь, исключения и горячие клавиши](docs/CREATIVE_RELAB.md)

## Оригинал и мод на одном компьютере

У версий общий профиль и два разных EXE. Из мода перейдите в **Моды → Панель → Открыть оригинал**. Чтобы вернуться, запустите мод. При переходе одна панель закрывается, затем открывается другая. Обновления из исходного проекта заменяют только `Smooth-Original.exe`. Эта сборка выпускается отдельно.

| Панель и смена версии | Расположение блоков |
| --- | --- |
| ![Переключатели панели и кнопка открытия оригинала](docs/images/mods-bar-ru.png) | ![Выравнивание каждого блока](docs/images/placement-ru.png) |

| Как открыть «Моды» | Обновление оригинала |
| --- | --- |
| ![Пункты «Настройки» и «Моды» в меню панели](docs/images/menu-ru.png) | ![Проверка обновлений оригинального Smooth](docs/images/about-ru.png) |

## Папки и QR-коды

| Папки в «Пуске» | QR для ссылки в буфере |
| --- | --- |
| ![Папка из трёх закреплённых программ](docs/images/folders-ru.png) | ![Код для открытия ссылки на телефоне](docs/images/qr-ru.png) |

## Освобождаем место на панели

**С приветствием.** Приветствие и часы открывают одно окно с календарём. В этом примере на панели помещаются четыре программы.

![Между часами и Пуском видно приветствие, часть программ находится в списке](docs/images/bar-before-ru.png)

**С кнопкой буфера.** Ширина панели та же. Теперь видны все семь программ. Часы открывают календарь, кнопка с планшетом открывает историю буфера, а четыре квадрата рядом с приложениями открывают «Пуск».

![Вместо приветствия видна отдельная кнопка буфера, рядом Пуск и семь программ](docs/images/creative-relab-ru.png)

## Как настроить панель

Откройте **Моды → Панель**. Отключите **«Показывать приветствие»**, если текст отвлекает. Календарь по-прежнему открывается нажатием на время, как привычно в Windows. Уведомления, таймер, музыка и громкость остаются на панели, когда нужны.

**«Буфер обмена»** включается отдельно. Кнопку можно перемещать. Она открывает историю с поиском, как **Win + V** в Smooth. На самой кнопке содержимое не показывается. Настройки хранения записей остаются прежними.

| Без приветствия и кнопки буфера | История буфера с поиском |
| --- | --- |
| ![Панель без приветствия и кнопки буфера](docs/images/bar-idle-ru.png) | ![Панель буфера с вымышленными записями и поиском](docs/images/bar-clips-ru.png) |

### Раскладка клавиатуры

| Флаг | Текст | Скрыть |
| --- | --- | --- |
| ![Российский флаг возле часов](docs/images/bar-flag-ru.png) | ![Буквы EN при английском вводе](docs/images/bar-text-ru.png) | ![Между зарядом и датой нет индикатора и пустого места](docs/images/bar-hidden-ru.png) |

Для русской, американской и британской раскладок есть флаги. Для остальных языков показывается буквенный код. В режиме «Текст» код виден всегда.

### Как поставить программу первой

Откройте **«…»**, нажмите на нужное приложение правой кнопкой и выберите **«Показывать первым на панели»**. Можно и перетащить значок из списка на панель. Прежние закрепления сохраняются. В примере «Терминал» занял первое место, «Проводник» сдвинулся на второе, а Paint остался доступен в списке.

| До | После |
| --- | --- |
| ![Терминал в списке под панелью, Проводник стоит первым](docs/images/bar-apps-before-ru.png) | ![Терминал стоит первым после Пуска, Проводник рядом](docs/images/bar-apps-after-ru.png) |

<img src="docs/images/bar-priority-ru.png" width="270" alt="Команда Показывать первым на панели в контекстном меню">

### Громкость и светлая тема

![Временный регулятор громкости и отдельная кнопка буфера](docs/images/bar-volume-ru.png)

![Светлая тема с буквенным обозначением EN](docs/images/creative-relab-en-light.png)

![Светлая тема меню «Моды» при масштабе 125 %](docs/images/mods-light.png)

Иллюстрации отрисованы самим Smooth с демонстрационными данными. Это экспериментальный форк версии 0.6.0. Кнопка Download в описании оригинала ниже ведёт к официальной сборке без изменений форка.

[Руководство и проверки](docs/CREATIVE_RELAB.md) · [English guide](docs/layout-flags-app-priority.md) · [Предложение разработчикам #1338](https://github.com/fursonek/smooth/pull/1338)

---

<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Smooth</h1>
<p align="center">A shell for Windows 11: a floating bar of glass islands, and one pill that grows into whatever you need.</p>
<p align="center"><a href="https://github.com/fursonek/smooth/releases/latest">Download</a> · <a href="https://discord.gg/ypYdthMUR6">Discord</a> · <a href="CHANGELOG.md">What is new</a></p>

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

Smooth takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **State: 0.6, early.** It runs, and it is careful with your taskbar, but it is young, so expect
> rough edges. `smooth --try` starts it next to the normal taskbar and changes nothing.

<p align="center"><a href="https://discord.gg/ypYdthMUR6"><img src="docs/images/discord.webp" width="100%" alt="Join us on Discord: get help, show your desktop, talk to the people who build it"></a></p>

## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Drag islands and apps to reorder them. Icons grow under the pointer, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, and always in the middle, whatever is on it. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Smooth shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete to close.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it), the Claude app, Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker, night light, and the icons other programs keep in the notification area.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers,
and no movement when Windows is told to show no animations.

**Languages:** English, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Tiếng Việt, Türkçe, Русский, 日本語,
简体中文, 繁體中文 and 한국어. Smooth follows the display language of Windows, or the one you choose under *Settings → General*. A better word
or another language is [a small change](CONTRIBUTING.md#languages).

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Bar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

Turn on *Settings → Bar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

Turn on *Settings → Bar → Islands → Show desktop* for a button in the corner that works like <kbd>Win</kbd>+<kbd>D</kbd>.
Click it to show the desktop and click again to bring your windows back. Drag it along the bar to move it.

To keep a notification-area icon on the bar, open quick settings and choose *Pin icons* beside *In the background*.
You can also use *Settings → Bar → Tray icons*. Pinned icons appear together while their apps are running.
Drag the group to move it. When space runs out, select the count to see the rest in quick settings.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.

## Getting it

Download `smooth.exe` from the [latest release](https://github.com/fursonek/smooth/releases/latest). It is one file:

```
smooth.exe --try        beside the Windows taskbar, no keys taken
smooth.exe              the real thing
smooth.exe --install    copies it to your programs, with a shortcut
```

The file is not signed, so Windows may warn about it the first time. To build it yourself, get [Rust](https://rustup.rs) and the
Visual Studio C++ build tools, and run `cargo build --release`; the program is then in `target\release`.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it, with everything it added elsewhere. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\Smooth`; `config.toml` can be edited by hand. They are only deleted if you say so.

Needs Windows 11 on x64. So far it has run on one build of Windows, 26300.

**Updates** come from inside. When there is a new version, the pill says so; a click shows what is new, and *Update now* brings
it. Smooth is back within a second or two, with the timer still running. If the new version does not start, the old one takes its place
again. Nothing is installed without that click, and *Settings → About* has a switch to stop looking.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 4.2 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. One thing is on from the start, and can be switched off under *Settings → About*: a few times a
day Smooth asks GitHub whether there is a new version. GitHub sees what it sees of every visitor, an address and the name of the program. Everything
else talks to the network only once you switch it on:

| | |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/fursonek/smooth/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any |

Login codes are found by looking at notifications on your computer, stay there, and are never written to the disk unless you
pin one. The clipboard list, pictures included, is a folder on your computer and nothing else. It can be switched off, and
leaves out what password managers mark as private. AI plan limits come from files T3 Code, the Claude app and Codex keep on
your computer and from the status line of Claude Code, which you can connect and disconnect in the settings; Smooth never
signs in anywhere for them. The pictures of people in notifications come from the list of notifications Windows keeps, which
is only read while the home panel, the pill or login codes need it.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
