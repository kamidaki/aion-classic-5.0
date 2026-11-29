import os
import zipfile

src_dir = 'Ferramentas e Documentos/Client e Coletas/Tradução - Português Brasil'
dst_pak = 'Ferramentas e Documentos/Patch final - Client 5.0/l10n/BRA/Data/Data.pak'

print(f"Recompilando {dst_pak}...")
count = 0
with zipfile.ZipFile(dst_pak, 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=6) as z:
    for root, dirs, files in os.walk(src_dir):
        # Sort for deterministic packing
        dirs.sort()
        files.sort()
        for f in files:
            if f.endswith('.md') or f.startswith('.'):
                continue
            full_path = os.path.join(root, f)
            rel_path = os.path.relpath(full_path, src_dir).replace('\\', '/')
            z.write(full_path, rel_path)
            count += 1

print(f"Data.pak recompilado com sucesso: {count} arquivos incluídos. Tamanho: {os.path.getsize(dst_pak) / 1024 / 1024:.2f} MB")
