# Спецификация плагина Claude Studio (`agy-claude-studio`)

> Источник: `/home/qubert/.gemini/config/plugins/agy-claude-studio`
> Версия: **2.4.1** (`plugin.json`, `package.json`) · Лицензия MIT · Fork от `0DNANCY/agy-claude-style`, автор `eosglyph`
> Назначение: плагин-улучшение UI для **Google Antigravity 2.33.1+ (v2.36.x ready)**, подключается через Chrome DevTools Protocol (CDP), не трогая файлы хоста.

---

## 1. Структура плагина

168 файлов (включая `.git`). Ключевые директории и файлы:

### 1.1 Корень

| Путь | Назначение |
|---|---|
| `plugin.json` | Манифест Antigravity-плагина: `name`, `displayName`, `version`, `description`, `logo`, `author`, `homepage`, `repository`, `suggestedPrompts` |
| `package.json` | Скрипты Node: `test` (`node --test test/*.test.mjs`), `launch`/`relaunch`/`managed`/`inject`/`watch` (→ `src/inject.js`), `remove` (`src/remove.js`), `build:locales`, `build:installer` |
| `hooks.json` | Одна hook-группа `claude-studio-notify` → событие `Stop` → `node ./scripts/notify-stop.mjs`, `timeout: 10` |
| `mcp_config.json` | MCP-конфиг плагина (хост-мост) |
| `config.example.json`, `i18n-compat.json` | Пример конфига; таблица совместимости i18n |
| `install.sh`, `README.md`, `README.zh-CN.md`, `CHANGELOG.md`, `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `LICENSE` | Установка и документация |

### 1.2 Директории

| Директория | Содержимое |
|---|---|
| **`src/`** (2.4 МБ, 24 файла, ~49 115 строк) | Весь рантайм. Главные файлы: `ui-runtime.js` (**20 366 строк** — весь DOM/UI), `style.css` (**6 841 строк** — все стили и токены), `i18n-locales.js` (3 260), `usage-core.js` (2 740), `cdp.js` (2 515), `lifecycle.js` (2 110), `quota-retry-core.js` (1 471), `notify-core.js` (924), `periodic-core.js` (888), `fork-core.js` (796), `i18n-core.js` (833), `inject.js` (761), `effort-core.js` (731), `periodic-sync.js` (731), `ai-translate-core.js` (696), `watcher-core.js` (665), `i18n-sync.js` (593), `ripple-core.js` (505), `scripts-core.js` (476), `stream-steps-core.js` (440), **`crab-assets.js` (281)**, `sidecar-core.js` (224), **`mascot-core.js` (158)**, `remove.js` (110) |
| **`assets/`** (4.3 МБ) | `logo.svg`, `clawd-banner.svg`, `clawd-moods.svg`, `git-branch.svg`, `agy-gemini-clawd.png/.ico`, `screenshots/*.png` (9 шт.: `effort-slider.png`, `periodic-selector.png`, `usage-monitor-pair.png`, `studio-overview.png`, `studio-panel.png`, `persistent-dock.png`, `palettes-showcase.png`, `context-btw-compact.png`, `workflow-triptych.png`, `installer-overview.png`) |
| **`sidecars/studio/`** (648 КБ) | Отдельное HTML-окно панели: `index.html`, `main.mjs`, `package.json`, `sidecar.json` |
| **`plugin/mcp-host.js`** | MCP-хост (20 КБ на директорию целиком) |
| **`locales/`** (904 КБ) | `manifest.json` + пакеты `ja.json`, `yue.json`, `zh-CN.json`, `zh-TW.json`, `ru.json` |
| **`scripts/`** (100 КБ) | `build-common.mjs`, `build-installer.mjs`, `build-locale-packs.mjs`, `fetch-agy-changelog.mjs`, `notify-stop.mjs`, `ops/check-repo-metrics.mjs`, `ops/sync-periodic-elements.mjs`, `WindowsFileAction.cs` |
| **`installer/`** | C#-установщик: `common/CdpClient.cs`, `common/MiniJson.cs`, `setup/Program.cs`, `setup/app.manifest`, `watcher/Program.cs` |
| **`test/`** (1.8 МБ) | ~60 тестов `*.test.mjs` (в т.ч. `mascot-core.test.mjs`, `effort-core.test.mjs`, `usage-core.test.mjs`, `ripple-core.test.mjs`, `periodic-core.test.mjs`, `dual-ring-quota-hud.test.mjs`, `explicit-dark-palettes.test.mjs`, `sidebar-glass.test.mjs`) |
| **`skills.off/`** | 4 отключённых скилла: `studio-doctor`, `studio-notify`, `studio-setup`, `studio-translation-protect` (по одному `SKILL.md`) |
| `.github/workflows/` | `ci.yml`, `release.yml`, `pr-guard.yml`, `_build-and-test.yml` |

### 1.3 Архитектура рантайма

UMD-фабрики: каждый модуль вида
```js
(function (root, factory) {
  if (typeof module === 'object' && module.exports) module.exports = factory();
  else root.__agCsXxx = factory();
})(typeof globalThis !== 'undefined' ? globalThis : window, function () { ... });
```
`src/inject.js` — точка входа: запускает CDP-инъекцию, `src/ui-runtime.js` собирает глобальные `__agCsMascotCore`, `__agCsCrabAssets`, `__agCsEffortCore`, `__agCsPeriodicCore`, `__agCsUsageCore` и монтирует UI.

Секции `src/style.css` (нумерация по комментариям в файле):
1 Palette Tokens → 2 Shell/Sidebar/Scrollbars → 3 Ripple Field → 4 Studio Home Layout & Usage Dashboard → 5 Composer → **6 Pixel Crab Mascot** → 7 Sidebar & Conversation → 8 Settings Panel → 9 Token HUD Inspector Popover → 10 Per-Turn Token Badges → **11 Effort Slider Popover** → 12 Smooth Typing Cursor → **13 Periodic Table Model Selector** → 13.1 Frosted glass → 13.2 Media capsules → 13.3 Focus halos/shadows → 14 Translate Pill → 15 File Context Menu → 16 Script Output Card → 17 Loading Spinner → Persistent 3-Column Dock → Thought Translation → Quota banner/card → 23 Fork button.

---

## 2. Анимированный пиксельный краб-маскот («Clawd»)

### 2.1 Где лежат спрайты

**`src/crab-assets.js`** (281 строка) — самодостаточный модуль `__agCsCrabAssets`:

- `CRAB_FRAME_MS = 80` — длительность одного кадра, **80 мс → 12.5 fps**.
- `CRAB_GUTTER = 1` — разделительная дорожка в 1px между ячейками спрайт-листа.
- `CRAB_SHEETS` — метаданные 20 листов (см. ниже): `{ frames, box: [x, y, w, h], still }`.
- `CRAB_SHEET_URLS` — для каждого ключа два **base64 data-URI PNG**: `body` (тело) и `ink` (маска контура). Происхождение: «Derived from dsh-claude-style MIT-licensed pixel crab sheets».

`box` — это `[left, top, width, height]` в **пикселях исходного листа**, при этом рендер идёт в **2×** (`frameOffset` умножает на 2, CSS `calc(var(--ag-cs-mascot-w) * 2px)`).

### 2.2 Полный список состояний (20)

| Ключ | frames | box `[x,y,w,h]` | still-кадр | Назначение |
|---|---|---|---|---|
| `idle` | 24 | [24,20,24,16] | 0 | Базовое покойное состояние |
| `idle-look` | 31 | [24,20,24,16] | 0 | Оглядывается («extra») |
| `idle-wave` | 12 | [24,15,24,21] | 0 | Машет клешнёй («extra») |
| `idle-laptop` | 43 | [14,13,34,23] | 0 | Сидит за ноутбуком («extra») |
| `thinking` | 48 | [20,0,30,36] | **24** | Модель думает (`isThinking`), priority 6 |
| `typing` | 6 | [15,22,28,14] | 0 | Генерация идёт (`isRunning`) — «coding», priority 5 |
| `music` | 16 | [19,9,31,27] | 0 | Декоративное |
| `conducting` | 24 | [20,12,29,24] | 0 | Декоративное |
| `building` | 6 | [15,19,28,17] | 0 | Декоративное |
| `error` | 24 | [23,11,26,25] | **4** | Ошибка (`hasError`), priority 8, «moment» с hold 4800 мс |
| `happy` | 32 | [18,6,34,30] | **3** | «attention»-момент, priority 5, hold 5200 мс |
| `notification` | 16 | [24,8,24,28] | 0 | Уведомление |
| `compacting` | 20 | [21,20,30,16] | **3** | Компакция контекста (`/compact`) |
| `sleeping` | 32 | [18,1,31,35] | 0 | Сон после 60 с простоя |
| `waking` | 12 | [24,4,24,32] | **11** | Пробуждение (режим `once`) |
| `poke-left` | 10 | [24,20,27,16] | 0 | Реакция: тычок слева |
| `poke-right` | 10 | [21,20,27,16] | 0 | Реакция: тычок справа |
| `tickle` | 16 | [23,18,26,18] | 0 | Реакция: щекотка |
| `drag` | 8 | [23,12,26,22] | 0 | Перетаскивание краба |

`still` — кадр, на котором замирают при `prefers-reduced-motion` (см. `playCrabAnimation`).

### 2.3 Машина состояний — `src/mascot-core.js` (158 строк, `__agCsMascotCore`)

Константы:
```js
MIN_SHOW_MS      = 1000    // минимальная длительность показа loop-анимации до переключения
SLEEP_AFTER_MS   = 60000   // 60 с покоя → sleeping
EXTRA_MIN_MS     = 20000   // первый «extra» не раньше 20 с
EXTRA_SPAN_MS    = 20000   // + случайный разброс 0..20 с
REACTION_PRIORITY = 10     // реакции на клики перебивают всё
CRAB_EXTRAS      = ['idle-look', 'idle-wave', 'idle-laptop']
```

`MOMENTS` — приоритетные «моменты»:
```js
error:     { state:'error',     animation:'error',  priority: 8, holdMs: 4800 }
attention: { state:'attention', animation:'happy',  priority: 5, holdMs: 5200 }
```
`takeMoment()` ставит момент в очередь `stage.queued`, если текущий момент имеет больший приоритет.

`levelFromActiveInfo(info)` — отображение состояния хоста в уровень:
```
info.hasError   → error     (priority 8)
info.isThinking → thinking  (priority 6)
info.isRunning  → typing    (priority 5)
иначе           → idle      (priority 1)
```

`decideStage(stage, now, level, around)` — ядро выбора:
1. Истёк момент → снять его, запустить очередь.
2. Есть свежая `reaction` → вернуть её с priority 10.
3. Выбрать `pick = max(moment.priority, level.priority)`. Если `pick.state !== 'idle'` → `{key: pick.animation, mode:'loop'}`.
4. Тишина ≥ 60 000 мс → `asleep` → `sleeping` (loop).
5. `waking` → `waking` (mode `once`).
6. Иначе, если `extrasAllowed` и настал `nextExtraAt` → случайный `CRAB_EXTRAS` (mode `once`).
7. Иначе → `idle` (loop).

`switchSettles()` — не прерывать loop, если прошло < `MIN_SHOW_MS`. `nextDecisionAt()` — возвращает момент следующего пересчёта (для планировщика `setTimeout`). `finishStage()` — сброс `extra`/`reaction`/`waking`.

`cellSize(sheet, gutter) = [w + 2gutter, h + 2gutter]`,
`frameOffset(sheet, frame, gutter)`:
```js
const cols = sheet.columns || 8;
return `translate(${ -((frame % cols) * cw + gutter) * 2 }px,
                  ${ -(Math.floor(frame / cols) * ch + gutter) * 2 }px)`;
```

### 2.4 Как реализована анимация — `src/ui-runtime.js` § «Pixel Crab Mascot Player» (строки 5405+)

- `playCrabAnimation(strip, key, mode)` — создаёт **`Element.animate()` (Web Animations API)**: набор ключевых кадров по всем `frames` листа с шагом `CRAB_FRAME_MS`, `fill: 'both'`, `iterations: mode === 'loop' ? Infinity : 1`. При `mode==='once'` последний кадр удерживается, затем `finishStage()` → `stepCrab()`.
- При `prefers-reduced-motion` ставится один `still`-кадр.
- `showCrabSheet(next, now)` — раскладывает лист в CSS-переменные на корне краба:
  `--ag-cs-mascot-sheet` (body URL), `--ag-cs-crab-ink` (ink URL), `--ag-cs-mascot-x/y/w/h`, `--ag-cs-mascot-cell-w`, `--ag-cs-mascot-columns = 8`, `--ag-cs-mascot-strip-h = ch * ceil(frames/8)`, плюс атрибут `data-animation="<key>"` и `data-ready`.
- `stepCrab()` — тикает по `mascotCore.decideStage(...)` и переключает лист.

### 2.5 CSS краба — `src/style.css` § 6 «Pixel Crab Mascot (Clawd on Composer Top-Right Edge)», строки 1971–2056

- `.ag-cs-crab` — `position:absolute; right:6px; bottom: calc(100% + var(--ag-cs-crab-lift,0px)); z-index:8; width:104px; height:72px; transition: opacity 120ms ease, bottom 160ms ease`. При `data-ag-cs-crab-lifted="1"` → `z-index:14`.
- `.ag-cs-crab-sprite` — окно кадра: `left/top/width/height` из `--ag-cs-mascot-*` × 2px, `overflow:hidden; contain: strict`.
- `.ag-cs-crab-strip` — сам спрайт-лист: `background-image: var(--ag-cs-mascot-sheet)`, `image-rendering: pixelated`, `will-change: transform`.
- **`.ag-cs-crab-strip::after`** — перекраска через **CSS-маску**: `background: var(--muted-foreground, #88929f); -webkit-mask: var(--ag-cs-crab-ink) no-repeat 0 0 / 100% 100%`. Т.е. цвет краба всегда наследуется от палитры.
- `.ag-cs-crab-hit` — невидимая зона клика 48×32 px (`left:48px; top:40px`), `cursor: grab/grabbing` — тут живут `poke-left`, `poke-right`, `tickle`, `drag`.
- `[data-ag-cs-crab-tucked="1"]` — краб плавно исчезает (`opacity:0`), когда над композером открыта popup-команда; размечает JS-функция `syncCrabClearance()`.
- `html[data-ag-cs-style="1"] [data-ag-cs-queued="1"], [data-ag-cs-takeover="1"] { margin-bottom:46px }` — карточки не наезжают на краба.

Тест: `test/mascot-core.test.mjs`.

---

## 3. Цветовые токены и типографика (primitive → semantic → component)

Всё в одном файле **`src/style.css`**, секция `/* ── 1. Palette Tokens ── */` (строки 7–721).

### 3.1 Уровень 0 — переключатель палитры (primitive selector)

Пять палитр, задаётся `html[data-ag-cs-style][data-ag-cs-palette="..."]`:

| Значение | Секция | Режим |
|---|---|---|
| `obsidian-dark` | 1a, стр. 11 | тёмный (принудительный) |
| `obsidian` | 1b, стр. 130 | светлый (принудительный) |
| `claude-dark` | 1c, стр. 252 | тёмный (принудительный) |
| `claude` | 1d, стр. 371 | светлый (принудительный) |
| `host` | 1e, стр. 493 | следует за темой хоста (fallback через `color-mix`) |

Селекторы перечисляют `body.theme-light`, `body.light-theme`, `body.light` и т.д., чтобы перебить инлайн-стили Antigravity. Секции 1f/1g нейтрализуют Prism-подсветку хоста под принудительную тему.

### 3.2 Уровень 1 — primitive / host tokens (переопределяются `!important`)

Семейства: `--background`, `--content`, `--shell`, `--shell-canvas`, `--body-background`, `--foreground`, `--sidebar`, `--sidebar-secondary`, `--sidebar-muted`, `--card`, `--card-border`, `--border`, `--popover`, `--popover-foreground`, `--glass`, `--glass-border`, `--glass-shadow`, `--secondary`, `--secondary-foreground`, `--muted`, `--muted-foreground`, `--placeholder`, `--primary`, `--primary-foreground`, `--link`, `--error`, `--warning`, `--success`, `--code-foreground`, `--home-glow`, `--scrim`, `--glass-highlight`, `--fg-cursor`, `--focus-ring-color`, `--focus-ring-offset-color`, `--bg-selection`, `--bg-selection-overlay`, `--bg-cursor-line`, `--onyx-frame`, `--onyx-well`, `--onyx-raised`, `--onyx-selected`, `--onyx-key`, и зеркальные `--vscode-*` для редактора.

**Сводная палитра (значения для 4 явных тем):**

| Токен | obsidian-dark | obsidian (light) | claude-dark | claude (light) |
|---|---|---|---|---|
| `--background` | `#13161d` | `#fbfcff` | `#191919` | `#ffffff` |
| `--shell-canvas` | `#13161d` | `#f7f9ff` | `#1f1f1f` | `#fafafa` |
| `--foreground` | `#f4f9ff` | `#131416` | `#fdfdfd` | `#161616` |
| `--card` | `#1b1e26` | `#ffffff` | `#232323` | `#ffffff` |
| `--card-border` | `#2c3038` | `#d4d8e3` | `rgba(255,255,255,.14)` | `#dedede` |
| `--border` | `#23262e` | `#e3e6ef` | `rgba(255,255,255,.09)` | `#e9e9e9` |
| `--primary` | `#4d6bfe` | `#4d6bfe` | **`#d97757`** | **`#d97757`** |
| `--link` | `#8fa4ff` | `#3b56d9` | `#8ab4f8` | `#184f95` |
| `--error` | `#ef8585` | `#dc3545` | `#ef8585` | `#dc3545` |
| `--warning` | `#e2a45f` | `#ac830b` | `#e2a45f` | `#ac830b` |
| `--success` | `#63c59a` | `#1f8b4c` | `#63c59a` | `#1f8b4c` |
| `--muted-foreground` | `#88929f` | `#646871` | `#9c9395` | `#70696b` |
| `--placeholder` | `#656e79` | `#8e94a0` | `#776f71` | `#91888b` |
| `--scrim` | `rgba(7,9,13,.72)` | `rgba(19,20,22,.36)` | `rgba(0,0,0,.64)` | `rgba(22,22,22,.32)` |
| `--onyx-frame` | `#0e1117` | `#f7f9ff` | `#141414` | — |
| `--onyx-well` | `#161922` | `#f0f1f4` | `#1f1f1f` | — |

