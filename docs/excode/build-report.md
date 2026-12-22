# Отчёт о сборке eXCode (desktop) под CachyOS Linux x86_64

Дата: 2026-12-21 · Репозиторий: `/home/qubert/Проекты/exCode`
Предыдущие запуски были прерваны (timeout / capacity); настоящий запуск не переделывал
уже готовое, а независимо перепроверил каждый пункт (guardrails, бинарь, архив,
checksums, git status) — все подтверждены повторно.

## 1. Проверка каркаса и guardrails

Команда (из `packages/desktop`):

```sh
bash scripts/guardrails.sh
```

Свежий прогон в этом запуске: **`guardrails: ok (14/14 passed in 4.6s)`, exit 0**.
Ключевые строки вывода:

```
==> tables-check
  INFO   prebaked records: 2/2 match dormant::VERSION (4), hashes native 19/19, web 13/13
  INFO   plugin spec: 70 generated files match contract.json 1.22
tables check: ok
==> plugin-props ... 0 error(s)
==> net-trust: errors: 0
==> engine-revision: ok (ENGINE_REVISION 75)
==> office-engine-revision: ok (OFFICE_ENGINE_REVISION 15)
==> private strings: 1613 files checked, errors: 0
guardrails: ok (14/14 passed in 3.7s)
```

Ошибок по `plugins/excode/*` нет — правки не потребовались.

### git status (проверен, чист по апстриму)

```
 M .gitignore
 M packages/desktop/apps/desktop/assets/web-plugin-records-en.json
 M packages/desktop/apps/desktop/src/plugin_host/runtime/prebaked_en.json
?? docs/
?? packages/desktop/plugins/excode/
```

- `?? docs/` — содержит только `docs/excode/` (наши файлы).
- `?? packages/desktop/plugins/excode/` — наш каркас (`plugin.toml`, `init.js`, `locales/`).
- `M .gitignore` — добавлена строка `dist-release/` (сборочные артефакты не попадут в git;
  проверено: `git check-ignore -v dist-release/` → `.gitignore:13:dist-release/`).
- `M` двух upstream JSON — **обязательные генерируемые артефакты**: guardrails
  (`scripts/guardrails/tables-check.mjs`, блок 3c) пересчитывает FNV-1a-64 хеши из
  `plugins/<id>/` и требует, чтобы `prebaked_en.json` и `web-plugin-records-en.json`
  содержали запись для каждого плагина, включая `excode`. Без этих изменений guardrails
  падает с «missing plugin entry "excode"». Изменение в обоих файлах — ровно одна
  добавленная запись `"excode": {"hash":"1224513674c7df23", ...}` (хеши остальных
  плагинов не изменились). Других изменений апстрима нет.

## 2. Сборка бинаря

Профиль выбран по `docs/excode/fork-setup.md` (разд. 3, «Релизная сборка») и
`.github/workflows/_build-desktop.yml` (для dev-канала CI использует `release-quick`):

- Профиль **`release-quick`** (`Cargo.toml`: `inherits = "release"`, `lto = false`,
  `codegen-units = 16`) — оптимизированная сборка без fat LTO (fat `release` на 15 GiB
  RAM рискован — 25–60 мин).
- **Trust-пины не требуются**: `OPENCODE_BROWSER_ENGINE_TRUST` / `OPENCODE_CEF_TRUST` /
  `OPENCODE_OFFICE_ENGINE_TRUST` в CI ставятся только для скачиваемых browser/office
  engine; локальная сборка с feature-флагами по умолчанию (`embed-plugins` включает
  `plugins/excode`) собирается без них — подтверждено фактом сборки.
- `--locked` использован как в CI.

Команда (из `packages/desktop`):

```sh
cargo build --locked -p opencode-desktop --profile release-quick
```

### Хронология (логи: `/tmp/opencode/build-release-quick*.log`)

