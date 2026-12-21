# Отчёт: подготовка окружения и развёртывание форка OpenCode для eXCode (Фаза 1, п. 1)

Дата: 2026-12-21. Репозиторий: `/home/qubert/Проекты/exCode` (клон `https://github.com/anomalyco/opencode.git`, `--depth 1`).

## 1. Статус шагов

| Шаг | Статус | Факт |
| --- | --- | --- |
| Rust/cargo в `$HOME` | выполнено (ранее) | `~/.cargo/bin/{rustc,cargo}` через `rustup` |
| Bun в `$HOME` | выполнено (ранее) | `~/.bun/bin/bun` |
| Клон в `/home/qubert/Проекты/exCode` | выполнено (ранее) | `HEAD = cc9078f3` (2026-12-21), remote переименован в `upstream` |
| Ветка `main` | выполнено (ранее) | `* main` на `cc9078f3`, также есть локальная `dev` (отслеживает `upstream/dev`) |
| `bun install` | проверено сейчас | `bun install --frozen-lockfile`: `Checked 1049 installs across 1397 packages (no changes) [350ms]`, postinstall `fix-node-pty` и `husky` OK; `git status` чистый |
| Тяжёлая release-сборка | не запускалась (по ТЗ) | — |

### Версии инструментов

```sh
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH"
rustc --version   # rustc 1.99.1 (58cf8f9c3 2026-10-13) — в packages/desktop (rust-toolchain.toml)
                  # rustc 1.100.1 (20ddd0171 2026-11-25) — вне packages/desktop (toolchain stable, default)
cargo --version   # cargo 1.99.1 (5f94df478 2026-08-27) в packages/desktop
bun --version     # 1.5.0 (root package.json закрепляет packageManager: bun@1.4.4, предупреждений/ошибок нет)
node --version    # v26.13.1 (/usr/bin/node)
```

`rustup show`: установлены `stable-x86_64-unknown-linux-gnu` (default) и `1.99.1-x86_64-unknown-linux-gnu`; в `packages/desktop` активен `1.99.1` из-за `packages/desktop/rust-toolchain.toml` (channel 1.99.1, components clippy, rustfmt). Цель `x86_64-unknown-linux-gnu` установлена.

Система: CachyOS Linux (Arch-like), x86_64, 16 CPU, 15 GiB RAM (~7 GiB доступно), 252 GiB свободно на `/home`.

### ВАЖНО: upstream сильно изменился относительно ожиданий ТЗ

В текущем upstream **нет Tauri, нет `packages/desktop/src-tauri/`, нет `tauri.conf.json`, нет `packages/desktop/package.json` и нет `packages/app`**. Desktop переписан с нуля на Rust на фреймворке **Rune** («OpenCode (Rune)», версия монорепо 2.6.6). Бывшие SolidJS/Electron-пакеты `packages/app`, `packages/gui-plugins`, `packages/session-ui` удалены (см. `packages/desktop/AGENTS.md`, раздел «Official app»). Поэтому системные зависимости — не GTK/WebKit Tauri, а набор libfontconfig/libxkbcommon/libwayland/libX11/libxcb/libdbus/libudev/libssl (см. §4).

## 2. Точная структура desktop-части

### Корень монорепо
- `package.json` — Bun workspaces: `packages/*`, `packages/plugins/*`, `services/*`, `packages/data/*`; скрипт `dev:desktop` = `cd packages/desktop && cargo run -p opencode-desktop`.
- `packages/` — JS/TS-пакеты CLI/сервера/UI: `cli`, `core`, `server`, `protocol`, `sdk`, `tui`, `ui`, `ai`, `cli-rs`, `ai-rs`, `plugin`, `plugins/*` и др.
- `services/` — `site`, `update`, `data`, `files`, `legacy`.
- Каталога `docs/` в корне пока нет.

