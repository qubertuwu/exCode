# Инспекция репозитория `qubertuwu/neyroseti` (рабочая копия `/home/qubert/.cache/neyroseti`)

> Источник: `/home/qubert/.cache/neyroseti` (git-репозиторий, последний коммит `1d546cc` «MCP и инструменты: каталоги mcp/ и tools/ с топами (17 серверов, 4 инструмента)»).
> Назначение репо: **каталог и аналитика установленных скиллов/MCP-серверов** + заметки по экономии токенов. Это НЕ магазин с самими скиллами: сами `SKILL.md` лежат вне репо (пути зафиксированы в `local-paths.json`).

---

## 1. Структура папок, файлы, счётчики

```
/home/qubert/.cache/neyroseti/
├── README.md               # обзор репо + чек-лист экономии токенов (5.7 КБ)
├── LICENSE                 # MIT
├── index.tsv               # 142 КБ, 729 строк = заголовок + 728 записей скиллов
├── local-paths.json        # 140 КБ, 729 записей: id → {gemini, opencode} пути к SKILL.md
├── duplicates.txt          # 2.5 КБ, 11 записей-дублей с колонкой «что выбрать»
├── docs/                   # 5 заметок про экономию токенов (1032 строки всего)
│   ├── 01-kak-schitayutsya-tokeny.md (204)
│   ├── 02-pamyatka-ekonomiya.md (220)
│   ├── 03-antigravity-nastroyki.md (283)
│   ├── 04-razbor-sessii.md (184)
│   └── 05-moi-oshibki.md (141)
├── skills/                 # КАТАЛОГИ скиллов (не сами скиллы)
│   ├── README.md           # туториал + методика обновления каталога
│   ├── catalog.md          # полный каталог 728 скиллов
│   ├── top.md              # топ-50, антирейтинг, дубли
│   ├── broken-links.md     # разбор 47–50 битых относительных ссылок
│   └── top/                # 13 файлов: 01-razrabotka.md … 13-protsess.md
├── mcp/                    # КАТАЛОГ MCP-серверов
│   ├── README.md           # что где настроено, как пересчитать
│   ├── catalog.md          # 17 серверов по 6 категориям
│   ├── top.md
│   └── top/                # 6 файлов: 01-razrabotka.md … 06-igry.md
├── tools/                  # 4 не-скилл-инструмента
│   ├── README.md, catalog.md, top.md
├── scripts/
│   ├── gen_skills_catalog.py     # 1268 строк — генератор skills/*
│   ├── gen_mcp_tools_catalog.py  # 535 строк — генератор mcp/* и tools/*
│   └── tokens.py                 # 404 строки — разбор телеметрии Antigravity
└── .github/, .gitignore, .git
```

### Счётчики

| Сущность | Количество | Источник |
|---|---|---|
| Скиллов в `index.tsv` | **728** (уникальных ID) | `wc -l index.tsv` = 729 со строкой заголовка |
| Записей в `local-paths.json` | **729** (лишний: `delegate-opencode` — есть в путях, нет в index.tsv) | `json.load` |
| Категорий | **13 активных** из 14 объявленных («14 Прочее» пуста) | `scripts/gen_skills_catalog.py` → `CATEGORIES` |
| Групп скиллов | 83 = 47 именованных + 36 верхнеуровневых | `skills/README.md` |
| Скиллов с MCP-зависимостью | **30** (26 строгих + 2 частичных Stitch + 2 частичных вне восьми: `shadcn-ui`, `effectcraft`) | `skills/catalog.md`; в `index.tsv` колонка `mcp != "-"` = 30 строк |
| MCP-серверов | **17**: подключено **9**, не подключено **8** | `mcp/catalog.md` |
| Категорий MCP | **6** (01-razrabotka … 06-igry) | `scripts/gen_mcp_tools_catalog.py` → `MCP_CATEGORIES` |
| Инструментов (tools) | **4** (установлено 2: `sculta`, `claude-seo-runtime`; нет 2: `playwright-chromium`, `treg-cli`) | `tools/catalog.md` |
| Документов `docs/` | **5** | `ls docs/` |
| Скиллов физически в репо | **0** — только каталоги; реальные файлы по путям `local-paths.json` | `find skills -name SKILL.md` = 0 |

