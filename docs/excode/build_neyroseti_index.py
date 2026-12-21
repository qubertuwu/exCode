#!/usr/bin/env python3
"""Сборка neyroseti-index.json для eXCode Hub из локальной копии qubertuwu/neyroseti.

Источники (только чтение):
  /home/qubert/.cache/neyroseti/index.tsv         — 728 скиллов: id, cat, score, mcp, desc
  /home/qubert/.cache/neyroseti/local-paths.json  — пути к SKILL.md (gemini / opencode)
  /home/qubert/.cache/neyroseti/mcp/catalog.md    — 17 MCP-серверов (статус, П, В, балл, описание)
  SKILL.md по путям из local-paths.json           — только поле name из frontmatter (фолбэк — id)

Секреты и значения env-переменных MCP в индекс НЕ попадают: только имена переменных.
Скрипт детерминирован (кроме generated_at) и пишет JSON атомарно.
"""

from __future__ import annotations

import csv
import datetime as dt
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO_DIR = Path("/home/qubert/.cache/neyroseti")
OUT_PATH = Path(__file__).with_name("neyroseti-index.json")
SCHEMA_VERSION = "1.0.0"
SOURCE_REPO = "qubertuwu/neyroseti"

# (код, название, слаг) — из scripts/gen_skills_catalog.py -> CATEGORIES / CAT_SLUG
CATEGORIES = [
    ("01", "Разработка и код", "razrabotka"),
    ("02", "Веб и фронтенд", "veb-frontend"),
    ("03", "Дизайн и UI", "dizayn-ui"),
    ("04", "Документы и офис", "dokumenty"),
    ("05", "Тексты и маркетинг", "teksty-marketing"),
    ("06", "Данные и аналитика", "dannye"),
    ("07", "Медиа, видео, звук", "media"),
    ("08", "3D и Blender", "3d-blender"),
    ("09", "Игры и движки", "igry"),
    ("10", "Инфраструктура и деплой", "infrastruktura"),
    ("11", "Безопасность и аудит", "bezopasnost"),
    ("12", "Исследования и знания", "issledovaniya"),
    ("13", "Процесс и планирование", "protsess"),
    ("14", "Прочее", "prochee"),
]

# Алиасы из колонки mcp (index.tsv) -> id MCP-сервера из mcp/catalog.md
MCP_ALIASES = {
    "mcp for unity": "unity-mcp",
    "ohmygame-studio": "ohmygame",
    "ohmygame": "ohmygame",
}

# Описания env-переменных: ТОЛЬКО имена и подсказки, без значений.
MCP_ENV_VARS = {
    "github": {
        "GITHUB_PERSONAL_ACCESS_TOKEN": "required, PAT GitHub (значение хранится в конфиге хоста, не в index.json)",
    },
    "telegram": {
        "TELEGRAM_API_ID": "required, Telegram API ID (значение хранится в конфиге хоста, не в index.json)",
        "TELEGRAM_API_HASH": "required, Telegram API Hash (значение хранится в конфиге хоста, не в index.json)",
    },
}

# Стоп-слова для генерации тегов из описаний
STOPWORDS = {
    "для", "или", "как", "что", "это", "при", "под", "над", "без", "все", "всё", "его", "она", "они",
    "оно", "так", "там", "тут", "где", "когда", "если", "чтобы", "через", "между", "после", "перед",
    "можно", "нужно", "быть", "есть", "нет", "уже", "ещё", "еще", "только", "также", "более", "менее",
    "очень", "самый", "свои", "своих", "свой", "свою", "этот", "эта", "эти", "того", "тому", "чем",
    "тем", "всех", "всем", "вами", "вас", "нам", "нас", "вам", "ваш", "ваша", "ваши", "вашего",
    "and", "the", "for", "with", "from", "into", "that", "this", "these", "those", "when", "use",
    "used", "using", "your", "you", "are", "not", "but", "can", "all", "any", "out", "via", "per",
    "или-по", "т.д", "т.п",
}