Набор `--ag-*` (host-level component hooks):
`--fg-cursor`, `--ag-user-bubble`, `--ag-composer-border`, `--ag-composer-border-focus`, `--ag-accent-fill` (`#4d6bfe`), `--ag-accent-fill-hover` (`#6a84ff` / `#3b56d9`), `--ag-focus` (`rgba(77,107,254,.55)`), `--ag-selection`, `--ag-scroll-thumb`, `--ag-scroll-thumb-active`, `--ag-sidebar-text` (`#acb5c0`), `--ag-sidebar-text-strong`, `--ag-sidebar-label` (`#88929f`).

### 3.3 Уровень 2 — semantic токены Claude Studio (`--ag-cs-*`)

Определены для `obsidian-dark` (стр. 85–117) и дублируются/переопределяются для остальных палитр; для `host` — через `color-mix` (стр. 493–534):

| Группа | Токены | obsidian-dark |
|---|---|---|
| Поверхности | `--ag-cs-canvas`, `--ag-cs-sidebar`, `--ag-cs-composer-bg`, `--ag-cs-popover-bg`, `--ag-cs-panel-bg`, `--ag-cs-tile-bg`, `--ag-cs-tile-border`, `--ag-cs-pill-bg`, `--ag-cs-pill-border`, `--ag-cs-tab-active`, `--ag-cs-bubble` | `#13161d`, `#13161d`, `#0e1117`, `#1b1e26`, `rgba(42,45,54,.94)`, `rgba(65,70,76,.86)`, `transparent`, `rgba(19,22,29,.65)`, `rgba(244,249,255,.14)`, `#383b45`, `#262b36` |
| Границы | `--ag-cs-border-1`, `--ag-cs-border-2` | `#23262e`, `#2c3038` |
| Взаимодействие | `--ag-cs-hover-wash`, `--ag-cs-focus-ring`, `--ag-cs-focus-halo` | `rgba(244,249,255,.08)`, `.22`, `.08` |
| Тени | `--ag-cs-composer-shadow` | `0 4px 14px rgba(0,0,0,.32), 0 1px 3px rgba(0,0,0,.18)` |
| Акцент / данные | `--ag-cs-accent` `#4d6bfe`, **`--ag-cs-data-ink` `#3b6ecf`**, **`--ag-cs-heat-empty` `#41444d`** | — |
| Ripple | `--ag-cs-ripple-ink` `#88929f`, `--ag-cs-ripple-wave` `#7fa6ff` | — |
| **Effort-градиент** | `--ag-cs-effort-low #4d6bfe`, `--ag-cs-effort-med #6b84ff`, `--ag-cs-effort-high #8fa4ff`, `--ag-cs-effort-xhigh #b0bfff` | 4 ступени синего |
| Тултип | `--ag-cs-tip-bg #f4f9ff`, `--ag-cs-tip-fg #13161d` | инверсия |
| Предупреждение | `--ag-cs-warn-fg #c28d40`, `--ag-cs-warn-border rgba(217,155,56,.32)`, `--ag-cs-warn-bg rgba(217,155,56,.08)` | — |
| Скроллбар | `--ag-cs-scroll rgba(55,59,64,.9)`, `--ag-cs-scroll-hover rgba(105,109,115,.9)` | — |

