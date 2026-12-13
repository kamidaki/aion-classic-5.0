# Repository agent instructions

For every request that may involve REA, Ghidra, binary inspection, decompilation, strings, procedures, cross-references, PAK extraction, or prior reverse-engineering conclusions:

1. Read `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/MASTER_INDEX.md`, `KNOWLEDGE_CATALOG.json`, and `ANALYSIS_POLICIES.md` first.
2. Search the knowledge base with `tools/re_knowledge.py query` using system, hash, function/address, string, procedure, and task keywords as applicable.
3. Run `cache-check` with the current artifact path and exact operation profile before asking REA/Ghidra to perform equivalent work. Reuse matching evidence and request only missing complementary operations.
4. Never use a filename alone as binary identity. Check current SHA-256 and the relevant Ghidra/program, provider/tool version, configuration, function/address, and parameters.
5. After new REA work, export its evidence bundle and import it with `ingest-rea`. After using the generator's existing reverse-engineering pipeline, synchronize its persisted runtime outputs with `migrate-generator`. Update system notes if the result adds technical conclusions beyond the raw Evidence.
6. Retain original Ghidra projects and prior evidence. Mark changed hashes `STALE` at binary scope; do not erase old results or invalidate unrelated systems.

Do not start a new binary investigation until these retrieval steps are complete. Source-only tasks that do not depend on shipped binaries can use normal repository analysis without invoking REA.
