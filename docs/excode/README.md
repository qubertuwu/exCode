# eXCode — Фаза 1: спецификации

Документы Фазы 1 плана eXCode (форк OpenCode Desktop). Все отчёты собраны в этом каталоге,
чтобы дальнейшие этапы не зависели от рабочего каталога агента.

## Оглавление

| Документ | Что внутри |
|---|---|
| [`fork-setup.md`](fork-setup.md) | Окружение и форк: клон `anomalyco/opencode` → `/home/qubert/Проекты/exCode`, версии Rust/Bun/Node, статус `bun install`, план тяжёлой release-сборки |
| [`claude-studio-spec.md`](claude-studio-spec.md) | Разбор плагина Antigravity `agy-claude-studio` 2.4.1: структура, цветовые токены, пиксельный маскот и анимации, тепловая карта, ползунок модели, i18n и хуки |
| [`olliecode-spec.md`](olliecode-spec.md) | Полный разбор приложения OllieCode (`olliEcode`): 36 встроенных тем OpenCode + 25 палитр Appearance kit, схема работы Auto JB / автопромптов, модифицированные рендерер-чанки |
| [`olliecode-themes.json`](olliecode-themes.json) | Машиночитаемый дамп тем OllieCode: `meta`, `opencode` (встроенные темы), `olliecodeKit` (25 палитр), `licenseDialog`, `appearanceStrings` |
| [`neyroseti-spec.md`](neyroseti-spec.md) | Инспекция каталога скиллов/MCP `qubertuwu/neyroseti`: структура, счётчики, `index.tsv`/`local-paths.json`, проектирование формата `index.json` для хаба |
| [`neyroseti-index.json`](neyroseti-index.json) | Сгенерированный индекс каталога по схеме `1.0.0`: 728 скиллов, 14 категорий, 17 MCP-серверов |
| [`build_neyroseti_index.py`](build_neyroseti_index.py) | Генератор `neyroseti-index.json` из локального каталога `neyroseti` |
| [`build-report.md`](build-report.md) | Отчёт о релизной сборке `release-quick`, проверке guardrails и упаковке архива `excode-desktop-linux-x86_64.tar.zst` |

## Изолированная архитектура модуля `excode`

Модуль живёт в одном месте и не трогает апстрим-исходники:

```
packages/desktop/plugins/excode/          # Lane A: Psychoscript JS-плагин (Tier 1)
├── plugin.toml                            # метаданные: id, contract 1.22, store `state`
├── init.js                                # каркас оконной половины + точки расширения
└── locales/
    ├── en.json                            # базовые строки eXCode (en)
    └── ru.json                            # базовые строки eXCode (ru)
docs/excode/                               # спецификации Фазы 1 (этот каталог)
```

**Почему без правок апстрима.** Сборка `packages/desktop` сама находит каждый `plugins/<id>/`
с `plugin.toml` (`apps/desktop/embed_plugins.rs`, `build.rs`) и встраивает его в бинарник;
горячая перезагрузка под `--plugin-hot` подхватывает сохранения без пересборки Rust. Единственное
 связующее звено с апстримом — **prebaked-записи** dormant-плагинов, которые guardrails сверяет с
хешами файлов плагина (FNV-1a-64):

- `apps/desktop/src/plugin_host/runtime/prebaked_en.json` (нативная сборка),
- `apps/desktop/assets/web-plugin-records-en.json` (wasm/web-сборка).

При любом изменении файлов `plugins/excode/` их `hash` нужно пересчитать и обновить в обоих
файлах (иначе `scripts/guardrails.sh` падает на шаге `tables-check` 3c). Запись `excode` в
обоих реестрах имеет пустой `window`: каркас ничего не регистрирует, поэтому dormant-плагин
молчит до первого этапа.

**Точки расширения** (`init.js`), каждая — отдельный этап, без правок апстрима:

| Этап | Точка | Опирается на |
|---|---|---|
| themes | `ctx.AddTheme(...)` | `olliecode-themes.json`, `olliecode-spec.md` |
| skins | `ctx.AddTheme(...)` / панель скинов | `olliecode-themes.json` |
| mascot | `ctx.AddPanel(...)` (маскот и анимации) | `claude-studio-spec.md` |
| gateway | `ctx.AddMcpTool(...)` | `fork-setup.md` |
| autoprompts | `ctx.AddCommand(...)` поверх store `state` | `olliecode-spec.md` |
| hub | `ctx.AddPanel(...)` (каталог скиллов/MCP) | `neyroseti-spec.md` |

**Состояние** модуля — глобальный store `state` (`plugin.toml` `[[stores]]`, `Store.Value("state", …)`),
расширяется добавлением полей, а не заведением новых апстрим-состояний.

## Проверки

```sh
cd packages/desktop
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH"
bash scripts/guardrails.sh     # arch-check, file-size, folder-shape, tables-check, plugin-props, …
```

Этот каталог (`docs/excode/`) — markdown/json вне `packages/desktop`, в guardrails-проверки
исходников не входит; контроль — `git status` содержит только файлы eXCode.
