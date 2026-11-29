import os
import sys

_pak_path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.environ.get("AION_CLIENT_DIR", "."), "data", "PC", "PC.pak")
with open(_pak_path, "rb") as f:
    raw = f.read(500)
    print("Raw header:")
    print(" ".join(f"{b:02x}" for b in raw[:64]))