| Попытка | Время | Результат |
|---|---|---|
| 1 (`build-release-quick.log`) | 6m43.7s (user 68m44s), конец 19:58 | **exit 101** — transient-ошибки сети при скачивании зависимостей `crates/terminal/build.rs`: `zig fetch` arocc из GitHub → `HttpConnectionClosing`, и `deps.files.ghostty.org` → `400 Bad Request` |
| 2 (`build-release-quick-2.log`) | 3m14.8s (user 14m16s), конец 20:04 | **exit 0** — те же fetch'и прошли (сеть восстановилась), бинарь собран |
| 3 (проверочный прогон) | 0.20s | **exit 0** — `Finished 'release-quick' profile [optimized] target(s)`, сборка актуальна |
| 4 (независимая перепроверка после capacity-прерывания) | 0.22s | **exit 0** — `Finished 'release-quick' profile [optimized] target(s)` |

Итого: первый проход (включая скачивание Zig 0.17.0/Ghostty и сборку `libghostty-vt.a`,
каталоги `target/release-quick/build/terminal-*` от 19:53 и 20:02) ~10 минут с одной
перезапускаемой сетевой ошибкой; повтор — 3m15s.

Бинарь: `packages/desktop/target/release-quick/opencode-desktop` (20:04, 255 242 336 байт ≈ 243 MiB).

### Проверка бинаря

```
$ file target/release-quick/opencode-desktop
ELF 64-bit LSB pie executable, x86-64, version 1 (SYSV), dynamically linked,
interpreter /lib64/ld-linux-x86-64.so.2, for GNU/Linux 6.1.0,
BuildID[sha1]=4f7a1e6eab44c3b1138f9f37a112b22994bbbcae, not stripped

$ ldd target/release-quick/opencode-desktop
linux-vdso.so.1
libgcc_s.so.1 => /usr/lib/libgcc_s.so.1
libm.so.6 => /usr/lib/libm.so.6
libc.so.6 => /usr/lib/libc.so.6
/lib64/ld-linux-x86-64.so.2 => /usr/lib64/ld-linux-x86-64.so.2
  (только libc/libgcc — GUI-зависимостей нет)

$ ./target/release-quick/opencode-desktop --version
opencode-rune 0.0.1 (local)          # exit 0

$ ./target/release-quick/opencode-desktop --help | head
usage: <app> [window]
  --snap OUT.png ... --playground ... --scene NAME ...
  (полный список опций печатается, exit 0)
```

Встроенный плагин excode подтверждён guardrails: prebaked-записи содержат `excode`
(хеш `1224513674c7df23`), `embed-plugins` (feature по умолчанию) встраивает
`plugins/excode/` через `build.rs`.

## 3. Упаковка в `dist-release/`

### Попытка через штатный скрипт

```sh
OPENCODE_RUNE_VERSION=0.0.1 OPENCODE_RUNE_BUILD_CHANNEL=local OPENCODE_RUNE_BUNDLE_CLI=0 \
  bash apps/desktop/scripts/package-linux.sh "target/release-quick/opencode-desktop" <out-dir>
```

Результат: **exit 127**, упала на строке 405 — `mksquashfs: command not found`
(`squashfs-tools` не установлен, ставить без `sudo` нельзя; `nasm`/`squashfs-tools`
перечислены в `docs/excode/fork-setup.md` как недоступные без sudo). Версия/канал
проверку скрипта (`opencode-rune 0.0.1 (local)`) прошли, AppImage-шаг — нет; из-за
`set -euo pipefail` ни один артефакт (AppImage/deb/rpm/tar.zst) не создан.

### Фолбэк: чистый самодостаточный архив

Скрипт: `/tmp/opencode/package-excode-fallback.sh` (создан предыдущим запуском,
прогон перепроверен). Содержимое:

- `bin/excode-desktop` — **stripped** копия бинаря (204 682 928 байт ≈ 195 MiB);
- `share/applications/excode-desktop.desktop` (шаблон из `package-linux.sh`, канал local);
- `share/icons/hicolor/{16,22,24,32,48,64,128,256,512}x*/apps/excode-desktop.png`
  (из `apps/desktop/assets/icon-dev/`);
- `share/doc/excode-desktop/README.md` — инструкция по запуску;
- `SHA256SUMS.txt` — суммы всех файлов внутри архива.

Архив детерминированный: `tar --format=ustar --sort=name --owner=0 --group=0
--numeric-owner --mtime="@0" | zstd -19` (как в `package-linux.sh`).

