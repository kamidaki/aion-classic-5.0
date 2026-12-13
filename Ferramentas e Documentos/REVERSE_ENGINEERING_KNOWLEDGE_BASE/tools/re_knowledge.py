#!/usr/bin/env python3
"""Persistent reverse-engineering evidence, search, and hash-aware cache."""
from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import zipfile
from pathlib import Path, PurePosixPath
from typing import Any, Iterable

ROOT = Path(__file__).resolve().parents[3]
BASE = Path(__file__).resolve().parents[1]
CATALOG = BASE / "KNOWLEDGE_CATALOG.json"
INDEX = BASE / "SEARCH_INDEX.sqlite3"
STATES = ("COMPLETE", "PARTIAL", "PENDING", "STALE", "FAILED")
SYSTEMS = {
    "CHAT_SERVER": "ChatServer", "MISSIONS": "Missões", "WEATHER_SYSTEM": "Clima",
    "VERSION_DLL": "Version.dll", "CLIENT_GRAPHICS": "Gráficos do cliente",
    "WORLD_SYSTEM": "Mundo", "QUEST_SYSTEM": "Quests", "NETWORK": "Rede",
    "OTHER_SYSTEMS": "Outros sistemas", "LOGIN_SERVER": "LoginServer",
    "GAME_SERVER": "GameServer", "CLIENT_ENGINE": "Engine do cliente",
    "GEO_NAV": "GEO/Nav", "PACK_FILES": "Arquivos PAK",
}
COMPONENTS = ("Cry3DEngine.dll", "CryEntitySystem.dll", "CryMovie.dll", "CryPhysics.dll", "CryScriptSystem.dll", "CrySystem.dll", "Game.dll", "ScriptDLL64.dll", "TextEngine.dll")
TEXT_EXT = {".md", ".json", ".jsonl", ".txt", ".csv", ".xml", ".c", ".h", ".cpp", ".java", ".rs", ".py"}


def now() -> str:
    return dt.datetime.now().astimezone().isoformat(timespec="seconds")