### Распределение скиллов по категориям (из `index.tsv`, колонка `cat`)

| cat | Скиллов | cat | Скиллов |
|---|---|---|---|
| 09-igry | 205 | 01-razrabotka | 29 |
| 08-3d-blender | 128 | 13-protsess | 15 |
| 03-dizayn-ui | 114 | 10-infrastruktura | 11 |
| 05-teksty-marketing | 94 | 12-issledovaniya | 10 |
| 02-veb-frontend | 66 | 04-dokumenty | 7 |
| 07-media | 41 | 11-bezopasnost | 4 |
| | | 06-dannye | 4 |

### Зависимости от MCP (колонка `mcp` в `index.tsv`)

`stitch` 9 · `chrome-devtools` 7 · `notion` 4 · `stitch (част.)` 2 · `MCP for Unity` 2 · `shopify` 1 · `shadcn (част.)` 1 · `posthog` 1 · `ohmygame-studio` 1 · `linear` 1 · `EffectCraft (част.)` 1.

---

## 2. Форматы метаданных

### 2.1 Скилл: `SKILL.md` frontmatter (YAML)

Реальный пример — `/home/qubert/.gemini/config/skills/extract-design-md/SKILL.md`:

```yaml
---
name: extract-design-md
description: >-
  Извлекает DESIGN.md из исходников фронтенда (React, Vue, Svelte, Angular, HTML/CSS) или по URL живого сайта.
allowed-tools:
  - "stitch*:*"
  - "Bash"
  - "Read"
  - "Write"
  - "web_fetch"
metadata:
  opencode/autoinvoke: false
---
# (дальше тело скилла в Markdown)
```

Второй пример — `extract-taste/SKILL.md`: те же поля + `disable-model-invocation: true`.

Ключевые факты (из `skills/README.md`):
- **ID скилла = имя каталога**, а не `name` из frontmatter (`name` — отображаемая метка, может отличаться).
- У **всех 728** скиллов `metadata.opencode/autoinvoke: false` — только ручной вызов `@id`.
- Глубина: 36 скиллов на уровне 2 (`<id>/SKILL.md`), 692 на уровне 3 (`<группа>/<id>/SKILL.md`).
- Парсер frontmatter в `gen_skills_catalog.py` — PyYAML с ручным фолбэком.

### 2.2 `index.tsv` (табличный индекс скиллов)

Разделитель — табуляция, 5 колонок, заголовок:

```
id	cat	score	mcp	desc
```

Примеры строк (реальные):

```
debugging-and-error-recovery	01-razrabotka	15	-	Систематическая отладка по корневой причине, когда падают тесты, сборка или поведение не совпадает с ожиданием
extract-design-md	03-dizayn-ui	9	-	Извлекает DESIGN.md из исходников фронтенда (React, Vue, Svelte, Angular, HTML/CSS) или по URL живого сайта
taste-design	03-dizayn-ui	7	stitch (част.)	Семантическая дизайн-система для Stitch: строгая типографика, калиброванный цвет, асимметричные раскладки…
```

- `score` — балл `2×П + В` (П, В ∈ 1..5, максимум 15), оценки живут **только** в `scripts/gen_skills_catalog.py` (таблицы `ID_SCORE` → `GROUP_SCORE` → `CATEGORY_SCORE`).
- `mcp` — `-` или `<id сервера>` (+ «(част.)» для частичной зависимости).

### 2.3 `local-paths.json` (пути установки)

```json
{
  "extract-design-md": {
    "gemini": "/home/qubert/.gemini/config/skills/extract-design-md/SKILL.md",
    "opencode": "/home/qubert/.config/opencode/skills/stitch/extract-design-md/SKILL.md"
  },
  "acestep": {
    "gemini": "/home/qubert/.gemini/config/skills/acestep/SKILL.md",
    "opencode": "/home/qubert/.config/opencode/skills/acestep/acestep/SKILL.md"
  }
}
```

729 ключей; значения — всегда объект из двух ключей `gemini` и `opencode`.

### 2.4 MCP-конфиг (два хоста, один сервер)

**Antigravity** — `/home/qubert/.gemini/config/mcp_config.json` (секреты опущены):

