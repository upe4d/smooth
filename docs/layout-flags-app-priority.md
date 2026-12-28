# Smooth Creative Relab for Windows x64

[Download the fork](https://github.com/upe4d/smooth/releases/tag/relab-0.6.0-mods.1.1) · [Source credits](MOD_CREDITS.md) · [Original project](https://github.com/fursonek/smooth)

Unpack the unsigned portable build in a writable folder. Quit any other running copy first. Back up `%LOCALAPPDATA%\Smooth`. Run `Smooth-Relab.exe --try` for a trial alongside the Windows taskbar. Start it without arguments for normal use.

Right-click the bar and choose **Mods**. There is also a link at the bottom of Settings. The **Features**, **Bar**, **Placement** and **Colours** sections have their own navigation.

![Separate Mods panel](images/mods-en.png)

The initial switches cover Russian and English layout search, clicking the layout indicator, notification badges, Start folders, Space preview, on-demand Windows OCR, local QR codes for copied URLs and reduced idle work. Use **Features** to opt into island alignment, per-desktop pins, completed downloads, GPU statistics, unread Codex results or live limits. Codex integrations need a compatible local installation. Live limits can contact the service via the signed-in CLI.

Typing `,kjryjn` finds Блокнот. Typing `вшысщкв` finds Discord. Start and Alt+Tab search both layouts. File search retries in the other layout when the first query returns no results. Text in other applications stays untouched.

## One profile, two executables

Place an official build named `Smooth-Original.exe` next to the mod or select **Mods → Bar → Get original** and confirm. Use **Run original** or `Smooth-Relab.exe --original` to switch. Start the mod again to switch back. Use `--mods` to go directly to the new menu.

The two programs use the same `config.toml`. The mod keeps its own switches, folder membership, per-desktop pins and clipboard button position in `relab.toml`. Back up both before changing builds. Only the original is replaced when you confirm a release from the official channel. This fork is updated separately.

![Edition switcher](images/mods-bar-en.png)

## A quieter bar

The greeting and the clock both open Smooth’s Home panel. For people used to clicking the time to see the calendar in Windows, an always-visible greeting can be distracting. **Mods → Bar → Show greeting** hides just the idle greeting. It stays on by default.

![The clock and the greeting are separate ways to open Home](images/bar-before-en.png)

**Clipboard** adds an independent, movable button. It opens the existing searchable clipboard history. The icon shows no copied text, image, code or count. The button is off by default. Enabling it leaves history collection and the Win + V preference unchanged. The four squares next to the apps still open Start.

![The clipboard button now sits between the clock and Start at the same bar width](images/bar-after-en.png)

| Bar settings | Clipboard with sample entries |
| --- | --- |
| ![Flag layout, greeting off and Clipboard on](images/mods-bar-en.png) | ![The existing clipboard history with a search field and pinned items](images/bar-clips-en.png) |

Hiding the greeting releases its space, including the gap. A volume change, timer, media session, notification, screenshot or login code can still use the pill. The heading inside Home is unchanged.

![The volume indicator appears while the greeting is hidden](images/bar-volume-en.png)

## Keyboard layout

| Flag | Text | Hide |
| --- | --- | --- |
| ![US flag](images/bar-flag-en.png) | ![English language code](images/bar-text-en.png) | ![The date follows the battery with no empty slot](images/bar-hidden-en.png) |

The flag view draws RU, US and UK flags locally and uses ISO codes for other languages. Text mode always uses the language code. The tooltip and accessible label include the Windows language name. Language and focus events trigger an immediate check. Windows can switch languages inside the same window without notifying Smooth. While the indicator is visible, the existing scheduler also checks the input thread’s language ID every 30 ms. Only a different, nonzero ID updates the label, flag and open tooltip. Two input methods for the same language can share the same label.

![Light bar with the English language code](images/creative-relab-en-light.png)
![Dark bar with the Russian language flag](images/creative-relab-ru.png)

## Getting an app out of overflow

Right-click an app and choose **Show first on the bar**. This pins the chosen app and moves it to the front, keeping previous pins in their relative order. In the example, Terminal takes the first slot and Explorer moves one place to the right. Paint remains available in overflow.

| Before | After |
| --- | --- |
| ![Terminal is in overflow](images/bar-apps-before-en.png) | ![Terminal is first after Start, ahead of Explorer](images/bar-apps-after-en.png) |

You can also drag from overflow onto the bar. Releasing inside overflow before reaching the bar leaves the order alone. Dragging an unpinned app onto the bar pins only that app.

<details>
<summary>App context menu</summary>

<img src="images/bar-priority-en.png" width="270" alt="Show first on the bar in the app context menu">

</details>

## Checks and boundaries

The Windows x64 build passed 323 default workspace tests. Nine additional opt-in checks passed, including profile migration, all Windows language, GPU and desktop probes, OCR on a sample image, two read-only Codex checks and installing an official executable without replacing the mod. The switch from mod to original and back also ran in a separate trial profile. Both settings files stayed byte-identical across the switch.

The available Intel adapter exposed load and memory. NVIDIA hardware and switching between multiple live virtual desktops still need hands-on verification. The UI screenshots use sample data. Please omit profile files, clipboard content and account details from public reports.
