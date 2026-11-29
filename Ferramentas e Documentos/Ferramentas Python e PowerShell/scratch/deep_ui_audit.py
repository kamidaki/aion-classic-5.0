# -*- coding: utf-8 -*-
"""
Análise Profunda e Diagnóstico Forense de Strings de UI, Mensagens e ETC
"""
import os
import sys
import re
from xml.etree import ElementTree as ET
from collections import Counter

sys.stdout.reconfigure(encoding='utf-8')

BASE_DIR = os.environ.get("AION_REPO_ROOT", os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
STRINGS_DIR = os.path.join(BASE_DIR, "Ferramentas e Documentos", "Client e Coletas", "Tradução - Português Brasil", "strings")

TARGET_FILES = [
    'client_strings_ui.xml',
    'client_strings_msg.xml',
    'client_strings_etc.xml',
    'client_strings_dic_etc.xml',
    'client_strings_bmrestrict.xml',
    'client_strings_bm.xml',
    'stringtable_tip.xml'
]

def load_file(fname):
    fpath = os.path.join(STRINGS_DIR, fname)
    if not os.path.exists(fpath):
        return None
    with open(fpath, 'rb') as f:
        raw = f.read()
    while raw.startswith(b'\xff\xfe'):
        raw = raw[2:]
    if raw.startswith(b'\xef\xbb\xbf'):
        raw = raw[3:]
        text = raw.decode('utf-8', errors='replace')
    else:
        try:
            text = raw.decode('utf-16-le')
        except:
            text = raw.decode('utf-8', errors='replace')
    
    text_clean = re.sub(r'<\?xml[^>]*\?>', '<?xml version="1.0" encoding="utf-8"?>', text, count=1)
    root = ET.fromstring(text_clean.encode('utf-8'))
    return root

def audit_file(fname):
    root = load_file(fname)
    if root is None:
        return
    
    nodes = root.findall('.//string')
    if not nodes:
        nodes = root.findall('.//tip')
    if not nodes:
        nodes = list(root)
    
    suspicious_terms = {
        'região autónoma': [],
        'funcionários': [],
        'idéia': [],
        'crack': [],
        'deficiência': [],
        'desvantagem': [],
        '’Baú de s': [],
        'Baú de s': [],
        'deve -ser': [],
        'médio': [],
        'de placas': [],
        'você é que': [],
        'falhou ao': [],
        'guildmaster': [],
        'warehouse': [],
        'inventory': [],
        'select': [],
        'cancel': [],
        'confirm': [],
        'close': [],
        'target': [],
        'click': [],
        'double-click': [],
        'right-click': [],
        'left-click': [],
        'party': [],
        'legion': [],
        'quest': [],
        'player': [],
        'server': [],
        'connection': [],
    }
    
    duplicates = []
    dup_regex = re.compile(r'\b([a-zA-ZÀ-ÿ]{2,})\s+\1\b', re.IGNORECASE)
    
    items_total = 0
    for n in nodes:
        name_el = n.find('name')
        if name_el is None:
            name_el = n.find('tip_name')
        
        body_el = n.find('body')
        if body_el is None:
            body_el = n.find('desc')
        if body_el is None:
            body_el = n.find('text')
        
        name = name_el.text if name_el is not None and name_el.text else (n.get('name') or n.tag)
        body = body_el.text if body_el is not None and body_el.text else ""
        
        if not body:
            continue
        items_total += 1
        body_lower = body.lower()
        
        for term in suspicious_terms:
            if term in body_lower:
                suspicious_terms[term].append((name, body[:100]))
                
        # Detecção de duplicações
        dup_matches = dup_regex.findall(body)
        for m in dup_matches:
            m_low = m.lower()
            if m_low not in ['dum', 'ha', 'la', 'nham', 'hora', 'pisc']:
                duplicates.append((name, m, body[:100]))
                
    print(f"\n=======================================================")
    print(f"RELATÓRIO: {fname} ({items_total} strings com texto)")
    print(f"=======================================================")
    
    for term, occurrences in suspicious_terms.items():
        if occurrences:
            print(f"  [ALERTA] Termo '{term}': {len(occurrences)} ocorrências")
            for name, snippet in occurrences[:3]:
                print(f"    - {name}: {snippet.strip()}")
                
    if duplicates:
        print(f"  [ALERTA] Palavras duplicadas: {len(duplicates)} ocorrências")
        for name, dup_word, snippet in duplicates[:5]:
            print(f"    - {name} [{dup_word}]: {snippet.strip()}")

def main():
    for fname in TARGET_FILES:
        audit_file(fname)

if __name__ == '__main__':
    main()