### `packages/desktop/` (Rust workspace)
```text
packages/desktop/
├── Cargo.toml            # workspace (resolver=3), ~95 members, [workspace.dependencies] + профили dev/dev-fast/release-quick/release-thin/perf/release
├── Cargo.lock
├── rust-toolchain.toml   # channel = 1.99.1
├── .cargo/config.toml    # linker = apps/desktop/scripts/link-order-linux.sh (Linux), LIBSQLITE3_FLAGS и др.
├── ARCHITECTURE.md, AGENTS.md, CLAUDE.md, README.md, docs/, skills/
├── plugins/              # Tier 1: встроенные Psychoscript JS-плагины (CommonJS): browser, context, debug, details, file, goal, media, microsoft-office, pairing, review, rune-ui, sources, ssh, terminal, updater, usage, wsl, btw...  + opencode.d.ts, plugin.schema.json
├── features/             # Tier 2: Rust-крейты opencode-feature-* (annotations, automations, browser, composer-input, connect, diag, dictation, egg, export-logs, files, find, history, inbox, mcp, mcp-apps, mentions, narrow, notifications, office, open-in, panels, plugin-boot, plugin-dormancy, projects, restore, review, session-menu, settings, subagents, switcher, tab-preview, terminal-surface, tick-cadence, timeline-extras, tips, updater, windows, workspace-tools, cold-pack)
├── crates/               # Tier 3: opencode-kernel, opencode-ui (дизайн-система), opencode-runtime, opencode-kit (HTTP/SSE клиент), opencode-storage (SQLite), opencode-i18n, opencode-search, opencode-servers, opencode-plugin-runtime, opencode-plugin-spec, session-view, opencode-code-view, opencode-pickers, rune-parts, terminal (Ghostty-VT), browser-pane, project-icon, hex-client, tar-zst, update-delta, win-install и др.
├── apps/
│   ├── desktop/          # opencode-desktop: src/lib.rs (библиотека), src/main.rs (тонкий бинарь), app.rs, tick.rs, kernel.rs, exports.rs, shell/, session/, workspace/, surfaces/, dialogs/, plugin_host/, stories/, assets/, scripts/, pgo/, layers/, tools/, src/dialogs|plugin_host|session|shell|stories|surfaces|workspace
│   ├── web/              # opencode-web — wasm32/WebGPU вход (index.html, src/web.rs, src/lib.rs, boot.js, sw.js, pwa/, fonts/, spell/)
│   ├── desktop-library/  # opencode-desktop-library (DLL-обёртка opencode-desktop для Windows)
│   ├── desktop-thin/     # opencode-desktop-thin (тонкий exe для Windows-установки)
│   ├── installer/        # opencode-rune-setup (Windows bootstrapper)
│   ├── browser-engine/   # opencode-browser-engine (CEF sidecar, исключён из workspace, свой Cargo.lock)
│   └── office-engine/    # opencode-office-engine (BetterOffice+Vello sidecar, исключён из workspace)
├── vendor/, perf/, scripts/, tools/, strobe.json
```
`packages/desktop/scripts/`: `dev-fast.sh` (быстрый локальный запуск `--profile dev-fast -p opencode-desktop --no-default-features --features knobs` + `--plugin-hot`), `new-feature.sh` (скаффолдинг Lane A `plugin` / Lane B `feature`), `setup-linux-zig-cc.sh` (опционально ставит pinned Zig 0.17.0 для переносимой glibc 2.31), `guardrails.sh`, `clippy.sh`, `arch-check.sh`, `file-size.sh`, `web.ps1` (wasm32).

`packages/desktop/apps/desktop/scripts/`: `package-linux.sh` (Linux-упаковка), `dev.sh` (только macOS `.app`), `build-app.sh` (macOS), `release.ps1` (Windows), `link-order-linux.sh` (обёртка линкера Linux: авто-выбор `ld.lld` → `ld.mold` → `wild` → `cc`), `validate-app.sh`, `smoke-app.sh`, `pgo*`, `set-crate-version.sh`, JSON-сценарии для `--snap`/`--script`.

### Где UI / «фронтенд» / конфиги
- **Нативный desktop UI**: Rust/Rune в `apps/desktop/src/` + `features/*` + `crates/opencode-ui`, `crates/session-view`, `crates/rune-parts`. UI-плагины/панели/диалоги — `packages/desktop/plugins/*` (Psychoscript JS, CommonJS, hot-reload).
- **Web-версия desktop**: `packages/desktop/apps/web` (wasm32/WebGPU, собирается `scripts/web.ps1` под PowerShell — на Linux потребуется pwsh или ручной аналог).
- **`packages/ui`** (`@opencode/ui`, версия 2.6.6) — **не UI десктопа**: это общая библиотека SolidJS-компонентов/токенов/иконок для веба; её используют `packages/tui`, `packages/data/app` и `services/site`. Аналога `packages/app` (SolidJS GUI) больше нет.
- Конфиги: `packages/desktop/Cargo.toml`, `.cargo/config.toml`, `apps/desktop/Cargo.toml`, `rust-toolchain.toml`; `build.rs` встраивает `plugins/<id>/` с `plugin.toml`; feature-флаги `apps/desktop`: `default = ["embed-plugins", "knobs", "office", "perf-monitor", "stories"]`, плюс `browser`, `web-preview` и др.

