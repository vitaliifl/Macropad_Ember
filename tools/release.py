#!/usr/bin/env python3
"""Signs a release: python tools/release.py --exe MacropadEmber.exe --mac MacropadEmber-mac.zip --uf2 MacropadEmber.uf2 --out dist

The private key comes from the RELEASE_KEY variable or from --key FILE. It never belongs in the repository.
A release candidate (1.3.0-rc.1) gets no latest.json, so programs never offer it as an update.
`python tools/release.py --new-key FILE` makes another key and writes its public half to companion/release.pub.
"""
import argparse, hashlib, json, os, pathlib, re, shutil, sys
from cryptography.hazmat.primitives import serialization as s
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

root = pathlib.Path(__file__).resolve().parent.parent
pub = root / "companion/release.pub"

def public(key):
    return key.public_key().public_bytes(s.Encoding.Raw, s.PublicFormat.Raw).hex()

p = argparse.ArgumentParser()
p.add_argument("--exe", type=pathlib.Path)
p.add_argument("--mac", type=pathlib.Path)
p.add_argument("--uf2", type=pathlib.Path)
p.add_argument("--out", type=pathlib.Path, default=root / "dist")
p.add_argument("--key", type=pathlib.Path)
p.add_argument("--new-key", type=pathlib.Path)
p.add_argument("--check-key", action="store_true", help="only see whether the key fits this repository")
a = p.parse_args()

if a.new_key:
    if a.new_key.exists():
        sys.exit(f"{a.new_key} exists already")
    key = Ed25519PrivateKey.generate()
    a.new_key.write_text(key.private_bytes(s.Encoding.Raw, s.PrivateFormat.Raw, s.NoEncryption()).hex())
    pub.write_text(public(key) + "\n")
    sys.exit("New key written. Programs that are already installed trust only the old one.")
if not a.check_key and not (a.exe and a.mac and a.uf2):
    p.error("--exe, --mac and --uf2 are needed")

text = a.key.read_text() if a.key else os.environ.get("RELEASE_KEY", "")
if not text.strip():
    sys.exit("No key: set RELEASE_KEY or give --key FILE")
try:
    key = Ed25519PrivateKey.from_private_bytes(bytes.fromhex(text.strip()))
except ValueError:
    sys.exit("The key must be 64 hexadecimal digits")
if public(key) != pub.read_text().strip():
    sys.exit("This key doesn't match companion/release.pub, installed programs would refuse the update")
if a.check_key:
    sys.exit(print("The key fits"))

version = re.search(r'^version = "(\d+\.\d+\.\d+(?:-rc\.\d+)?)"', (root / "companion/Cargo.toml").read_text(), re.M)[1]
firmware = int(re.search(r"#define LINK_FIRMWARE (\d+)", (root / "firmware/macropad9/keymaps/vial/link.h").read_text())[1])
a.out.mkdir(parents=True, exist_ok=True)
sums = {}
for name, src in (("MacropadEmber.exe", a.exe), ("MacropadEmber-mac.zip", a.mac), ("MacropadEmber.uf2", a.uf2)):
    shutil.copyfile(src, a.out / name)
    sums[name] = hashlib.sha256(src.read_bytes()).hexdigest()
if "-" in version:
    sys.exit(print(f"v{version}, firmware v{firmware}, a candidate"))
data = json.dumps({"app": version, "app_sha256": sums["MacropadEmber.exe"], "mac_sha256": sums["MacropadEmber-mac.zip"], "firmware": firmware, "firmware_sha256": sums["MacropadEmber.uf2"]}, indent=2).encode()
(a.out / "latest.json").write_bytes(data)
(a.out / "latest.json.sig").write_text(key.sign(data).hex())
print(f"v{version}, firmware v{firmware}")
