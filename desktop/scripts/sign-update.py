#!/usr/bin/env python3
"""Sign an explicitly selected SPARK release artifact; never publish or execute it."""
import argparse
import base64
import hashlib
import os
from pathlib import Path
import re
import subprocess
import tempfile

NAMES = {"SPARK-windows-x64.exe", "SPARK-windows-x64-setup.exe", "SPARK-linux-amd64.deb"}
MAX_SIZE = 256 * 1024 * 1024
PUBLIC_KEY = Path(__file__).resolve().parent.parent / "update-public-key.txt"
VERSION = re.compile(r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?")

def sign(version, artifact):
    if not VERSION.fullmatch(version) or any(
        p.isdigit() and len(p) > 1 and p.startswith("0")
        for p in version.partition("-")[2].split(".")
    ):
        raise SystemExit("Expected canonical SemVer without v prefix or build metadata")
    if artifact.name not in NAMES or artifact.is_symlink() or not artifact.is_file():
        raise SystemExit("Unexpected release artifact")
    sidecar = artifact.with_name(artifact.name + ".sig")
    if sidecar.exists() or sidecar.is_symlink():
        raise SystemExit("Existing signature preserved")
    secret = os.environ.pop("SPARK_UPDATE_PRIVATE_KEY", "")
    if not secret:
        raise SystemExit("Signing secret unavailable")
    with tempfile.TemporaryDirectory(prefix="spark-sign-") as temp:
        root = Path(temp)
        private = root / "private.pem"
        fd = os.open(private, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
        with os.fdopen(fd, "w", encoding="ascii", newline="\n") as f:
            f.write(secret.rstrip() + "\n")
        del secret
        public = subprocess.check_output(["openssl", "pkey", "-in", str(private), "-pubout", "-outform", "DER"], stderr=subprocess.DEVNULL)
        expected = base64.b64decode(PUBLIC_KEY.read_text().strip(), validate=True)
        if public != bytes.fromhex("302a300506032b6570032100") + expected:
            raise SystemExit("Signing key does not match embedded public key")
        digest = hashlib.sha256()
        size = 0
        with artifact.open("rb") as f:
            for chunk in iter(lambda: f.read(65536), b""):
                size += len(chunk)
                if size > MAX_SIZE:
                    raise SystemExit("Artifact exceeds size limit")
                digest.update(chunk)
        if not size:
            raise SystemExit("Empty artifact")
        msg = root / "message"
        msg.write_bytes((f"SPARK application update v1\nrepository=Nyx-Asteria/Spark-Desktop\n"
                         f"version={version}\nasset={artifact.name}\nsize={size}\nsha256={digest.hexdigest()}\n").encode("ascii"))
        raw = root / "signature"
        subprocess.run(["openssl", "pkeyutl", "-sign", "-rawin", "-inkey", str(private), "-in", str(msg), "-out", str(raw)], check=True, stderr=subprocess.DEVNULL)
        signature = raw.read_bytes()
        if len(signature) != 64:
            raise SystemExit("Unexpected signature length")
        # Verify signature before writing the public sidecar.
        pub = root / "public.der"
        pub.write_bytes(public)
        subprocess.run(["openssl", "pkeyutl", "-verify", "-rawin", "-pubin", "-keyform", "DER", "-inkey", str(pub), "-in", str(msg), "-sigfile", str(raw)], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        with sidecar.open("xb") as f:
            f.write(base64.b64encode(signature) + b"\n")
    print(f"Signed {artifact.name}")

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("version")
    parser.add_argument("artifact", type=Path)
    args = parser.parse_args()
    sign(args.version, args.artifact)