```json
{
  "mcpServers": {
    "github": {
      "command": "~/.gemini/config/mcp-servers/node/node_modules/.bin/mcp-server-github",
      "args": [],
      "env": { "GITHUB_PERSONAL_ACCESS_TOKEN": "***" }
    },
    "figma": { "serverUrl": "https://mcp.figma.com/mcp" },
    "telegram": {
      "command": "~/.gemini/config/mcp-servers/telegram/.venv/bin/python",
      "args": [".../telegram/server.py"],
      "env": { "TELEGRAM_API_ID": "***", "TELEGRAM_API_HASH": "***" }
    }
  }
}
```

**OpenCode** — `/home/qubert/.config/opencode/opencode.jsonc`, секция `mcp.servers`:

```jsonc
{
  "mcp": {
    "servers": {
      "github": {
        "type": "local",
        "command": ["/home/qubert/.gemini/config/mcp-servers/node/node_modules/.bin/mcp-server-github"],
        "environment": { "GITHUB_PERSONAL_ACCESS_TOKEN": "***" }
      },
      "figma": { "type": "remote", "url": "https://mcp.figma.com/mcp" }  // remote-вариант
    }
  }
}
```

**Метаданные MCP-сервера в каталоге** (`mcp/catalog.md`) — колонки: `ID`, `Название`, `Статус` (подключён/не подключён), `П`, `В`, `Балл`, `Что даёт`, `Где / репозиторий` (npm-пакет, репо, remote URL, путь к бинарю/локальному серверу).

Транспорты, встречающиеся в живых конфигах: **stdio/local** (`command` + `args` + `env`) и **remote/HTTP** (`serverUrl` / `type: remote`). Нужные env-перемены известны только у части серверов: `GITHUB_PERSONAL_ACCESS_TOKEN` (github), `TELEGRAM_API_ID` + `TELEGRAM_API_HASH` (telegram), OAuth (figma), `TREG_TOKEN` (treg-cli, не MCP).

---

## 3. Проектированный формат `index.json` для eXCode Hub

