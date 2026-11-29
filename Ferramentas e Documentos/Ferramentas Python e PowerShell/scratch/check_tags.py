# -*- coding: utf-8 -*-
import os, sys, re
from xml.etree import ElementTree as ET

sys.stdout.reconfigure(encoding='utf-8')
for fname in ['client_strings_etc.xml', 'stringtable_tip.xml', 'client_strings_bmrestrict.xml']:
    fpath = os.path.join(os.path.join(os.environ.get("AION_REPO_ROOT", os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))), 'Ferramentas e Documentos', 'Client e Coletas', 'Tradução - Português Brasil', 'strings'), fname)
    with open(fpath, 'rb') as f: raw = f.read()
    while raw.startswith(b'\xff\xfe'): raw = raw[2:]
    if raw.startswith(b'\xef\xbb\xbf'): raw = raw[3:]
    try: text = raw.decode('utf-16-le')
    except: text = raw.decode('utf-8', errors='replace')
    text_clean = re.sub(r'<\?xml[^>]*\?>', '<?xml version="1.0" encoding="utf-8"?>', text, count=1)
    root = ET.fromstring(text_clean.encode('utf-8'))
    print(fname, 'root:', root.tag)
    if len(root) > 0:
        c = root[0]
        print('  child[0] tag:', c.tag, 'subs:', [(sub.tag, sub.text[:30] if sub.text else "") for sub in c])
