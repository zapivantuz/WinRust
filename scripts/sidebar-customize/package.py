"""A single offline CMD installer: embeds the built binary, no extra files or network."""
from pathlib import Path
import base64
import gzip
import hashlib


root = Path(__file__).resolve().parents[2]
exe = (root / "target/release/rust-explorer.exe").read_bytes()
assert exe[:2] == b"MZ", "Missing Windows executable"
digest = hashlib.sha256(exe).hexdigest().upper()
template = (Path(__file__).parent / "Install-Sidebar.template.cmd").read_text(encoding="ascii")
assert template.count("__SHA256__") == 1
compressed = gzip.compress(exe, compresslevel=9, mtime=0)
payload = base64.b64encode(compressed).decode("ascii")
out = root / "dist/Install-WinRust-Sidebar.cmd"
out.parent.mkdir(exist_ok=True)
text = template.replace("__SHA256__", digest) + "\n".join((payload[i:i + 120] for i in range(0, len(payload), 120))) + "\n"
out.write_bytes(text.replace("\n", "\r\n").encode("ascii"))
raw = out.read_bytes().split(b"\r\n:WR_PAYLOAD_BEGIN\r\n", 1)[1]
assert hashlib.sha256(gzip.decompress(base64.b64decode(raw))).hexdigest().upper() == digest
print(f"{out.name}: {out.stat().st_size} bytes, embedded SHA256 {digest}")