SECRET_PATTERNS = [
    re.compile(r"ghp_[A-Za-z0-9]{20,}"),
    re.compile(r"github_pat_[A-Za-z0-9_]{20,}"),
    re.compile(r"gho_[A-Za-z0-9]{20,}"),
    re.compile(r"sk-[A-Za-z0-9]{20,}"),
    re.compile(r"xox[baprs]-[A-Za-z0-9-]{10,}"),
    re.compile(r"\b\d{8,10}:[A-Za-z0-9_-]{30,}\b"),
]


def git_commit() -> str:
    try:
        out = subprocess.check_output(
            ["git", "-C", str(REPO_DIR), "rev-parse", "--short", "HEAD"],
            stderr=subprocess.DEVNULL,
            text=True,
        ).strip()
        return out or "unknown"
    except Exception:
        return "unknown"


def read_frontmatter_name(skill_md: Path) -> str | None:
    """Читает только поле name из YAML frontmatter; при любой проблеме возвращает None."""
    try:
        with skill_md.open("r", encoding="utf-8", errors="replace") as fh:
            head = fh.read(4096)
    except OSError:
        return None
    lines = head.splitlines()
    if not lines or lines[0].strip() != "---":
        return None
    name = None
    for line in lines[1:60]:
        if line.strip() == "---":
            break
        m = re.match(r"^name:\s*(.+?)\s*$", line)
        if m:
            raw = m.group(1).strip()
            if raw and raw[0] not in ">|&*":
                if (raw.startswith('"') and raw.endswith('"')) or (
                    raw.startswith("'") and raw.endswith("'")
                ):
                    raw = raw[1:-1]
                name = raw.strip()
            break
    if name:
        return name[:120]
    return None


def derive_group(paths: dict) -> str | None:
    """Группа = первый сегмент после .../skills/ в opencode-пути (например stitch/id/SKILL.md)."""
    for key in ("opencode", "gemini"):
        p = paths.get(key) or ""
        m = re.search(r"/skills/(.+)$", p)
        if not m:
            continue
        parts = [x for x in m.group(1).split("/") if x]
        if len(parts) >= 3 and parts[-1] == "SKILL.md":
            return parts[0]
    return None


def normalize_mcp(raw: str) -> tuple[list[str], str]:
    raw = (raw or "").strip()
    if not raw or raw == "-" or raw == "—":
        return [], "none"
    partial = "(част" in raw.lower()
    base = re.sub(r"\s*\(част\.?\)\s*", "", raw, flags=re.IGNORECASE).strip().lower()
    base = MCP_ALIASES.get(base, base)
    base = re.sub(r"\s+", "-", base)
    base = re.sub(r"[^a-z0-9_-]+", "-", base).strip("-")
    deps = [base] if base else []
    return deps, ("partial" if partial else "strict")


def tokenize(text: str) -> list[str]:
    text = text.lower().replace("ё", "е")
    tokens = re.findall(r"[a-zа-я0-9][a-zа-я0-9+#._-]*", text)
    result = []
    for tok in tokens:
        tok = tok.strip("._-")
        if len(tok) < 3 or tok in STOPWORDS:
            continue
        result.append(tok)
    return result


def build_tags(skill_id: str, description: str, category: str, group: str | None, deps: list[str]) -> list[str]:
    tags: list[str] = []
    seen: set[str] = set()

    def add(tag: str) -> None:
        tag = tag.strip().lower()
        if tag and tag not in seen and len(tags) < 10:
            seen.add(tag)
            tags.append(tag)

    # 1) осмысленные токены описания (латиница важнее для тегов, но берём и кириллицу)
    desc_tokens = tokenize(description)
    latin = [t for t in desc_tokens if re.search(r"[a-z]", t)]
    for tok in latin[:4]:
        add(tok)
    # 2) части id, если в них есть смысл
    for tok in re.split(r"[-_]+", skill_id.lower()):
        if len(tok) >= 3 and tok not in STOPWORDS and tok not in {"skill", "skills"}:
            add(tok)
    # 3) русские токены описания, если ещё мало тегов
    if len(tags) < 4:
        for tok in desc_tokens:
            if re.search(r"[а-я]", tok):
                add(tok)
            if len(tags) >= 4:
                break
    # 4) группа, MCP-зависимости, категория
    if group:
        add(group)
    for dep in deps:
        add(dep)
    add(category)
    return tags


