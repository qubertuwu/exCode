# Полный аудит дизайна интерфейса `excode-desktop`

- **Цель аудита:** `/home/qubert/.local/bin/excode-desktop` (исходный код: `/home/qubert/Проекты/exCode/packages/desktop`)
- **Референс Liquid Glass:** `https://github.com/ziuus/liquid-glass` (`ARCHITECTURE.md`, `glass-core/src/renderer/glass.wgsl`)
- **Референс Material You:** Google Material 3 / Material 3 Expressive (`SchemeTonalSpot`, HCT, State Layers, Elevation, Shape, Motion)
- **Охват:** WGSL-шейдеры, FX-пайплайн, пружинная физика, палитры, токены, `rune_kit`-интеграция, все кнопки, бары, сайдбар, композер, диалоги, поповеры, тосты, шиты, настройки, карточки сообщений и микро-детали.

---

## Содержание

1. [Критические баги (ломают читаемость или базовую работу UI)](#1-критические-баги)
2. [Liquid Glass vs референс `ziuus/liquid-glass`](#2-liquid-glass-vs-референс-ziuusliquid-glass)
3. [Material You (M3 / M3 Expressive) — ошибки палитры, ролей и поведения](#3-material-you-m3--m3-expressive)
4. [Аудит каждой кнопки, бара, панели и микро-детали](#4-аудит-каждой-кнопки-бара-панели-и-микро-детали)
5. [Архитектурные расхождения и мёртвый код](#5-архитектурные-расхождения-и-мёртвый-код)
6. [Пошаговый план исправлений](#6-пошаговый-план-исправлений)

---

## 1. Критические баги

### 1.1. Чёрный фон на светлой теме Liquid Glass (нечитаемый текст!)
- **Файлы:**
  - `crates/session-view/src/turns/chrome.rs:23-24`
  - `crates/session-view/src/tools/files.rs:545-546`
- **Что не так:**
  ```rust
  if opencode_ui::excode_style::is_liquid_glass() {
      Color::srgb_u8(18, 20, 26).alpha(0.88)
  }
  ```
  Цвет захардкожен **без проверки `p.dark`**. В Light Mode Liquid Glass текст имеет цвет `#0F172A` (тёмный сланец), а фон карточек/пузырей — `#12141A` @ 88% (почти чёрный). Итог — чёрный текст на чёрном фоне.
- **Как исправить:** Заменить на `if p.dark { Color::srgb_u8(18, 20, 26).alpha(0.86) } else { Color::srgb_u8(248, 250, 253).alpha(0.90) }` (или использовать токен `p.code_bg` / отдельный токен `p.card_bg`).

### 1.2. Невидимое `disabled`-состояние кнопки отправки (`submit_button`)
- **Файл:** `crates/opencode-ui/src/widgets.rs:218-276`
- **Что не так:**
  - В **Material You** (`L237-239`) при `!live` кнопка отключает клик (`disabled(true)`), но **не тускнеет** и **не останавливает вращение** шейдера `m3_cookie_button` (`clock(true)`).
  - В **Liquid Glass** (`L258-260`) `glass_surface` перезаписывает заливку одинаковым `surface` для `live == true` и `live == false`.
  - В `submit_ink()` (`L268-275`) для обоих скинов возвращается `p.q.submit_text` со 100% непрозрачностью без учёта `live`.
- **Как исправить:**
  - При `!live` в M3: статичная форма без вращения (`clock(false)`), заливка `on_surface.alpha(0.12)`, иконка `on_surface.alpha(0.38)` (по спецификации M3 Disabled FAB/Button).
  - При `!live` в Liquid Glass: иконка `p.q.submit_text.alpha(0.38)`, приглушённый `glass_surface` без `interactive_pill`.

### 1.3. `glass_surface()` молча уничтожает `fill`, `border` и игнорирует `corners`
- **Файл:** `crates/opencode-ui/src/excode_fx.rs:451-482`
- **Что не так:**
  - Сигнатура `fn glass_layer(mut el: El, _corners: [f32; 4], dark: bool, tinted: bool) -> El` — параметр `_corners` **вообще не используется**. Вызовы `glass_surface(el, radius, ...)` и `glass_overlay(el, [10.0, 10.0, 0.0, 0.0], ...)` (`apps/desktop/src/shell/view/session.rs:331`) не применяют переданные радиусы.
  - Строки `L473-475` безусловно делают:
    ```rust
    el.vis.fill = surface;
    el.vis.set_border(0.0, Color::TRANSPARENT);
    ```
    Это уничтожает:
    1. заливку `p.q.submit` у `submit_button` (`widgets.rs:253`),
    2. заливку `p.bg_accent` у кнопки «Новая сессия» (`sidebar.rs:457`),
    3. **фокус-рамку** у поля фильтра `filter_field_frame` (`panel_chrome.rs:172-181`) — при фокусе поля нет никакой индикации!
- **Как исправить:**
  - Применять `el = el.corners(corners);` внутри `glass_layer`.
  - Разделить `glass_surface` (нейтральное стекло) и `glass_accent_surface` (для CTA-кнопок вроде Submit / New Session), либо сохранять пользовательский tint, если он явно передан.
  - Не затирать `border`, если элемент в состоянии фокуса (либо рисовать фокус-кольцо через `focus_ring` / `Pal::ring_out`).

### 1.4. Сломанная формула цвета `success` в Material You (красный «успех»!)
- **Файл:** `crates/opencode-ui/src/excode_palette.rs:152-153`
- **Что не так:**
  ```rust
  let success_pal = TonalPalette::from_hue_and_chroma(hct.hue + 210.0, 46.0);
  ```
  Оттенок `success` вычисляется поворотом сида на `+210°`. При выборе пресета **Mint** (`#2E6B4E`, `hue ≈ 155°`) получается `155 + 210 = 5°` — **красный** цвет для статуса `connected` / `success`! При **Crimson** (`hue ≈ 25°`) получается **синий** (`235°`).
- **Как исправить:** Зафиксировать базовый зелёный оттенок (`145.0°`) с мягкой M3-гармонизацией к `hct.hue` (сдвиг не более ±15°).

### 1.5. Залипание `press = 1.0` и «замерзание» пружин без движения мыши
- **Файлы:**
  - `apps/desktop/src/shell/view/mod.rs:288-295`
  - `crates/opencode-ui/src/excode_fx.rs:344-400`
- **Что не так:**
  - `sync_backdrop_fx(..., press = 1.0, ...)` вызывается на клике, а сброс в `0.0` — только на `pointer_move`. Если кликнуть и не двигать курсор, преломление (`1.28×`) и `ptr_glow` залипают навсегда.
  - `LiquidPhysicsState::update(dt)` вызывается только внутри `update_pointer()`, а не по тику анимации — пружина `press` и `smin_k` замирает в промежуточном состоянии, как только мышь остановилась.
- **Как исправить:**
  - Сбрасывать `press = 0.0` на событии `pointer_up` / `pointer_cancel`.
  - Двигать `LiquidPhysicsState` в frame-tick только пока `!state.is_settled()`, и останавливать тик, когда все пружины успокоились (0% CPU в idle).

### 1.6. `kit_from()` игнорирует скины при `p.theme == 0` и не меняет радиусы `rune_kit`
- **Файл:** `crates/opencode-ui/src/palette.rs:764-788`
- **Что не так:**
  - На строке `L769`: `if p.theme == 0 { return k; }` — если активен `EXCODE_SKIN=material-you` или `EXCODE_SKIN=liquid-glass` поверх базовой темы, все виджеты `rune_kit` (`Button`, `Badge`, `Input`, `Select`) остаются в оригинальных цветах OpenCode.
  - `kit_from` вообще не трогает радиусы `k.r` — все стандартные кнопки (`widgets::button`) остаются с жёсткими `6px` углами и высотой `28px` во всех скинах.
- **Как исправить:** Проверять `if p.theme == 0 && crate::excode_style::is_original() { return k; }` и прокидывать скин-радиусы в `k.r` (полные pill `999.0` для кнопок/бейджей в Material You и Liquid Glass).

---

## 2. Liquid Glass vs референс `ziuus/liquid-glass`

### 2.1. Сравнительная таблица оптики

| Компонент оптики | Референс `ziuus/liquid-glass` | Текущий `exCode` | Ошибка и визуальный эффект |
|---|---|---|---|
| **Профиль фаски** | $C^1$-непрерывный `1.0 - smoothstep(0.0, 1.0, t)` (нулевые производные на обоих концах) | `thickness_arc(t) = sqrt(t * (2.0 - t))` (`backdrop_composite.wgsl:86-89`) | Бесконечный наклон на кромке ($t \to 0$) и резкий излом на границе фаски ($t = 1$) — видна «ступенька»/перелом. |
| **Спектральная дисперсия** | 7-tap Cauchy (`for i in 0..7`) с треугольными весами + **зеркальный** clamp UV | 3-tap RGB (`uv_r`, `uv_g`, `uv_b`) + жёсткий `clamp(uv, 0.001, 0.999)` (`backdrop_composite.wgsl:198-205`) | Грубое красно-синее двоение вместо плавного спектра; на краях окна пиксели растягиваются в полосы. |
| **Резкость преломления** | В Clear-режиме (`blur = 0`) преломляется **чёткий** `background_texture` | Всегда сэмплируется `blurred` (`BackdropBlur::new(4.0)` даже в Clear) (`excode_fx.rs:479`) | Даже чистое стекло выглядит мыльным, нет кристаллического увеличения линзы. |
| **Френель** | Приближение Шлика $F_0 + (1 - F_0)(1 - \cos\theta)^5$ | **Отсутствует** — заменён плоским `face_grade` + белой пеленой `mix(rgb, 1.0, 0.14..0.42)` (`backdrop_composite.wgsl:223-225`) | Нет физического блеска на скользящих углах; Light Mode превращается в мутный белый пластик. |
| **Край и блики** | **0 нарисованных обводок**. Только направленный 1.0px specular-блик строго со стороны ключевого света `(-0.45, -0.65)` | 1) Двойные блики (top-left + 0.65× bottom-right); 2) 360° вращающийся `rim_shimmer`; 3) 360° тёмная обводка `outer_hair` в Light Mode (`backdrop_composite.wgsl:251-275`) | Контур выглядит как нарисованная 2D-рамка с постоянным «неон-шиммером». |
| **Контактная тень** | Направленная 7.0px тень строго вниз-вправо (`-light_dir`), макс. 7% opacity (Light) / 3.5% (Dark), `0` ореола на освещённой стороне | Огромная диффузная тень во все стороны `y: 12, blur: 32, alpha: 0.38` (Dark) / `y: 8, blur: 24, alpha: 0.11` (Light) (`excode_fx.rs:431-447`) | Тяжёлый чёрный «дым» по всему периметру, включая освещённую верхнюю кромку. |
| **Idle-нагрузка** | **0.0% CPU/GPU** в простое | `AMBIENT_BG_WGSL` с `.clock(true)` (`excode_fx.rs:280`) + `rim_shimmer` с `u.fx.x` перерисовывают всё окно каждый кадр | Постоянный расход GPU/батареи в покое. |

### 2.2. Прочие ошибки Liquid Glass
1. **Непрозрачный `glass_popover_surface` с двойной рамкой** (`excode_fx.rs:486-516`):
   - Заливка `alpha(0.88)` Dark / `alpha(0.94)` Light практически полностью перекрывает `BackdropBlur(18.0)` — пользователь платит полную цену GPU-размытия и преломления, видя лишь 6–12% фона.
   - Поверх бликов `backdrop_composite.wgsl` накладываются ещё `set_border(1.0, rim_border)` и `inset box_shadow(y: 1.0)` → эффект «двойной рамки».
2. **Нулевая иерархия поверхностей и полная ахроматичность** (`excode_palette.rs:70-118`):
   - `layer1 == layer2 == layer3 == q.layer4 == frost == search_bg == q.neutral == standard.surface == glass_tint`. Вложенные карточки и поля никак не отделяются по глубине от родительских панелей.
   - `accent == text == icon == interactive == switch_thumb == q.focus == crystal` (чисто белый/чёрный). Выбранный пользователем акцент (`m3_seed`) игнорируется на всех контролах.
3. **Непроверенный масштаб координат курсора (`ptr_glow`)** (`backdrop_composite.wgsl:260-265`): `screen = i.pos.xy + projection.xy` работает в физических пикселях фреймбуфера, тогда как `update_pointer` / `sync_backdrop_fx` передают `ev.window_x, ev.window_y` (логические пиксели). На HiDPI (1.5× / 2×) пятно свечения курсора смещается от реального курсора.

---

## 3. Material You (M3 / M3 Expressive)

### 3.1. Палитра и HCT-роли (`excode_palette.rs` + `m3_hct.rs`)
1. **Неиспользуемые роли из `m3_hct::scheme()`**: структура `Scheme` (`m3_hct.rs:176-209`) уже вычисляет `error`, `on_error`, `error_container`, `on_error_container`, `tertiary`, `on_tertiary`, `tertiary_container`, `inverse_surface`, `inverse_on_surface`, `surface_dim`, `surface_bright`, `surface_container_lowest`, но `material_you()` (`excode_palette.rs:130-212`) **не маппит** их в `Pal`.
   - `pal.danger` / `pal.warning` / `pal.v2.bg_inverse` остаются от базовой темы и визуально конфликтуют с сидом.
2. **Все иконки покрашены в `primary`** (`excode_palette.rs:168`): `pal.icon = primary;` нарушает M3 — стандартные иконки должны быть `on_surface` (активные) и `on_surface_variant` (обычные), а `primary` резервируется для акцентов и выбранных состояний.
3. **Сломана типографическая иерархия в Dark Mode** (`excode_palette.rs:165, 170`): `pal.faint = on_surface_variant` равен `pal.muted` — вторичные подписи и третичные метаданные сливаются.
4. **Чрезмерно прозрачные границы** (`excode_palette.rs:173-175`): `outline_variant` (тон 30/80) дополнительно режется до `alpha(0.55)` и `alpha(0.32)`, из-за чего разделители становятся еле заметными.
5. **Тосты не соответствуют M3 Snackbar** (`crates/opencode-ui/src/toast/view.rs:596-597`): используют `p.layer2` вместо `inverse_surface` + `inverse_on_surface`.

### 3.2. Неправильное применение шейдеров M3
1. **`m3_surface` (hover-свечение + ink-ripple) навешен на статические контейнеры**:
   - Сайдбар (`apps/desktop/src/shell/view/sidebar.rs:190`),
   - Модальные диалоги (`crates/opencode-ui/src/widgets.rs:198`, `crates/opencode-ui/src/dialog.rs:279`),
   - Поповеры (`crates/opencode-ui/src/popover/mod.rs:205, 771`),
   - Поле ввода композера (`crates/session-view/src/composer/view.rs:82`) — каждый клик для перемещения текстового курсора запускает волну ink-ripple по всему блоку!
   - **По M3:** state-layer и ripple применяются **только** к интерактивным контролам (кнопкам, строкам списков, чипам, табам).
2. **Бесконечное вращение `m3_cookie_button`** (`crates/opencode-ui/src/excode_fx.rs:69-71`):
   - Постоянный `rot = t * 0.38` на кнопках Submit, «Новая сессия» и Jump сжигает GPU в простое и противоречит M3 Expressive (формы должны плавно морфить и поворачиваться при **hover / press / смене состояния / загрузке**, а не крутиться как спиннер в покое).

---

## 4. Аудит каждой кнопки, бара, панели и микро-детали

| Элемент | Файл и строки | Найденные ошибки | Что сделать |
|---|---|---|---|
| **Стандартные кнопки `widgets::button`** | `crates/opencode-ui/src/widgets.rs:25-36`, `palette.rs:764-788` | Квадратные углы `6px`, высота `28px`, нет pill-радиуса, нет `interactive_pill`, игнорируют скин при `p.theme == 0`. | Прокинуть радиусы и скин-токены в `kit_from()`; убрать ранний return при активном скине; добавить скин-стилизацию для `Button`. |
| **Кнопка Submit в композере** | `crates/opencode-ui/src/widgets.rs:218-276` | Невидимый `disabled` в обоих скинах; `glass_surface` стирает заливку `p.q.submit`; печенька крутится в покое; размеры `42 / 34 / 28px` разъезжаются с соседними иконками. | Починить `disabled` (38% ink, стоп анимации, тусклый контейнер); сохранить CTA-заливку в Glass; морфинг печеньки по состоянию, а не по времени. |
| **Кнопки Titlebar (`nav_button`, `new_button`)** | `apps/desktop/src/shell/view/titlebar.rs:217-279` | Нет `glass_surface` / `m3_surface` / `interactive_pill` / `.press()`; разные размеры (`36×28` vs `28×28`); в M3 при `pressed` иконка может терять контраст на `secondary_container`. | Унифицировать размеры, добавить `interactive_pill`, `.press(p.pressed)` и скин-поверхность для активного состояния; в M3 иконка активной кнопки = `p.on_secondary_container`. |
| **Кнопка «Новая сессия» (сайдбар)** | `apps/desktop/src/shell/view/sidebar.rs:447-485` | В M3 `.radius(16.0)`, а в `m3_surface` передан `pill` (`999.0`); hover/press сделаны через понижение альфы (`0.92 / 0.84`) вместо state-layer; внутри 32px кнопки вертится 26px печенька; в Glass `glass_surface` стирает `p.bg_accent`. | Передавать `16.0` в `m3_surface`; заменить alpha-снижение на M3 state-layer поверх `primary_container`; убрать постоянное вращение иконки; сохранить CTA-акцент в Glass. |
| **Тумблер (Switch)** | `features/settings/src/rows.rs:157-216` | **M3:** `48×28` вместо `52×32`, рамка `1.5px muted@65%` вместо `2.0px outline`, OFF-бегунок `muted` вместо `outline`, нет press-увеличения бегунка до `28px`, hover красит серым весь внешний прямоугольник вместо круглого 40px state-layer на бегунке.<br>**Glass:** плоский `36×20` с хардкод-рамкой, без оптики, при ON заливается чисто белым в Dark Mode. | Привести M3 Switch к точной геометрии и state-layer спецификации; в Glass сделать оптический трек с цветовым акцентом при ON. |
| **Кнопка сворачивания дерева** | `crates/opencode-ui/src/panel_chrome.rs:51-97` | В Liquid Glass вызывает `glass_surface` даже при `open == false` — неактивная кнопка получает фон, blur и тень. | Применять `glass_surface` только при `open == true` (или на hover). |
| **Поле фильтра дерева** | `crates/opencode-ui/src/panel_chrome.rs:157-186` | `glass_surface` затирает фокус-рамку (`border_focus`) и фокусную заливку; `m3_surface` даёт ripple на текстовом поле. | Сохранять фокус-индикацию в Glass; убрать ripple с текстового поля в M3 (оставить `surface_container_highest` + focus border). |
| **Кнопка очистки фильтра** | `crates/opencode-ui/src/panel_chrome.rs:146-155` | Hit-target `20×20px` — слишком мелкая. | Увеличить кликабельную зону минимум до `24×24`–`28×28px` (иконка может остаться `14–16px`). |
| **Композер (контейнер)** | `crates/session-view/src/composer/view.rs:46-94` | Хардкод радиуса `24.0` в `m3_surface` и `glass_surface` при `composer_radius() == 14.0`; `_focused` не используется; двойная тень (`elevate(p.raised)` + `glass_shadow`); ripple при клике по тексту. | Передавать `composer_radius()` в оба эффекта; реализовать фокус-кольцо по `focused`; убрать `.elevate()` в Glass; убрать `m3_surface` с контейнера. |
| **Диалоги, поповеры, тосты, сайдбар** | `widgets.rs:195-200`, `dialog.rs:273-281`, `popover/mod.rs:197-207`, `toast/view.rs:606-612`, `sidebar.rs:136-182` | Везде двойные/тройные тени (`.elevate(...)` + `glass_shadow` + ручные `box_shadow`); в `popup/standard.rs:139-146` у M3 хардкод-рамка и 3 чёрные тени. | В Liquid Glass **не** вызывать `.elevate(...)` до `glass_surface`/`glass_popover_surface`; использовать единую направленную контактную тень. В M3 — чистую тональную элевацию без лишних рамок. |
| **Секции настроек** | `features/settings/src/rows.rs:45-49` | В Liquid Glass используют `glass_popover_surface` (88–94% непрозрачности) вместо `glass_surface`. | Перевести на `glass_surface` (или облегчённый `card_surface`). |
| **Bottom Sheet (`sheet.rs`)** | `crates/opencode-ui/src/sheet.rs:74-76` | В Liquid Glass только `.fill(p.frost).elevate(p.overlay)` — без `glass_surface` и `backdrop_blur`. | Подключить `glass_overlay` с верхними радиусами `[panel_radius, panel_radius, 0, 0]`. |
| **Панель поиска (`find_bar.rs`)** | `crates/opencode-ui/src/find_bar.rs:52,72,114-140` | Полностью без скинов: `.radius(4.0)` / `6.0`, без `glass_popover_surface`, без `interactive_pill`. | Перевести на `panel_radius` / `control_radius`, `glass_popover_surface` (Glass), тональный контейнер (M3). |
| **Карточки режимов и выбор тем** | `features/settings/src/mode_card.rs`, `pages/theme_picker.rs`, `search/view.rs` | Хардкод `.radius(4.0 / 6.0 / 8.0)`, нет `interactive_pill` и скин-поверхностей. | Перевести на `radius::CARD` / `radius::ROW` / `radius::PILL` и `interactive_pill`. |
| **Карточки инструментов и файлов** | `crates/session-view/src/tools/details/chrome.rs:287-308`, `tools/files.rs:545-729` | В `details/chrome.rs` используется `glass_popover_surface` и `m3_surface` на развёрнутой карточке; в `files.rs` хардкод тёмного фона без `p.dark` + жёсткие 1px `border(1.0, p.border)` на всех сторонах в обоих скинах. | Починить светлый фон в `files.rs`; заменить `glass_popover_surface` на `glass_surface`; в M3 убрать лишние рамки на тональных карточках. |
| **Мелкие захардкоженные радиусы** | 215 мест по кодовой базе (в т.ч. `rows.rs:279` `3.0`, `sidebar/sections/bar.rs:55` `4.0`, `go_meter.rs:256,298` `4.0/2.0`, `toast/split.rs` `4.0/8.0`, `jump/styles.rs:298` `8.0`) | Нарушают единую систему радиусов `excode_style::radius::*`. | Централизованно заменить на `excode_style::radius::PILL / SMALL / ROW / CARD / PANEL`. |

---

## 5. Архитектурные расхождения и мёртвый код

1. **Мёртвая настройка `radiusScale`** (`crates/opencode-ui/src/excode_style.rs:41-60, 167-173, 338-386`):
   - `radius_scale` парсится из JSON, кладётся в `ExcodeAppearance`, но **ни одна** функция (`card_radius`, `control_radius`, `panel_radius`, `row_radius`, `composer_radius`) его не читает.
   - Кроме того, в `plugins/excode/init.js:39` диапазон зажат в `0.5..=2.2`, а в `excode_style.rs:41-42` — в `0.4..=2.4`.
   - **Решение:** либо реально умножать не-pill радиусы (`PANEL`, `CARD`, `ROW`, `SMALL`) на `radius_scale` с одинаковым clamp `0.5..=2.0`, либо удалить настройку из UI/состояния.
2. **Дубликат фонового шейдера**:
   - `plugins/excode/shaders/liquid_glass.wgsl` дублирует `AMBIENT_BG_WGSL` из `crates/opencode-ui/src/excode_fx.rs:112-221` с различающимися цветами и коэффициентами.
   - **Решение:** оставить один источник истины (в Rust-шейдере `excode_fx.rs` или подгружаемый единый `.wgsl`).

---

## 6. Пошаговый план исправлений

### Этап 1 — Критика и читаемость (сделать в первую очередь)
1. Починить Light Mode фон в `turns/chrome.rs:23-24` и `tools/files.rs:545-546`.
2. Починить формулу `success` в `excode_palette.rs:152-153` и замаппить `error`, `tertiary`, `inverse_surface`, `inverse_on_surface` из `m3_hct::scheme()`.
3. Починить `disabled`-состояние в `widgets.rs::submit_button` + `submit_ink`.
4. Починить `glass_layer` (`excode_fx.rs:461-482`): применять `corners`, не затирать фокус-рамку и CTA-заливку.
5. Исправить `palette.rs::kit_from()` (не выходить при `p.theme == 0` при активном скине, прокинуть скин-радиусы `k.r`).
6. Исправить залипание `press = 1.0` (`mod.rs:288-295`) и тик `LiquidPhysicsState` до `is_settled()`.

### Этап 2 — Физическая оптика Liquid Glass по `ziuus/liquid-glass`
1. В `vendor/rune-render-fx/src/shaders/backdrop_composite.wgsl`:
   - Заменить `thickness_arc` на `1.0 - smoothstep(0.0, 1.0, t)` ($C^1$ без изломов).
   - Перейти на 7-tap спектральную дисперсию Коши + зеркальный UV-clamp.
   - Добавить физический Френель Шлика.
   - Убрать 360° `outer_hair`, задний блик и постоянный `rim_shimmer`; оставить 1px направленный specular-блик от `(-0.45, -0.65)`.
   - Для Clear-режима сэмплировать неразмытый фон.
   - Проверить умножение `pointer_x/y` на scale factor фреймбуфера для HiDPI.
2. В `excode_fx.rs`:
   - Заменить `glass_shadow` на направленную 7px контактную тень (`x: 3.0, y: 5.0, blur: 7.0`, opacity `0.07` Light / `0.035` Dark).
   - Облегчить `glass_popover_surface` (opacity `0.65–0.72`, убрать лишнюю рамку и inset-тень).
   - Убрать `.clock(true)` в простое для 0% idle GPU.
3. В `excode_palette.rs::liquid_glass`: развести `layer1..layer4` и вернуть цветовой акцент из `m3_seed` для CTA, активных тумблеров и фокус-колец.

### Этап 3 — Аутентичный Material You и полировка всех контролов
1. Убрать `m3_surface` со статических контейнеров (`sidebar.rs`, `widgets.rs`, `dialog.rs`, `popover/mod.rs`, `composer/view.rs`).
2. Перевести `m3_cookie_button` с бесконечного вращения на морфинг по hover/press/loading.
3. Починить `pal.icon`, `pal.faint`, `outline_variant` в `excode_palette.rs::material_you` и перевести тосты (`toast/view.rs`) на `inverse_surface` / `inverse_on_surface`.
4. Убрать двойные `.elevate(...)` перед `glass_surface` / `glass_popover_surface` во всех оверлеях.
5. Довести до спецификации `titlebar.rs`, `sidebar.rs` (кнопка «Новая сессия»), `composer/view.rs`, `rows.rs` (`switch` и карточки секций), `panel_chrome.rs`, `sheet.rs`, `find_bar.rs`, `mode_card.rs`, `theme_picker.rs`.
6. Заменить 215 захардкоженных `.radius(2.0..10.0)` на токены `excode_style::radius::*` и определиться с `radius_scale`.
7. Пересобрать и переустановить `/home/qubert/.local/bin/excode-desktop`, затем визуально проверить Light + Dark для всех 3 скинов (Original, Material You, Liquid Glass Clear/Tinted).