### Готовые артефакты

| Путь | Размер |
|---|---|
| `dist-release/excode-desktop-linux-x86_64.tar.zst` | 62 044 986 байт (60 MiB) |
| `dist-release/SHA256SUMS.txt` | 102 байт |

`SHA256SUMS.txt`:
```
72244a94ccd01ed101808028bd32bfed047a954f274c06685893f96ecef92643  excode-desktop-linux-x86_64.tar.zst
```

### Верификация упаковки (свежая)

- Извлечение во временный каталог и запуск:
  `./excode-desktop-linux-x86_64/bin/excode-desktop --version` → `opencode-rune 0.0.1 (local)`, exit 0.
- Внутренние контрольные суммы: `cd excode-desktop-linux-x86_64 && sha256sum -c SHA256SUMS.txt`
  → **12/12 OK, exit 0** (бинарь, .desktop, README, 9 иконок).
- Внешняя: `cd dist-release && sha256sum -c SHA256SUMS.txt` → **OK, exit 0**.
- `dist-release/` игнорируется git (`git check-ignore` подтверждён) — в коммит не попадёт.

## 4. Итог / статус шагов

- [x] `guardrails.sh`: 14/14 ok, exit 0; ошибок по `plugins/excode/*` нет.
- [x] git status: изменения только наши (`docs/excode/`, `plugins/excode/`, `.gitignore`)
      плюс два генерируемых prebaked-JSON, без которых guardrails падает (см. п. 1).
- [x] Сборка `cargo build --locked -p opencode-desktop --profile release-quick`:
      exit 0, бинарь исполняем (`file`/`ldd`/`--version`/`--help`).
- [x] `package-linux.sh`: попытка зафиксирована — падает на отсутствии `mksquashfs` (без sudo).
- [x] Фолбэк-архив `excode-desktop-linux-x86_64.tar.zst` собран и проверен (checksums 0-й
      детерминизм, запуск бинаря из архива).
- [x] `dist-release/` в `.gitignore`.
- [ ] НЕ делалось (по заданию — отдельный следующий шаг): push в GitHub, создание релиза.

## 5. Независимая перепроверка (запуск после capacity-прерывания)

Все пункты перепроверены заново, без переделки готового:

| Проверка | Результат |
|---|---|
| `bash scripts/guardrails.sh` | `guardrails: ok (14/14 passed in 4.6s)`, **exit 0** |
| `git status --porcelain` | только `.gitignore`, 2 генерируемых prebaked-JSON, `?? docs/`, `?? packages/desktop/plugins/excode/` |
| `git diff --stat` (апстрим) | `.gitignore` +1 строка (`dist-release/`); оба JSON — ровно `1 insertion(+), 1 deletion(-)` (одна строка — весь файл), добавлена только запись `"excode":{"hash":"1224513674c7df23",...}` |
| `git check-ignore -v dist-release/` | `.gitignore:13:dist-release/` → игнорируется |
| `cargo build --locked -p opencode-desktop --profile release-quick` | **exit 0**, `Finished 'release-quick' profile [optimized] target(s)` (no-op 0.22s — сборка актуальна) |
| `file target/release-quick/opencode-desktop` | ELF 64-bit LSB pie executable, x86-64, BuildID `4f7a1e6e...`, not stripped, 255 242 336 байт |
| `./target/release-quick/opencode-desktop --version` | `opencode-rune 0.0.1 (local)`, **exit 0** |
| `./target/release-quick/opencode-desktop --help` | печатает usage, **exit 0** |
| `sha256sum -c SHA256SUMS.txt` в `dist-release/` | `excode-desktop-linux-x86_64.tar.zst: OK`, **exit 0** |
| Извлечение архива в `/tmp/opencode/verify-excode` | 13 файлов: `bin/excode-desktop`, `.desktop`, README, 9 иконок, `SHA256SUMS.txt` |
| Внутренние checksums архива | **12/12 OK**, **exit 0** |
| Запуск бинаря из архива | `opencode-rune 0.0.1 (local)`, **exit 0** |

Вывод `guardrails.sh` (свежий, ключевые строки):

