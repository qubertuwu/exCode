# Handoff для следующей сессии: eXCode — Фаза 2 (текущее состояние + точный перенос Claude Studio)

Дата: 2026-12-22 · Репозиторий: `/home/qubert/Проекты/exCode` · Ветка: `main` (HEAD `8e80b680`, запушено в `origin/main` `qubertuwu/exCode`, приватный).

---

## 1. Что уже сделано и работает (коммит `8e80b680`, релиз `v0.2.0-phase2`)

### 1.1 Архитектура и файлы
- **Стек:** Rust + Rune (нативный GUI, НЕ Electron/Tauri), Psychoscript JS-плагин в `packages/desktop/plugins/excode/` (контракт 1.22).
- **Изолированный плагин `packages/desktop/plugins/excode/`** (`v0.2.0`):
  - `m3.js` (467 строк) — беззависимый OKLab/HCT генератор палитр **Material You (M3 + M3 Expressive)** + конструктор кастомных тем с проверкой контраста WCAG AA ≥ 4.5.
  - `themes.js` (432 строки) — **33 темы**: 25 палитр OllieCode (`docs/excode/olliecode-themes.json`), Antigravity, Claude Code, Codex, Neon, Crimson Red, Material You Dynamic, Apple Liquid Glass, Custom.
  - `mascot.js` (315 строк) — маскот в слоте `composer.before` (4 состояния `idle/thinking/coding/done`, клик-прыжок).
  - `heatmap.js` (305 строк) — тепловая карта активности 7×12 / 7×8 из `Sessions.List()` + `Store`.
  - `slider.js` (250 строк) — ползунок уровня рассуждений в `composer.toolbar` (`Composer.SetVariant`).
  - `panel.js` (573 строки) — панель/настройки eXCode (4 раздела: `Авторотация`, `Автопромпты`, `Персонализация`, `Хаб магазинов`, галерея 33 тем со свотчами, Material You seed, конструктор темы и бренда) + сайдбар-карточка (`Orig / M3 / Glass`).
  - `init.js` (290 строк) — регистрация тем, слотов (`composer.before`, `composer.toolbar`, `sidebar.section`), панели `excode-hub`, настроек `excode`, команд.
  - `locales/en.json`, `locales/ru.json` (по 112 строк), `plugin.toml` (`0.2.0`).
- **Минимальные Rust-хуки (гибридный подход, `#![forbid(unsafe_code)]`):**
  - `packages/desktop/crates/opencode-ui/src/excode_style.rs` (210 строк) — глобальное хранилище `ExcodeAppearance` (`skin`: Original / MaterialYou / LiquidGlass, `radius_scale`, `radius_composer` 21/24/22pt, `frost_alpha` 0.92/0.97/0.72, `brand_name` `"eXCode"`, `ui_font`, `active_theme`).
  - `packages/desktop/apps/desktop/src/plugin_host/services/store.rs` — синхронизация `Store.Value("state")` плагина `excode` в `excode_style` + живое переключение тем.
  - `packages/desktop/crates/opencode-ui/src/palette.rs`, `style.rs`, `popup/standard.rs`, `crates/session-view/src/composer/view.rs` и `dock/*` — применение динамического радиуса композера и `frost`/стеклянной грани Liquid Glass.
  - `apps/desktop/src/shell/view/{palette_sync.rs,settings_window.rs,splash.rs,draft.rs}`, `surfaces/egg.rs` — сохранение активной темы eXCode при перерисовке и замена wordmark «OpenCode» на `eXCode`/кастомный бренд.
- **Prebaked-манифесты обновлены реальными вкладами `excode`** (`slots`, `panels`, `settings_pages`, `commands`, `signals`) и пересчитаны FNV-1a-64 хеши (`prebaked_en.json` → `6c403f66e1be34a7`, `web-plugin-records-en.json` → `51f1b78e2c3d79e8`).
- **Проверки и сборка:**
  - `cd /home/qubert/Проекты/exCode/packages/desktop && bash scripts/guardrails.sh` → **14/14 passed**.
  - `cargo build --locked -p opencode-desktop --profile release-quick` → бинарь `packages/desktop/target/release-quick/opencode-desktop`.
  - Архив: `dist-release/excode-desktop-linux-x86_64.tar.zst` (SHA256 `fb49b675823b03a76f8cf484cc2216e9b497b5e93826e89ffa7fd02f70113952`).
  - Релиз на GitHub: `https://github.com/qubertuwu/exCode/releases/tag/v0.2.0-phase2`.

### 1.2 Обновлён скилл оркестрации и справочники
- `/home/qubert/.gemini/config/skills/delegate-opencode/SKILL.md` — обновлён:
  - роли **Gemini (мозг, дизайн-директор, визуал)** ↔ **DeepSeek (руки и код)**;
  - запрет дубликатов сессий (всегда `--session <id> "продолжи"`), отказ от жёсткого `timeout`, ожидание ротации Шлюза (`shluz-api GET /api/state`), лимит Numes (отдельная сессия, max 2), фактический бинарь `/home/qubert/.opencode/bin/opencode`;
  - обязательный визуальный QA-цикл по `--snap` скриншотам перед релизом.