def sha(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def digest(value: Any) -> str:
    data = json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode()
    return hashlib.sha256(data).hexdigest()


def write_json(path: Path, value: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_suffix(path.suffix + ".tmp")
    tmp.write_text(json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    tmp.replace(path)


def read_json(path: Path, default: Any = None) -> Any:
    if not path.is_file():
        return default
    return json.loads(path.read_text(encoding="utf-8-sig"))


def rel(path: Path) -> str:
    try:
        return path.resolve().relative_to(ROOT.resolve()).as_posix()
    except ValueError:
        return str(path.resolve())


def norm(path: Path) -> str:
    return os.path.normcase(os.path.abspath(str(path)))


def safe(value: str) -> str:
    return re.sub(r"[^A-Za-z0-9_.-]+", "_", value).strip("._-")[:80] or "item"


def runtime() -> Path:
    return ROOT / "Ferramentas e Documentos" / "Aion Emulator Generator - Lost Academy Group" / "Produto Compilado" / "runtime"


def installed_ghidra_version() -> str:
    properties=runtime().parent/"ghidra"/"dist"/"Ghidra"/"application.properties"
    if not properties.is_file(): return "UNKNOWN"
    match=re.search(r"(?m)^application\.version=(.+)$",properties.read_text(encoding="utf-8",errors="replace"))
    return match.group(1).strip() if match else "UNKNOWN"


def layout() -> None:
    for folder in ("SYSTEMS", "BINARY_DATABASE/RAW_EVIDENCE", "GHIDRA/PROJECTS", "GHIDRA/EXPORTS", "REA/PROCEDURES", "REA/SEARCH_RESULTS", "REA/EXECUTION_HISTORY", "REA/EVIDENCE", "REA/EVIDENCE_BUNDLES", "CROSS_REFERENCES", "SESSIONS"):
        (BASE / folder).mkdir(parents=True, exist_ok=True)
    for key, title in SYSTEMS.items():
        folder = BASE / "SYSTEMS" / key
        for sub in ("FUNCTIONS", "PROCEDURES", "STRINGS", "XREFS", "FINDINGS", "TESTS", "RAW_EVIDENCE"):
            (folder / sub).mkdir(parents=True, exist_ok=True)
        if not (folder / "manifest.json").exists():
            write_json(folder / "manifest.json", {"schema_version": 1, "system": key, "title": title, "state": "PENDING", "knowledge_state": "UNKNOWN", "analysis_count": 0, "updated_at": now()})
        if not (folder / "README.md").exists():
            (folder / "README.md").write_text(f"# {title}\n\nEstado: `PENDING`; não há evidência migrada para este sistema.\n", encoding="utf-8")
        for name, title_text in (("FILE_INVENTORY.md", "Inventário"), ("ARCHITECTURE.md", "Arquitetura"), ("DATA_FLOW.md", "Fluxo de dados"), ("CALL_GRAPH.md", "Call graph")):
            p = folder / name
            if not p.exists():
                p.write_text(f"# {title_text} — {title}\n\n`UNKNOWN`: nenhuma evidência recuperada para este tópico.\n", encoding="utf-8")
    for name in COMPONENTS:
        folder = BASE / "SYSTEMS" / "CLIENT_ENGINE" / "COMPONENTS" / safe(name)
        for sub in ("FUNCTIONS", "PROCEDURES", "STRINGS", "XREFS", "FINDINGS", "TESTS", "RAW_EVIDENCE"):
            (folder / sub).mkdir(parents=True, exist_ok=True)


def connect() -> sqlite3.Connection:
    c = sqlite3.connect(INDEX)
    c.row_factory = sqlite3.Row
    c.execute("PRAGMA journal_mode=DELETE")
    c.executescript("""
      CREATE TABLE IF NOT EXISTS search_entries(id INTEGER PRIMARY KEY,kind TEXT,system TEXT,name TEXT,path TEXT,binary_sha256 TEXT,address TEXT,content TEXT,evidence_path TEXT);
      CREATE INDEX IF NOT EXISTS search_hash ON search_entries(binary_sha256);
      CREATE INDEX IF NOT EXISTS search_addr ON search_entries(address);
      CREATE TABLE IF NOT EXISTS indexed_files(path TEXT PRIMARY KEY,size INTEGER,content_sha256 TEXT);
      CREATE TABLE IF NOT EXISTS analysis_cache(
        fingerprint TEXT PRIMARY KEY,artifact_path TEXT,binary_sha256 TEXT,system TEXT,program_id TEXT,target_id TEXT,
        operation TEXT,provider TEXT,tool_version TEXT,profile_digest TEXT,
        state TEXT CHECK(state IN ('COMPLETE','PARTIAL','PENDING','STALE','FAILED')),
        covered_json TEXT,evidence_json TEXT,rationale TEXT,created_at TEXT,updated_at TEXT);
      CREATE INDEX IF NOT EXISTS cache_path_scope ON analysis_cache(artifact_path,target_id,operation);
    """)
    indexed_columns={row[1] for row in c.execute("PRAGMA table_info(indexed_files)")}
    if "content_sha256" not in indexed_columns:
        c.execute("ALTER TABLE indexed_files ADD COLUMN content_sha256 TEXT")
        c.execute("DELETE FROM indexed_files")
    try:
        fts_schema=c.execute("SELECT sql FROM sqlite_master WHERE type='table' AND name='search_fts'").fetchone()
        if fts_schema and "detail=column" not in (fts_schema[0] or ""):
            c.execute("DROP TABLE search_fts")
            c.execute("DELETE FROM indexed_files")
        c.execute("CREATE VIRTUAL TABLE IF NOT EXISTS search_fts USING fts5(name,content,path,system,tokenize='unicode61 remove_diacritics 2',detail=column)")
    except sqlite3.OperationalError:
        pass
    return c


def index_files() -> list[Path]:
    skipped = {".git", "target", "dist", "node_modules", "__pycache__", ".venv"}
    return sorted((p for p in BASE.rglob("*") if p.is_file() and p.suffix.lower() in TEXT_EXT and not any(x in skipped for x in p.parts) and p.name != INDEX.name), key=lambda p: p.as_posix().casefold())


def rebuild(force: bool = False) -> dict[str, int]:
    layout()
    paths = index_files()
    current = {rel(p): (p.stat().st_size, sha(p)) for p in paths}
    c = connect()
    prior = {r["path"]: (r["size"], r["content_sha256"]) for r in c.execute("SELECT path,size,content_sha256 FROM indexed_files")}
    rebuilt = force or prior != current
    if rebuilt:
        c.execute("DELETE FROM search_entries")
        c.execute("DELETE FROM indexed_files")
        has_fts = c.execute("SELECT 1 FROM sqlite_master WHERE type='table' AND name='search_fts'").fetchone() is not None
        if has_fts:
            c.execute("DELETE FROM search_fts")
        for p in paths:
            try:
                text = p.read_text(encoding="utf-8-sig", errors="replace")[:20_000_000]
            except OSError:
                continue
            path = rel(p)
            system = next((s for s in SYSTEMS if f"/SYSTEMS/{s}/" in "/" + path), "")
            kind = p.suffix.lower().lstrip(".")
            indexed_text=text
            if "/CROSS_REFERENCES/" in "/"+path and len(indexed_text)>65536:
                indexed_text=indexed_text[:65536]+"\n[arquivo longo; entidades indexadas individualmente abaixo]"
            cur = c.execute("INSERT INTO search_entries(kind,system,name,path,binary_sha256,address,content,evidence_path) VALUES(?,?,?,?,?,?,?,?)", (kind, system, p.name, path, "", "", indexed_text, path))
            if has_fts:
                c.execute("INSERT INTO search_fts(rowid,name,content,path,system) VALUES(?,?,?,?,?)", (cur.lastrowid, p.name, indexed_text, path, system))
            c.execute("INSERT INTO indexed_files(path,size,content_sha256) VALUES(?,?,?)", (path, p.stat().st_size, current[path][1]))
            # Add exact-address/function rows from the compact global indices.
            if p.suffix.lower() == ".json" and "CROSS_REFERENCES/" in path:
                try:
                    data = json.loads(text)
                    rows = data.get("items", []) if isinstance(data, dict) else []
                except json.JSONDecodeError:
                    rows = []
                for obj in rows:
                    if not isinstance(obj, dict):
                        continue
                    name = str(obj.get("member_path") if obj.get("kind")=="archive-member" else (obj.get("relative_path") if obj.get("kind")=="client-file" else (obj.get("name") or obj.get("value") or obj.get("relative_path") or "")))
                    address = str(obj.get("address") or obj.get("caller_address") or "")
                    binary_hash = str(obj.get("binary_sha256") or obj.get("sha256") or "")
                    content = json.dumps(obj, ensure_ascii=False, sort_keys=True)
                    if p.stem=="GLOBAL_BINARY_INDEX" and obj.get("kind")=="archive-member":
                        content=f"{name} {obj.get('parent_package') or ''}".strip()
                    elif p.stem=="GLOBAL_BINARY_INDEX" and obj.get("kind")=="client-file":
                        content=f"{name} {obj.get('summary') or ''} {obj.get('format_id') or ''} {obj.get('size_bytes') or ''}".strip()
                    elif p.stem=="GLOBAL_SYMBOL_INDEX":
                        content=f"{name} {address} {binary_hash} {obj.get('kind') or ''}".strip()
                    cur = c.execute("INSERT INTO search_entries(kind,system,name,path,binary_sha256,address,content,evidence_path) VALUES(?,?,?,?,?,?,?,?)", (p.stem, system, name, path, binary_hash, address, content, path))
                    # The full client archive-member catalogue stays available for exact lookup
                    # in SQLite, while FTS indexes documentation and technical entities.
                    if has_fts and p.stem!="GLOBAL_SYMBOL_INDEX" and not (p.stem=="GLOBAL_BINARY_INDEX" and obj.get("kind") in ("archive-member","client-file")):
                        c.execute("INSERT INTO search_fts(rowid,name,content,path,system) VALUES(?,?,?,?,?)", (cur.lastrowid, name, content, path, system))
        for row in c.execute("SELECT * FROM analysis_cache"):
            content = json.dumps(dict(row), ensure_ascii=False, sort_keys=True)
            cur = c.execute("INSERT INTO search_entries(kind,system,name,path,binary_sha256,address,content,evidence_path) VALUES(?,?,?,?,?,?,?,?)", ("analysis", row["system"], row["operation"] + " " + row["target_id"], row["artifact_path"], row["binary_sha256"], row["target_id"], content, row["evidence_json"]))
            if has_fts:
                c.execute("INSERT INTO search_fts(rowid,name,content,path,system) VALUES(?,?,?,?,?)", (cur.lastrowid, row["operation"] + " " + row["target_id"], content, row["artifact_path"], row["system"]))
        c.commit()
        if rebuilt:
            if has_fts:
                c.execute("INSERT INTO search_fts(search_fts) VALUES('optimize')")
                c.commit()
            c.execute("VACUUM")
    result = {"indexed_files": c.execute("SELECT COUNT(*) FROM indexed_files").fetchone()[0], "search_entries": c.execute("SELECT COUNT(*) FROM search_entries").fetchone()[0], "fts5": int(c.execute("SELECT 1 FROM sqlite_master WHERE name='search_fts'").fetchone() is not None), "rebuilt": int(rebuilt)}
    c.close()
    return result


def load_catalog() -> dict[str, Any]:
    data = read_json(CATALOG, {})
    return data if isinstance(data, dict) else {}


def save_catalog(data: dict[str, Any]) -> None:
    data["generated_at"] = now()
    data["counts"] = {k: len(data.get(k, [])) for k in ("systems", "binaries", "analyses", "ghidra_projects")}
    write_json(CATALOG, data)


def fingerprint_args(a: argparse.Namespace, binary_hash: str) -> tuple[str, dict[str, Any]]:
    params = json.loads(a.parameters or "{}")
    config = json.loads(a.config or "{}")
    profile_digest = digest({"provider": a.provider, "tool_version": a.tool_version, "program_id": a.program_id or "unknown", "config": config})
    target = a.target or a.address or "binary"
    record = {"binary_sha256": binary_hash, "program_id": a.program_id or "unknown", "ghidra_version": a.ghidra_version or "unknown", "profile_digest": profile_digest, "provider": a.provider, "tool_version": a.tool_version, "target": target, "operation": a.operation, "parameters": params}
    return digest(record), record


def cmd_cache_check(a: argparse.Namespace) -> int:
    artifact = Path(a.artifact).resolve()
    if not artifact.is_file():
        print(json.dumps({"state": "PENDING", "decision": "no-reuse", "reason": "artifact unavailable"}, indent=2))
        return 2
    binary_hash = sha(artifact)
    key, record = fingerprint_args(a, binary_hash)
    required = set(filter(None, (a.require or "").split(",")))
    c = connect()
    row = c.execute("SELECT * FROM analysis_cache WHERE fingerprint=?", (key,)).fetchone()
    if row:
        covered = set(json.loads(row["covered_json"]))
        missing = sorted(required - covered)
        reuse = bool(covered) and not missing
        decision = "reuse" if reuse and row["state"] == "COMPLETE" else ("reuse-partial-coverage" if reuse else ("run-complementary-operations" if missing else "no-reuse"))
        result = {"fingerprint": key, "binary_sha256": binary_hash, "state": row["state"], "decision": decision, "covered": sorted(covered), "missing_operations": missing, "evidence": json.loads(row["evidence_json"]), "rationale": row["rationale"], "profile_digest": record["profile_digest"]}
    else:
        prior = c.execute("SELECT fingerprint,binary_sha256,state,target_id,operation FROM analysis_cache WHERE artifact_path=? ORDER BY updated_at DESC", (norm(artifact),)).fetchall()
        changed = [dict(r) for r in prior if r["binary_sha256"] != binary_hash]
        result = {"fingerprint": key, "binary_sha256": binary_hash, "state": "STALE" if changed else "PENDING", "decision": "no-reuse", "reason": "this binary path has analyses for different SHA-256 values" if changed else "no exact fingerprint", "stale_records": changed, "required_operations": sorted(required)}
    c.close()
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return 0


def cmd_cache_record(a: argparse.Namespace) -> int:
    artifact = Path(a.artifact).resolve()
    binary_hash = sha(artifact)
    key, record = fingerprint_args(a, binary_hash)
    covered = set(filter(None, (a.covered or "").split(",")))
    evidence = [str(Path(x).resolve()) if Path(x).exists() else x for x in a.evidence]
    c = connect()
    stamp = now()
    c.execute("UPDATE analysis_cache SET state='STALE',updated_at=?,rationale='SHA-256 mudou neste binário; invalidação limitada a este caminho.' WHERE artifact_path=? AND binary_sha256<>? AND state IN ('COMPLETE','PARTIAL','PENDING')", (stamp, norm(artifact), binary_hash))
    old = c.execute("SELECT * FROM analysis_cache WHERE fingerprint=?", (key,)).fetchone()
    if old:
        covered.update(json.loads(old["covered_json"]))
        evidence.extend(json.loads(old["evidence_json"]))
        if old["state"] == "COMPLETE" and a.state != "COMPLETE":
            a.state = "COMPLETE"
    c.execute("""INSERT INTO analysis_cache VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)
      ON CONFLICT(fingerprint) DO UPDATE SET state=excluded.state,covered_json=excluded.covered_json,evidence_json=excluded.evidence_json,rationale=excluded.rationale,updated_at=excluded.updated_at""",
      (key,norm(artifact),binary_hash,a.system,record["program_id"],record["target"],a.operation,a.provider,a.tool_version,record["profile_digest"],a.state,json.dumps(sorted(covered)),json.dumps(sorted(set(evidence))),a.rationale or "Resultado registrado pelo agente.",old["created_at"] if old else stamp,stamp))
    c.commit()
    c.close()
    catalog = load_catalog()
    catalog.setdefault("analyses", [])
    item = {"fingerprint":key,"system":a.system,"binary_sha256":binary_hash,"binary_path":str(artifact),"program_id":record["program_id"],"target":record["target"],"operation":a.operation,"provider":a.provider,"tool_version":a.tool_version,"profile_digest":record["profile_digest"],"state":a.state,"covered":sorted(covered),"evidence":sorted(set(evidence)),"rationale":a.rationale or "Resultado registrado pelo agente.","updated_at":stamp}
    catalog["analyses"] = [x for x in catalog["analyses"] if x.get("fingerprint") != key] + [item]
    catalog.setdefault("binaries", [])
    if not any(x.get("sha256") == binary_hash for x in catalog["binaries"]):
        catalog["binaries"].append({"id":binary_hash,"system":a.system,"name":artifact.name,"sha256":binary_hash,"size_bytes":artifact.stat().st_size,"workspace_path":rel(artifact),"hash_status":"VERIFIED","state":"PARTIAL"})
    save_catalog(catalog)
    rebuild(True)
    print(json.dumps(item, ensure_ascii=False, indent=2))
    return 0


def cmd_query(a: argparse.Namespace) -> int:
    stats = rebuild()
    if not any((a.query,a.binary,a.function,a.address,a.procedure,a.string,a.system)):
        raise ValueError("informe consulta, binário, função, endereço, procedimento, string ou sistema")
    c = connect()
    rows: list[sqlite3.Row] = []
    if a.address:
        rows += c.execute("SELECT * FROM search_entries WHERE lower(replace(address,'0x',''))=? LIMIT ?", (a.address.lower().removeprefix("0x"),a.limit)).fetchall()
    if a.binary:
        q=a.binary.lower()
        rows += c.execute("SELECT * FROM search_entries WHERE lower(binary_sha256)=? OR lower(name) LIKE ? OR lower(path) LIKE ? LIMIT ?", (q,f"%{q}%",f"%{q}%",a.limit)).fetchall()
    for term in (a.function,a.procedure,a.string):
        if term:
            rows += c.execute("SELECT * FROM search_entries WHERE lower(name)=? OR lower(name) LIKE ? LIMIT ?", (term.lower(),f"%{term.lower()}%",a.limit)).fetchall()
    if a.query:
        fts = c.execute("SELECT 1 FROM sqlite_master WHERE name='search_fts'").fetchone() is not None
        tokens = re.findall(r"[\w.-]+", a.query, re.UNICODE)
        if fts and tokens:
            q=" AND ".join('"'+t.replace('"','""')+'"' for t in tokens)
            sql="SELECT e.* FROM search_fts f JOIN search_entries e ON e.id=f.rowid WHERE search_fts MATCH ?"
            params: list[Any]=[q]
            if a.system:
                sql+=" AND lower(e.system)=lower(?)"; params.append(a.system)
            sql+=" ORDER BY bm25(search_fts) LIMIT ?"; params.append(a.limit)
            try: rows += c.execute(sql,params).fetchall()
            except sqlite3.OperationalError: pass
        if not fts:
            rows += c.execute("SELECT * FROM search_entries WHERE lower(content) LIKE ? LIMIT ?",(f"%{a.query.lower()}%",a.limit)).fetchall()
    if a.system and not (a.query or a.binary or a.function or a.address or a.procedure or a.string):
        rows += c.execute("SELECT * FROM search_entries WHERE lower(system)=lower(?) LIMIT ?",(a.system,a.limit)).fetchall()
    c.close()
    unique={r["id"]:r for r in rows}
    results=[]
    for r in unique.values():
        if a.system and r["system"].lower()!=a.system.lower(): continue
        results.append({"kind":r["kind"],"system":r["system"],"name":r["name"],"path":r["path"],"binary_sha256":r["binary_sha256"] or None,"address":r["address"] or None,"evidence":r["evidence_path"],"snippet":r["content"][:600]})
        if len(results)>=a.limit: break
    print(json.dumps({"query":a.query,"index":stats,"result_count":len(results),"results":results},ensure_ascii=False,indent=2))
    return 0


def copy_file(source: Path, target: Path) -> str:
    target.parent.mkdir(parents=True, exist_ok=True)
    if not target.exists() or sha(target) != sha(source):
        temp = target.with_suffix(target.suffix + ".tmp")
        shutil.copy2(source, temp)
        temp.replace(target)
    return sha(target)


def tree_hash(folder: Path) -> tuple[str, list[dict[str, Any]]]:
    entries=[]
    for path in sorted((p for p in folder.rglob("*") if p.is_file()),key=lambda p:p.relative_to(folder).as_posix().casefold()):
        entries.append({"path":path.relative_to(folder).as_posix(),"size":path.stat().st_size,"sha256":sha(path)})
    return digest(entries),entries


def backup(folder: Path, project_id: str, tree_digest: str) -> dict[str, Any]:
    dest=runtime()/"backups"/"re_knowledge"/"ghidra"
    dest.mkdir(parents=True,exist_ok=True)
    archive=dest/f"{safe(project_id)}_{tree_digest[:12]}.zip"
    if not archive.exists():
        with zipfile.ZipFile(archive,"x",zipfile.ZIP_DEFLATED,compresslevel=6) as z:
            for p in sorted((x for x in folder.rglob("*") if x.is_file()),key=lambda x:x.relative_to(folder).as_posix().casefold()):
                z.write(p,Path(folder.name)/p.relative_to(folder))
    return {"path":rel(archive),"sha256":sha(archive),"bytes":archive.stat().st_size}


def create_component(binary: dict[str, Any], exported: dict[str, Any] | None, report: Path | None, export_path: Path | None) -> None:
    name=binary["name"]
    folder=BASE/"SYSTEMS"/"CLIENT_ENGINE"/"COMPONENTS"/safe(name)
    for sub in ("FUNCTIONS","PROCEDURES","STRINGS","XREFS","FINDINGS","TESTS","RAW_EVIDENCE"):
        (folder/sub).mkdir(parents=True,exist_ok=True)
    funcs=(exported or {}).get("functions",[])
    strings=(exported or {}).get("strings",[])
    symbols=(exported or {}).get("symbols",[])
    calls=(exported or {}).get("call_edges",[])
    decomp=(exported or {}).get("decompiled_functions",[])
    xrefs=(exported or {}).get("xrefs",[])
    report_path=None
    if report and report.is_file():
        report_path=folder/"RAW_EVIDENCE"/report.name
        copy_file(report,report_path)
    export_rel=rel(export_path) if export_path else None
    manifest={"schema_version":1,"system":"CLIENT_ENGINE","component":name,"binary_sha256":binary.get("sha256"),"original_path":binary.get("original_path"),"workspace_path":binary.get("workspace_path"),"size_bytes":binary.get("size_bytes"),"state":"PARTIAL","knowledge_state":"RECOVERED" if exported or report else "UNKNOWN","ghidra_project_id":binary.get("ghidra_project_id"),"ghidra_version":"12.1.4" if exported else None,"export_path":export_rel,"report_path":rel(report_path) if report_path else None,"functions_exported":len(funcs),"pseudocode_functions":len(decomp),"strings_exported":len(strings),"symbols_exported":len(symbols),"call_edges_exported":len(calls),"xrefs_exported":len(xrefs),"limitations":binary.get("limitations",[]),"updated_at":now()}
    write_json(folder/"manifest.json",manifest)
    (folder/"README.md").write_text(f"# {name}\n\nEstado: `PARTIAL`.\n\n- SHA-256: `{binary.get('sha256','UNKNOWN')}`\n- Caminho original: `{binary.get('original_path','UNKNOWN')}`\n- Cópia correspondente no patch: `{binary.get('workspace_path') or 'não encontrada'}`\n- Projeto Ghidra: `{binary.get('ghidra_project_id') or 'não recuperado'}`\n- Funções no export: {len(funcs)}; pseudocódigos recuperados: {len(decomp)}; strings: {len(strings)}.\n\nConsulte [manifest](manifest.json), [inventário](FILE_INVENTORY.md) e as evidências brutas citadas. `COMPLETED` no SQLite original indica término da tarefa; este estado mede a cobertura recuperada.\n",encoding="utf-8")
    inv=["# Arquivos — "+name,"","| Papel | Caminho | SHA-256 |","|---|---|---|"]
    inv.append(f"| Binário | `{binary.get('original_path') or 'UNKNOWN'}` | `{binary.get('sha256') or 'UNKNOWN'}` |")
    inv.append(f"| Report bruto | `{rel(report_path) if report_path else 'não recuperado'}` | — |")
    inv.append(f"| Export Ghidra | `{export_rel or 'não recuperado'}` | — |")
    (folder/"FILE_INVENTORY.md").write_text("\n".join(inv)+"\n",encoding="utf-8")
    lang=(exported or {}).get("language_id","UNKNOWN")
    (folder/"ARCHITECTURE.md").write_text(f"# Arquitetura observada — {name}\n\nExport Ghidra: linguagem `{lang}`. O nome do módulo não comprova arquitetura funcional completa; esta página descreve somente os campos presentes na evidência.\n",encoding="utf-8")
    (folder/"DATA_FLOW.md").write_text(f"# Fluxo de dados — {name}\n\nForam exportadas {len(calls)} arestas de chamada e {len(decomp)} funções decompiladas. Esses totais não provam cobertura de todos os fluxos.\n",encoding="utf-8")
    call_lines=["# Arestas de chamada — "+name,"","Somente arestas presentes no export Ghidra; não representa grafo completo.",""]
    call_lines += [f"- `{e.get('caller','?')}` (`{e.get('caller_address','?')}`) → `{e.get('callee','?')}` (`{e.get('callee_address','?')}`)" for e in calls]
    if not calls: call_lines.append("Nenhuma aresta exportada; isso não demonstra ausência de chamadas.")
    (folder/"CALL_GRAPH.md").write_text("\n".join(call_lines)+"\n",encoding="utf-8")
    write_json(folder/"STRINGS"/"index.json",{"source_export":export_rel,"count":len(strings),"items":strings})
    write_json(folder/"XREFS"/"index.json",{"source_export":export_rel,"count":len(xrefs),"scope":"export Ghidra preservado","items":xrefs})
    write_json(folder/"PROCEDURES"/"CALL_EDGES.json",{"source_export":export_rel,"count":len(calls),"items":calls})
    (folder/"FINDINGS"/"README.md").write_text("# Achados — "+name+"\n\n"+("\n".join("- Limitação: "+x for x in binary.get("limitations",[])) if binary.get("limitations") else "Nenhuma conclusão nova foi criada durante a migração." )+"\n",encoding="utf-8")
    (folder/"TESTS"/"README.md").write_text("# Testes e experimentos — "+name+"\n\nNenhum experimento dinâmico foi recuperado nos arquivos migrados.\n",encoding="utf-8")
    decomp_by_addr={str(x.get("address")):x for x in decomp if isinstance(x,dict)}
    for fn in funcs if isinstance(funcs,list) else []:
        addr=str(fn.get("address") or "")
        dec=decomp_by_addr.get(addr)
        if not dec: continue
        stem=safe(str(dec.get("name") or "unnamed"))+"_"+safe(addr)
        body=[f"# {dec.get('name','UNKNOWN')}","",f"- Endereço: `{addr}`",f"- Assinatura decompilada: `{dec.get('signature') or 'UNKNOWN'}`",f"- Binário SHA-256: `{binary.get('sha256') or 'UNKNOWN'}`",f"- Evidência: `{export_rel or 'UNKNOWN'}`","","## Caller/callee observados",""]
        body += ["- Caller: `"+str(v)+"`" for v in dec.get("callers",[])] or ["- Nenhum caller listado."]
        body += ["- Callee: `"+str(v)+"`" for v in dec.get("callees",[])] or ["- Nenhum callee listado."]
        body += ["","## Pseudocódigo do Ghidra","","```c",str(dec.get("c_pseudocode") or ""),"```",""]
        (folder/"FUNCTIONS"/(stem+".md")).write_text("\n".join(body),encoding="utf-8")


def seed_known_cache(artifact: Path, binary_hash: str, system: str, program_id: str, operation: str, target: str, provider: str, tool_version: str, ghidra_version: str, config: dict[str, Any], parameters: dict[str, Any], state: str, covered: list[str], evidence: list[str], rationale: str) -> str:
    artifact=artifact.resolve()
    profile=digest({"provider":provider,"tool_version":tool_version,"program_id":program_id or "unknown","config":config})
    target_id=target or "binary"
    fingerprint=digest({"binary_sha256":binary_hash,"program_id":program_id or "unknown","ghidra_version":ghidra_version or "unknown","profile_digest":profile,"provider":provider,"tool_version":tool_version,"target":target_id,"operation":operation,"parameters":parameters})
    stamp=now(); c=connect()
    old=c.execute("SELECT * FROM analysis_cache WHERE fingerprint=?",(fingerprint,)).fetchone()
    if old:
        covered=sorted(set(covered)|set(json.loads(old["covered_json"])))
        evidence=sorted(set(evidence)|set(json.loads(old["evidence_json"])))
        if old["state"]=="COMPLETE" and state!="COMPLETE": state="COMPLETE"
    c.execute("""INSERT INTO analysis_cache VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)
      ON CONFLICT(fingerprint) DO UPDATE SET state=excluded.state,covered_json=excluded.covered_json,evidence_json=excluded.evidence_json,rationale=excluded.rationale,updated_at=excluded.updated_at""",
      (fingerprint,norm(artifact),binary_hash,system,program_id or "unknown",target_id,operation,provider,tool_version,profile,state,json.dumps(sorted(set(covered))),json.dumps(evidence),rationale,old["created_at"] if old else stamp,stamp))
    c.commit();c.close();return fingerprint


def migrate(make_backups: bool=True) -> dict[str, Any]:
    layout()
    previous_catalog=load_catalog()
    previous_weather=read_json(BASE/"SYSTEMS"/"WEATHER_SYSTEM"/"manifest.json",{})
    preserve_weather=bool(previous_weather.get("analysis_count",0) or previous_weather.get("state")=="COMPLETE" or previous_weather.get("knowledge_state")=="RECOVERED_AND_INDEXED")
    history_path=BASE/"SESSIONS"/"ANALYSIS_HISTORY.md"
    previous_history=history_path.read_text(encoding="utf-8") if history_path.is_file() else ""
    rt=runtime(); ad=rt/"analyses"; db_path=rt/"aion_emulator_generator.sqlite"
    source_cache=[]; cache_manifest=[]; sessions=[]; inventories=[]; evidence=[]; binaries={}; exports={}; projects=[]
    if db_path.is_file():
        source=sqlite3.connect(f"file:{db_path.resolve().as_posix()}?mode=ro",uri=True); source.row_factory=sqlite3.Row
        source_cache=source.execute("SELECT sha256,tool_version,binary_path,file_size,status,packed_detected,payload_json,updated_at FROM binary_cache ORDER BY updated_at").fetchall()
        sessions=source.execute("SELECT id,client_profile_id,binary_sha256,status,json,started_at,finished_at FROM re_sessions ORDER BY started_at").fetchall()
        inventories=source.execute("SELECT * FROM re_dll_inventory ORDER BY dll_name").fetchall()
        evidence=source.execute("SELECT id,entity_kind,entity_id,dll_name,dll_sha256,symbol_name,address,evidence_kind,certainty,snippet,updated_at FROM re_evidence_index ORDER BY id").fetchall()
        for row in source_cache:
            payload=json.loads(row["payload_json"] or "{}")
            name=payload.get("binary_name") or Path(row["binary_path"].replace("\\\\?\\","")).name
            candidate=ROOT/"Ferramentas e Documentos"/"Patch final - Client 5.0"/"bin64"/name
            matched=bool(candidate.is_file() and candidate.stat().st_size==row["file_size"] and sha(candidate)==row["sha256"])
            limitations=list(payload.get("warnings") or [])
            if not payload.get("ghidra_executed"): limitations.append("Ghidra não foi executado para este registro; a evidência contém apenas o escopo do scanner existente.")
            if row["packed_detected"]: limitations.append("Binário protegido/empacotado em disco; a evidência não comprova comportamento interno desempacotado.")
            if payload.get("decompiled_functions"): limitations.append(f"Pseudocódigo disponível para {len(payload['decompiled_functions'])} funções; não há prova de cobertura integral.")
            b=binaries.setdefault(row["sha256"],{"id":row["sha256"],"system":"CLIENT_ENGINE","name":name,"sha256":row["sha256"],"size_bytes":row["file_size"],"original_path":row["binary_path"],"workspace_path":rel(candidate) if matched else None,"workspace_hash_match":matched,"hash_status":"VERIFIED_IN_SOURCE_CACHE","state":"PARTIAL","limitations":[]})
            b.update({"ghidra_executed":bool(payload.get("ghidra_executed")),"packed_detected":bool(row["packed_detected"]),"function_count":int(payload.get("total_functions",0) or 0),"string_count":int(payload.get("total_strings",0) or 0),"limitations":sorted(set(b["limitations"]+limitations))})
            key=safe(row["sha256"][:16]+"_"+hashlib.sha256(row["tool_version"].encode()).hexdigest()[:10])
            out=BASE/"REA"/"EVIDENCE"/f"generator_cache_{key}.json"; write_json(out,payload)
            profile={"integration":"eg-reverse-engineering/v2","tool_version":row["tool_version"],"parameters_not_in_cache":["analysis_timeout_seconds","max_java_memory_mb"]}
            cache_record={"id":"generator:"+row["sha256"]+":"+hashlib.sha256(row["tool_version"].encode()).hexdigest()[:12],"system":"CLIENT_ENGINE","component":name,"binary_sha256":row["sha256"],"binary_path":row["binary_path"],"operation":"binary-report","provider":"Aion Emulator Generator / Ghidra + native scanner","tool_version":row["tool_version"],"analysis_profile":profile,"profile_digest":digest(profile),"state":"PARTIAL","source_status":row["status"],"coverage":{"functions":payload.get("total_functions",0),"strings":payload.get("total_strings",0),"decompiled_functions":len(payload.get("decompiled_functions",[]))},"evidence":[rel(out)],"updated_at":row["updated_at"],"limitations":b["limitations"]}
            b.setdefault("cache_records",[]).append(cache_record["id"]); cache_record["fingerprint"]=digest({"binary_sha256":row["sha256"],"profile":profile,"operation":"binary-report"}); cache_manifest.append(cache_record)
            if matched:
                coverage=["pe_metadata"]
                if payload.get("ghidra_executed"):
                    coverage += ["function_inventory","strings","symbols","call_edges","selected_pseudocode"]
                else:
                    coverage += ["strings","opcodes"]
                seed_known_cache(candidate,row["sha256"],"CLIENT_ENGINE","","binary-report","binary","Aion Emulator Generator",row["tool_version"],str(payload.get("ghidra_version") or "12.1.4"),{"source":"persisted-binary-cache","headless":bool(payload.get("ghidra_executed"))},{"scope":"persisted-cache-payload"},"PARTIAL",coverage,[rel(out)],"Historical cache payload; Ghidra timeout/memory settings are not recorded, and source COMPLETED is not full coverage.")
        for r in inventories:
            b=binaries.setdefault(r["sha256"],{"id":r["sha256"],"system":"CLIENT_ENGINE","name":r["dll_name"],"sha256":r["sha256"],"size_bytes":r["file_size"],"original_path":r["dll_path"],"hash_status":"VERIFIED_IN_SOURCE_DATABASE","state":"PARTIAL","limitations":[]})
            b.update({"entropy":r["entropy"],"packed_detected":bool(r["packed"]),"rtti_class_count":r["rtti_class_count"],"quest_class_count":r["quest_class_count"],"instance_class_count":r["instance_class_count"],"rtti_index_status":r["ghidra_status"],"rtti_notes":r["notes"]})
            candidate=ROOT/"Ferramentas e Documentos"/"Patch final - Client 5.0"/"bin64"/r["dll_name"]
            if candidate.is_file() and candidate.stat().st_size==r["file_size"] and sha(candidate)==r["sha256"]:
                b["workspace_path"]=rel(candidate); b["workspace_hash_match"]=True
        with (BASE/"REA"/"PROCEDURES"/"RTTI_EVIDENCE.jsonl").open("w",encoding="utf-8",newline="\n") as out:
            for r in evidence: out.write(json.dumps(dict(r),ensure_ascii=False,sort_keys=True)+"\n")
        write_json(BASE/"REA"/"EXECUTION_HISTORY"/"generator_sessions.json",[dict(r) for r in sessions])
        source.close()
    # Persist the complete cache report payloads and session summaries, not just their prose reports.
    write_json(BASE/"REA"/"ANALYSIS_REGISTRY.json",{"schema_version":1,"source_database":rel(db_path),"source_database_sha256":sha(db_path) if db_path.is_file() else None,"cache_records":cache_manifest,"active_REA_session":{"open":False,"reason":"REA binary_session reported no open target during this migration."},"migrated_at":now()})
    # Link raw reports and exact exports to their binary hashes and existing Ghidra projects.
    reports=list((ad/"reverse_engineering").glob("*.md")) if (ad/"reverse_engineering").is_dir() else []
    for report in reports:
        text=report.read_text(encoding="utf-8",errors="replace")
        m=re.search(r"SHA-256:\*\* `([0-9a-f]{64})`",text)
        if not m: continue
        binary=binaries.setdefault(m.group(1),{"id":m.group(1),"system":"CLIENT_ENGINE","name":report.stem,"sha256":m.group(1),"state":"PARTIAL","limitations":[]})
        binary["report_path"]=rel(report)
    by_name={b["name"].lower():b for b in binaries.values()}
    gdir=rt/"ghidra_projects"
    for folder in sorted((p for p in gdir.iterdir() if p.is_dir()),key=lambda p:p.name) if gdir.is_dir() else []:
        gprs=list(folder.glob("*.gpr")); src=folder/"ghidra_export.json"
        if not gprs: continue
        exp=read_json(src,{}) if src.is_file() else {}
        name=str(exp.get("program_name") or gprs[0].stem)
        binary=by_name.get(name.lower(),{})
        digest_value=binary.get("sha256")
        export_copy=None
        if digest_value and src.is_file():
            export_copy=BASE/"GHIDRA"/"EXPORTS"/(digest_value+".json")
            copy_file(src,export_copy); exports[digest_value]=exp
            binary["ghidra_project_id"]=folder.name
            binary["ghidra_export_path"]=rel(export_copy)
        th,items=tree_hash(folder)
        backup_info=backup(folder,folder.name,th) if make_backups else None
        project={"project_id":folder.name,"program_name":name,"binary_sha256":digest_value,"project_file":rel(gprs[0]),"project_directory":rel(folder),"project_tree_sha256":th,"project_bytes":sum(x["size"] for x in items),"project_files":len(items),"file_manifest":items,"ghidra_version":"12.1.4" if exp else None,"export_path":rel(export_copy) if export_copy else None,"export_sha256":sha(export_copy) if export_copy else None,"backup":backup_info,"state":"PARTIAL" if exp else "PENDING","limitations":["Projeto original fica no runtime ignorado pelo Git.","O export é limitado ao script existente e não substitui o banco original."]}
        projects.append(project); write_json(BASE/"GHIDRA"/"PROJECTS"/(folder.name+".manifest.json"),project)
    # Existing source reports are copied as raw evidence, never moved or rewritten.
    for binary in binaries.values():
        report=next((p for p in reports if binary.get("sha256") and binary["sha256"] in p.read_text(encoding="utf-8",errors="replace")),None)
        create_component(binary,exports.get(binary.get("sha256")),report,BASE/"GHIDRA"/"EXPORTS"/(binary["sha256"]+".json") if binary.get("sha256") in exports else None)
    # Preserve the prior file and package-member inventory. Hashless members are not cache identities.
    client_src=ad/"latest_client_analysis.json"; resources=[]; client_info={}
    if client_src.is_file():
        raw=BASE/"BINARY_DATABASE"/"RAW_EVIDENCE"/client_src.name; client_hash=copy_file(client_src,raw)
        client=read_json(client_src,{}); file_rows=client.get("files",[]) if isinstance(client,dict) else []
        exts={}
        for f in file_rows if isinstance(file_rows,list) else []:
            if not isinstance(f,dict): continue
            path=str(f.get("relative_path", "")); ext=Path(path).suffix.lower() or "(none)"; exts[ext]=exts.get(ext,0)+1
            resources.append({"kind":"client-file","system":"PACK_FILES","name":Path(path).name,"relative_path":path,"size_bytes":f.get("size_bytes"),"format_id":f.get("format_id"),"format_kind":f.get("kind"),"valid":f.get("valid"),"pak_internal_count":f.get("pak_internal_count"),"summary":f.get("summary"),"sha256":None,"hash_status":"NOT_AVAILABLE","source_evidence":rel(raw)})
        member_rows=[]
        for entry in client.get("data_catalog_entries",[]) if isinstance(client,dict) else []:
            value=str(entry); package,member=value.split("::",1) if "::" in value else (None,value)
            member_rows.append({"kind":"archive-member","system":"PACK_FILES","name":Path(member).name,"parent_package":package,"member_path":member,"sha256":None,"hash_status":"NOT_AVAILABLE","source_evidence":rel(raw)})
        resources.extend(member_rows)
        binary_hashes={b.get("relative_path"):b.get("sha256") for b in client.get("binaries",[]) if isinstance(b,dict)}
        for item in resources:
            if item.get("relative_path") in binary_hashes and binary_hashes[item["relative_path"]]:
                item["sha256"]=binary_hashes[item["relative_path"]]; item["hash_status"]="VERIFIED_IN_SOURCE_ANALYSIS"
        client_info={"source":rel(client_src),"sha256":client_hash,"analyzed_at":client.get("analyzed_at"),"client_root":client.get("client_root"),"file_records":len(file_rows),"archive_member_records":len(member_rows),"extension_counts":dict(sorted(exts.items()))}
        index_src=ad/"latest_re_evidence_index.json"
        if index_src.is_file(): copy_file(index_src,BASE/"BINARY_DATABASE"/"RAW_EVIDENCE"/index_src.name)
    # Find weather server config files and hash them; this does not claim REA extraction.
    weather=[]
    for top in (ROOT/"Código Fonte - Emulador",ROOT/"Emulador - Produto Final"):
        if not top.exists(): continue
        for flavor in ("game-server-remake","game-server-gameforge","GameServer-Remake","GameServer-GameForge"):
            for suffix in (Path("data/static_data/weather_table.xml"),Path("data/static_data/zones/zones_weather.xml")):
                p=top/flavor/suffix
                if p.is_file(): weather.append({"path":rel(p),"size_bytes":p.stat().st_size,"sha256":sha(p),"status":"FILE_IDENTIFIED_NOT_REA_ANALYZED"})
    weather_doc={"schema_version":1,"system":"WEATHER_SYSTEM","state":"PENDING","knowledge_state":"FILES_IDENTIFIED_ANALYSIS_MISSING","source_xml_files":weather,"client_package":"Sounds/weather/weather.pak","client_package_members_reported":19,"limitations":["Não foi recuperada extração REA dos membros de Sounds/weather/weather.pak.","O snapshot antigo não traz XML nominal de Oriel, Poeta ou Inggison nem hashes de membros.","XMLs de configuração do servidor foram localizados/hashados, sem declarar análise comportamental."]}
    if preserve_weather:
        weather_doc=previous_weather
        weather_doc["source_xml_files"]=weather
        weather_doc["updated_at"]=now()
        write_json(BASE/"SYSTEMS"/"WEATHER_SYSTEM"/"manifest.json",weather_doc)
    else:
        write_json(BASE/"SYSTEMS"/"WEATHER_SYSTEM"/"manifest.json",weather_doc)
        (BASE/"SYSTEMS"/"WEATHER_SYSTEM"/"README.md").write_text("# Sistema de clima\n\nEstado `PENDING` para a extração dos XMLs do cliente. O snapshot registra `Sounds/weather/weather.pak` com 19 membros, mas não preserva seus nomes/bytes. Foram encontrados `weather_table.xml` e `zones/zones_weather.xml` nas árvores de servidor; esses arquivos foram catalogados por hash, não analisados por REA. Nenhuma evidência disponível comprova extração para Oriel, Poeta ou Inggison.\n",encoding="utf-8")
        lines=["# Inventário — clima","","Arquivos localizados e hashados; hash não significa que foram analisados.","","| Caminho | SHA-256 | Bytes |","|---|---|---:|"]
        lines += [f"| `{x['path']}` | `{x['sha256']}` | {x['size_bytes']} |" for x in weather]
        lines += ["","Pacote cliente observado: `Sounds/weather/weather.pak` (19 membros informados no snapshot); nomes e bytes dos membros não recuperados."]
        (BASE/"SYSTEMS"/"WEATHER_SYSTEM"/"FILE_INVENTORY.md").write_text("\n".join(lines)+"\n",encoding="utf-8")
        (BASE/"SYSTEMS"/"WEATHER_SYSTEM"/"ARCHITECTURE.md").write_text("# Arquitetura — clima\n\n`UNKNOWN`: não há evidência recuperada do fluxo do cliente por região.\n",encoding="utf-8")
        (BASE/"SYSTEMS"/"WEATHER_SYSTEM"/"DATA_FLOW.md").write_text("# Fluxo — clima\n\n`UNKNOWN`: o conteúdo do PAK de clima não foi extraído nesta migração.\n",encoding="utf-8")
    # Rebuild exact global cross-references from the exports.
    funcs=[]; strings=[]; symbols=[]; edges=[]
    for h,exp in exports.items():
        b=binaries.get(h,{}); pid=b.get("ghidra_project_id"); ev=b.get("ghidra_export_path")
        decompiled={str(x.get("address")):x for x in exp.get("decompiled_functions",[]) if isinstance(x,dict)}
        for f in exp.get("functions",[]):
            d=decompiled.get(str(f.get("address")),{})
            funcs.append({"system":"CLIENT_ENGINE","binary_name":b.get("name"),"binary_sha256":h,"program_id":pid,**f,"signature":d.get("signature"),"decompiled":bool(d),"pseudocode":d.get("c_pseudocode"),"callers":d.get("callers",[]),"callees":d.get("callees",[]),"evidence_path":ev,"state":"PARTIAL"})
        for x in exp.get("strings",[]): strings.append({"system":"CLIENT_ENGINE","binary_name":b.get("name"),"binary_sha256":h,"program_id":pid,**x,"evidence_path":ev})
        for x in exp.get("symbols",[]): symbols.append({"system":"CLIENT_ENGINE","binary_name":b.get("name"),"binary_sha256":h,"program_id":pid,**x,"evidence_path":ev})
        for x in exp.get("call_edges",[]): edges.append({"system":"CLIENT_ENGINE","binary_name":b.get("name"),"binary_sha256":h,"program_id":pid,**x,"evidence_path":ev})
        artifact=ROOT/b["workspace_path"] if b.get("workspace_path") else None
        if artifact and artifact.is_file():
            config={"source":"persisted-ghidra-export","schema_version":2}
            tool_version="12.1.4-export-schema2"
            base_params={"scope":"persisted-export-function-inventory"}
            seed_known_cache(artifact,h,"CLIENT_ENGINE",pid,"list_procedures","binary","Ghidra",tool_version,"12.1.4",config,base_params,"COMPLETE",["function_inventory"],[ev],"The saved export contains the entire recorded function array for this program; other Ghidra procedure metadata may be absent.")
            seed_known_cache(artifact,h,"CLIENT_ENGINE",pid,"list_strings","binary","Ghidra",tool_version,"12.1.4",config,{"scope":"persisted-export-string-inventory"},"PARTIAL",["string_values","string_addresses"],[ev],"The saved export contains string values/addresses only; encoding, terminators, and undefined/packed strings are not established.")
            seed_known_cache(artifact,h,"CLIENT_ENGINE",pid,"get_call_graph","binary","Ghidra",tool_version,"12.1.4",config,{"scope":"persisted-export-call-edges"},"PARTIAL",["exported_call_edges"],[ev],"The saved call edge list is preserved; completeness for indirect calls is not established.")
            for addr,dec in decompiled.items():
                if dec.get("c_pseudocode"):
                    seed_known_cache(artifact,h,"CLIENT_ENGINE",pid,"procedure_pseudo_code",addr,"Ghidra",tool_version,"12.1.4",config,{"selector":"entry-address","representation":"c_pseudocode"},"COMPLETE",["pseudocode"],[ev],"Pseudocode for this exact function address is present in the saved export; this does not assert complete XREFs or assembly.")
    registry=read_json(BASE/"REA"/"ANALYSIS_REGISTRY.json",{})
    registry["reusable_cache_entries"]={"ghidra_function_inventory":sum(1 for x in exports.values() for _ in x.get("functions",[])),"ghidra_pseudocode_functions":sum(1 for x in exports.values() for f in x.get("decompiled_functions",[]) if f.get("c_pseudocode")),"ghidra_string_inventories":len(exports),"ghidra_call_graph_inventories":len(exports),"configuration":"See REA/README.md for the exact fingerprint profile; coverage is operation-scoped."}
    write_json(BASE/"REA"/"ANALYSIS_REGISTRY.json",registry)
    def merge_index(base_items: list[dict[str,Any]], old_items: list[dict[str,Any]], fields: tuple[str,...], prefer_evidence: bool=False) -> list[dict[str,Any]]:
        result=list(base_items); positions={tuple(str(x.get(k,"")).lower().removeprefix("0x") for k in fields):i for i,x in enumerate(result)}
        for old_item in old_items:
            key=tuple(str(old_item.get(k,"")).lower().removeprefix("0x") for k in fields)
            pos=positions.get(key)
            if pos is None:
                positions[key]=len(result);result.append(old_item)
            elif prefer_evidence and str(old_item.get("evidence_path","")).replace("\\","/").find("/REA/EVIDENCE/")>=0:
                result[pos]={**result[pos],**old_item}
        return result
    old_functions=read_json(BASE/"CROSS_REFERENCES"/"GLOBAL_FUNCTION_INDEX.json",{}).get("items",[])
    old_strings=read_json(BASE/"CROSS_REFERENCES"/"GLOBAL_STRING_INDEX.json",{}).get("items",[])
    old_symbols=read_json(BASE/"CROSS_REFERENCES"/"GLOBAL_SYMBOL_INDEX.json",{}).get("items",[])
    old_edges=read_json(BASE/"CROSS_REFERENCES"/"GLOBAL_CALL_EDGE_INDEX.json",{}).get("items",[])
    old_binaries=read_json(BASE/"CROSS_REFERENCES"/"GLOBAL_BINARY_INDEX.json",{}).get("items",[])
    funcs=merge_index(funcs,old_functions,("binary_sha256","address"),True)
    strings=merge_index(strings,old_strings,("binary_sha256","address","value"))
    symbols=merge_index(symbols,old_symbols,("binary_sha256","address","name"))
    edges=merge_index(edges,old_edges,("binary_sha256","caller_address","callee_address"))
    all_binaries=merge_index([{"kind":"analyzed-binary",**b} for b in binaries.values()]+resources+[{"kind":"weather-server-xml","system":"WEATHER_SYSTEM",**w} for w in weather],old_binaries,("kind","sha256","binary_sha256","relative_path","member_path","path","parent_package","name"))
    write_json(BASE/"CROSS_REFERENCES"/"GLOBAL_FUNCTION_INDEX.json",{"schema_version":1,"coverage":"5 exports plus preserved later evidence; pseudocode is a selected subset","count":len(funcs),"items":funcs})
    write_json(BASE/"CROSS_REFERENCES"/"GLOBAL_STRING_INDEX.json",{"schema_version":1,"coverage":"Ghidra-defined strings and preserved later evidence","count":len(strings),"items":strings})
    write_json(BASE/"CROSS_REFERENCES"/"GLOBAL_SYMBOL_INDEX.json",{"schema_version":1,"coverage":"symbols capped by existing export; not complete","count":len(symbols),"items":symbols})
    write_json(BASE/"CROSS_REFERENCES"/"GLOBAL_CALL_EDGE_INDEX.json",{"schema_version":1,"coverage":"call edges present in exports plus preserved later evidence","count":len(edges),"items":edges})
    write_json(BASE/"CROSS_REFERENCES"/"GLOBAL_BINARY_INDEX.json",{"schema_version":1,"coverage":"analyzed binaries + prior client file/member inventory; hashless entries are not reusable cache identities","counts":{"analyzed_binaries":len(binaries),"client_files":client_info.get("file_records",0),"archive_members":client_info.get("archive_member_records",0),"weather_xmls":len(weather)},"client_analysis":client_info,"items":all_binaries})
    write_json(BASE/"GHIDRA"/"PROJECT_REGISTRY.json",{"schema_version":1,"storage":"original projects remain under Produto Compilado/runtime/ghidra_projects (outside Git); backups are under runtime/backups/re_knowledge/ghidra","projects":projects,"generated_at":now()})
    # Component/system manifests document only measured coverage.
    client_m={"schema_version":1,"system":"CLIENT_ENGINE","title":"Engine do cliente","state":"PARTIAL","knowledge_state":"RECOVERED_AND_INDEXED","binary_count":len(binaries),"analysis_count":len(cache_manifest),"ghidra_project_count":len(projects),"updated_at":now()}
    write_json(BASE/"SYSTEMS"/"CLIENT_ENGINE"/"manifest.json",client_m)
    (BASE/"SYSTEMS"/"CLIENT_ENGINE"/"README.md").write_text("# Engine do cliente\n\nEstado `PARTIAL`. A migração recuperou relatórios, 11 registros de cache (9 hashes distintos), 5 projetos Ghidra e inventário RTTI. Os projetos permanecem em seu diretório original, preservados e com backup externo ao Git.\n\nConsulte [componentes](COMPONENTS/), o [índice de funções](../../CROSS_REFERENCES/GLOBAL_FUNCTION_INDEX.json) e [histórico](../../SESSIONS/ANALYSIS_HISTORY.md).\n",encoding="utf-8")
    file_lines=["# Inventário — engine do cliente","","| Binário | SHA-256 | Projeto Ghidra | Estado |","|---|---|---|---|"]
    for b in sorted(binaries.values(),key=lambda x:x["name"].casefold()): file_lines.append(f"| [{b['name']}](COMPONENTS/{safe(b['name'])}/README.md) | `{b.get('sha256','UNKNOWN')}` | `{b.get('ghidra_project_id','não recuperado')}` | `PARTIAL` |")
    (BASE/"SYSTEMS"/"CLIENT_ENGINE"/"FILE_INVENTORY.md").write_text("\n".join(file_lines)+"\n",encoding="utf-8")
    (BASE/"SYSTEMS"/"CLIENT_ENGINE"/"ARCHITECTURE.md").write_text("# Arquitetura observada — engine do cliente\n\nOs exports identificam módulos CryEngine no cliente e fornecem dados por DLL. A evidência migrada não confirma um grafo de dependências completo entre módulos.\n",encoding="utf-8")
    (BASE/"SYSTEMS"/"CLIENT_ENGINE"/"DATA_FLOW.md").write_text("# Fluxo de dados — engine do cliente\n\nArestas de chamadas estão limitadas aos exports listados por binário. Não foi recuperado um fluxo completo entre DLLs.\n",encoding="utf-8")
    (BASE/"CROSS_REFERENCES"/"SYSTEM_DEPENDENCIES.md").write_text("# Dependências entre sistemas\n\nSó há arestas de chamadas intra-binário exportadas para cinco DLLs. Relações entre DLLs e sistemas permanecem `UNKNOWN`; não foram inferidas pelo nome ou diretório.\n",encoding="utf-8")
    counts={}
    if db_path.is_file():
        c=sqlite3.connect(f"file:{db_path.resolve().as_posix()}?mode=ro",uri=True)
        session_count=c.execute("SELECT COUNT(*) FROM re_sessions").fetchone()[0]
        ev_count=c.execute("SELECT COUNT(*) FROM re_evidence_index").fetchone()[0]
        counts=c.execute("SELECT entity_kind||' / '||evidence_kind||' / '||certainty,COUNT(*) FROM re_evidence_index GROUP BY 1 ORDER BY 1").fetchall();c.close()
    hist=["# Histórico de análises migradas","",f"Migração: {now()}","",f"- Cache do gerador preservado: {len(cache_manifest)} registros.",f"- Sessões do gerador preservadas: {len(sessions)}.",f"- Linhas de evidência RTTI preservadas: {ev_count if db_path.is_file() else 0}.",f"- Projetos Ghidra catalogados/backup: {len(projects)}.",f"- Arquivos do cliente: {client_info.get('file_records',0)}; membros em PAK: {client_info.get('archive_member_records',0)}.","","## Evidências RTTI por classe","",*[f"- {r[0]}: {r[1]}" for r in counts],"","O status `COMPLETED` do aplicativo original é estado de execução; a base usa `PARTIAL` onde a cobertura de pseudocódigo/extração é limitada."]
    if previous_history.strip():
        previous_history=previous_history.rstrip()+"\n\n## Sincronização do gerador "+now()+"\n\n"+"\n".join(hist[3:])
        history_path.write_text(previous_history+"\n",encoding="utf-8")
    else: history_path.write_text("\n".join(hist)+"\n",encoding="utf-8")
    (BASE/"BINARY_DATABASE"/"BINARY_INVENTORY.md").write_text(f"# Inventário binário migrado\n\n- {len(binaries)} SHA-256 distintos de DLLs analisadas.\n- {client_info.get('file_records',0)} arquivos físicos no snapshot de análise do cliente.\n- {client_info.get('archive_member_records',0)} referências a membros de PAK.\n\nEntradas sem SHA-256 próprio são inventário histórico e não podem autorizar reutilização de análise. Consulte [hashes](FILE_HASHES.json) e [índice binário](../CROSS_REFERENCES/GLOBAL_BINARY_INDEX.json).\n",encoding="utf-8")
    write_json(BASE/"BINARY_DATABASE"/"FILE_HASHES.json",{"schema_version":1,"generated_at":now(),"items":[{"path":b.get("workspace_path") or b.get("original_path"),"name":b["name"],"sha256":b.get("sha256"),"size_bytes":b.get("size_bytes"),"workspace_hash_match":b.get("workspace_hash_match")} for b in binaries.values()]+[{"path":w["path"],"name":Path(w["path"]).name,"sha256":w["sha256"],"size_bytes":w["size_bytes"]} for w in weather]})
    analysis_map={x.get("fingerprint"):x for x in cache_manifest if x.get("fingerprint")}
    for item in previous_catalog.get("analyses",[]):
        if item.get("fingerprint") and item.get("fingerprint") not in analysis_map and not str(item.get("id","")).startswith("generator:"):
            analysis_map[item["fingerprint"]]=item
    binary_map={x.get("sha256"):x for x in binaries.values()}
    for item in previous_catalog.get("binaries",[]):
        if item.get("sha256") and item["sha256"] not in binary_map: binary_map[item["sha256"]]=item
    project_map={x.get("project_id"):x for x in projects}
    for item in previous_catalog.get("ghidra_projects",[]):
        if item.get("project_id") not in project_map: project_map[item.get("project_id")]=item
        elif item.get("backup") and project_map[item["project_id"]].get("project_tree_sha256")==item.get("project_tree_sha256") and not project_map[item["project_id"]].get("backup"):
            project_map[item["project_id"]]["backup"]=item["backup"]
    old_systems={x.get("id"):x for x in previous_catalog.get("systems",[]) if x.get("id")}
    system_rows=[]
    for key,title in SYSTEMS.items():
        baseline="PARTIAL" if key in ("CLIENT_ENGINE","PACK_FILES") else "PENDING"
        prior=old_systems.get(key,{})
        system_rows.append({"id":key,"title":title,"path":f"SYSTEMS/{key}/","state":prior.get("state") if prior.get("state") not in (None,"PENDING") else baseline})
    catalog={"schema_version":1,"systems":system_rows,"binaries":sorted(binary_map.values(),key=lambda b:(b.get("name","").casefold(),b.get("sha256",""))),"analyses":list(analysis_map.values()),"ghidra_projects":list(project_map.values()),"client_resource_inventory":client_info,"migration_sources":[{"path":rel(db_path),"sha256":sha(db_path)} if db_path.is_file() else {"path":str(db_path),"state":"MISSING"},{"path":rel(client_src),"sha256":sha(client_src)} if client_src.is_file() else {"path":str(client_src),"state":"MISSING"}]}
    save_catalog(catalog)
    search=rebuild(True)
    return {"binaries":len(binaries),"cache_analyses":len(cache_manifest),"ghidra_projects":len(projects),"functions":len(funcs),"decompiled_functions":sum(1 for f in funcs if f.get("decompiled")),"strings":len(strings),"symbols":len(symbols),"call_edges":len(edges),"rtti_evidence":ev_count if db_path.is_file() else 0,"sessions":len(sessions),"client_files":client_info.get("file_records",0),"archive_members":client_info.get("archive_member_records",0),"weather_xmls":len(weather),"search":search}


def evidence_records(node: Any) -> Iterable[dict[str, Any]]:
    seen=set()
    def walk(x: Any):
        if isinstance(x,dict):
            if id(x) in seen: return
            seen.add(id(x))
            if x.get("evidence_id") and x.get("operation") and any(k in x for k in ("normalized_result","raw_result","subject")): yield x
            for v in x.values(): yield from walk(v)
        elif isinstance(x,list):
            for v in x: yield from walk(v)
    yield from walk(node)


def cmd_ingest(a: argparse.Namespace) -> int:
    bundle=Path(a.bundle).resolve(); artifact=Path(a.artifact).resolve()
    if not bundle.is_file() or not artifact.is_file(): raise FileNotFoundError("bundle REA e binário precisam existir")
    data=read_json(bundle); records=list(evidence_records(data)); bh=sha(bundle); ah=sha(artifact)
    dest=BASE/"REA"/"EVIDENCE_BUNDLES"/f"{ah[:16]}_{bh[:12]}_{safe(bundle.name)}"
    copy_file(bundle,dest)
    c=connect(); catalog=load_catalog(); catalog.setdefault("analyses",[]); added=[]
    for ev in records:
        profile=ev.get("analysis_profile") if isinstance(ev.get("analysis_profile"),dict) else {}
        params=ev.get("parameters") if isinstance(ev.get("parameters"),dict) else {}
        norm_result=ev.get("normalized_result") if isinstance(ev.get("normalized_result"),dict) else {}
        subject=ev.get("subject") if isinstance(ev.get("subject"),dict) else {}
        operation=str(ev.get("operation") or "unknown")
        target=str(subject.get("address") or params.get("address") or params.get("procedure") or "binary")
        profile_id=str(profile.get("digest") or ev.get("analysis_profile_digest") or "unknown")
        key=digest({"binary_sha256":ah,"program_id":a.program_id or "unknown","ghidra_version":a.ghidra_version or "unknown","provider":a.provider,"tool_version":a.tool_version,"profile":profile_id,"operation":operation,"target":target,"parameters":params})
        limits=ev.get("limitations") if isinstance(ev.get("limitations"),list) else []
        complete=(norm_result.get("coverage") or {}).get("status") in ("complete","complete-within-inputs") and not limits
        state="COMPLETE" if complete else "PARTIAL"
        ev_path=BASE/"REA"/"EVIDENCE"/("rea_"+safe(str(ev["evidence_id"]))+".json")
        write_json(ev_path,ev)
        refs=json.dumps([rel(dest),rel(ev_path)])
        c.execute("""INSERT INTO analysis_cache VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?) ON CONFLICT(fingerprint) DO UPDATE SET evidence_json=excluded.evidence_json,updated_at=excluded.updated_at""",(key,norm(artifact),ah,a.system,a.program_id or "unknown",target,operation,a.provider,a.tool_version,profile_id,state,json.dumps([operation]),refs,"Bundle importado; COMPLETE somente com coverage explícita complete e sem limitações.",now(),now()))
        item={"id":"rea:"+str(ev["evidence_id"]),"fingerprint":key,"system":a.system,"binary_sha256":ah,"binary_path":str(artifact),"program_id":a.program_id or "unknown","target":target,"operation":operation,"provider":a.provider,"tool_version":a.tool_version,"profile_digest":profile_id,"parameters":params,"state":state,"evidence":[rel(dest),rel(ev_path)],"limitations":limits,"updated_at":now()}
        catalog["analyses"]=[x for x in catalog["analyses"] if x.get("fingerprint")!=key]+[item]; added.append(item)
    c.commit();c.close()
    catalog.setdefault("binaries",[])
    if not any(x.get("sha256")==ah for x in catalog["binaries"]): catalog["binaries"].append({"id":ah,"system":a.system,"name":artifact.name,"sha256":ah,"size_bytes":artifact.stat().st_size,"workspace_path":rel(artifact),"hash_status":"VERIFIED","state":"PARTIAL"})
    save_catalog(catalog)
    registry=read_json(BASE/"REA"/"ANALYSIS_REGISTRY.json",{"schema_version":1,"cache_records":[]})
    registry.setdefault("rea_evidence",[])
    registry["rea_evidence"]=[x for x in registry["rea_evidence"] if x.get("fingerprint") not in {v["fingerprint"] for v in added}]+[{k:v for k,v in item.items() if k!="limitations"} for item in added]
    write_json(BASE/"REA"/"ANALYSIS_REGISTRY.json",registry)
    system_dir=BASE/"SYSTEMS"/a.system
    system_dir.mkdir(parents=True,exist_ok=True)
    for sub in ("PROCEDURES","STRINGS","XREFS","FINDINGS","RAW_EVIDENCE"):(system_dir/sub).mkdir(parents=True,exist_ok=True)
    evidence_refs=[]
    function_refs=[]; string_refs=[]; xref_refs=[]
    for item,ev in zip(added,records):
        op=item["operation"].lower(); norm_result=ev.get("normalized_result") if isinstance(ev.get("normalized_result"),dict) else {}
        subject=ev.get("subject") if isinstance(ev.get("subject"),dict) else {}
        locations=ev.get("locations") if isinstance(ev.get("locations"),list) else []
        address=str(subject.get("address") or subject.get("procedure_address") or subject.get("function_address") or (locations[0].get("address") if locations and isinstance(locations[0],dict) else ""))
        name=str(subject.get("name") or subject.get("procedure_name") or subject.get("function_name") or item["target"])
        evidence_path=next((p for p in item["evidence"] if p.endswith(".json") and "/EVIDENCE/rea_" in p),item["evidence"][-1])
        evidence_refs.append({"evidence_id":item["id"].removeprefix("rea:"),"fingerprint":item["fingerprint"],"system":a.system,"binary_sha256":ah,"operation":item["operation"],"target":item["target"],"address":address,"name":name,"state":item["state"],"evidence_path":evidence_path})
        folder_name="PROCEDURES" if any(x in op for x in ("procedure","function","decomp")) else ("STRINGS" if "string" in op else ("XREFS" if any(x in op for x in ("xref","reference")) else "FINDINGS"))
        doc=system_dir/folder_name/(safe(item["id"])+".md")
        doc.write_text(f"# Evidência REA: {item['operation']}\n\n- Binário SHA-256: `{ah}`\n- Alvo/endereço: `{name}` / `{address or item['target']}`\n- Estado: `{item['state']}`\n- Evidência original: `{evidence_path}`\n- Bundle: `{rel(dest)}`\n\nLimitações registradas: {('; '.join(item['limitations']) if item['limitations'] else 'nenhuma declarada pelo registro')}\n",encoding="utf-8")
        if folder_name=="PROCEDURES": function_refs.append({"system":a.system,"binary_name":artifact.name,"binary_sha256":ah,"name":name,"address":address,"operation":item["operation"],"state":item["state"],"evidence_path":evidence_path})
        if folder_name=="STRINGS": string_refs.append({"system":a.system,"binary_name":artifact.name,"binary_sha256":ah,"name":name,"value":item.get("parameters",{}).get("query"),"operation":item["operation"],"evidence_path":evidence_path})
        if folder_name=="XREFS": xref_refs.append({"system":a.system,"binary_name":artifact.name,"binary_sha256":ah,"name":name,"address":address,"operation":item["operation"],"evidence_path":evidence_path})
    global_evidence=read_json(BASE/"CROSS_REFERENCES"/"GLOBAL_EVIDENCE_INDEX.json",{"schema_version":1,"items":[]})
    global_evidence.setdefault("items",[])
    known={x.get("fingerprint") for x in global_evidence["items"]}
    global_evidence["items"].extend(x for x in evidence_refs if x["fingerprint"] not in known)
    global_evidence["count"]=len(global_evidence["items"]);write_json(BASE/"CROSS_REFERENCES"/"GLOBAL_EVIDENCE_INDEX.json",global_evidence)
    for filename,refs in (("GLOBAL_FUNCTION_INDEX.json",function_refs),("GLOBAL_STRING_INDEX.json",string_refs),("GLOBAL_XREF_INDEX.json",xref_refs)):
        path=BASE/"CROSS_REFERENCES"/filename; index=read_json(path,{"schema_version":1,"items":[]}); index.setdefault("items",[])
        known_ids={x.get("evidence_path") for x in index["items"]}; index["items"].extend(x for x in refs if x.get("evidence_path") not in known_ids)
        index["count"]=len(index["items"]);index["generated_at"]=now();write_json(path,index)
    binary_index=read_json(BASE/"CROSS_REFERENCES"/"GLOBAL_BINARY_INDEX.json",{"schema_version":1,"items":[]})
    binary_index.setdefault("items",[])
    if not any(x.get("sha256")==ah or x.get("binary_sha256")==ah for x in binary_index["items"]): binary_index["items"].append({"kind":"analyzed-binary","system":a.system,"name":artifact.name,"sha256":ah,"size_bytes":artifact.stat().st_size,"path":rel(artifact),"hash_status":"VERIFIED"})
    binary_index["generated_at"]=now();write_json(BASE/"CROSS_REFERENCES"/"GLOBAL_BINARY_INDEX.json",binary_index)
    manifest=read_json(system_dir/"manifest.json",{"schema_version":1,"system":a.system,"state":"PENDING","analysis_count":0})
    manifest["analysis_count"]=int(manifest.get("analysis_count",0))+len(added)
    system_analyses=[x for x in catalog.get("analyses",[]) if x.get("system")==a.system]
    manifest["state"]="COMPLETE" if system_analyses and all(x.get("state")=="COMPLETE" for x in system_analyses) else "PARTIAL"
    manifest["knowledge_state"]="RECOVERED_AND_INDEXED";manifest["updated_at"]=now();write_json(system_dir/"manifest.json",manifest)
    catalog.setdefault("systems",[])
    system_row=next((x for x in catalog["systems"] if x.get("id")==a.system),None)
    if system_row: system_row["state"]=manifest["state"]
    else: catalog["systems"].append({"id":a.system,"title":a.system,"path":f"SYSTEMS/{a.system}/","state":manifest["state"]})
    save_catalog(catalog)
    with (BASE/"SESSIONS"/"ANALYSIS_HISTORY.md").open("a",encoding="utf-8") as out: out.write(f"\n## Importação REA {now()}\n\n- Binário SHA-256: `{ah}`\n- Bundle: `{rel(dest)}`\n- Evidências reconhecidas: {len(added)}\n")
    stats=rebuild(True)
    print(json.dumps({"bundle":rel(dest),"binary_sha256":ah,"records_recognized":len(added),"search":stats},ensure_ascii=False,indent=2))
    return 0


def cmd_status(_: argparse.Namespace) -> int:
    catalog=load_catalog(); stats=rebuild(); c=connect()
    cache={r["state"]:r["count"] for r in c.execute("SELECT state,COUNT(*) count FROM analysis_cache GROUP BY state")}
    c.close()
    print(json.dumps({"base":str(BASE),"catalog":catalog.get("counts",{}),"cache_states":cache,"search":stats,"source_databases":catalog.get("migration_sources",[])},ensure_ascii=False,indent=2))
    return 0


def backup_command(a: argparse.Namespace) -> int:
    folder=Path(a.project_dir).resolve()
    if not folder.is_dir(): raise FileNotFoundError(folder)
    th,_=tree_hash(folder); print(json.dumps(backup(folder,a.project_id or folder.name,th),ensure_ascii=False,indent=2)); return 0


def register_ghidra_project(a: argparse.Namespace) -> int:
    artifact=Path(a.artifact).resolve(); project_dir=Path(a.project_dir).resolve()
    if not artifact.is_file(): raise FileNotFoundError(artifact)
    if not project_dir.is_dir(): raise NotADirectoryError(project_dir)
    if a.project_file:
        project_file=Path(a.project_file).resolve()
    else:
        candidates=sorted(project_dir.glob("*.gpr"))
        if len(candidates)!=1: raise ValueError("Indique --project-file quando o diretório não contém exatamente um arquivo .gpr.")
        project_file=candidates[0]
    if not project_file.is_file(): raise FileNotFoundError(project_file)
    try: project_file.relative_to(project_dir)
    except ValueError: raise ValueError("O arquivo .gpr precisa estar dentro da árvore que será preservada no backup.")
    installed_version=installed_ghidra_version()
    if installed_version=="UNKNOWN" or a.ghidra_version!=installed_version: raise ValueError(f"Projeto informado como Ghidra {a.ghidra_version}; runtime instalado detectado: {installed_version}.")
    binary_hash=sha(artifact); project_id=a.project_id or digest({"binary_sha256":binary_hash,"project_file":str(project_file)})[:16]
    tree_digest,manifest=tree_hash(project_dir); archive=backup(project_dir,project_id,tree_digest)
    project={"project_id":project_id,"system":a.system,"binary_sha256":binary_hash,"program_name":a.program_name or artifact.name,"ghidra_version":a.ghidra_version,"project_directory":rel(project_dir),"project_file":rel(project_file),"project_tree_sha256":tree_digest,"project_bytes":sum(x["size"] for x in manifest),"project_files":len(manifest),"file_manifest":manifest,"backup":archive,"state":"PARTIAL","registered_at":now(),"limitations":["Cobertura depende dos exports e perfis registrados; cadastro não afirma que o programa foi analisado."]}
    write_json(BASE/"GHIDRA"/"PROJECTS"/(safe(project_id)+".manifest.json"),project)
    registry=read_json(BASE/"GHIDRA"/"PROJECT_REGISTRY.json",{"schema_version":1,"projects":[]});registry.setdefault("projects",[])
    registry["projects"]=[x for x in registry["projects"] if x.get("project_id")!=project_id]+[project];registry["generated_at"]=now();write_json(BASE/"GHIDRA"/"PROJECT_REGISTRY.json",registry)
    catalog=load_catalog();catalog.setdefault("ghidra_projects",[]);catalog["ghidra_projects"]=[x for x in catalog["ghidra_projects"] if x.get("project_id")!=project_id]+[project]
    catalog.setdefault("binaries",[])
    if not any(x.get("sha256")==binary_hash for x in catalog["binaries"]): catalog["binaries"].append({"id":binary_hash,"system":a.system,"name":artifact.name,"sha256":binary_hash,"size_bytes":artifact.stat().st_size,"workspace_path":rel(artifact),"hash_status":"VERIFIED","state":"PARTIAL"})
    catalog.setdefault("systems",[])
    if not any(x.get("id")==a.system for x in catalog["systems"]): catalog["systems"].append({"id":a.system,"title":a.system,"path":f"SYSTEMS/{a.system}/","state":"PARTIAL"})
    save_catalog(catalog)
    items=read_json(BASE/"CROSS_REFERENCES"/"GLOBAL_BINARY_INDEX.json",{"schema_version":1,"items":[]});items.setdefault("items",[])
    if not any(x.get("binary_sha256")==binary_hash or x.get("sha256")==binary_hash for x in items["items"]): items["items"].append({"kind":"analyzed-binary","system":a.system,"name":artifact.name,"sha256":binary_hash,"binary_sha256":binary_hash,"size_bytes":artifact.stat().st_size,"path":rel(artifact),"program_id":project_id,"hash_status":"VERIFIED"})
    items["generated_at"]=now();write_json(BASE/"CROSS_REFERENCES"/"GLOBAL_BINARY_INDEX.json",items)
    with (BASE/"SESSIONS"/"ANALYSIS_HISTORY.md").open("a",encoding="utf-8") as out: out.write(f"\n## Cadastro de projeto Ghidra {now()}\n\n- Sistema: `{a.system}`\n- Binário SHA-256: `{binary_hash}`\n- Projeto: `{project_id}`\n- Árvore SHA-256: `{tree_digest}`\n- Backup: `{archive['path']}`\n- Cadastro não implica análise concluída.\n")
    stats=rebuild(True)
    print(json.dumps({"state":"PARTIAL","decision":"project-registered-and-backed-up","system":a.system,"project_id":project_id,"binary_sha256":binary_hash,"project_tree_sha256":tree_digest,"backup":archive,"search":stats},ensure_ascii=False,indent=2))
    return 0


def cmd_ghidra_function(a: argparse.Namespace) -> int:
    artifact=Path(a.artifact).resolve()
    if not artifact.is_file(): raise FileNotFoundError(artifact)
    binary_hash=sha(artifact)
    address=a.address.lower().removeprefix("0x")
    if not re.fullmatch(r"[0-9a-f]{6,16}",address): raise ValueError("Endereço deve ser hexadecimal simples, opcionalmente com prefixo 0x.")
    required=set(filter(None,(a.require or "pseudocode").split(",")))
    if "xrefs" in required:
        required.remove("xrefs");required.update(("incoming_references","outgoing_references"))
    catalog=load_catalog()
    binary=next((b for b in catalog.get("binaries",[]) if b.get("sha256")==binary_hash),None)
    project=next((p for p in catalog.get("ghidra_projects",[]) if p.get("binary_sha256")==binary_hash and (not a.project_id or p.get("project_id")==a.project_id)),None)
    registered_system=(project or {}).get("system") or (binary or {}).get("system") or "CLIENT_ENGINE"
    if a.system and a.system!=registered_system: raise ValueError(f"O catálogo vincula este binário/projeto a {registered_system}; o sistema informado foi {a.system}.")
    system_id=str(registered_system)
    if not binary or not project:
        print(json.dumps({"state":"PENDING","decision":"no-reuse","reason":"não há projeto Ghidra persistente associado a este SHA-256"},ensure_ascii=False,indent=2)); return 2
    project_id=str(project["project_id"])
    # Reuse an exact pseudocode already recovered from the prior export before launching Ghidra.
    old_args=argparse.Namespace(provider="Ghidra",tool_version="12.1.4-export-schema2",program_id=project_id,ghidra_version="12.1.4",operation="procedure_pseudo_code",target=address,address="",config=json.dumps({"source":"persisted-ghidra-export","schema_version":2}),parameters=json.dumps({"selector":"entry-address","representation":"c_pseudocode"}))
    old_key,_=fingerprint_args(old_args,binary_hash)
    conn=connect(); old=conn.execute("SELECT * FROM analysis_cache WHERE fingerprint=?",(old_key,)).fetchone()
    prior=None;old_covered=set();old_evidence=[]
    if old:
        old_covered=set(json.loads(old["covered_json"]));old_evidence=json.loads(old["evidence_json"])
        try:
            export_path=ROOT/next(x for x in old_evidence if x.endswith(".json"))
            export=read_json(export_path,{})
            prior=next((x for x in export.get("decompiled_functions",[]) if str(x.get("address","" )).lower().removeprefix("0x")==address),None)
        except Exception:
            prior=None
        if old["state"] in ("COMPLETE","PARTIAL") and required.issubset(old_covered) and prior and prior.get("c_pseudocode"):
            conn.close()
            print(json.dumps({"state":"COMPLETE","decision":"reuse","binary_sha256":binary_hash,"address":address,"name":prior.get("name"),"pseudocode":prior.get("c_pseudocode"),"evidence":old_evidence,"reason":"export existente cobre os campos solicitados; Ghidra não foi iniciado"},ensure_ascii=False,indent=2)); return 0
    project_dir=ROOT/project["project_directory"]
    gpr=ROOT/project["project_file"]
    if not project_dir.is_dir() or not gpr.is_file():
        conn.close(); print(json.dumps({"state":"STALE","decision":"no-reuse","reason":"projeto Ghidra catalogado está ausente"},ensure_ascii=False,indent=2)); return 2
    before_hash,before_files=tree_hash(project_dir)
    project_name=Path(project["project_file"]).stem
    current_tree_hash=before_hash
    ghidra_version=installed_ghidra_version()
    if ghidra_version=="UNKNOWN" or str(project.get("ghidra_version") or ghidra_version)!=ghidra_version:
        conn.close();print(json.dumps({"state":"PENDING","decision":"no-reuse","reason":"versão Ghidra do projeto não corresponde ao runtime instalado"},ensure_ascii=False,indent=2));return 2
    tool_version=ghidra_version+"-persistent-project-single-function-v1"
    # The mutable project-tree digest is recorded as provenance and backup state, not as
    # part of the function cache key: Ghidra can advance internal database snapshots when
    # opening a project, even though the input binary and function analysis profile are unchanged.
    config={"source":"existing-ghidra-project","project_id":project_id,"noanalysis":True,"script":"ExportFunctionEvidence.java","schema_version":1}
    parameters={"requested_address":address}
    new_args=argparse.Namespace(provider="Ghidra",tool_version=tool_version,program_id=project_id,ghidra_version=ghidra_version,operation="analyze_function",target=address,address="",config=json.dumps(config),parameters=json.dumps(parameters))
    key,profile=fingerprint_args(new_args,binary_hash)
    cached=conn.execute("SELECT * FROM analysis_cache WHERE fingerprint=?",(key,)).fetchone()
    cached_covered=set(json.loads(cached["covered_json"])) if cached else set()
    cached_evidence=json.loads(cached["evidence_json"]) if cached else []
    saved=None
    if cached:
        cached_file=next((ROOT/x for x in cached_evidence if isinstance(x,str) and "/REA/EVIDENCE/ghidra_" in x.replace("\\","/") and x.endswith(".json")),None)
        if cached_file is None:
            cached_file=next((ROOT/x for x in cached_evidence if isinstance(x,str) and x.endswith(".json")),None)
        saved=read_json(cached_file,{}) if cached_file and cached_file.is_file() else None
    available=old_covered|cached_covered
    if cached and cached["state"] in ("COMPLETE","PARTIAL") and required.issubset(available) and saved:
        conn.close(); print(json.dumps({"state":cached["state"],"decision":"reuse","binary_sha256":binary_hash,"address":address,"evidence":cached_evidence,"result":saved,"reason":"fingerprint idêntico do projeto persistente"},ensure_ascii=False,indent=2)); return 0
    fields_to_collect=required-available
    if not prior and not saved:
        fields_to_collect={"pseudocode","assembly","incoming_references","outgoing_references"}
    if not fields_to_collect:
        fields_to_collect={"pseudocode","assembly","incoming_references","outgoing_references"}
    # Keep prior pseudo and any earlier partial export while requesting only uncovered fields.
    base_result=saved or {}
    if prior:
        for field_name,value in {"name":prior.get("name"),"entry_address":prior.get("address"),"signature":prior.get("signature"),"pseudocode":prior.get("c_pseudocode")}.items():
            if field_name not in base_result or (not base_result.get(field_name) and value): base_result[field_name]=value
    request_id=digest(sorted(fields_to_collect))[:8]
    conn.close()
    runtime_dir=runtime(); ghidra_root=runtime_dir.parent/"ghidra"
    headless=ghidra_root/"dist"/"support"/"analyzeHeadless.bat"
    script_dir=BASE/"GHIDRA"/"scripts"
    java_home=Path(os.environ.get("JAVA_HOME") or r"C:\Program Files\Java\jdk-21")
    if not headless.is_file(): raise FileNotFoundError(f"analyzeHeadless não encontrado: {headless}")
    if not (java_home/"bin"/"java.exe").is_file(): raise FileNotFoundError(f"JDK 21 não encontrado: {java_home}")
    if sha(artifact)!=binary_hash: raise RuntimeError("SHA-256 do binário mudou após o fingerprint.")
    # A known-good archive is retained before an invocation that opens the persistent project.
    backup(project_dir,project_id,before_hash)
    evidence_file=BASE/"REA"/"EVIDENCE"/f"ghidra_{binary_hash[:16]}_{address}_{key[:12]}_{request_id}.json"
    log_file=BASE/"REA"/"EXECUTION_HISTORY"/f"ghidra_{binary_hash[:12]}_{address}_{key[:8]}_{request_id}.log"
    fields_arg=",".join(sorted(fields_to_collect))
    command=[str(headless),str(project_dir),project_name,"-process",str(project.get("program_name") or artifact.name),"-noanalysis","-scriptPath",str(script_dir),"-postScript","ExportFunctionEvidence.java",address,binary_hash,str(evidence_file),fields_arg]
    env=os.environ.copy(); env["JAVA_HOME"]=str(java_home); env["GHIDRA_HEADLESS_MAXMEM"]=a.max_memory
    try:
        completed=subprocess.run(command,capture_output=True,text=True,encoding="utf-8",errors="replace",timeout=a.timeout,env=env,shell=True)
        log_text="COMMAND: "+subprocess.list2cmdline(command)+"\nRETURN CODE: "+str(completed.returncode)+"\n\nSTDOUT:\n"+completed.stdout+"\nSTDERR:\n"+completed.stderr
    except Exception as exc:
        completed=None; log_text="COMMAND: "+subprocess.list2cmdline(command)+"\nERROR: "+repr(exc)
    log_file.parent.mkdir(parents=True,exist_ok=True); log_file.write_text(log_text,encoding="utf-8")
    after_hash,after_files=tree_hash(project_dir)
    if after_hash!=before_hash:
        archive=backup(project_dir,project_id,after_hash)
        project.update({"project_tree_sha256":after_hash,"project_bytes":sum(x["size"] for x in after_files),"project_files":len(after_files),"file_manifest":after_files,"backup":archive,"state":"PARTIAL"})
        write_json(BASE/"GHIDRA"/"PROJECTS"/(project_id+".manifest.json"),project)
        registry=read_json(BASE/"GHIDRA"/"PROJECT_REGISTRY.json",{"schema_version":1,"projects":[]})
        registry["projects"]=[project if x.get("project_id")==project_id else x for x in registry.get("projects",[])]
        write_json(BASE/"GHIDRA"/"PROJECT_REGISTRY.json",registry)
        catalog["ghidra_projects"]=[project if x.get("project_id")==project_id else x for x in catalog.get("ghidra_projects",[])]
    if completed is None or completed.returncode!=0 or not evidence_file.is_file():
        seed_known_cache(artifact,binary_hash,system_id,project_id,"analyze_function",address,"Ghidra",tool_version,ghidra_version,config,parameters,"FAILED",[],[rel(log_file)],"A execução headless falhou; stdout/stderr foram preservados.")
        print(json.dumps({"state":"FAILED","binary_sha256":binary_hash,"address":address,"log":rel(log_file),"return_code":completed.returncode if completed else None},ensure_ascii=False,indent=2)); return 1
    result=read_json(evidence_file,{})
    for field_name,value in base_result.items():
        if field_name not in result or (not result.get(field_name) and value): result[field_name]=value
    complete=bool(result.get("function_found"))
    if "pseudocode" in fields_to_collect: complete=complete and bool(result.get("pseudocode"))
    if "assembly" in fields_to_collect: complete=complete and not result.get("instructions_truncated")
    if "incoming_references" in fields_to_collect: complete=complete and not result.get("incoming_references_truncated")
    if "outgoing_references" in fields_to_collect: complete=complete and not result.get("outgoing_references_truncated")
    state="COMPLETE" if complete else "PARTIAL"
    evidence_id="ghidra:"+binary_hash[:16]+":"+address+":"+key[:12]+":"+request_id
    result.update({"evidence_id":evidence_id,"system":system_id,"provider":"Ghidra","tool_version":tool_version,"ghidra_version":ghidra_version,"program_id":project_id,"operation":"analyze_function","analysis_profile":{"digest":profile["profile_digest"],"parameters":config},"input_project_tree_sha256":before_hash,"result_project_tree_sha256":after_hash,"collected_fields":sorted(fields_to_collect),"reused_fields":sorted(available),"reused_evidence":sorted(set(old_evidence+cached_evidence)),"state":state,"limitations":([] if complete else ["Um ou mais campos solicitados continuam ausentes ou foram limitados."]),"execution_log":rel(log_file),"collected_at":now()})
    write_json(evidence_file,result)
    collected=available|fields_to_collect
    refs=sorted(set(old_evidence+cached_evidence+[rel(evidence_file),rel(log_file)]))
    seed_known_cache(artifact,binary_hash,system_id,project_id,"analyze_function",address,"Ghidra",tool_version,ghidra_version,config,parameters,state,sorted(collected),refs,"Evidência exportada de um projeto Ghidra persistente com -noanalysis; somente os campos faltantes para a função/endereço solicitados foram coletados.")
    system_dir=BASE/"SYSTEMS"/safe(system_id);component=system_dir/"COMPONENTS"/safe(artifact.name)
    function_name=str(result.get("name") or "UNKNOWN")
    fnfile=component/"FUNCTIONS"/(safe(function_name)+"_"+safe(address)+".md")
    xrefs=list(result.get("incoming_references",[]))+list(result.get("outgoing_references",[]))
    write_json(component/"XREFS"/(safe(address)+".json"),{"binary_sha256":binary_hash,"address":address,"covered":sorted(collected),"evidence_path":rel(evidence_file),"items":xrefs,"incoming_truncated":result.get("incoming_references_truncated"),"outgoing_truncated":result.get("outgoing_references_truncated")})
    body=[f"# {function_name}","",f"- Endereço: `{result.get('entry_address') or address}`",f"- Assinatura: `{result.get('signature') or 'UNKNOWN'}`",f"- Binário SHA-256: `{binary_hash}`",f"- Projeto Ghidra: `{project_id}`",f"- Estado: `{state}`",f"- Evidência: `{rel(evidence_file)}`","", "## Cobertura", "", "- Campos coletados agora: "+(", ".join(sorted(fields_to_collect)) or "nenhum"), "- Campos reutilizados: "+(", ".join(sorted(available)) or "nenhum"), "", "## Assembly", ""]
    if "assembly" in collected: body += ["```asm"]+[str(i.get("address"))+"  "+str(i.get("text")) for i in result.get("instructions",[])]+["```"]
    else: body.append("Assembly não foi coletado nesta evidência.")
    body += ["","## Pseudocódigo",""]
    if "pseudocode" in collected: body += ["```c",str(result.get("pseudocode") or ""),"```"]
    else: body.append("Pseudocódigo não foi coletado nesta evidência.")
    body += ["","## Referências cruzadas",""]
    if not collected.intersection(("incoming_references","outgoing_references")): body.append("XREFs não foram coletados nesta evidência.")
    else: body += [f"- `{r.get('from')}` → `{r.get('to')}` ({r.get('type')})" for r in xrefs] or ["Nenhuma referência presente nos campos coletados."]
    fnfile.parent.mkdir(parents=True,exist_ok=True); fnfile.write_text("\n".join(body)+"\n",encoding="utf-8")
    function_index_path=BASE/"CROSS_REFERENCES"/"GLOBAL_FUNCTION_INDEX.json"; function_index=read_json(function_index_path,{"schema_version":1,"items":[]}); function_index.setdefault("items",[])
    existing=next((x for x in function_index["items"] if x.get("binary_sha256")==binary_hash and str(x.get("address","")).lower().removeprefix("0x")==address),None)
    if existing:
        old_evidence=list(existing.get("prior_evidence_paths",[])); old_evidence.extend([existing.get("evidence_path")] if existing.get("evidence_path") else [])
        existing.update({"system":system_id,"name":function_name,"signature":result.get("signature"),"pseudocode":result.get("pseudocode"),"decompiled":bool(result.get("pseudocode")),"evidence_path":rel(evidence_file),"state":state,"prior_evidence_paths":sorted(set(old_evidence))})
    else:
        function_index["items"].append({"system":system_id,"binary_name":artifact.name,"binary_sha256":binary_hash,"program_id":project_id,"name":function_name,"address":result.get("entry_address") or address,"signature":result.get("signature"),"decompiled":bool(result.get("pseudocode")),"pseudocode":result.get("pseudocode"),"evidence_path":rel(evidence_file),"state":state})
    function_index["count"]=len(function_index["items"]);function_index["generated_at"]=now();write_json(function_index_path,function_index)
    xref_path=BASE/"CROSS_REFERENCES"/"GLOBAL_XREF_INDEX.json"; xref_index=read_json(xref_path,{"schema_version":1,"items":[]});xref_index.setdefault("items",[])
    xref_keys={(x.get("binary_sha256"),str(x.get("from","" )).lower().removeprefix("0x"),str(x.get("to","" )).lower().removeprefix("0x"),x.get("type")) for x in xref_index["items"]}
    for r in xrefs:
        item={"system":system_id,"binary_name":artifact.name,"binary_sha256":binary_hash,"function_name":function_name,"address":address,**r,"evidence_path":rel(evidence_file)}
        identity=(binary_hash,str(r.get("from","" )).lower().removeprefix("0x"),str(r.get("to","" )).lower().removeprefix("0x"),r.get("type"))
        if identity not in xref_keys: xref_index["items"].append(item);xref_keys.add(identity)
    xref_index["count"]=len(xref_index["items"]);write_json(xref_path,xref_index)
    global_ev=BASE/"CROSS_REFERENCES"/"GLOBAL_EVIDENCE_INDEX.json"; evindex=read_json(global_ev,{"schema_version":1,"items":[]});evindex.setdefault("items",[])
    if not any(x.get("evidence_id")==evidence_id for x in evindex["items"]): evindex["items"].append({"evidence_id":evidence_id,"fingerprint":key,"system":system_id,"binary_sha256":binary_hash,"operation":"analyze_function","address":address,"name":function_name,"state":state,"evidence_path":rel(evidence_file)})
    evindex["count"]=len(evindex["items"]);write_json(global_ev,evindex)
    catalog.setdefault("analyses",[]);catalog["analyses"]=[x for x in catalog["analyses"] if x.get("fingerprint")!=key]
    catalog["analyses"].append({"id":evidence_id,"fingerprint":key,"system":system_id,"component":artifact.name,"binary_sha256":binary_hash,"binary_path":str(artifact),"program_id":project_id,"target":address,"operation":"analyze_function","provider":"Ghidra","tool_version":tool_version,"profile_digest":profile["profile_digest"],"state":state,"covered":sorted(collected),"evidence":refs,"updated_at":now()})
    manifest=read_json(system_dir/"manifest.json",{"schema_version":1,"system":system_id,"state":"PENDING","analysis_count":0})
    targets=[]
    for item in manifest.get("targeted_functions",[]):
        if isinstance(item,dict):
            if not (item.get("binary_sha256")==binary_hash and str(item.get("address","")).lower().removeprefix("0x")==address): targets.append(item)
        elif str(item).lower().removeprefix("0x")!=address:
            targets.append({"binary_sha256":"UNKNOWN","address":str(item),"name":"UNKNOWN","covered":[],"state":"PARTIAL"})
    targets.append({"binary_sha256":binary_hash,"address":address,"name":function_name,"covered":sorted(collected),"state":state,"evidence":rel(evidence_file)})
    manifest["targeted_functions"]=targets;manifest["targeted_function_count"]=len(targets)
    manifest["targeted_pseudocode_count"]=sum("pseudocode" in x.get("covered",[]) for x in targets)
    manifest["targeted_reference_record_count"]=sum(len(m.read_json(ROOT/x.get("evidence",""),{}).get("incoming_references",[]))+len(m.read_json(ROOT/x.get("evidence",""),{}).get("outgoing_references",[])) for x in targets if x.get("evidence"))
    manifest["knowledge_state"]="RECOVERED_AND_INDEXED";manifest["updated_at"]=now()
    if manifest.get("state")=="PENDING": manifest["state"]="PARTIAL"
    write_json(system_dir/"manifest.json",manifest)
    catalog.setdefault("systems",[]);system_row=next((x for x in catalog["systems"] if x.get("id")==system_id),None)
    if system_row:
        if system_row.get("state")=="PENDING": system_row["state"]="PARTIAL"
    else: catalog["systems"].append({"id":system_id,"title":system_id,"path":f"SYSTEMS/{system_id}/","state":"PARTIAL"})
    component_manifest=read_json(component/"manifest.json",{"schema_version":1,"system":system_id,"component":artifact.name,"binary_sha256":binary_hash,"state":"PARTIAL"})
    component_targets=component_manifest.get("targeted_functions",[]);component_targets=[x for x in component_targets if str(x.get("address","")).lower().removeprefix("0x")!=address]
    component_targets.append({"address":address,"name":function_name,"covered":sorted(collected),"state":state,"evidence":rel(evidence_file)})
    component_manifest["targeted_functions"]=component_targets;component_manifest["targeted_function_count"]=len(component_targets)
    component_manifest["targeted_pseudocode_count"]=sum("pseudocode" in x.get("covered",[]) for x in component_targets)
    component_manifest["targeted_xref_count"]=sum(len(m.read_json(path,{}).get("items",[])) for path in (component/"XREFS").glob("*.json"))
    component_manifest["updated_at"]=now();write_json(component/"manifest.json",component_manifest)
    save_catalog(catalog)
    with (BASE/"SESSIONS"/"ANALYSIS_HISTORY.md").open("a",encoding="utf-8") as out: out.write(f"\n## Ghidra função {now()}\n\n- Sistema: `{system_id}`\n- Binário SHA-256: `{binary_hash}`\n- Função/endereço: `{function_name}` / `{address}`\n- Projeto persistente: `{project_id}`\n- Estado: `{state}`\n- Campos coletados: `{', '.join(sorted(fields_to_collect))}`\n- Campos reutilizados: `{', '.join(sorted(available))}`\n- Evidência: `{rel(evidence_file)}`\n")
    rebuild(True)
    print(json.dumps({"state":state,"decision":"targeted-analysis-recorded","binary_sha256":binary_hash,"project_id":project_id,"address":address,"name":function_name,"evidence":rel(evidence_file),"project_backup_updated":after_hash!=before_hash},ensure_ascii=False,indent=2))
    return 0


def restore_command(a: argparse.Namespace) -> int:
    archive=Path(a.archive).resolve(); dest=Path(a.destination).resolve()
    if not archive.is_file(): raise FileNotFoundError(archive)
    if dest.exists() and (not dest.is_dir() or any(dest.iterdir())): raise FileExistsError("O destino precisa estar ausente ou vazio; nenhum arquivo foi sobrescrito.")
    with zipfile.ZipFile(archive) as z:
        for member in z.infolist():
            path=PurePosixPath(member.filename)
            if path.is_absolute() or ".." in path.parts: raise ValueError("O ZIP contém caminho inseguro: "+member.filename)
        dest.mkdir(parents=True,exist_ok=True); z.extractall(dest)
    print(json.dumps({"archive":str(archive),"destination":str(dest),"files":len(zipfile.ZipFile(archive).infolist()),"sha256":sha(archive)},ensure_ascii=False,indent=2)); return 0


def add_fingerprint_args(p: argparse.ArgumentParser) -> None:
    p.add_argument("--artifact",required=True); p.add_argument("--system",required=True); p.add_argument("--provider",required=True); p.add_argument("--tool-version",required=True)
    p.add_argument("--program-id",default=""); p.add_argument("--ghidra-version",default=""); p.add_argument("--operation",required=True); p.add_argument("--target",default=""); p.add_argument("--address",default="")
    p.add_argument("--config",default="{}"); p.add_argument("--parameters",default="{}")


def main() -> int:
    if hasattr(sys.stdout,"reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8",errors="replace")
    if hasattr(sys.stderr,"reconfigure"):
        sys.stderr.reconfigure(encoding="utf-8",errors="replace")
    parser=argparse.ArgumentParser(description=__doc__); sub=parser.add_subparsers(dest="cmd",required=True)
    sub.add_parser("init",help="create the KB layout and index")
    sub.add_parser("migrate-generator",help="migrate existing Ghidra/REA cache, reports, and client inventory")
    q=sub.add_parser("query",help="search exact keys and FTS5 text")
    q.add_argument("query",nargs="?",default=""); q.add_argument("--system"); q.add_argument("--binary"); q.add_argument("--function"); q.add_argument("--address"); q.add_argument("--procedure"); q.add_argument("--string"); q.add_argument("--limit",type=int,default=15)
    ck=sub.add_parser("cache-check",help="check for an exact reusable analysis fingerprint"); add_fingerprint_args(ck); ck.add_argument("--require",default="")
    cr=sub.add_parser("cache-record",help="record evidence and selectively invalidate old hashes"); add_fingerprint_args(cr); cr.add_argument("--state",required=True,choices=STATES); cr.add_argument("--covered",default=""); cr.add_argument("--evidence",action="append",default=[]); cr.add_argument("--rationale",default="")
    ir=sub.add_parser("ingest-rea",help="preserve an exported REA evidence bundle under the target binary hash")
    for flag in ("bundle","artifact","system","provider","tool-version"): ir.add_argument("--"+flag,required=True)
    ir.add_argument("--program-id",default=""); ir.add_argument("--ghidra-version",default="")
    gf=sub.add_parser("ghidra-function",help="reuse saved pseudocode or export one function from an existing Ghidra project")
    gf.add_argument("--artifact",required=True); gf.add_argument("--address",required=True); gf.add_argument("--require",default="pseudocode",help="campos separados por vírgula; xrefs solicita referências de entrada e saída")
    gf.add_argument("--system",choices=tuple(SYSTEMS.keys()));gf.add_argument("--project-id")
    gf.add_argument("--timeout",type=int,default=180); gf.add_argument("--max-memory",default="4G")
    rg=sub.add_parser("ghidra-register-project",help="catalog and back up an existing Ghidra project without analyzing it")
    rg.add_argument("--artifact",required=True);rg.add_argument("--system",required=True,choices=tuple(SYSTEMS.keys()));rg.add_argument("--project-dir",required=True);rg.add_argument("--project-file");rg.add_argument("--project-id");rg.add_argument("--program-name");rg.add_argument("--ghidra-version",default="12.1.4")
    bp=sub.add_parser("backup-ghidra",help="create a new non-overwriting project backup ZIP"); bp.add_argument("--project-dir",required=True); bp.add_argument("--project-id",default="")
    rp=sub.add_parser("restore-ghidra",help="restore a project to an empty directory"); rp.add_argument("--archive",required=True); rp.add_argument("--destination",required=True)
    sub.add_parser("status",help="show knowledge, cache, and index counts")
    a=parser.parse_args()
    try:
        if a.cmd=="init":
            layout()
            if not CATALOG.exists(): save_catalog({"schema_version":1,"systems":[],"binaries":[],"analyses":[],"ghidra_projects":[]})
            print(json.dumps({"base":str(BASE),"search":rebuild(True)},ensure_ascii=False,indent=2)); return 0
        if a.cmd=="migrate-generator": print(json.dumps(migrate(),ensure_ascii=False,indent=2)); return 0
        if a.cmd=="query": return cmd_query(a)
        if a.cmd=="cache-check": return cmd_cache_check(a)
        if a.cmd=="cache-record": return cmd_cache_record(a)
        if a.cmd=="ingest-rea": return cmd_ingest(a)
        if a.cmd=="ghidra-function": return cmd_ghidra_function(a)
        if a.cmd=="backup-ghidra": return backup_command(a)
        if a.cmd=="ghidra-register-project": return register_ghidra_project(a)
        if a.cmd=="restore-ghidra": return restore_command(a)
        if a.cmd=="status": return cmd_status(a)
    except Exception as exc:
        print(f"erro: {exc}",file=sys.stderr); return 1
    return 1


if __name__=="__main__":
    raise SystemExit(main())