## 3. Сборка desktop под Linux

Локальный запуск из исходников (из `packages/desktop`):
```sh
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH"
cargo run -p opencode-desktop -- --live            # обычный debug
scripts/dev-fast.sh                                 # быстрый цикл (dev-fast, JS hot-reload)
# или из корня: bun run dev:desktop
```

Релизная сборка (CI, `.github/workflows/_build-desktop.yml`):
```sh
cargo build --locked -p opencode-desktop --profile release-quick   # для dev-канала; release-thin для latest
OPENCODE_RUNE_VERSION=<ver> OPENCODE_RUNE_BUILD_CHANNEL=dev \
  bash apps/desktop/scripts/package-linux.sh "target/release-quick/opencode-desktop" <out-dir>
```
`package-linux.sh` создаёт **AppImage, .deb, .rpm и детерминированный .tar.zst** (артефакты: `OpenCode-Rune-<ver>-linux-x64.{AppImage,deb,rpm,tar.zst}`; в релизе переименовываются в `opencode-desktop-linux-{x86_64,amd64}.{AppImage,deb,rpm,tar.zst}`).
Нужные env: `OPENCODE_RUNE_VERSION`, `OPENCODE_RUNE_BUILD_CHANNEL` (`stable|dev|beta|local`; встраивает CLI через `scripts/fetch-cli.mjs` — можно отключить `OPENCODE_RUNE_BUNDLE_CLI=0`); опционально `OPENCODE_RUNE_MAX_GLIBC=2.31`, `OPENCODE_LINUX_REQUIRE_ZST=1`. Скрипт вызывает: `strip`, `readelf` (binutils), `mksquashfs` (squashfs-tools) для AppImage, скачивает pinned AppImage type2-runtime через `curl`, `zstd` для `.tar.zst`, `rpmbuild` (rpm-tools) для `.rpm`, `dpkg-deb`/`ar` (dpkg) для `.deb`, `python3`/`make-zsync.py` опционально.

Профили (`packages/desktop/Cargo.toml`, `docs/fast-builds.md`):
- `dev` / `dev-fast` — ~1.5–4 GB RAM, 1–3 мин;
- `release-quick` — LTO off, ~3–5 GB, 2–5 мин (упаковка Linux в CI);
- `release-thin` — thin LTO, ~4–6 GB, 4–10 мин;
- `release` — fat LTO, ~10 GB RAM, 25–60 мин (для этой машины с 15 GiB RAM рискованно; использовать `release-quick`/`release-thin`).

## 4. Системные зависимости на CachyOS x86_64

Официальный список из CI (Ubuntu 24.04, `_build-desktop.yml`): `clang cmake pkg-config nasm binutils zstd jq libfontconfig1-dev libxkbcommon-dev libwayland-dev libx11-dev libxcb1-dev libdbus-1-dev libudev-dev libssl-dev rpm squashfs-tools`. Tauri/GTK/WebKit **не нужны** (и не используются).

