import os, sys, re
from collections import Counter

sys.stdout.reconfigure(encoding='utf-8')

strings_dir = 'Ferramentas e Documentos/Client e Coletas/Tradução - Português Brasil/strings'
en_dir = 'Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/Idioma em Inglês/strings'

def read_xml(base, filename):
    path = os.path.join(base, filename)
    with open(path, 'rb') as f:
        data = f.read()
    while data.startswith(b'\xff\xfe'):
        data = data[2:]
    return data.decode('utf-16le', errors='ignore')

item_files = ['client_strings_item.xml', 'client_strings_item2.xml', 'client_strings_dic_item.xml']

all_pt_items = []
all_en_items = {}

print("Carregando arquivos de itens PT e EN...")
for f in item_files:
    pt_text = read_xml(strings_dir, f)
    en_text = read_xml(en_dir, f)
    
    en_matches = re.findall(r'<string>\s*<id>([^<]*)</id>\s*(?:<name>([^<]*)</name>\s*)?<body>([^<]*)</body>\s*</string>', en_text)
    for sid, name, body in en_matches:
        if name:
            all_en_items[name] = (sid, body, f)
            
    pt_matches = re.findall(r'<string>\s*<id>([^<]*)</id>\s*(?:<name>([^<]*)</name>\s*)?<body>([^<]*)</body>\s*</string>', pt_text)
    for sid, name, body in pt_matches:
        if name:
            all_pt_items.append((sid, name, body, f))

print(f"Total de strings carregadas: {len(all_pt_items):,}")

# Filtrar apenas NOMES de itens (não descrições)
item_names = [x for x in all_pt_items if not x[1].endswith('_desc') and not x[1].endswith('_DESC') and not x[1].endswith('_Desc')]
print(f"Total de NOMES de itens: {len(item_names):,}")

# Analisar categorias de problemas nos nomes de itens
anomalies = []

# 1. Nobre/Digno/Superior prefixado antes do equipamento (ex: "Nobre Manoplas", "Nobre Botas", "Nobre Espada", "Nobre Elmo")
equipment_nouns = [
    'Manoplas', 'Manopla', 'Luvas', 'Luva',
    'Botas', 'Bota', 'Sapatos', 'Sapato',
    'Espadrilhas', 'Espadrilha',
    'Grevas', 'Greva', 'Calças', 'Calça', 'Perneiras', 'Perneira',
    'Peitoral', 'Peitorais', 'Couraça', 'Couraças', 'Túnica', 'Túnicas', 'Camisinha', 'Camisão',
    'Ombreiras', 'Ombreira', 'Espalhares', 'Guarda-ombros',
    'Elmo', 'Elmos', 'Capacete', 'Capacetes', 'Diadema', 'Diademas', 'Capuz', 'Capuzes', 'Bandana', 'Tiara',
    'Escudo', 'Escudos',
    'Espada', 'Espadas', 'Adaga', 'Adagas', 'Maça', 'Maças', 'Martelo', 'Martelos',
    'Espadão', 'Espadões', 'Montante', 'Glaive', 'Glaives', 'Lança', 'Lanças',
    'Cajado', 'Cajados', 'Orbe', 'Orbes', 'Livro', 'Livros', 'Tomo', 'Tomos',
    'Arco', 'Arcos', 'Canhão', 'Canhões', 'Canhão Mágico', 'Pistola', 'Pistolas', 'Revólver',
    'Harpa', 'Harpas', 'Chave', 'Chaves',
    'Colar', 'Colares', 'Brinco', 'Brincos', 'Anel', 'Anéis', 'Cinto', 'Cintos',
    'Asas', 'Asa'
]

pat_prefix_adj = re.compile(
    r'^(Nobre|Digno|Digna|Superior|Excelente|Brilhante|Lustroso|Lustrosa|Glorioso|Gloriosa|Sombrio|Sombria|Antigo|Antiga|Raro|Rara|Poderoso|Poderosa)\s+(' +
    '|'.join(equipment_nouns) + r')\b',
    re.IGNORECASE
)

for sid, name, pt_body, fname in item_names:
    en_body = all_en_items.get(name, ('', '', ''))[1]
    
    # 1. Possessivos 's / ’s
    if "'s" in pt_body or "’s" in pt_body:
        anomalies.append(('Possessivo Anglo-saxão (\'s)', sid, name, pt_body, en_body, fname))
    # 2. Resíduos de dicionário (: n. / : v. / • / etc.)
    elif re.search(r'(?::\s*[a-z]{1,4}\.|•|\bvt\s*\(|\bvi\s*\(|:\s*[a-z]\))', pt_body):
        anomalies.append(('Marcador de Dicionário', sid, name, pt_body, en_body, fname))
    # 3. Aberrações de vocabulário conhecidas
    elif any(w in pt_body.lower() for w in ['idéia', 'funcionários', 'bedotia', 'crack faz']):
        anomalies.append(('Vocabulário Aberrante', sid, name, pt_body, en_body, fname))
    # 4. Palavras duplicadas
    elif re.search(r'\b([a-zA-Zà-úÀ-Ú]{3,})\s+\1\b', pt_body, re.IGNORECASE):
        anomalies.append(('Palavra Duplicada', sid, name, pt_body, en_body, fname))
    # 5. Adjetivo de raridade/qualidade prefixado invertido (ex: Nobre Manoplas)
    elif pat_prefix_adj.search(pt_body):
        anomalies.append(('Adjetivo Prefixado Invertido', sid, name, pt_body, en_body, fname))
    # 6. "de Placas" em vez de "de Placa"
    elif 'de Placas' in pt_body:
        anomalies.append(('de Placas -> de Placa', sid, name, pt_body, en_body, fname))

print(f"\n=======================================================")
print(f"ANOMALIAS DETECTADAS EM NOMES DE ITENS: {len(anomalies):,}")
print(f"=======================================================")
c = Counter([x[0] for x in anomalies])
for lbl, cnt in c.most_common():
    print(f"  {lbl}: {cnt:,}")

print("\n--- AMOSTRAS DE CADA CATEGORIA ---")
shown = set()
for lbl, sid, name, pt, en, fn in anomalies:
    if lbl not in shown:
        shown.add(lbl)
        print(f"\n[{lbl}] ({fn}) - {name}:")
        print(f"   EN: \"{en}\"")
        print(f"   PT: \"{pt}\"")

# Mostrar 10 exemplos da categoria Adjetivo Prefixado Invertido
print("\n--- 10 EXEMPLOS DE ADJETIVO PREFIXADO INVERTIDO ---")
for lbl, sid, name, pt, en, fn in [x for x in anomalies if x[0] == 'Adjetivo Prefixado Invertido'][:10]:
    print(f"[{name}]")
    print(f"   EN: \"{en}\"")
    print(f"   PT: \"{pt}\"")