- Исходники и гайды:
  - `/home/qubert/.gemini/config/plugins/agy-claude-studio` — **живой исходник плагина Antigravity Claude Studio v2.4.1**;
  - `/home/qubert/Проекты/exCode/docs/excode/claude-studio-spec.md` — разбор плагина;
  - `/home/qubert/Проекты/exCode/docs/excode/olliecode-themes.json` — 25 палитр OllieCode;
  - `/home/qubert/.gemini/antigravity/brain/e46a06d9-a351-472a-beb4-8899464ea83a/scratch/material_you_guide.md` — гайд Material You (M3 + M3 Expressive).

---

## 2. Референсные скриншоты настоящего Antigravity `Claude Studio` (задача для следующей сессии)

Пользователь приложил 3 скриншота эталонного плагина `agy-claude-studio`:
1. `/home/qubert/.gemini/antigravity/brain/e46a06d9-a351-472a-beb4-8899464ea83a/.user_uploaded/media_1797921913525_e0937b52.jpg`
2. `/home/qubert/.gemini/antigravity/brain/e46a06d9-a351-472a-beb4-8899464ea83a/.user_uploaded/media_1797921936250_ddbf3f75.jpg`
3. `/home/qubert/.gemini/antigravity/brain/e46a06d9-a351-472a-beb4-8899464ea83a/.user_uploaded/media_1797921947046_9884b5b4.png`

### Что нужно точно перенести из `agy-claude-studio` в `exCode` в следующей сессии:
1. **Интерактивный переливающийся фон (ASCII/матричный ripple-эффект при клике на фон):**
   - В Rune доступен `ui.shader` (WGSL) и `Shaders.SetWindowShader` (`shaders` capability в `plugin.toml`) — реализовать переливающийся матричный/глифовый фон с волной от клика мыши (`ripple` из `agy-claude-studio`), как на скриншоте 1!
2. **Точный пиксельный маскот Clawd (Claude Code, прямоугольно-блочный коралловый `#d97757`, НЕ «Space Invader»):**
   - Перенести точный силуэт и спрайты/интерактив из `/home/qubert/.gemini/config/plugins/agy-claude-studio` (`src/mascot-core.js`, `assets/mascot*`): сидит на верхнем правом крае композера, реагирует на клик/поглаживание/перетаскивание (`poke-left`, `poke-right`, `tickle`, `drag`) и состояния сессии.
3. **Центральная карточка активности на стартовом экране (`home.main` / `draft`):**
   - Приветствие + карточка `Обзор | Модели`, фильтры `Всё | 30 дн. | 7 дн.`, 6 KPI-карточек (`Сеансы`, `Сообщения`, `Всего токенов`, `Активные дни`, `Пиковый час`, `Любимая модель`), сетка heatmap прямо в центре и строка сравнения объёма токенов (как на скриншоте 1).
4. **Композер в точном стиле Claude Studio (скриншоты 1 и 3):**
   - Тёплая терракотовая/медная рамка композера (`#d97757`, `radius 21px`);
   - Над композером — цветная полоса заполнения контекста (`Ост. X% | Использовано | Кэш % | Квота % | /compact`);
   - Под композером — телеметрия сессии (`выз. / шагов / tok/s / Кэш`, модель, режим).
5. **Поповер «Глубина рассуждений» со звёздным градиентным ползунком (скриншот 3):**
   - Космическая фиолетово-синяя полоса со звёздочками (`#4d6bfe → #7c3aed → #c084fc`) и крупным белым ползунком + подпись `Extra High` (можно через WGSL `ui.shader` или слоистый Rune UI).
6. **Боковая панель `Claude Studio` + HUD контекста и токенов + строка телеметрии под сообщениями (скриншоты 2 и 3):**
   - Правая панель с вкладками `Чат | Инструменты | Настройки`, цветной разбивкой контекста (`Сообщения / MCP / Системные / Навыки / Правила / Субагенты / Плагины / Свободно`);
   - Строка телеметрии в слоте `session.message.footer` (`#T14 · Конт. · Вывод · Разм. · tok/s · Кэш %`).

---

## 3. Команды быстрой проверки в следующей сессии

```bash
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$HOME/.local/bin:$PATH"
cd /home/qubert/Проекты/exCode/packages/desktop

# Guardrails (обязательно 14/14):
bash scripts/guardrails.sh

# Сборка под CachyOS x86_64:
cargo build --locked -p opencode-desktop --profile release-quick

# Визуальный QA через offscreen --snap (проверять глазами через read_file!):
./target/release-quick/opencode-desktop --scene session --snap /tmp/snap_session.png --at 1.5 --settle --size 1440x900 --theme dark
./target/release-quick/opencode-desktop --scene draft --snap /tmp/snap_draft.png --at 1.5 --settle --size 1440x900 --theme dark
./target/release-quick/opencode-desktop --scene layout-side-tabs --snap /tmp/snap_sidebar.png --at 1.5 --settle --size 1440x900 --theme dark
```
