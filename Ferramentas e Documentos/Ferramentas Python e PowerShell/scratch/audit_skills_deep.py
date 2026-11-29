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

print("Carregando client_strings_skill.xml (EN e PT)...")
en_sk_text = read_xml(en_dir, 'client_strings_skill.xml')
pt_sk_text = read_xml(strings_dir, 'client_strings_skill.xml')

en_items = re.findall(r'<string>\s*<id>([^<]*)</id>\s*(?:<name>([^<]*)</name>\s*)?<body>([^<]*)</body>\s*</string>', en_sk_text)
pt_items = re.findall(r'<string>\s*<id>([^<]*)</id>\s*(?:<name>([^<]*)</name>\s*)?<body>([^<]*)</body>\s*</string>', pt_sk_text)

en_by_name = {name: (sid, body) for sid, name, body in en_items if name}
pt_by_name = {name: (sid, body) for sid, name, body in pt_items if name}

print(f"Total strings em client_strings_skill.xml: EN={len(en_items)}, PT={len(pt_items)}")

# Filtrar apenas NOMES de skills (excluir _DESC, _desc)
skill_name_entries = []
for name, (sid, pt_body) in pt_by_name.items():
    if not name.endswith('_DESC') and not name.endswith('_desc') and not name.endswith('_Desc'):
        en_body = en_by_name.get(name, ('', ''))[1] if name in en_by_name else ''
        skill_name_entries.append((sid, name, pt_body, en_body))

print(f"Total de NOMES de magias/habilidades catalogados: {len(skill_name_entries):,}")

# Analisar anomalias nos nomes de skills
anomalies = []
for sid, name, pt_b, en_b in skill_name_entries:
    if not pt_b.strip():
        continue
        
    # 1. Possessivos 's / ’s
    if "'s" in pt_b or "’s" in pt_b:
        anomalies.append(('Possessivo Anglo-saxão (\'s)', sid, name, pt_b, en_b))
    # 2. Resíduos de dicionário (: n. / : v. / etc.)
    elif re.search(r':\s*[a-z]{1,4}\.', pt_b):
        anomalies.append(('Marcador de Dicionário', sid, name, pt_b, en_b))
    # 3. Aberrações conhecidas de vocabulário
    elif any(w in pt_b.lower() for w in ['idéia', 'funcionários', 'mulher', 'eles derramam', 'bedotia', 'deveriam', 'crack']):
        anomalies.append(('Vocabulário Aberrante', sid, name, pt_b, en_b))
    # 4. Adjetivos prefixados invertidos (ex: "Sagrado X", "Mágico X", "Divino X", "Sombrio X", "Feroz X")
    elif re.search(r'^(?:Nobre|Digno|Superior|Sagrado|Divino|Antigo|Raro|Heroico|Mítico|Lendário|Glorioso|Excelente|Brilhante|Poderoso|Mágico|Feroz|Sombrio|Bênção)\s+([A-ZÀ-Ú][a-zà-ú]+)', pt_b):
        anomalies.append(('Adjetivo Prefixado Invertido', sid, name, pt_b, en_b))
    # 5. Preposições não-contraídas
    elif re.search(r'\b(?:de o|de a|em o|em a|a o|de os|de as|em os|em as)\b', pt_b, re.IGNORECASE):
        anomalies.append(('Preposição não-contraída', sid, name, pt_b, en_b))
    # 6. Termos em inglês óbvios mantidos intactos no nome da skill
    elif re.search(r'\b(?:Strike|Slash|Arrow|Shot|Wave|Storm|Fire|Ice|Wind|Earth|Shield|Armor|Curse|Blessing|Roar|Stance|Breath|Trap|Song|Dance|Word|Hand|Heal|Charge|Raid|Assault|Burst|Gale|Smite|Punishment|Crash)\b', pt_b):
        anomalies.append(('Termo em Inglês no Nome', sid, name, pt_b, en_b))

print(f"\n=======================================================")
print(f"ANOMALIAS DETECTADAS EM NOMES DE MAGIAS/SKILLS: {len(anomalies)}")
print(f"=======================================================")
c = Counter([x[0] for x in anomalies])
for lbl, cnt in c.most_common():
    print(f"  {lbl}: {cnt}")

print("\n--- TODAS AS ANOMALIAS DE NOMES DE MAGIAS ENCONTRADAS ---")
for lbl, sid, name, pt, en in anomalies:
    print(f"[{name}] ({lbl})\n   EN: \"{en}\"\n   PT: \"{pt}\"\n")