Проверка на этой машине:
- **Есть:** `gcc`, `clang`, `cmake`, `pkg-config`, `make`, `ninja`, `zstd`, `jq`, `strip`/`readelf` (binutils), `rpm`/`rpmbuild`, `dpkg-deb`/`dpkg`/`ar`, `patchelf`, `ccache`, `lld`/`ld.lld`, `python3`, `git`, `curl`; pkg-config: `fontconfig 2.18.4`, `xkbcommon 1.13.2`, `wayland-client 1.26.0`, `x11 1.8.14`, `xcb 1.17.0`, `dbus-1 1.16.4`, `libudev 262`, `openssl 4.1.0`, `alsa`, `libpulse`, `libpipewire-0.3`, `gtk+-3.0`, `webkit2gtk-4.1` (последние для Rune не обязательны).
- **Отсутствуют:** `nasm` (нужен CI-сборке; проверить, требуется ли локально — при ошибке сборки SIMD-зависимостей поставить `nasm`), `squashfs-tools` (`mksquashfs`, нужен только для AppImage в `package-linux.sh`).
- **Опционально:** `sccache` (кэш сборки), `mold` (быстрый линкер). `zig` ставить в систему не нужно: `scripts/setup-linux-zig-cc.sh --glibc 2.31 --mode desktop` сам скачивает pinned Zig 0.17.0 (нужен для переносимых glibc 2.31 релизов/терминала, для локального запуска не обязателен).
- Установка без sudo невозможна для pacman-пакетов `nasm`/`squashfs-tools`; при необходимости их можно собрать/распаковать в `$HOME` вручную (например, `squashfs-tools` из исходников в `~/.local/bin`), либо собрать tar.zst+binary без AppImage.

## 5. Рекомендация: куда разместить изолированный модуль `excode`

С учётом реальной архитектуры upstream (Rune, три «дорожки» из `ARCHITECTURE.md`) и требования минимально трогать upstream:

1. **Документация:** `docs/excode/` в корне репозитория (новый каталог, upstream-файлы не меняются). Дубли/ссылки на архитектуру desktop при желании — `packages/desktop/docs/excode.md` (один новый файл).
2. **UI/«фронтенд» excode (Lane A — предпочтительно):** `packages/desktop/plugins/excode/` (`plugin.toml` + `init.js` + `locales/en.json`), генерируется `scripts/new-feature.sh plugin excode` — **0 изменений в upstream-файлах**, hot-reload, автоматически встраивается `build.rs`. Для UI-плагинов доступны диалоги/панели/попапы/команды/настройки/MCP-инструменты через `ctx.*`.
3. **Rust-модуль excode (Lane B):** `packages/desktop/features/excode/` (`opencode-feature-excode`) + тонкий адаптер `packages/desktop/apps/desktop/src/surfaces/excode.rs` (или `dialogs/`/`workspace/`), создаётся `scripts/new-feature.sh feature excode`. Минимально затрагиваемые upstream-файлы (ровно то, что делает скаффолдер): `packages/desktop/Cargo.toml` (member `features/excode`), `apps/desktop/Cargo.toml` (dep), `apps/desktop/src/surfaces/mod.rs` (`pub mod excode;`), `apps/desktop/src/exports.rs`, `apps/desktop/src/kernel.rs` (`b.with_feature(...)`). Правила: без тестов, без `unsafe` (`#![forbid(unsafe_code)]`), файлы ≤ 800 строк, явные state machines, никаких межфичевых зависимостей. Если Rust-код — переиспользуемая библиотека без UI, класть в `packages/desktop/crates/excode/` (Lane C).
4. **Важно (правило upstream):** если Rust-движок требует собственного UI — UI должен жить в Lane B (`features/excode/`), а не оборачиваться тонким JS-плагином; чистый UI/диалоги/команды — Lane A. Не добавлять поля в `struct App` (использовать `opencode_kernel::Slot`/`StateSlots`).
5. **Если нужен отдельный TS/SolidJS-фронтенд** (не встроенный в Rune): не класть его в `packages/*` (иначе он попадёт в bun workspaces и потребует правки `bun.lock`); лучше выделить отдельный корневой каталог `excode/` (например, `excode/go.mod`-подобный или `excode/frontend/`, `excode/docs/`) как самодостаточный подпроект. Но для desktop-приложения eXCode предпочтительнее пути 2–3, чтобы не тащить второй UI-стек.

## 6. Полезные ссылки внутри репозитория
- `packages/desktop/ARCHITECTURE.md` — Tier 1–4, Three-Lane Feature Rule, «Which file do I touch?».
- `packages/desktop/AGENTS.md` — правила работы, запрет тестов, guardrails, память/производительность.
- `packages/desktop/docs/fast-builds.md`, `docs/releasing.md`, `docs/rust-best-practices.md`.
- `.github/workflows/_build-desktop.yml` — точная Linux-сборка/упаковка.
- `packages/desktop/crates/opencode-plugin-spec/docs/writing-a-plugin.md` — гайд по Psychoscript-плагинам.