### 3.4 Уровень 3 — component-токены

**Секция 13.1/13.2 (frosted glass)**, локальные на `.ag-cs-ps-drawer` и др.:
`--ps-bg`, `--ps-surface`, `--ps-surface-container`, `--ps-surface-high`, `--ps-surface-highest`, `--ps-text`, `--ps-text-var`, `--ps-text-disable`, `--ps-outline-var`, `--ps-outline`, `--ps-hover`, `--ps-accent` (`#1a73e8` light / `#6c8eff` dark), `--ps-tile-shadow-tight`, `--ps-tile-shadow-soft`, `--ps-tile-edge-highlight`, `--ps-tile-edge-side`, `--ps-sheen-top`, `--ps-sheen-bot`, `--ps-noise-blend`, `--ps-noise-opacity`.

**Effort popover**: `--ag-cs-effort-pct` (по умолчанию `66.67%`), `--ag-cs-effort-step-tint`, `--ag-cs-effort-ink`, `--ag-cs-effort-groove rgba(255,255,255,.06)`, `--ag-cs-effort-tick rgba(255,255,255,.24)`.

**Mascot**: `--ag-cs-mascot-sheet`, `--ag-cs-crab-ink`, `--ag-cs-mascot-x/y/w/h`, `--ag-cs-mascot-cell-w`, `--ag-cs-mascot-columns`, `--ag-cs-mascot-strip-h`, `--ag-cs-crab-lift`.

