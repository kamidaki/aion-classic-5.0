# -*- coding: utf-8 -*-
"""
Auditoria ortográfica e léxica sistemática em UI, MSG e ETC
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

pt_pt_and_typos = {
    'ágora': re.compile(r'\bágora\b', re.IGNORECASE),
    'facto': re.compile(r'\bfacto\b', re.IGNORECASE),
    'contacto': re.compile(r'\bcontacto(s)?\b', re.IGNORECASE),
    'acção': re.compile(r'\bacç(ão|ões)\b', re.IGNORECASE),
    'óptimo': re.compile(r'\bóptim[oa](s)?\b', re.IGNORECASE),
    'directo': re.compile(r'\bdirect[oa](s)?\b', re.IGNORECASE),
    'directamente': re.compile(r'\bdirectamente\b', re.IGNORECASE),
    'seleccion': re.compile(r'\bseleccio\w+\b', re.IGNORECASE),
    'utilizador': re.compile(r'\butilizador(es)?\b', re.IGNORECASE),
    'ecrã': re.compile(r'\becrã(s)?\b', re.IGNORECASE),
    'rato (mouse)': re.compile(r'\brato\b', re.IGNORECASE),
    'botão direito do rato': re.compile(r'botão direito do rato', re.IGNORECASE),
    'botão esquerdo do rato': re.compile(r'botão esquerdo do rato', re.IGNORECASE),
    'clique no rato': re.compile(r'clique no rato', re.IGNORECASE),
    'ficheiro': re.compile(r'\bficheiro(s)?\b', re.IGNORECASE),
}

for fname in FILES:
    fpath = os.path.join(STRINGS_DIR, fname)
    with open(fpath, 'rb') as f: raw = f.read()
    while raw.startswith(b'\xff\xfe'): raw = raw[2:]
    try: text = raw.decode('utf-16-le')
    except: text = raw.decode('utf-8', errors='replace')
    
    print(f"\n==================== {fname} ====================")
    for term, regex in pt_pt_and_typos.items():
        matches = regex.findall(text)
        if matches:
            print(f"  {term:<25}: {len(matches)} ocorrências")
