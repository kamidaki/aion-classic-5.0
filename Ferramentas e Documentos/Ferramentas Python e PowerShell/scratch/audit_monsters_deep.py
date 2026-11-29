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
    return data.decode('utf-8', errors='ignore')

print("Carregando client_strings_monster.xml (EN e PT)...")
en_mon_text = read_xml(en_dir, 'client_strings_monster.xml')
pt_mon_text = read_xml(strings_dir, 'client_strings_monster.xml')

en_items = re.findall(r'<string>\s*<id>([^<]*)</id>\s*(?:<name>([^<]*)</name>\s*)?<body>([^<]*)</body>\s*</string>', en_mon_text)
pt_items = re.findall(r'<string>\s*<id>([^<]*)</id>\s*(?:<name>([^<]*)</name>\s*)?<body>([^<]*)</body>\s*</string>', pt_mon_text)

en_by_name = {name: (sid, body) for sid, name, body in en_items if name}
pt_by_name = {name: (sid, body) for sid, name, body in pt_items if name}

print(f"Total monstros em client_strings_monster.xml: EN={len(en_items)}, PT={len(pt_items)}")

# Padrões suspeitos em monstros
anomalies = []
for name, (sid, pt_body) in pt_by_name.items():
    if not pt_body.strip():
        continue
    en_body = en_by_name.get(name, ('', ''))[1] if name in en_by_name else ''
    
    # 1. Possessivos 's
    if "'s" in pt_body or "’s" in pt_body:
        anomalies.append(('Possessivo \'s', sid, name, pt_body, en_body))
    # 2. Resíduos de dicionário (: n. / : v. / etc.)
    elif re.search(r':\s*[a-z]{1,4}\.', pt_body):
        anomalies.append(('Marcador Dicionário', sid, name, pt_body, en_body))
    # 3. Termos aberrantes conhecidos
    elif any(w in pt_body for w in ['idéia', 'Funcionários', 'Mulher', 'Eles derramam', 'Bedotia geayi', 'deveriam']):
        anomalies.append(('Aberração Conhecida', sid, name, pt_body, en_body))
    # 4. Adjetivos prefixados em monstros (ex: "Feroz Lobo", "Sombrio Guerreiro", "Poderoso Chefe", "Grande Urso")
    elif re.search(r'^(?:Nobre|Digno|Superior|Sagrado|Divino|Antigo|Raro|Heroico|Mítico|Lendário|Glorioso|Excelente|Brilhante|Poderoso|Mágico|Feroz|Sombrio)\s+([A-ZÀ-Ú][a-zà-ú]+)', pt_body):
        anomalies.append(('Adjetivo Invertido', sid, name, pt_body, en_body))
    # 5. Preposições não contraídas
    elif re.search(r'\b(?:de o|de a|em o|em a|a o|de os|de as|em os|em as)\b', pt_body, re.IGNORECASE):
        anomalies.append(('Preposição não-contraída', sid, name, pt_body, en_body))
    # 6. Monstro com palavra em inglês não traduzida (onde EN tinha título ou classe de monstro)
    elif re.search(r'\b(?:Baby|Young|Giant|Elder|Old|King|Queen|Chief|Boss|Captain|Leader|Minion|Servant|Ghost|Spirit|Shadow|Flame|Ice|Stone|Tree)\b', pt_body):
        anomalies.append(('Termo Inglês', sid, name, pt_body, en_body))

print(f"\nTotal anomalias detectadas em client_strings_monster.xml: {len(anomalies):,}")
c = Counter([x[0] for x in anomalies])
for lbl, cnt in c.most_common():
    print(f"  {lbl}: {cnt}")

print("\n--- AMOSTRA DE ANOMALIAS EM MONSTROS ---")
for lbl, sid, name, pt, en in anomalies[:25]:
    print(f"[{name}] ({lbl})\n   EN: \"{en}\"\n   PT: \"{pt}\"\n")