### 3.5 Скругления (радиусы) — фактическая шкала

| Радиус | Применение |
|---|---|
| `9999px` / `999px` | пилюли, чипы, круглые бейджи |
| `50%` | аватары, круглые иконки |
| **`21px`** | Tier-1 rounded input box (композер) |
| **`16px`** | дровер периодической таблицы |
| **`14px`** | поповер effort, drag-over highlight, карточки |
| **`12px`** | панели, карточки |
| `10px`, `9px` (по углам), `8px` | плитки, KPI-тайлы, иконочные плашки (28×28) |
| `7px`, `6px` | кнопки, меню, поля (наиболее частый) |
| `5px`, `4px`, `3px`, `2px` | тонкие элементы, полосы прогресса, heat-ячейки (**`3px`**) |
| `0` | разделители |

### 3.6 Тени

- `--glass-shadow` (тема): `0 20px 44px -12px rgb(0 0 0 / .44), 0 3px 10px -2px rgb(0 0 0 / .30)` (dark) / `0 20px 44px -12px rgb(15 23 42 / .14), 0 3px 10px -2px rgb(15 23 42 / .08)` (light).
- `--ag-cs-composer-shadow`: `0 4px 14px rgba(0,0,0,.32), 0 1px 3px rgba(0,0,0,.18)`.
- Effort popover: `0 18px 42px rgba(0,0,0,.52), 0 2px 8px rgba(0,0,0,.24)` (dark) / `0 14px 34px rgba(15,23,42,.14), 0 2px 8px rgba(15,23,42,.06)` (light).
- Heat tooltip: `0 4px 12px rgba(0,0,0,.28)`.
- Дровер: `0 18px 48px rgba(15,23,42,.14), 0 4px 14px rgba(15,23,42,.06), inset 0 1px 0 rgba(255,255,255,.85)` (light) / `0 22px 56px rgba(0,0,0,.52), 0 6px 18px rgba(0,0,0,.30), inset 0 1px 0 rgba(255,255,255,.06)` (dark).
- `--ps-tile-shadow-tight` / `--ps-tile-shadow-soft` — плотные/мягкие тени плиток.

