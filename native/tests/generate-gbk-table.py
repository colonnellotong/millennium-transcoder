"""Reproduce the native GBK table and verify every pair against Python's codec."""

import json
from pathlib import Path
import re
import struct


root = Path(__file__).resolve().parents[2]
html = (root / "web/转码器.html").read_text(encoding="utf-8")
match = re.search(r'const gbkCharacters = (".*");', html)
if match is None:
    raise SystemExit("Standalone page's GBK mapping was not found.")
characters = json.loads(match.group(1))
assert len(characters) == 126 * 190

for index, character in enumerate(characters):
    trail = index % 190
    pair = bytes([0x81 + index // 190, 0x40 + trail + (trail >= 63)])
    try:
        expected = pair.decode("gbk", errors="strict")
    except UnicodeDecodeError:
        expected = "\0"
    assert character == expected, f"GBK mapping differs at {pair.hex()}."

data = b"".join(struct.pack("<H", ord(character)) for character in characters)
(root / "native/src/gbk-table.bin").write_bytes(data)
print(f"Verified all {len(characters)} GBK pairs; wrote {len(data)} bytes.")
