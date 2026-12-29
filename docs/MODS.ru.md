# Как добавить мод в Smooth Creative Relab

[English](MODS.en.md) · [Предложить идею](https://github.com/upe4d/smooth/issues/new?template=mod-ru.md) · [Список предложений](https://github.com/upe4d/smooth/issues)

Мод в этом форке — функция, встроенная в исходный код Smooth. У неё есть свой переключатель. Для установки новой функции нужна сборка программы. Загрузчика сторонних DLL в этом процессе нет.

Можно начать с идеи. Расскажите, кому она поможет, опишите один сценарий и приложите эскиз, если он есть. Если уже написали код, открывайте PR сразу. Пишите по-русски или по-английски.

## 1. Подготовьте рабочую копию

Нажмите [Fork](https://github.com/upe4d/smooth/fork). В PowerShell укажите адрес **своей** копии. Если у вас уже есть форк оригинального Smooth, используйте его. Создайте ветку от актуальной версии Creative Relab.

```powershell
git clone https://github.com/YOUR-LOGIN/smooth.git
cd smooth
git remote add relab https://github.com/upe4d/smooth.git
git fetch relab main
git switch -c mod/my-feature relab/main
```

Для сборки под Windows x64 установите [Rust](https://rustup.rs/) и Visual Studio Build Tools с компонентами C++ и Windows SDK. [Скрипт сборки](../crates/shell/build.rs) также использует компилятор C# и библиотеки WPF из .NET Framework 4.x. Проверьте их наличие.

```powershell
$net = "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319"
Get-Item "$net\csc.exe", "$net\WPF\UIAutomationClient.dll", "$net\WPF\UIAutomationTypes.dll", "$net\WPF\WindowsBase.dll"
rustup component add rustfmt clippy
```

## 2. Попробуйте пример «Скрыть дату»

Этот шаг необязателен. В чистой ветке примените [учебный патч](examples/hide-date.patch). Он добавляет переключатель в **Моды → Панель** и оставляет часы и календарь доступными. Если проверка патча сообщает о конфликте, остановитесь и сравните код с текущей веткой.

```powershell
git apply --check docs/examples/hide-date.patch
if ($LASTEXITCODE -eq 0) { git apply docs/examples/hide-date.patch }
cargo test -p smooth-core --locked hide_date_is_opt_in
cargo build -p smooth-shell --profile fast --locked
```

Закройте запущенную копию Smooth через «Выйти». Для теста откройте отдельное окно PowerShell и задайте временную папку настроек только в этом окне. Режим `--try` оставляет панель Windows на месте.

```powershell
$env:SMOOTH_HOME = Join-Path $env:TEMP ("smooth-mod-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $env:SMOOTH_HOME
.\target\fast\smooth.exe --try
```

Щёлкните панель правой кнопкой и откройте **Моды → Панель → Скрыть дату**. Дата должна исчезнуть вместе с отступом, часы должны по-прежнему открывать календарь. Перезапустите тестовую сборку в том же окне и проверьте, что выбор сохранился. Выключите опцию и убедитесь, что дата вернулась.

Завершите тестовую сборку. Чтобы убрать только пример перед началом своей работы, выполните команды ниже. Если первая проверка не прошла, проверьте `git diff` и не отменяйте свои изменения.

```powershell
git apply --check -R docs/examples/hide-date.patch
if ($LASTEXITCODE -eq 0) { git apply -R docs/examples/hide-date.patch }
git status --short
```

![Пример переключателя «Скрыть дату» в разделе «Панель»](examples/hide-date-ru.png)

## 3. Добавьте свою функцию

1. В [Relab](../crates/core/src/relab.rs) добавьте именованное поле и значение по умолчанию в `Default`. Для новой функции используйте `false`, чтобы после обновления поведение осталось привычным. Проверьте загрузку старого профиля и сохранение нового значения.
2. В [настройках](../crates/shell/src/views/settings.rs) добавьте `l.toggle` с подписями на русском и английском. Для сетки «Функции» проверьте [список и размеры групп](../crates/shell/src/views/settings/relab.rs). Лишняя строка может не поместиться в окно. Для общих строк Smooth используйте `tr` и правила перевода из [CONTRIBUTING](../CONTRIBUTING.md#languages).
3. Проверяйте флаг рядом с поведением функции. В примере это [отрисовка панели](../crates/shell/src/views/bar.rs). При отключении освобождайте горячие клавиши и останавливайте свои фоновые задачи.
4. Храните настройки мода через [штатный профиль](../crates/core/src/profile.rs) в `relab.toml`. Сохраняйте общие настройки `config.toml` и совместимость с оригинальной программой.

## 4. Проверьте изменения и откройте PR

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
cargo build -p smooth-shell --profile fast --locked
.\target\fast\smooth.exe --render settings-modbar mod-ru.png ru
.\target\fast\smooth.exe --render settings-modbar mod-en.png en light
```

Для другого раздела подставьте его имя, например `settings-modcolors`. Рендер использует демонстрационные данные. Проверьте и настоящее поведение. Например, `--try` не запускает помощник умной раскладки. Если проверку провести не удалось, укажите это в PR. Уберите из снимков личные данные.

```powershell
git status --short
git add -p
git diff --cached --check
git commit -m "Describe the mod and its purpose"
git push -u origin mod/my-feature
```

Новые файлы добавьте отдельно через `git add путь-к-файлу` перед коммитом. Не включайте личные профили, ключи, EXE и папку `target`.

Откройте [сравнение веток](https://github.com/upe4d/smooth/compare) и выберите **compare across forks**.

| GitHub | Что выбрать |
| --- | --- |
| Base repository / base | **upe4d/smooth** / **main** |
| Head repository / compare | **YOUR-LOGIN/smooth** / **mod/my-feature** |

Один PR — одна функция. Опишите сценарий, способ отключения и результаты проверок. Если работа ещё идёт, выберите **Draft**. Мы обсудим изменения в форке. Передача в оригинальный Smooth возможна отдельным PR и зависит от решения его автора. См. [лицензии](../CONTRIBUTING.md#licence).