### 3.7 Типографика

- **Семейство по умолчанию**: `var(--font-sans, system-ui, sans-serif)` — наследуется от хоста.
- **Явные исключения**:
  - Периодическая таблица (`.ag-cs-ps-drawer`): `'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif`.
  - Effort-значение (`.ag-cs-effort-value`): тот же Inter-стек.
  - Код/моно: `ui-monospace, SFMono-Regular, Menlo, Consolas, monospace`.
- **Шкала кеглей** (частота в `style.css`): `12px` (24×), `11px` (23×), `12.5px` (19×), `13px` (16×), `11.5px` (16×), `10.5px` (12×), `14px` (6×), `13.5px` (5×), `10px` (5×), `9px`, `8.5px`, `15px`, `16px`, `18px`, `20px`.
- **Начертания**: 400 (основной), 500 (заголовки поповеров, `font-size:13px; font-weight:500`), 700 (значение effort: `13.5px/700`), `font-weight:600` у KPI-значений.
- **Табличные цифры**: `font-variant-numeric: tabular-nums` в heat-тултипе и KPI.
- **Линейные высоты**: 16/17/22 px (`line-height:16px` у `--ag-cs-home-fun`, `17px` у тултипа, `22px` у заголовка дровера).

---

## 4. Плавные анимации и микровзаимодействия

### 4.1 Все `@keyframes` (21 шт., `src/style.css`)

| Ключ | Строки | Тело | Длительность/кривая по умолчанию |
|---|---|---|---|
| `ag-cs-pulse` | 1138 | `0%,100%{opacity:1} 50%{opacity:.45}` | `1.5s ease-in-out infinite` (skeleton) |
| `ag-cs-bar-grow` | 1190 | `from{transform:scaleY(0)} to{scaleY(1)}` | `260ms cubic-bezier(.22,1,.36,1) both` |
| `ag-cs-pop-in` | 2407 | `from{opacity:0;translateY(4px) scale(.98)}` | `120ms cubic-bezier(.16,1,.3,1)` |
| `ag-cs-swap-in-up` | 3267 | `opacity 0→1, translateY 7px→0` | `150ms cubic-bezier(.22,1,.36,1)` |
| `ag-cs-swap-in-down` | 3271 | `translateY -7px→0` | `150ms cubic-bezier(.22,1,.36,1)` |
| `ag-cs-swap-out-up` | 3275 | `translateY 0→-7px, opacity→0` | `150ms cubic-bezier(.22,1,.36,1)` |
| `ag-cs-swap-out-down` | 3279 | `translateY 0→7px, opacity→0` | `150ms cubic-bezier(.22,1,.36,1)` |
| `ag-cs-codex-sweep` | 3597 | `translateX 100%→-100%` | бегущая полоса |
| `ag-cs-codex-star-sweep` | 3601 | `0%{0,0;op:0} 6%{op:1} 94%{op:1} 100%{translate3d(-100%,0,0);op:0}` | слой звёзд |
| `ag-cs-caret-blink` | 3646 | `0%,100%{op:1} 50%{op:0}` | плавный курсор |
| `ag-cs-ps-pop-in` | 3741 | `translateY(8px) scale(.975) → none` | `175ms cubic-bezier(.22,1,.36,1) forwards` |
| `ag-cs-ps-spin` | 3809 | `rotate 0→360deg` | спиннер |
| `ag-cs-ps-roll` | 4029 | `translateY 0 → calc(var(--roll-steps) * -1.35em)` | `0.9s cubic-bezier(.65,0,.35,1) .15s both` |
| `ag-cs-ps-neon-flip` | 4137 | `rotateY 0→180deg` | `0.66s cubic-bezier(.22,1,.36,1) .08s both` |
| `ag-cs-ps-sheen` | 4168 | `translateX -140%→140%, opacity 1→0` | блик по плитке |
| `ag-cs-pt-spin` | 4790 | `rotate 360deg` | спиннер тайтлбара |
| `ag-cs-file-menu-in` | 4821 | `scale(.96) translateY(-2px) → none` | `110ms cubic-bezier(.16,1,.3,1)` |
| `ag-cs-script-card-in` | 4928 | `translateY(8px) scale(.99) → none` | `150ms cubic-bezier(.22,1,.36,1)` |
| `ag-cs-halo-step` | 5140 | `100%{rotate(1turn)}` | 12-tick halo ring |
| `ag-cs-thought-spin` | 5767 | `rotate 360deg` | индикатор перевода |
| `ag-cs-fork-pulse` | 6795 | `0%,100%{op:.45;scale(.94)} 50%{op:1;scale(1.04)}` | пульс кнопки fork |

### 4.2 Кривые безье (частота использования)

| Кривая | Роль | Примеры |
|---|---|---|
| **`cubic-bezier(0.22, 1, 0.36, 1)`** (easeOutQuint) | основная «пружинистая» кривая UI | bar-grow 260ms, swap 150ms, ps-pop-in 175ms, neon-flip 660ms, script-card 150ms, transform 55ms |
| **`cubic-bezier(0.16, 1, 0.3, 1)`** (easeOutExpo) | быстрый вход поповеров/меню | pop-in 120ms, file-menu-in 110ms |
| **`cubic-bezier(0.23, 1, 0.32, 1)`** | раскрытие | grid-template-rows 160ms, transform 130ms |
| **`cubic-bezier(0.65, 0, 0.35, 1)`** (easeInOutCubic) | «карусель» значений | ps-roll 0.9s |
| **`cubic-bezier(0.2, 0.8, 0.2, 1)`** | flex-layout dock | width/flex-basis 160ms |

### 4.3 Типовые `transition`

