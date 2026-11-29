# -*- coding: utf-8 -*-
"""
Auditoria Forense de Strings de UI e Mensagens do Aion Classic 5.0 PT-BR
"""
import os
import sys
import re
from xml.etree import ElementTree as ET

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
        return None, 0, ""
    with open(fpath, 'rb') as f:
        raw = f.read()
    bom_count = 0
    while raw.startswith(b'\xff\xfe'):
        bom_count += 1
        raw = raw[2:]
    if raw.startswith(b'\xef\xbb\xbf'):
        bom_count += 1
        raw = raw[3:]
        text = raw.decode('utf-8', errors='replace')
    else:
        try:
            text = raw.decode('utf-16-le')
        except:
            text = raw.decode('utf-8', errors='replace')
    
    # Remove ou substitui a declaracao para parsing em memoria
    text_for_parse = re.sub(r'<\?xml[^>]*\?>', '<?xml version="1.0" encoding="utf-8"?>', text, count=1)
    root = ET.fromstring(text_for_parse.encode('utf-8'))
    return root, bom_count, text

def main():
    print("=" * 70)
    print("INSPEÇÃO DOS ARQUIVOS DE UI / MSG / ETC")
    print("=" * 70)
    
    total_strings = 0
    for fname in TARGET_FILES:
        root, bom_count, raw_text = load_file(fname)
        if root is None:
            continue
        strings = root.findall('.//string')
        if not strings:
            strings = root.findall('.//tip')
        if not strings:
            strings = list(root)
        count = len(strings)
        total_strings += count
        print(f"{fname:<30}: {count:>6} strings | BOMs detectados: {bom_count}")
    
    print("-" * 70)
    print(f"TOTAL DE STRINGS DE UI/MENSAGENS: {total_strings}")
    print("=" * 70)

if __name__ == '__main__':
    main()
