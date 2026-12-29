# Build a mod for Smooth Creative Relab

[Русский](MODS.ru.md) · [Suggest a mod](https://github.com/upe4d/smooth/issues/new?template=mod-en.md) · [Browse proposals](https://github.com/upe4d/smooth/issues)

A mod here is a feature compiled into Smooth with its own switch. Adding a feature requires rebuilding the app. This workflow does not load third-party DLLs.

Start with an idea if you like. Tell us who it helps, describe one use case and include a sketch if you have one. Already have code? Open a PR directly. Russian and English are both welcome.

## 1. Set up your working copy

Select [Fork](https://github.com/upe4d/smooth/fork). In PowerShell, use the URL of **your own** fork. If you already have a fork of the original Smooth, use it. Branch from the current Creative Relab version.

```powershell
git clone https://github.com/YOUR-LOGIN/smooth.git
cd smooth
git remote add relab https://github.com/upe4d/smooth.git
git fetch relab main
git switch -c mod/my-feature relab/main
```

On Windows x64, install [Rust](https://rustup.rs/) and Visual Studio Build Tools with C++ and the Windows SDK. The [build script](../crates/shell/build.rs) also uses the .NET Framework 4.x C# compiler and WPF assemblies. Check that the files exist.

```powershell
$net = "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319"
Get-Item "$net\csc.exe", "$net\WPF\UIAutomationClient.dll", "$net\WPF\UIAutomationTypes.dll", "$net\WPF\WindowsBase.dll"
rustup component add rustfmt clippy
```

## 2. Try the “Hide date” example

This step is optional. On a clean branch, apply the [example patch](examples/hide-date.patch). It adds a switch under **Mods → Bar** and keeps the clock and calendar available. If the patch check fails, stop and compare the example with the current source.

```powershell
git apply --check docs/examples/hide-date.patch
if ($LASTEXITCODE -eq 0) { git apply docs/examples/hide-date.patch }
cargo test -p smooth-core --locked hide_date_is_opt_in
cargo build -p smooth-shell --profile fast --locked
```

Quit any running copy of Smooth. Open a separate PowerShell window in the repository and give it a temporary profile. The `--try` mode leaves the Windows taskbar in place.

```powershell
$env:SMOOTH_HOME = Join-Path $env:TEMP ("smooth-mod-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $env:SMOOTH_HOME
.\target\fast\smooth.exe --try
```

Right-click the bar and open **Mods → Bar → Hide date**. The date and its spacing should disappear. Clicking the clock should still open the calendar. Restart the test build in the same shell and verify that the choice persists. Turn the option off and check that the date returns.

Quit the test build. To remove just the example before starting your own change, run the following commands. If the check fails, inspect `git diff` and preserve your edits.

```powershell
git apply --check -R docs/examples/hide-date.patch
if ($LASTEXITCODE -eq 0) { git apply -R docs/examples/hide-date.patch }
git status --short
```

![Example Hide date switch on the Bar page](examples/hide-date-en.png)

## 3. Add your own feature

1. Add a named field to [Relab](../crates/core/src/relab.rs) and a `Default` value. Start new features at `false` so updates preserve existing behavior. Test loading an older profile and saving the new value.
2. Add an `l.toggle` in [settings](../crates/shell/src/views/settings.rs) with English and Russian labels. For the Features grid, check the [list and group sizes](../crates/shell/src/views/settings/relab.rs). Another row may exceed the viewport. For shared Smooth strings use `tr` and the [translation guidelines](../CONTRIBUTING.md#languages).
3. Check the flag where the feature takes effect. The example changes [bar rendering](../crates/shell/src/views/bar.rs). Release any hotkeys and stop background work when disabled.
4. Use the [profile layer](../crates/core/src/profile.rs) to store mod preferences in `relab.toml`. Preserve shared `config.toml` settings and compatibility with the original app.

## 4. Test and open a PR

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
cargo build -p smooth-shell --profile fast --locked
.\target\fast\smooth.exe --render settings-modbar mod-ru.png ru
.\target\fast\smooth.exe --render settings-modbar mod-en.png en light
```

Use the relevant view name, such as `settings-modcolors`. Rendering uses demo data. Check real interactions too. For example, `--try` skips the smart layout helper. List anything you could not verify in the PR and redact private information from screenshots.

```powershell
git status --short
git add -p
git diff --cached --check
git commit -m "Describe the mod and its purpose"
git push -u origin mod/my-feature
```

Stage new files separately with `git add path-to-file` before committing. Keep private profiles, credentials, executables and `target` out of the PR.

Open [Compare](https://github.com/upe4d/smooth/compare) and choose **compare across forks**.

| GitHub | Choose |
| --- | --- |
| Base repository / base | **upe4d/smooth** / **main** |
| Head repository / compare | **YOUR-LOGIN/smooth** / **mod/my-feature** |

Keep each PR focused on one feature. Describe the use case, how to turn it off and what you tested. Use **Draft** for work in progress. We review changes in this fork. Any upstream proposal would be a separate PR subject to the original maintainer’s decision. See the [licence terms](../CONTRIBUTING.md#licence).