- `background-color 220ms ease` — heat-ячейки.
- `width 220ms cubic-bezier(.22,1,.36,1), background-color 180ms ease` — прогресс-бар.
- `width 140ms cubic-bezier(.22,1,.36,1), opacity 140ms ease, background-color 140ms ease` — KPI/бейджи.
- `translate 140ms cubic-bezier(.22,1,.36,1)` — значение effort.
- `color 140ms ease` — `--ag-cs-effort-ink`.
- `opacity 100ms ease, transform 100ms ease` — heat-тултип (`scale(.95) → scale(1)`).
- `opacity 120ms ease, bottom 160ms ease` — подъём/опуск краба (`--ag-cs-crab-lift`).
- `transform 130ms cubic-bezier(.23,1,.32,1), opacity 150ms ease` — плитки периодической таблицы.
- `grid-template-rows 160ms cubic-bezier(.23,1,.32,1)` — аккордеон.

### 4.4 Прочие микровзаимодействия

- **ASCII Ripple Field** (`src/ripple-core.js`, § 3 CSS) — интерактивное поле-волна на главной.
- **Плавный курсор** (§ 12, `.ag-cs-smooth-caret`) — глиссада вместо резкого прыжка каретки.
- **Frosted glass** (§ 13.1–13.2): `backdrop-filter: blur(20px) saturate(1.2)` (light) / `blur(22px) saturate(1.25)` (dark), 1px specular highlight через `inset 0 1px 0`, шум `--ps-noise-opacity .065/.085`.
- **12-tick halo ring** (§ 17) — замена спиннера загрузки Gemini-chan.
- **3D Flip hero tile** (§ 13, `ag-cs-ps-neon-flip`).
- **Sweep/Sheen** по плиткам (`ag-cs-codex-sweep`, `ag-cs-ps-sheen`).
- Уважение `prefers-reduced-motion`: `motionReduced()` в `ui-runtime.js` отключает WAAPI-анимации краба, матрицу effort и т.д.

---

## 5. Тепловая карта использования (heatmap)

### 5.1 Где реализовано

| Слой | Файл | Строки |
|---|---|---|
| Данные | `src/usage-core.js` | константы 5–7, `homeHeatGrid()` 424–443, `aggregateUsageRollup()` 445+ (сбор `allDayTotals`), экспорт `grid` строка **581**, реэкспорт 2692–2712 |
| Рендер | `src/ui-runtime.js` | `heatTipEl` 1791, `showHeatTip()` 1824, `hideHeatTip()` 1842, построение сетки 1946–1971 |
| Стили | `src/style.css` | секция `/* 26x7 Activity Heatmap Grid */`, строки **1058–1136** |
| Тесты | `test/usage-core.test.mjs` | — |

### 5.2 Константы и формат данных

```js
const HOME_HEAT_WEEKS = 26;                  // 26 недель × 7 дней
const HOME_HEAT_RAMP  = [8, 28, 52, 76, 100]; // 5 уровней интенсивности, %
const HOME_HEAT_STEPS = HOME_HEAT_RAMP.length; // = 5
```

**Вход** `homeHeatGrid(dayTotalsMap, nowDate)` — `dayTotalsMap: { "YYYY-MM-DD": number /* токены */ }`.

**Алгоритм:**
1. `today` — обрезанный до полуночи `nowDate`; `start = today − (26*7 − 1)` дней, затем откат к воскресенью (`start.setDate(start.getDate() - start.getDay())`) — сетка всегда начинается с недели.
2. Пройти все дни от `start` до `today`, собрать `cells[]`.
3. Найти `peak` — максимум токенов за день.
4. `level = max(1, min(5, ceil(tokens / peak * 5)))`, при `tokens ≤ 0` → `level = 0`.

**Выход:**
```js
{
  cells: [ { date: "YYYY-MM-DD", tokens: number, level: 0|1|2|3|4|5 }, ... ],  // ровно 26*7 = 182 (с обрезкой по сегодня)
  peak: number
}
```

Источник `allDayTotals` заполняется в `aggregateUsageRollup()` **вне фильтра диапазона** (комментарий: «heat grid shows 26 weeks always»), т.е. heat всегда за полгода, а KPI/чарты — за выбранный `HOME_RANGES` диапазон (`homeRangeStart(rangeObj.days, nowDate)`).

### 5.3 Рендер

```js
const heat = document.createElement('div');
heat.className = 'ag-cs-home-heat';
for (const c of data.grid.cells) {
  const sq = document.createElement('span');
  sq.className = 'ag-cs-home-heat-cell';
  sq.setAttribute('data-level', String(c.level));
  sq.setAttribute('data-tip', `${дата} — ${токены} tokens`);
  sq.setAttribute('aria-label', tip);
  heat.appendChild(sq);
}
heatTipEl = document.createElement('span');   // .ag-cs-home-heat-hint
```
Повесить `mouseover` → `showHeatTip(cell, heat)` и `mouseleave` → `hideHeatTip()`. `showHeatTip` позиционирует тултип **над** ячейкой, либо снизу, если снизу больше места (`sideBelow = below > above && below >= tBox.height + 6`), и центрирует по горизонтали с клампом к границам сетки.

**CSS-сетка:**
```css
.ag-cs-home-heat {
  display: grid;
  grid-auto-flow: column;                 /* колонки = недели */
  grid-template-rows: repeat(7, 1fr);     /* строки = дни недели */
  grid-auto-columns: 1fr;
  gap: 3px;
  contain: layout style;
}
.ag-cs-home-heat-cell { aspect-ratio:1; border-radius:3px; background: var(--ag-cs-heat-empty); transition: background-color 220ms ease; }
```
**5 уровней через `color-mix`** (привязка к `--ag-cs-data-ink`):
```css
[data-level="1"] { background: color-mix(in srgb, var(--ag-cs-data-ink) 22%, var(--ag-cs-heat-empty)); }
[data-level="2"] { ... 42% ... }
[data-level="3"] { ... 64% ... }
[data-level="4"] { ... 84% ... }
[data-level="5"] { background: var(--ag-cs-data-ink); }   /* чистая краска */
```
Тултип: `--ag-cs-tip-bg/--ag-cs-tip-fg`, `12px/500`, `tabular-nums`, `box-shadow: 0 4px 12px rgba(0,0,0,.28)`, вход `opacity 0→1 + scale(.95)→1` за `100ms ease`.

