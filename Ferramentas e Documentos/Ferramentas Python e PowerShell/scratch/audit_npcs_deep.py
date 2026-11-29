import os, sys, re
from collections import Counter

sys.stdout.reconfigure(encoding='utf-8')

strings_dir = 'Ferramentas e Documentos/Client e Coletas/Tradução - Português Brasil/strings'
en_dir = 'Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/Idioma em Inglês/strings'

def read_xml(base, filename):
    path = os.path.join(base, filename)
    with open(path, 'rb') as f:
        data = f.read()
    if data.startswith(b'\xff\xfe'):
        return data.decode('utf-16le', errors='ignore')
    elif data.startswith(b'\xef\xbb\xbf'):
        return data.decode('utf-8-sig', errors='ignore')
    return data.decode('utf-8', errors='ignore')

print("Carregando arquivos de NPC...")
en_npc_text = read_xml(en_dir, 'client_strings_npc.xml')
pt_npc_text = read_xml(strings_dir, 'client_strings_npc.xml')

en_items = re.findall(r'<string>\s*<id>([^<]*)</id>\s*(?:<name>([^<]*)</name>\s*)?<body>([^<]*)</body>\s*</string>', en_npc_text)
pt_items = re.findall(r'<string>\s*<id>([^<]*)</id>\s*(?:<name>([^<]*)</name>\s*)?<body>([^<]*)</body>\s*</string>', pt_npc_text)

en_by_name = {name: (sid, body) for sid, name, body in en_items if name}
pt_by_name = {name: (sid, body) for sid, name, body in pt_items if name}

print(f"Total NPCs em client_strings_npc.xml: EN={len(en_items)}, PT={len(pt_items)}")

# 1. Analisar títulos de NPCs (STR_NPCTITLE_*)
title_issues = []
name_issues = []
general_issues = []

# Padrões suspeitos
suspicious_patterns = [
    (r'\b(?:Merchant|Trader|Vendor|Trainer|Master|Officer|Guard|Captain|Commander|General|Priest|Courier|Broker|Chef|Blacksmith|Tailor|Alchemist|Armorsmith|Handicrafter|Weaponsmith)\b', 'Termo em Inglês'),
    (r'\b(?:of|the|in|at|on|for|from|to|by|with)\b', 'Preposição em Inglês'),
    (r'[\'’]s\b', 'Possessivo Inglês (\'s)'),
    (r':\s*[a-z]{1,4}\.', 'Marcador de Dicionário (: n. / : v.)'),
    (r'\b(?:de o|de a|em o|em a|a o|de os|de as|em os|em as)\b', 'Preposição não-contraída'),
    (r'\b([A-Za-zÀ-ÿ]{3,})\s+\1\b', 'Palavra Duplicada'),
    (r'^(?:Nobre|Digno|Superior|Sagrado|Divino|Antigo|Raro|Heroico|Mítico|Lendário|Glorioso|Excelente|Brilhante|Poderoso|Mágico|Feroz|Sombrio)\s+([A-ZÀ-Ú][a-zà-ú]+)', 'Adjetivo Prefixado Invertido'),
    (r'\b(?:idéia|Funcionários|Mulher|Eles derramam|Bedotia geayi)\b', 'Aberração Conhecida')
]

for name, (sid, pt_body) in pt_by_name.items():
    en_body = en_by_name.get(name, ('', ''))[1] if name in en_by_name else ''
    
    # Ignorar strings vazias
    if not pt_body.strip():
        continue
        
    for pat, label in suspicious_patterns:
        # Se for termo em inglês, ignorar se for nome próprio idêntico ao inglês (ex: nome de pessoa 'Kromede')
        m = re.findall(pat, pt_body, re.IGNORECASE)
        if m:
            entry = {
                'id': sid,
                'name': name,
                'pt': pt_body,
                'en': en_body,
                'label': label,
                'matches': m
            }
            if name.startswith('STR_NPCTITLE_'):
                title_issues.append(entry)
            else:
                name_issues.append(entry)

print(f"\n=======================================================")
print(f"RESULTADOS DA AUDITORIA EM CLIENT_STRINGS_NPC.XML")
print(f"=======================================================")
print(f"Problemas encontrados em TÍTULOS de NPCs: {len(title_issues)}")
print(f"Problemas encontrados em NOMES de NPCs: {len(name_issues)}")

# Agrupar títulos por label
by_label_title = Counter([x['label'] for x in title_issues])
print("\nTítulos por categoria de anomalia:")
for lbl, c in by_label_title.most_common():
    print(f"  {lbl}: {c}")

# Agrupar nomes por label
by_label_name = Counter([x['label'] for x in name_issues])
print("\nNomes por categoria de anomalia:")
for lbl, c in by_label_name.most_common():
    print(f"  {lbl}: {c}")

print("\n--- AMOSTRA DE TÍTULOS COM PROBLEMAS ---")
for x in title_issues[:20]:
    print(f"[{x['name']}] ({x['label']})\n   PT: \"{x['pt']}\"\n   EN: \"{x['en']}\"\n")

print("\n--- AMOSTRA DE NOMES COM PROBLEMAS ---")
for x in name_issues[:20]:
    print(f"[{x['name']}] ({x['label']})\n   PT: \"{x['pt']}\"\n   EN: \"{x['en']}\"\n")
