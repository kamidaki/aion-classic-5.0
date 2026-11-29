# -*- coding: utf-8 -*-
"""
Mapeamento exato de anomalias por arquivo em strings/
"""
import os, sys, re
from collections import defaultdict

sys.stdout.reconfigure(encoding='utf-8')
BASE_DIR = os.environ.get("AION_REPO_ROOT", os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
STRINGS_DIR = os.path.join(BASE_DIR, "Ferramentas e Documentos", "Client e Coletas", "Tradução - Português Brasil", "strings")

PATTERNS = {
    'mus (mouse)': re.compile(r'\bdo mus\b', re.IGNORECASE),
    'ágora': re.compile(r'\bágora\b', re.IGNORECASE),
    'andamento (tempo)': re.compile(r'\b(ao mesmo andamento|muito andamento|tanto andamento|andamento restante|andamento de espera|andamento de vôo|andamento de recarga|período de andamento|quanto andamento|nas areias do andamento)\b', re.IGNORECASE),
    'região autónoma': re.compile(r'região autónoma', re.IGNORECASE),
    'idéia (general)': re.compile(r'\bidéia\b', re.IGNORECASE),
    'funcionários (staff)': re.compile(r'\bfuncionários\b', re.IGNORECASE),
    'cardápio (menu)': re.compile(r'\bcardápio\b', re.IGNORECASE),
    'deputado (MP)': re.compile(r'\bdeputado(s)?\b', re.IGNORECASE),
    'crack (elite)': re.compile(r'\bcrack\b', re.IGNORECASE),
    'deve -ser (shoulder)': re.compile(r'deve\s*-\s*ser', re.IGNORECASE),
    'bedotia geayi': re.compile(r'bedotia geayi', re.IGNORECASE),
    'festa (grupo)': re.compile(r'\b(formar uma festa|entrar em uma festa|membros da festa|líder da festa|convidar para a festa)\b', re.IGNORECASE),
    'caracteres (personagens)': re.compile(r'\b(outros caracteres|seus caracteres|excluir caracteres|criar caracteres|selecionar caracteres)\b', re.IGNORECASE),
}

file_stats = defaultdict(lambda: defaultdict(int))

for fname in sorted(os.listdir(STRINGS_DIR)):
    if not fname.endswith('.xml'): continue
    fpath = os.path.join(STRINGS_DIR, fname)
    with open(fpath, 'rb') as fh: raw = fh.read()
    while raw.startswith(b'\xff\xfe'): raw = raw[2:]
    if raw.startswith(b'\xef\xbb\xbf'): raw = raw[3:]
    try: text = raw.decode('utf-16-le')
    except:
        try: text = raw.decode('utf-8')
        except: text = raw.decode('cp1252', errors='ignore')
        
    for p_name, regex in PATTERNS.items():
        cnt = len(regex.findall(text))
        if cnt > 0:
            file_stats[fname][p_name] = cnt

print("=" * 80)
print(f"{'Arquivo':<35} | {'Total':<6} | Detalhes")
print("=" * 80)

total_overall = 0
for fname, stats in sorted(file_stats.items(), key=lambda x: -sum(x[1].values())):
    total = sum(stats.values())
    total_overall += total
    details = ", ".join(f"{k.split()[0]}: {v}" for k, v in sorted(stats.items(), key=lambda x: -x[1]))
    print(f"{fname:<35} | {total:>6} | {details}")

print("=" * 80)
print(f"TOTAL GERAL EM STRINGS: {total_overall:,} anomalias detectadas")
print("=" * 80)