**Skeleton:** `[data-skeleton] .ag-cs-home-heat-cell { animation: ag-cs-pulse 1.5s ease-in-out infinite }`.

Соседние KPI (3×2 grid, `.ag-cs-home-stat`): Sessions, Messages, Total tokens, Active days, Peak hour, Favorite model + «книжная» метафора объёма (`data.funBook`).

---

## 6. Ползунок / переключатель варианта модели

Здесь **две** отдельные сущности: (А) ползунок уровня рассуждений (effort) внутри одного семейства моделей и (Б) полноэкранный переключатель семейств моделей.

### 6.1 Ползунок уровня рассуждений (Effort Slider)

**Логика — `src/effort-core.js` (731 строка, `__agCsEffortCore`)**

1. **Лестница силы** `EFFORT_STRENGTH` (frozen):
   `none/off = 0`, `minimal = 1`, `light = 2`, `low = 3`, `medium = 4`, `high/on = 5`, `xhigh = 6`, `max = 7`, `ultra = 8`.

2. **Тиры `EFFORT_TIERS`** — 6 мета-тиров, каждый с полной локализацией (`zh-CN`, `zh-TW`, `yue`, `en`, `ru`, `ja`):

   | id | display | tint | rgb | ru-label | ru-desc |
   |---|---|---|---|---|---|
   | `low` | Low | `#9d9eff` | 157,158,255 | Низкое рассуждение | Максимальная скорость · Для быстрых правок и простых задач |
   | `medium` | Medium | `#6d6eff` | 109,110,255 | Среднее рассуждение | Сбалансированно · Оптимальная скорость и глубина анализа |
   | `high` | High | `#5254ff` | 82,84,255 | Глубокий анализ | Глубокий анализ · Для сложного кода и многошаговой отладки |
   | `xhigh` | XHigh («Extra High»/«Extra» из бейджа) | `#a359ff` | 163,89,255 | Сверхвысокий уровень | Расширенное рассуждение и проверка |
   | `max` | Max | `#a359ff` | 163,89,255 | Макс. рассуждение | … |
   | (и `ultra`/другие — через `EFFORT_BY_ID`) | | | | | |

3. **Режимы UI** — `normalizeEffortStyle(style)`:
   ```
   false | 'off' | 'none' | 'disabled' → 'off'     (нативный слайдер хоста)
   'chatgpt' | 'codex'                  → 'chatgpt' (звёздная туманность)
   всё остальное                         → 'claude'  (5-строчная точечная матрица)
   ```
   В `ui-runtime.js` режим вешается как `html[data-ag-cs-effort-slider="on|off"]` и `data-ag-cs-effort-accent="on|off"`; выключен слайдер через `cfg.effortSlider === false` / `cfg.effortSliderStyle === 'off'`.

4. **Обнаружение реальных вариантов** `resolveClaudeEffortSteps(modelOptions, selectedLabel, badgeEffort)`:
   - `parseModelLabelEffort(label)` парсит `«<base>» + <effort>` из label модели.
   - Бейдж `extra high` → `xhigh`, `extra` → `xhigh` (display «Extra High»/«Extra»).
   - Группирует `modelOptions` по effort-суффиксу одного `base`; `hasRealVariants = size >= 2`.
   - Если < 2 реальных вариантов — fallback-лестница: `['low','medium','high','xhigh']` (или `['low','medium','high','max']` если текущий `max`).
   - `orderEffortSteps()` сортирует по `EFFORT_STRENGTH`.
   - Возвращает `{ baseName, steps, selectedIdx, hasRealVariants }`.

5. **Физика ползунка**:
   - `DETENT = 0.8` — сила «машинального упора» (detent) в синусоиде `dampTravel(x, span, stepCount)`: `index + t − DETENT·sin(2πt)/(2π)`.
   - `DRAG_THRESHOLD_PX = 3` — порог начала перетаскивания.
   - `nearestStepIndex(x, span, stepCount)` — округление к ближайшему упору.
   - `computeEffortTintPercent(stepCount, index)` → `0…100` → CSS `--ag-cs-effort-pct`.

6. **Две темы ползунка**:
   - **Claude 5-Row Dot Matrix** (`solveField`, `BAND_H=26`, `FIELD_ROWS=5`, `FLASH_S=1.45`, `FLOW_S=4.0`, `SURFACE_S=0.15`, `FLOW_CLUSTERS=9`, `GLOW_PEAK=0.9`, `FLOW_PEAK=0.95`, `PEAK_APEX_SHARE=62`, `PEAK_SHARE_SPREAD=22`) — canvas-поле из точек: `flashAt`/`flowAt`/`composeBlockColour` смешивают акцент, вспышку и поток. Рисуется в `ui-runtime.js` (строки 6704+), 60 fps через RAF.
   - **ChatGPT/Codex Starry Nebula** — константы `CODEX_TRACK_HEIGHT=28`, `CODEX_KNOB_SIZE=28`, `CODEX_KNOB_RADIUS=14`, `CODEX_GOLDEN_RATIO=0.6180339887498949`, `CODEX_MIN_HEIGHT_SLOTS=3`, `CODEX_ENERGY_START=1/3`, `CODEX_ENERGY_END=2/3`, `CODEX_COLOR_BLUE=[77,147,248]`, `CODEX_COLOR_VIOLET=[147,51,234]`, `CODEX_COLOR_DEEP=[76,29,149]`, `CODEX_COLOR_TEXT_VIOLET=[139,92,246]`, `CODEX_STAR_COUNT=22`, `CODEX_STARFIELD_DURATION_FIXED=2`, `CODEX_STARFIELD_DURATION_SPREAD=0.08`, `CODEX_STARFIELD_MIN=0.5`, `CODEX_PARTICLES`. Пружина `CODEX_MOTION = {K:20, A:120, k:40, amax:240, vmax:6, epsX:0.0015, epsV:0.02}` через `codexMotionStep(m, dt, p)` — инерционный доводчик ползунка.

**UI — `src/style.css` § 11 (строки 3149–3611), `.ag-cs-effort-popover`**