def parse_mcp_catalog(path: Path) -> list[dict]:
    text = path.read_text(encoding="utf-8")
    servers: list[dict] = []
    for line in text.splitlines():
        if not line.startswith("| `"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 8:
            continue
        sid = cells[0].strip("`").strip()
        name = cells[1].strip()
        status = cells[2].strip().lower()
        score_m = re.search(r"\d+", cells[5])
        score = int(score_m.group(0)) if score_m else 0
        what = re.sub(r"\s+", " ", cells[6]).strip()
        where = re.sub(r"\s+", " ", cells[7]).strip()

        installed = status.startswith("подключ")
        is_remote = "remote:" in where.lower() or "(remote)" in name.lower()
        transport = "remote" if is_remote else "stdio"

        entry: dict = {
            "id": sid,
            "name": name,
            "description": what,
            "transport": transport,
        }

        if is_remote:
            url_m = re.search(r"https?://[^\s;]+", where)
            if url_m:
                entry["url"] = url_m.group(0).rstrip(".,)")
        else:
            npm_m = re.search(r"npm:\s*([^;\s]+)", where)
            bin_m = re.search(r"бинарь:\s*([^;\s]+)", where)
            local_m = re.search(r"локальный:\s*([^;\s]+)", where)
            if npm_m:
                entry["command"] = "npx"
                entry["args"] = ["-y", npm_m.group(1)]
            elif bin_m:
                entry["command"] = bin_m.group(1)
                entry["args"] = []
            elif local_m:
                target = local_m.group(1)
                if target.endswith(".py"):
                    entry["command"] = "python3"
                    entry["args"] = [target]
                else:
                    entry["command"] = target
                    entry["args"] = []
            elif installed:
                entry["command"] = sid
                entry["args"] = []

        entry["env_vars"] = dict(MCP_ENV_VARS.get(sid, {}))
        if installed:
            entry["config_path"] = "~/.config/opencode/opencode.jsonc"
        entry["installed"] = installed
        entry["score"] = score
        servers.append(entry)

    servers.sort(key=lambda s: (-s["score"], s["id"]))
    return servers


def load_skills() -> tuple[list[dict], dict]:
    tsv_path = REPO_DIR / "index.tsv"
    local_paths = json.loads((REPO_DIR / "local-paths.json").read_text(encoding="utf-8"))

    skills: list[dict] = []
    seen_ids: set[str] = set()
    missing_paths = 0

    with tsv_path.open("r", encoding="utf-8", newline="") as fh:
        reader = csv.DictReader(fh, delimiter="\t")
        for row in reader:
            sid = (row.get("id") or "").strip()
            if not sid:
                continue
            if sid in seen_ids:
                raise ValueError(f"дублирующийся id в index.tsv: {sid}")
            seen_ids.add(sid)

            category = (row.get("cat") or "").strip()
            score_raw = (row.get("score") or "0").strip()
            score = int(score_raw) if score_raw.lstrip("-").isdigit() else 0
            score = max(0, min(15, score))
            description = re.sub(r"\s+", " ", (row.get("desc") or "").strip())[:500]
            mcp_deps, deps_kind = normalize_mcp(row.get("mcp") or "")

            raw_paths = local_paths.get(sid)
            if not isinstance(raw_paths, dict):
                missing_paths += 1
                paths = {"gemini": "", "opencode": ""}
            else:
                paths = {
                    "gemini": str(raw_paths.get("gemini") or ""),
                    "opencode": str(raw_paths.get("opencode") or ""),
                }

            group = derive_group(paths)
            name = None
            if paths["gemini"]:
                name = read_frontmatter_name(Path(paths["gemini"]))
            name = name or sid
            tags = build_tags(sid, description, category, group, mcp_deps)

            search_parts = [sid, name, description, category, group or "", " ".join(tags), " ".join(mcp_deps)]
            raw_search = re.sub(r"\s+", " ", " ".join(p for p in search_parts if p)).strip().lower()
            seen_tokens: set[str] = set()
            deduped: list[str] = []
            for tok in raw_search.split(" "):
                if tok and tok not in seen_tokens:
                    seen_tokens.add(tok)
                    deduped.append(tok)
            search_text = " ".join(deduped)

            skills.append(
                {
                    "id": sid,
                    "name": name,
                    "category": category,
                    "group": group,
                    "description": description,
                    "tags": tags,
                    "path": paths["gemini"] or paths["opencode"],
                    "paths": paths,
                    "score": score,
                    "mcp_deps": mcp_deps,
                    "deps_kind": deps_kind,
                    "search_text": search_text,
                }
            )

    skills.sort(key=lambda s: (-s["score"], s["id"]))
    extra_paths = sorted(set(local_paths) - seen_ids)
    if extra_paths:
        print(f"WARN: id есть в local-paths.json, но нет в index.tsv: {extra_paths}", file=sys.stderr)
    if missing_paths:
        print(f"WARN: нет путей в local-paths.json для {missing_paths} скиллов", file=sys.stderr)
    return skills, local_paths


def build_index() -> dict:
    skills, _ = load_skills()
    mcp_servers = parse_mcp_catalog(REPO_DIR / "mcp" / "catalog.md")

    counts: dict[str, int] = {}
    for s in skills:
        counts[s["category"]] = counts.get(s["category"], 0) + 1

    categories = []
    for code, name, slug in CATEGORIES:
        cid = f"{code}-{slug}"
        categories.append({"id": cid, "name": name, "slug": slug, "skill_count": counts.get(cid, 0)})

    known_cats = {c["id"] for c in categories}
    unknown_cats = sorted({s["category"] for s in skills} - known_cats)
    if unknown_cats:
        raise ValueError(f"неизвестные категории скиллов: {unknown_cats}")

    generated_at = dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat().replace("+00:00", "Z")
    return {
        "schema_version": SCHEMA_VERSION,
        "generated_at": generated_at,
        "source": {
            "repo": SOURCE_REPO,
            "commit": git_commit(),
            "generator": "build_neyroseti_index.py",
        },
        "categories": categories,
        "skills": skills,
        "mcp_servers": mcp_servers,
    }


def validate(index: dict) -> None:
    errors: list[str] = []
    for key in ("schema_version", "generated_at", "categories", "skills", "mcp_servers"):
        if key not in index:
            errors.append(f"нет обязательного ключа {key}")
    if index.get("schema_version") != SCHEMA_VERSION:
        errors.append("неверный schema_version")

    cat_ids = set()
    for c in index["categories"]:
        if not re.match(r"^[0-9]{2}-[a-z0-9-]+$", c["id"]):
            errors.append(f"плохой id категории: {c['id']}")
        cat_ids.add(c["id"])

    ids = set()
    cat_counts: dict[str, int] = {}
    for s in index["skills"]:
        for req in ("id", "name", "category", "description", "path"):
            if not isinstance(s.get(req), str) or not s.get(req):
                errors.append(f"скилл {s.get('id')}: пустое/нестроковое поле {req}")
        if s["id"] in ids:
            errors.append(f"дубль id скилла: {s['id']}")
        ids.add(s["id"])
        if s["category"] not in cat_ids:
            errors.append(f"скилл {s['id']}: категория {s['category']} не объявлена")
        cat_counts[s["category"]] = cat_counts.get(s["category"], 0) + 1
        if not isinstance(s.get("search_text"), str) or not s["search_text"].strip():
            errors.append(f"скилл {s['id']}: пустой search_text")
        if len(s.get("description", "")) > 500:
            errors.append(f"скилл {s['id']}: description > 500")
        if s.get("deps_kind") not in ("none", "strict", "partial"):
            errors.append(f"скилл {s['id']}: плохой deps_kind")
        if not isinstance(s.get("mcp_deps"), list):
            errors.append(f"скилл {s['id']}: mcp_deps не список")
        if not (0 <= int(s.get("score", -1)) <= 15):
            errors.append(f"скилл {s['id']}: score вне 0..15")

    for c in index["categories"]:
        if c["skill_count"] != cat_counts.get(c["id"], 0):
            errors.append(f"категория {c['id']}: skill_count {c['skill_count']} != {cat_counts.get(c['id'], 0)}")
    total_declared = sum(c["skill_count"] for c in index["categories"])
    if total_declared != len(index["skills"]):
        errors.append(f"сумма skill_count {total_declared} != числа скиллов {len(index['skills'])}")

    mcp_ids = set()
    for m in index["mcp_servers"]:
        for req in ("id", "name", "transport"):
            if not isinstance(m.get(req), str) or not m.get(req):
                errors.append(f"MCP {m.get('id')}: пустое поле {req}")
        if m["id"] in mcp_ids:
            errors.append(f"дубль MCP id: {m['id']}")
        mcp_ids.add(m["id"])
        if m.get("transport") not in ("stdio", "remote"):
            errors.append(f"MCP {m['id']}: плохой transport")
        if not (0 <= int(m.get("score", -1)) <= 15):
            errors.append(f"MCP {m['id']}: score вне 0..15")
        if not isinstance(m.get("env_vars"), dict):
            errors.append(f"MCP {m['id']}: env_vars не объект")

    serialized = json.dumps(index, ensure_ascii=False)
    for pat in SECRET_PATTERNS:
        if pat.search(serialized):
            errors.append(f"похоже на утечку секрета: /{pat.pattern}/")

    if errors:
        raise ValueError("Валидация не пройдена:\n  - " + "\n  - ".join(errors))


def atomic_write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(prefix=path.name + ".", suffix=".tmp", dir=str(path.parent))
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as fh:
            fh.write(text)
        os.replace(tmp_name, path)
    except Exception:
        try:
            os.unlink(tmp_name)
        except OSError:
            pass
        raise


def main() -> int:
    index = build_index()
    validate(index)

    text = json.dumps(index, ensure_ascii=False, indent=2) + "\n"
    atomic_write(OUT_PATH, text)

    # повторная проверка записанного файла
    reloaded = json.loads(OUT_PATH.read_text(encoding="utf-8"))
    validate(reloaded)

    skills = reloaded["skills"]
    mcps = reloaded["mcp_servers"]
    active_cats = [c for c in reloaded["categories"] if c["skill_count"] > 0]
    strict = sum(1 for s in skills if s["deps_kind"] == "strict")
    partial = sum(1 for s in skills if s["deps_kind"] == "partial")
    with_deps = sum(1 for s in skills if s["mcp_deps"])
    with_search = sum(1 for s in skills if s["search_text"].strip())
    installed = sum(1 for m in mcps if m["installed"])
    groups = sorted({s["group"] for s in skills if s["group"]})

    print(f"OK: {OUT_PATH}")
    print(f"size: {OUT_PATH.stat().st_size} bytes")
    print(f"schema_version: {reloaded['schema_version']}  source.commit: {reloaded['source']['commit']}")
    print(f"categories: {len(reloaded['categories'])} declared, {len(active_cats)} active")
    print("  " + ", ".join(f"{c['id']}={c['skill_count']}" for c in reloaded["categories"]))
    print(f"skills: {len(skills)}  (search_text non-empty: {with_search}, groups named: {len(groups)})")
    print(f"  deps: none={len(skills)-with_deps}, strict={strict}, partial={partial}")
    print(f"mcp_servers: {len(mcps)}  (installed={installed}, not_installed={len(mcps)-installed})")
    print("  " + ", ".join(f"{m['id']}[{m['transport']},{'on' if m['installed'] else 'off'},{m['score']}]" for m in mcps))
    return 0


if __name__ == "__main__":
    sys.exit(main())