```
==> tables-check
  INFO   prebaked records: 2/2 match dormant::VERSION (4), hashes native 19/19, web 13/13
  INFO   plugin spec: 70 generated files match contract.json 1.22
tables check: ok
==> plugin-props ... 0 error(s)
==> net-trust: errors: 0
==> engine-revision: ok (ENGINE_REVISION 75)
==> office-engine-revision: ok (OFFICE_ENGINE_REVISION 15)
==> private strings: 1613 files checked, errors: 0
guardrails: ok (14/14 passed in 4.6s)
```

Вывод `file`:

```
target/release-quick/opencode-desktop: ELF 64-bit LSB pie executable, x86-64,
version 1 (SYSV), dynamically linked, interpreter /lib64/ld-linux-x86-64.so.2,
for GNU/Linux 6.1.0, BuildID[sha1]=4f7a1e6eab44c3b1138f9f37a112b22994bbbcae, not stripped
```

**Статус: все 4 шага задания выполнены.** Готово к следующему шагу (push / релиз) —
по заданию сейчас НЕ делается.

## 6. Phase 2 — релиз `v0.2.0-phase2`

Шаг 2.5: финальный хук смены темы, сборка, архив и публикация.

- **Хук живой смены темы** (`apps/desktop/src/plugin_host/services/store.rs`):
  `sync_excode_style` читает `activeTheme` из JSON `state` плагина `excode` и вызывает
  `opencode_ui::themes::set_active(id)` (с резолвом зарегистрированного id `excode:<id>`).
  Неизвестная или ещё не зарегистрированная тема игнорируется; при изменении применяется
  `plugin_host::bump()` и обновление шрифтов.
- **Guardrails** (`bash scripts/guardrails.sh` из `packages/desktop`):
  `guardrails: ok (14/14 passed in 4.6s)`, exit 0.
- **Сборка** (`cargo build --locked -p opencode-desktop --profile release-quick`):
  exit 0 за 3m46s; бинарь `target/release-quick/opencode-desktop` 255 396 824 байт;
  `--version` → `opencode-rune 0.0.1 (local)`, exit 0.
- **Архив** (`dist-release/excode-desktop-linux-x86_64.tar.zst`): 62 065 670 байт,
  SHA256 `434ccaaffb2070d9c433c935a29d46085eb7a2b91f17ebba5de640c36cb4cdf7`.
  Внутри: `bin/excode-desktop` (stripped), `.desktop` (`eXCode`), 9 иконок,
  `share/doc/excode-desktop/README.md`, `SHA256SUMS.txt`.
- **Проверка**: `zstd -t` OK, `sha256sum -c` внешняя и внутренняя (12/12) OK,
  запуск бинаря из архива `opencode-rune 0.0.1 (local)` OK.
- **Публикация**: коммит в `main`, push в `origin/main`, GitHub Release
  `v0.2.0-phase2` в `qubertuwu/exCode` с архивом и `SHA256SUMS.txt`.

## 7. Phase 2 — визуальный редизайн и Visual QA (2026-12-22)

- **Редизайн**: вертикальные карточки скинов с короткими подписями
  (`Antigravity · 21px`, `M3 tonal · 24px`, `Frosted · 22px`), активная тема
  eXCode (`active_theme` / `resolved_theme`) больше не перезаписывается
  `settings.theme` на кадрах окна, радиус композера использует
  `opencode_ui::style::composer_radius()` (21 / 24 / 22 pt по скинам).
- **Visual QA (`--snap`)**: проверены и приняты все 5 экранов —
  Original/Antigravity, Material You, Apple Liquid Glass, eXCode Settings и
  Draft wordmark.
- **Guardrails**: `guardrails: ok (14/14 passed)`; prebaked-хеши обновлены
  (native `6c403f66e1be34a7`, web `51f1b78e2c3d79e8`).
- **Пересборка и архив**: `release-quick` собран заново; архив
  `dist-release/excode-desktop-linux-x86_64.tar.zst` обновлён из свежего бинаря
  (SHA256 `fb49b675823b03a76f8cf484cc2216e9b497b5e93826e89ffa7fd02f70113952`),
  проверены `zstd -t`, внешние и внутренние `sha256sum -c`.