### 3.1 JSON-схема (JSON Schema draft 2020-12, сжатая)

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "eXCode Hub index",
  "type": "object",
  "required": ["schema_version", "generated_at", "categories", "skills", "mcp_servers"],
  "properties": {
    "schema_version": { "type": "string", "const": "1.0.0" },
    "generated_at":   { "type": "string", "format": "date-time" },
    "source": { "type": "object",
      "properties": {
        "repo": { "type": "string" },
        "commit": { "type": "string" },
        "generator": { "type": "string", "description": "например scripts/gen_index_json.py" }
      } },

    "categories": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["id", "name"],
        "properties": {
          "id":   { "type": "string", "pattern": "^[0-9]{2}-[a-z0-9-]+$",
                    "examples": ["01-razrabotka"] },
          "name": { "type": "string", "examples": ["Разработка и код"] },
          "slug": { "type": "string" },
          "skill_count": { "type": "integer", "minimum": 0 }
        }
      }
    },

    "skills": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["id", "name", "category", "description", "path"],
        "properties": {
          "id":          { "type": "string", "description": "ID = имя каталога скилла" },
          "name":        { "type": "string", "description": "отображаемое имя (из frontmatter name, фолбэк — id)" },
          "category":    { "type": "string", "description": "id категории, напр. 03-dizayn-ui" },
          "group":       { "type": ["string", "null"], "description": "именованная группа, напр. stitch; null для верхнеуровневых" },
          "description": { "type": "string", "maxLength": 500 },
          "tags":        { "type": "array", "items": { "type": "string" } },
          "path":        { "type": "string", "description": "путь к SKILL.md в целевой системе (из local-paths.json)" },
          "paths": {
            "type": "object",
            "properties": { "gemini": { "type": "string" }, "opencode": { "type": "string" } }
          },
          "score":       { "type": "integer", "minimum": 0, "maximum": 15 },
          "mcp_deps":    { "type": "array", "items": { "type": "string" },
                           "description": "ID MCP-серверов; [] если не требуются; поле mcp (част.) отражается в deps_kind" },
          "deps_kind":   { "type": "string", "enum": ["none", "strict", "partial"] },
          "search_text": { "type": "string", "description": "конкатенация для полнотекстового поиска, lowercase" }
        }
      }
    },

    "mcp_servers": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["id", "name", "transport"],
        "properties": {
          "id":          { "type": "string", "examples": ["github"] },
          "name":        { "type": "string", "examples": ["GitHub MCP"] },
          "description": { "type": "string" },
          "transport":   { "type": "string", "enum": ["stdio", "remote"] },
          "command":     { "type": ["string", "array"], "description": "для stdio: executable + args" },
          "args":        { "type": "array", "items": { "type": "string" } },
          "env_vars":    { "type": "object", "additionalProperties": { "type": "string" },
                           "description": "имя → описание/подсказка (значения секретов НЕ кладём), напр. {\"GITHUB_PERSONAL_ACCESS_TOKEN\": \"required, PAT GitHub\"}" },
          "config_path": { "type": "string", "description": "какой файл конфига описывает сервер" },
          "installed":   { "type": "boolean" },
          "score":       { "type": "integer", "minimum": 0, "maximum": 15 }
        }
      }
    }
  }
}
```

### 3.2 Примеры 2–3 реальных записей (данные из `/home/qubert/.cache/neyroseti`)

```json
{
  "schema_version": "1.0.0",
  "generated_at": "2026-12-21T18:00:00Z",
  "source": { "repo": "qubertuwu/neyroseti", "commit": "1d546cc" },
  "categories": [
    { "id": "01-razrabotka", "name": "Разработка и код", "skill_count": 29 },
    { "id": "03-dizayn-ui",  "name": "Дизайн и UI",      "skill_count": 114 }
  ],
  "skills": [
    {
      "id": "debugging-and-error-recovery",
      "name": "debugging-and-error-recovery",
      "category": "01-razrabotka",
      "group": null,
      "description": "Систематическая отладка по корневой причине, когда падают тесты, сборка или поведение не совпадает с ожиданием",
      "tags": ["debug", "отладка", "01-razrabotka"],
      "path": "/home/qubert/.gemini/config/skills/debugging-and-error-recovery/SKILL.md",
      "paths": {
        "gemini": "/home/qubert/.gemini/config/skills/debugging-and-error-recovery/SKILL.md",
        "opencode": "/home/qubert/.config/opencode/skills/debugging-and-error-recovery/SKILL.md"
      },
      "score": 15,
      "mcp_deps": [],
      "deps_kind": "none",
      "search_text": "debugging-and-error-recovery debugging отладка root cause тесты сборка 01-razrabotka"
    },
    {
      "id": "extract-design-md",
      "name": "extract-design-md",
      "category": "03-dizayn-ui",
      "group": "stitch",
      "description": "Извлекает DESIGN.md из исходников фронтенда (React, Vue, Svelte, Angular, HTML/CSS) или по URL живого сайта",
      "tags": ["design-md", "frontend", "stitch", "03-dizayn-ui"],
      "path": "/home/qubert/.gemini/config/skills/extract-design-md/SKILL.md",
      "paths": {
        "gemini": "/home/qubert/.gemini/config/skills/extract-design-md/SKILL.md",
        "opencode": "/home/qubert/.config/opencode/skills/stitch/extract-design-md/SKILL.md"
      },
      "score": 9,
      "mcp_deps": [],
      "deps_kind": "none",
      "search_text": "extract-design-md design md react vue svelte angular html css 03-dizayn-ui stitch"
    },
    {
      "id": "taste-design",
      "name": "taste-design",
      "category": "03-dizayn-ui",
      "group": "stitch",
      "description": "Семантическая дизайн-система для Stitch: строгая типографика, калиброванный цвет, асимметричные раскладки…",
      "tags": ["design-system", "taste", "stitch", "03-dizayn-ui"],
      "path": "/home/qubert/.gemini/config/skills/taste-design/SKILL.md",
      "paths": {
        "gemini": "/home/qubert/.gemini/config/skills/taste-design/SKILL.md",
        "opencode": "/home/qubert/.config/opencode/skills/stitch/taste-design/SKILL.md"
      },
      "score": 7,
      "mcp_deps": ["stitch"],
      "deps_kind": "partial",
      "search_text": "taste-design дизайн система типографика цвет раскладки stitch 03-dizayn-ui"
    }
  ],
  "mcp_servers": [
    {
      "id": "github",
      "name": "GitHub MCP",
      "description": "Репозитории, issues, PR, коммиты, поиск по коду",
      "transport": "stdio",
      "command": "mcp-server-github",
      "args": [],
      "env_vars": { "GITHUB_PERSONAL_ACCESS_TOKEN": "required, PAT GitHub (не хранить в index.json)" },
      "config_path": "~/.gemini/config/mcp_config.json",
      "installed": true,
      "score": 12
    },
    {
      "id": "figma",
      "name": "Figma MCP (remote)",
      "description": "Чтение макетов, переменных, скриншотов и запись изменений в Figma",
      "transport": "remote",
      "env_vars": {},
      "config_path": "~/.config/opencode/opencode.jsonc",
      "installed": true,
      "score": 12
    },
    {
      "id": "stitch",
      "name": "Stitch MCP",
      "description": "Генерация дизайн-макетов Stitch; строго требует 9 скиллов группы stitch",
      "transport": "stdio",
      "env_vars": {},
      "config_path": "~/.config/opencode/opencode.jsonc",
      "installed": false,
      "score": 9
    }
  ]
}
```

### 3.3 Рекомендации по быстрому клиентскому поиску и локальному кэшированию

**Поиск:**
1. **`search_text` — заранее нормализованная строка** (lowercase, `name + description + category + group + tags` через пробел): клиент делает один `includes()`-чек на записи, без токенизации на лету. Для 728 записей линейный скан < 1 мс — индекс не нужен.
2. Полнотекст — по префиксу/подстроке; для русского описания хранить и оригинал (описания в репо уже на русском), опционально транслит-вариант.
3. Ранжирование: `score` (0–15) + точность совпадения (id/name > description > tags) + флаг `installed`/`deps_kind` (скиллы без MCP-зависимости выше, если сервер не подключён).
4. Фасеты на клиенте: `category`, `group`, `deps_kind`, `score >= N`, `installed` — все поля уже в записи, фильтрация без доп. запросов.
5. Поиск по `mcp_deps` — через обратный индекс `mcp_server_id → [skill_ids]`, строится один раз из массива.

**Кэширование:**
1. Хранить `index.json` вместе с `schema_version` и `generated_at`; клиент кэширует файл целиком (например, `~/.cache/excode-hub/index.json` + `index.json.etag`) и обновляет по TTL (сутки) или ETag/If-None-Match.
2. `source.commit` — ключ инвалидации: если коммит не изменился — не перекачивать.
3. Разбить на `index.json` (метаданные, ~300–500 КБ) и `bodies/` (тела SKILL.md отдельно, лениво по `path`) — поиск работает по легкому файлу, тело скилла тянется только при открытии.
4. Атомарная запись кэша: скачать во временный файл → `rename`, чтобы не ловить обрыв.
5. `paths.gemini`/`paths.opencode` — хранить оба варианта, клиент выбирает по своему хосту (в `local-paths.json` они уже есть, не вычислять).
6. Секреты (env-значения MCP) в `index.json` не кладём — только имена переменных и описание; сам `index.json` должен быть безопасен для публикации.

**Генерация:** расширить `scripts/gen_skills_catalog.py` (он уже читает frontmatter всех 728 скиллов + `index.tsv`-оценки) выводом `--json index.json`, объединив с `local-paths.json` и таблицей MCP из `gen_mcp_tools_catalog.py`; режим `--check` гарантирует детерминизм, как у существующих каталогов.

---

## 4. Ограничения / замечания

- Файлы в `/home/qubert/.cache/neyroseti` при анализе не изменялись.
- В конфигах хостов лежат открытые секреты (GitHub PAT, Telegram API ID/Hash) — в этот отчёт они не включались; при публикации `index.json` держать только имена env-переменных.
- Расхождение 728 vs 729: `delegate-opencode` есть в `local-paths.json`, но отсутствует в `index.tsv` — при генерации `index.json` решить, брать ли его (рекомендую брать из `index.tsv` как источник истины по оценкам, а `local-paths.json` — только для путей).