- `position: fixed; width: 264px; padding: 13px 16px 15px; border-radius: 14px;`
- `z-index: 2147483550` (максимальный).
- Вход: `animation: ag-cs-pop-in 120ms cubic-bezier(.16,1,.3,1)`.
- Локальные токены: `--ag-cs-effort-pct: 66.67%`, `--ag-cs-effort-step-tint: #6d6eff`, `--ag-cs-effort-ink: color-mix(in oklch, #5254ff var(--ag-cs-effort-pct), #9d9eff)` (тема), светлая: `color-mix(in oklch, #4338ca var(--ag-cs-effort-pct), #6366f1)`, apex: `#a359ff` / `#7c3aed`.
- Структура: `.ag-cs-effort-head` → `.ag-cs-effort-title` (13px/500) + `.ag-cs-effort-value-slot` (grid-overlay `.ag-cs-effort-value` и `.ag-cs-effort-value-preview`, 13.5px/700, `color: var(--ag-cs-effort-ink)`, `transition: color 140ms ease`) + `.ag-cs-effort-ends`; трек `.ag-cs-effort-*` (groove/tick), тики `.ag-cs-effort-*`.
- Смена значения — вертикальный своп `data-swap-dir="up|down"` → `ag-cs-swap-in-up/down 150ms cubic-bezier(.22,1,.36,1)`.
- Codex-вариант: `.ag-cs-codex-track[role="slider"][aria-valuemin][aria-valuemax][aria-valuenow]`, тики `.ag-cs-codex-tick` позиционируются через `codexKnobOffsetOf(codexPctFromIndex(idx, count))`, слой звёзд `ag-cs-codex-star-sweep`, подсветка `ag-cs-codex-sweep`.
- Коммит выбора: `commitSelection(opt, effortId, effortDisplay, fullLabel, onHostResolved)` в `ui-runtime.js` (стр. 6627) — кликом по опции хоста ставит `data-ag-cs-effort="<level>"` на бейдж `.ag-cs-effort-badge` и подменяет label модели.

Скриншот: `assets/screenshots/effort-slider.png`. Тесты: `test/effort-core.test.mjs`.

### 6.2 Переключатель семейств моделей — «Gemini 4 Periodic Table»

**Логика — `src/periodic-core.js` (888 строк)**, экспорт: `PERIODIC_ELEMENTS`, `GEMINI4_SPECS`, `setDynamicSpecs`, `getEffectiveSpecs`, `getSpec`, `parseOptionEffort`, `matchGemini4Element`, `isNonSelectableModelOption`, `isPlanLockedOption`, `findLiveSelectableOption`, `collectPlanLockedOptions`, `parseOrchestratorOption`, `resolveOrchestratorState`, `resolveOrchestratorPlanner`, `computeOrchestratorToggleTarget`, `groupModelOptions`, `pickPreferredVariant`, `filterModelFamilies`, `buildPeriodicSyncPrompt`.

- `PERIODIC_ELEMENTS` — настоящая таблица Менделеева: `{ row, col, num, symbol, name }`, строки 1–7, колонки 1–18 (H/He в строке 1, Li…Ne в 2 и т.д., строки 6–7 помечены «faded»). Каждый элемент сопоставляется с моделью через `matchGemini4Element()`.
- `GEMINI4_SPECS` + `setDynamicSpecs()` — динамические спецификации моделей (синхронизация с AI Studio через `buildPeriodicSyncPrompt()`).
- Группировка вариантов: `groupModelOptions()`, `pickPreferredVariant()` (приоритет `effortId === current → high → medium → первый`), `filterModelFamilies(families, tabId, query)` c табами `all | gemini | orchestrator` + поиск.
- Синхронизация с `periodic-sync.js` (731 строка) и `scripts/ops/sync-periodic-elements.mjs`.

**UI — `src/style.css` § 13 (строки 3651+), `.ag-cs-ps-drawer`**

- Backdrop: `.ag-cs-ps-backdrop { position:fixed; inset:0; z-index:10040; background:transparent }`.
- Дровер: `position: fixed; left: 12px; bottom: 64px; width: min(700px, calc(100vw - 24px)); max-height: min(620px, calc(100vh - 88px)); z-index: 10041; border-radius: 16px;`
- Стекло: `backdrop-filter: blur(20px) saturate(1.2)` (light) / `blur(22px) saturate(1.25)` (dark), `animation: ag-cs-ps-pop-in 175ms cubic-bezier(.22,1,.36,1) forwards`, `transform-origin: bottom center`.
- Компонентные токены `--ps-*` (см. § 3.4), акцент `#1a73e8` (light) / `#6c8eff` (dark).
- Шрифт: `'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif`.
- Заголовок `.ag-cs-ps-title` — `15px/500/22px`.
- Анимации плиток: `ag-cs-ps-sheen` (блик), `ag-cs-ps-neon-flip` (3D-переворот), `ag-cs-ps-roll` («прокрутка» значения за `--roll-steps * -1.35em`), `ag-cs-ps-spin` (спиннер синхронизации).
- Режимы/фильтры: табы категорий, строка поиска, бейджи квот, кнопка прямой синхронизации с AI Studio.

Скриншот: `assets/screenshots/periodic-selector.png`. Тесты: `test/periodic-core.test.mjs`, `test/periodic-sync.test.mjs`.

---

## 7. Резюме для переиспользования

| Что взять | Откуда | Формат |
|---|---|---|
| Пиксельный спрайт-маскот с 20 состояниями и приоритетной машиной состояний | `src/crab-assets.js` + `src/mascot-core.js` + §6 `style.css` | base64 PNG body/ink, WAAPI, CSS-маска для перекраски |
| 3-уровневая система токенов (host → `--ag-cs-*` → component `--ps-*`) с 5 палитрами | `src/style.css` § 1, 13.1 | CSS custom properties + `color-mix` |
| Тепловая карта 26×7 с 5 уровнями через `color-mix` | `src/usage-core.js` `homeHeatGrid()` + `src/ui-runtime.js` 1946 | `{cells:[{date,tokens,level}], peak}` |
| Детент-ползунок с 2 темами (dot-matrix / starry nebula) | `src/effort-core.js` | `DETENT=0.8`, `cubic-bezier(.22,1,.36,1)`, RAF |
| Смена значений вертикальным свопом | `ag-cs-swap-in-up/down` | 150ms, `cubic-bezier(.22,1,.36,1)` |
