# -*- coding: utf-8 -*-
"""
Levantamento estatístico e inventário completo da pasta de Tradução PT-BR
"""
import os, sys
from collections import defaultdict

sys.stdout.reconfigure(encoding='utf-8')
BASE_DIR = os.environ.get("AION_REPO_ROOT", os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
TRANS_DIR = os.path.join(BASE_DIR, "Ferramentas e Documentos", "Client e Coletas", "Tradução - Português Brasil")

folders = defaultdict(lambda: {'count': 0, 'size': 0, 'exts': defaultdict(int)})

for root, dirs, files in os.walk(TRANS_DIR):
    rel_root = os.path.relpath(root, TRANS_DIR)
    top_folder = rel_root.split(os.sep)[0] if rel_root != '.' else '.'
    for f in files:
        fpath = os.path.join(root, f)
        sz = os.path.getsize(fpath)
        ext = os.path.splitext(f)[1].lower()
        folders[top_folder]['count'] += 1
        folders[top_folder]['size'] += sz
        folders[top_folder]['exts'][ext] += 1

print("=" * 75)
print("INVENTÁRIO COMPLETO DA PASTA DE TRADUÇÃO PT-BR")
print("=" * 75)
total_files = sum(d['count'] for d in folders.values())
total_size = sum(d['size'] for d in folders.values())
print(f"Total Geral: {total_files:,} arquivos | {total_size / 1024 / 1024:,.2f} MB\n")

for folder, data in sorted(folders.items(), key=lambda x: -x[1]['size']):
    ext_summary = ", ".join(f"{ext}: {cnt}" for ext, cnt in sorted(data['exts'].items(), key=lambda x: -x[1]))
    print(f"{folder:<25}: {data['count']:>6} arquivos | {data['size'] / 1024 / 1024:>7.2f} MB | {ext_summary}")
