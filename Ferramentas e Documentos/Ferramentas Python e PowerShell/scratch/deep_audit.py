import os
import sys
import re
from collections import Counter

if hasattr(sys.stdout, 'reconfigure'):
    sys.stdout.reconfigure(encoding='utf-8')

REPO_ROOT = os.environ.get("AION_REPO_ROOT", os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
PT_DIR = os.path.join(REPO_ROOT, 'Ferramentas e Documentos', 'Client e Coletas', 'Tradução - Português Brasil', 'strings')
EN_DIR = os.path.join(REPO_ROOT, 'Ferramentas e Documentos', 'Client e Coletas', 'Client 5.0 - Dados Extraidos', 'Idioma em Inglês', 'strings')

STRING_PAT = re.compile(r'<string>\s*<id>(\d+)</id>\s*<name>([^<]+)</name>(?:\s*<body>(.*?)</body>)?', re.S)

def read_xml(path):
    with open(path, 'rb') as f:
        raw = f.read()
    if raw[:2] in (b'\xff\xfe', b'\xfe\xff'):
        return raw.decode('utf-16le', errors='replace')
    return raw.decode('utf-8', errors='replace')

# 1. Carregar EN
en_strings = {}
for fname in os.listdir(EN_DIR):
    if not fname.endswith('.xml'): continue
    content = read_xml(os.path.join(EN_DIR, fname))
    for sid, sname, sbody in STRING_PAT.findall(content):
        en_strings[int(sid)] = (sbody or '').strip()

# 2. Carregar PT e categorizar
dup_word_pat = re.compile(r'\b([A-Za-zÀ-ÖØ-öø-ÿ0-9]+)(?:\s+|[-_]+)\1\b', re.IGNORECASE)
allowed_dup = {'ja', 'já', 'ta', 'tá', 'mim', 'ha', 'há', 'he', 'la', 'lá', 'para'}

category_counts = Counter()
samples_by_category = {}

def add_sample(cat, item):
    category_counts[cat] += 1
    if cat not in samples_by_category:
        samples_by_category[cat] = []
    if len(samples_by_category[cat]) < 10:
        samples_by_category[cat].append(item)

for fname in sorted(os.listdir(PT_DIR)):
    if not fname.endswith('.xml'): continue
    content = read_xml(os.path.join(PT_DIR, fname))
    for sid_str, sname, sbody in STRING_PAT.findall(content):
        sid = int(sid_str)
        txt = (sbody or '').strip()
        en_txt = en_strings.get(sid, '')
        if not txt: continue

        # Cat 1: Palavras duplicadas consecutivas
        m_dup = dup_word_pat.search(txt)
        if m_dup:
            w = m_dup.group(1).lower()
            if w not in allowed_dup:
                add_sample('palavras_duplicadas', (fname, sid, sname, txt, en_txt, m_dup.group(0)))

        # Cat 2: Pessoal como Staff
        if 'Pessoal' in txt and 'Staff' in en_txt:
            add_sample('pessoal_staff', (fname, sid, sname, txt, en_txt))
        elif 'pessoal' in txt.lower() and 'staff' in en_txt.lower():
            add_sample('pessoal_staff', (fname, sid, sname, txt, en_txt))

        # Cat 3: 'Liga Ouro' ou 'Liga Prata'
        if 'Liga Ouro' in txt or 'Liga Prata' in txt:
            add_sample('liga_ouro_prata', (fname, sid, sname, txt, en_txt))

        # Cat 4: 'Aço Aço' ou 'aço aço' (Steel Rake)
        if 'aço aço' in txt.lower():
            add_sample('aco_aco_steel_rake', (fname, sid, sname, txt, en_txt))

        # Cat 5: 'do Oficial / do Comandante / etc.' no início
        if re.search(r'^(?:do|da|dos|das)\s+(?:Oficial|Comandante|Centurião|Tribuno|Soldado|General|Guardião|Arconte)\b', txt, re.IGNORECASE):
            add_sample('inversao_patente_inicio', (fname, sid, sname, txt, en_txt))

        # Cat 6: Adjetivo inicial antes de substantivo plural ou feminino
        if re.search(r'^(?:Nobre|Divino|Brilhante|Glorioso|Antigo|Especial|Lendário|Mítico|Resplandecente|Excelente|Raro|Superior)\s+(?:Botas|Luvas|Manoplas|Calças|Ombreiras|Grevas|Perneiras|Braceletes|Sapatos|Túnicas|Cotas|Adaga|Espada|Maça|Orbe|Cajado|Arco|Lança|Escudo|Elmo|Tiara|Capuz|Anel|Brinco|Colar|Cinto)\b', txt, re.IGNORECASE):
            add_sample('adjetivo_ingles_invertido', (fname, sid, sname, txt, en_txt))

        # Cat 7: Elemento + substantivo invertido (ex: 'Fogo Espada', 'Gelo Cajado', 'Chama Adaga', 'Alma Lança')
        if re.search(r'^(?:Fogo|Gelo|Vento|Terra|Chama|Alma|Sombra|Luz|Trevas|Sangue|Morte|Trovão|Relâmpago)\s+(?:Espada|Adaga|Maça|Cajado|Arco|Lança|Escudo|Orbe|Tomo|Livro|Peitoral|Botas|Luvas|Calças|Ombreiras)\b', txt, re.IGNORECASE):
            add_sample('elemento_substantivo_invertido', (fname, sid, sname, txt, en_txt))

        # Cat 8: Preposições duplicadas ('de de', 'do do', 'da da', 'em em', etc.)
        m_prep = re.search(r'\b(de\s+de|do\s+do|da\s+da|dos\s+dos|das\s+das|no\s+no|na\s+na|em\s+em|com\s+com|para\s+para)\b', txt, re.IGNORECASE)
        if m_prep:
            add_sample('preposicao_duplicada', (fname, sid, sname, txt, en_txt, m_prep.group(0)))

        # Cat 9: Cobrança como skill de combate (Charge)
        if ('cobrança' in txt.lower() or 'cobranca' in txt.lower()) and 'charge' in en_txt.lower():
            add_sample('cobranca_charge', (fname, sid, sname, txt, en_txt))

print("=== RESULTADOS DA CATEGORIZAÇÃO ===")
for cat, cnt in category_counts.most_common():
    print(f"\n--- {cat}: {cnt} ocorrências ---")
    for sample in samples_by_category[cat][:5]:
        print(f"  [{sample[0]}] ID={sample[1]} ({sample[2]}):")
        print(f"     PT: {sample[3]}")
        print(f"     EN: {sample[4]}")
        if len(sample) > 5:
            print(f"     EXTRA: {sample[5]}")
