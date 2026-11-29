# -*- coding: utf-8 -*-
"""
Auditoria de palavras duplicadas em UI, MSG, ETC e DIC_ETC
"""
import os, sys, re
from xml.etree import ElementTree as ET

sys.stdout.reconfigure(encoding='utf-8')
BASE_DIR = os.environ.get("AION_REPO_ROOT", os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
STRINGS_DIR = os.path.join(BASE_DIR, "Ferramentas e Documentos", "Client e Coletas", "Tradução - Português Brasil", "strings")

FILES = [
    'client_strings_ui.xml',
    'client_strings_msg.xml',
    'client_strings_etc.xml',
    'client_strings_dic_etc.xml'
]

COMMON_DUPS = ['de', 'do', 'da', 'dos', 'das', 'em', 'no', 'na', 'nos', 'nas', 'o', 'a', 'os', 'as', 'para', 'por', 'com', 'que', 'se', 'você', 'seu', 'sua', 'seus', 'suas', 'um', 'uma', 'uns', 'umas', 'não', 'foi', 'ser', 'está', 'este', 'esta']

def load_file(fname):
    fpath = os.path.join(STRINGS_DIR, fname)
    with open(fpath, 'rb') as f: raw = f.read()
    while raw.startswith(b'\xff\xfe'): raw = raw[2:]
    try: text = raw.decode('utf-16-le')
    except: text = raw.decode('utf-8', errors='replace')
    text_clean = re.sub(r'<\?xml[^>]*\?>', '<?xml version="1.0" encoding="utf-8"?>', text, count=1)
    root = ET.fromstring(text_clean.encode('utf-8'))
    return root

total_dups = 0
for fname in FILES:
    root = load_file(fname)
    file_dups = []
    for n in root.findall('.//string'):
        name = (n.find('name').text or '') if n.find('name') is not None else ''
        body = (n.find('body').text or '') if n.find('body') is not None else ''
        if not body: continue
        
        for w in COMMON_DUPS:
            pat = r'\b(' + w + r')\s+\1\b'
            if re.search(pat, body, re.IGNORECASE):
                file_dups.append((name, w, body.strip()))
                break
                
    print(f"{fname}: {len(file_dups)} duplicações comuns encontradas")
    total_dups += len(file_dups)
    for name, w, body in file_dups[:10]:
        print(f"  [{w} {w}] {name}: {body[:85]}")
    print()

print(f"TOTAL DE DUPLICAÇÕES: {total_dups}")
