# -*- coding: utf-8 -*-
"""
Scanner Amplo de Anomalias em Toda a Base de Tradução PT-BR
Varre: strings, dialogs, cutscene, help, ui, housing
"""
import os, sys, re
from collections import defaultdict, Counter

sys.stdout.reconfigure(encoding='utf-8')
BASE_DIR = os.environ.get("AION_REPO_ROOT", os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
TRANS_DIR = os.path.join(BASE_DIR, "Ferramentas e Documentos", "Client e Coletas", "Tradução - Português Brasil")

PATTERNS = {
    'região autónoma (wooden)': re.compile(r'região autónoma', re.IGNORECASE),
    'funcionários (staff)': re.compile(r'\bfuncionários\b', re.IGNORECASE),
    'idéia (general)': re.compile(r'\bidéia\b', re.IGNORECASE),
    'crack (elite)': re.compile(r'\bcrack\b', re.IGNORECASE),
    'bedotia geayi (zone)': re.compile(r'bedotia geayi', re.IGNORECASE),
    'deputado (MP)': re.compile(r'\bdeputado(s)?\b', re.IGNORECASE),
    'andamento (tempo)': re.compile(r'\b(ao mesmo andamento|muito andamento|tanto andamento|andamento restante|andamento de espera|andamento de vôo|andamento de recarga|período de andamento|quanto andamento|nas areias do andamento)\b', re.IGNORECASE),
    'mus (mouse)': re.compile(r'\bdo mus\b', re.IGNORECASE),
    'festa (grupo)': re.compile(r'\b(formar uma festa|entrar em uma festa|membros da festa|líder da festa|convidar para a festa)\b', re.IGNORECASE),
    'caracteres (personagens)': re.compile(r'\b(outros caracteres|seus caracteres|excluir caracteres|criar caracteres|selecionar caracteres)\b', re.IGNORECASE),
    'ágora (agora com acento)': re.compile(r'\bágora\b', re.IGNORECASE),
    'deve -ser (shoulder)': re.compile(r'deve\s*-\s*ser', re.IGNORECASE),
    'deficiência/desvantagem (craft)': re.compile(r'\b(fazer itens de desvantagem|especialista em deficiência|missão de desvantagem)\b', re.IGNORECASE),
    'mojibake (caracteres corrompidos)': re.compile(r'(Ã[¡-¿]|â€|Â[¡-¿])'),
    'cardápio (menu)': re.compile(r'\bcardápio\b', re.IGNORECASE),
    'Baú de s (possessivo quebrado)': re.compile(r'[’\']?Baú de s\b', re.IGNORECASE),
}

results_by_folder = defaultdict(lambda: defaultdict(int))
results_by_file = defaultdict(lambda: defaultdict(int))
samples = defaultdict(list)

def check_text(text, rel_path, folder):
    for pat_name, regex in PATTERNS.items():
        matches = regex.findall(text)
        if matches:
            cnt = len(matches)
            results_by_folder[folder][pat_name] += cnt
            results_by_file[rel_path][pat_name] += cnt
            if len(samples[pat_name]) < 5:
                # Localiza trecho para amostra
                m = regex.search(text)
                if m:
                    start = max(0, m.start() - 30)
                    end = min(len(text), m.end() + 50)
                    snippet = text[start:end].replace('\n', ' ').strip()
                    samples[pat_name].append((rel_path, snippet))

print("Iniciando varredura ampla em todos os arquivos da tradução...")
file_count = 0

for root, dirs, files in os.walk(TRANS_DIR):
    rel_root = os.path.relpath(root, TRANS_DIR)
    folder = rel_root.split(os.sep)[0] if rel_root != '.' else '.'
    
    for f in files:
        ext = os.path.splitext(f)[1].lower()
        if ext not in ('.xml', '.html', '.txt', '.ready'):
            continue
        
        fpath = os.path.join(root, f)
        rel_path = os.path.relpath(fpath, TRANS_DIR)
        file_count += 1
        
        try:
            with open(fpath, 'rb') as fh:
                raw = fh.read()
            # Tenta decodificar
            while raw.startswith(b'\xff\xfe'): raw = raw[2:]
            if raw.startswith(b'\xef\xbb\xbf'): raw = raw[3:]
            try:
                text = raw.decode('utf-16-le')
            except:
                try:
                    text = raw.decode('utf-8')
                except:
                    text = raw.decode('cp1252', errors='ignore')
            check_text(text, rel_path, folder)
        except Exception as e:
            pass

print(f"\nVarredura concluída: {file_count:,} arquivos textuais analisados.\n")

print("=" * 80)
print("RESUMO DE ANOMALIAS POR DIRETÓRIO")
print("=" * 80)
all_anomalies = set()
for folder, data in results_by_folder.items():
    all_anomalies.update(data.keys())

for folder, data in sorted(results_by_folder.items(), key=lambda x: -sum(x[1].values())):
    total_folder = sum(data.values())
    print(f"\n[Pasta: {folder}] - Total de ocorrências: {total_folder:,}")
    for pat_name, cnt in sorted(data.items(), key=lambda x: -x[1]):
        print(f"   {pat_name:<35}: {cnt:>5}")

print("\n" + "=" * 80)
print("TOP 20 ARQUIVOS COM MAIOR NÚMERO DE ANOMALIAS")
print("=" * 80)
sorted_files = sorted(results_by_file.items(), key=lambda x: -sum(x[1].values()))
for fpath, data in sorted_files[:25]:
    total_f = sum(data.values())
    top_issues = ", ".join(f"{k.split()[0]}: {v}" for k, v in sorted(data.items(), key=lambda x: -x[1])[:3])
    print(f"  {fpath:<55} ({total_f:>4} erros) => {top_issues}")

print("\n" + "=" * 80)
print("AMOSTRAS REAIS ENCONTRADAS")
print("=" * 80)
for pat_name, smp_list in sorted(samples.items()):
    print(f"\n--- {pat_name} ---")
    for rpath, snip in smp_list[:3]:
        print(f"  [{rpath}] {snip}")
