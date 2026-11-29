# -*- coding: utf-8 -*-
"""
Auditoria Forense Abrangente em MSG, TIPS, LEVEL, GOSSIP, ETC
"""
import os, sys, re
from xml.etree import ElementTree as ET

sys.stdout.reconfigure(encoding='utf-8')
BASE_DIR = os.environ.get("AION_REPO_ROOT", os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
STRINGS_DIR = os.path.join(BASE_DIR, "Ferramentas e Documentos", "Client e Coletas", "Tradução - Português Brasil", "strings")

FILES = [
    'client_strings_msg.xml',
    'stringtable_tip.xml',
    'client_strings_etc.xml',
    'client_strings_dic_etc.xml',
    'client_strings_level.xml',
    'client_strings_gossip.xml',
    'client_strings_bm.xml',
    'client_strings_bmrestrict.xml'
]

PATTERNS = {
    'andamento (tempo)': re.compile(r'\b(ao mesmo andamento|período de andamento|andamento de espera|andamento restante|muito andamento|pouco andamento|tanto andamento|quanto andamento|andamento limite)\b', re.IGNORECASE),
    'mus (mouse)': re.compile(r'\bdo mus\b', re.IGNORECASE),
    'festa (grupo/party)': re.compile(r'\b(formar uma festa|entrar em uma festa|membros da festa|líder da festa|convidar para a festa)\b', re.IGNORECASE),
    'caracteres (personagens)': re.compile(r'\b(dos caracteres|seus caracteres|outros caracteres|excluir caracteres|criar caracteres|selecionar caracteres|número de caracteres)\b', re.IGNORECASE),
    'geada/flue (shift)': re.compile(r'<(geada|flue)[^>]*>', re.IGNORECASE),
    'baw (tab)': re.compile(r'<baw>', re.IGNORECASE),
    'mumlock (numlock)': re.compile(r'<mumlock>', re.IGNORECASE),
    'fuir (fundir)': re.compile(r'\bfuir\b', re.IGNORECASE),
    'e-correio (correio)': re.compile(r'\be\s*-\s*correio\b', re.IGNORECASE),
    'deputado (MP)': re.compile(r'\bdeputado(s)?\b', re.IGNORECASE),
    'funcionários (staff)': re.compile(r'\bfuncionários\b', re.IGNORECASE),
    'região autónoma': re.compile(r'região autónoma', re.IGNORECASE),
    'deve -ser': re.compile(r'deve\s*-\s*ser', re.IGNORECASE),
    'manatone': re.compile(r'\bmanatone(s)?\b', re.IGNORECASE),
    'encantment': re.compile(r'\bencantment\b', re.IGNORECASE),
    'bedotia geayi': re.compile(r'bedotia geayi', re.IGNORECASE),
}

def load_file(fname):
    fpath = os.path.join(STRINGS_DIR, fname)
    if not os.path.exists(fpath): return None
    with open(fpath, 'rb') as f: raw = f.read()
    while raw.startswith(b'\xff\xfe'): raw = raw[2:]
    if raw.startswith(b'\xef\xbb\xbf'):
        raw = raw[3:]
        text = raw.decode('utf-8', errors='replace')
    else:
        try: text = raw.decode('utf-16-le')
        except: text = raw.decode('utf-8', errors='replace')
    text_clean = re.sub(r'<\?xml[^>]*\?>', '<?xml version="1.0" encoding="utf-8"?>', text, count=1)
    root = ET.fromstring(text_clean.encode('utf-8'))
    return root

total_found = {}
details = []

for fname in FILES:
    root = load_file(fname)
    if root is None: continue
    nodes = root.findall('.//string') or root.findall('.//string_tip') or list(root)
    file_matches = 0
    for n in nodes:
        name_el = n.find('name')
        if name_el is None: name_el = n.find('tip_name')
        body_el = n.find('body')
        if body_el is None: body_el = n.find('desc')
        if body_el is None: body_el = n.find('text')
        
        name = name_el.text if name_el is not None and name_el.text else ""
        body = body_el.text if body_el is not None and body_el.text else ""
        if not body: continue
        
        for p_name, regex in PATTERNS.items():
            m = regex.findall(body)
            if m:
                total_found[p_name] = total_found.get(p_name, 0) + len(m)
                file_matches += 1
                details.append((fname, name, p_name, body.strip()[:100]))
    print(f"{fname:<30}: {file_matches} correspondências encontradas")

print("\n" + "=" * 70)
print("RESUMO DE ANOMALIAS IDENTIFICADAS:")
print("=" * 70)
for p_name, cnt in sorted(total_found.items(), key=lambda x: -x[1]):
    print(f"  {p_name:<25}: {cnt:>4} ocorrências")

print("\nExemplos de Ocorrências:")
for fname, name, p_name, snippet in details[:30]:
    print(f"  [{fname}] {name} ({p_name}): {snippet}")
