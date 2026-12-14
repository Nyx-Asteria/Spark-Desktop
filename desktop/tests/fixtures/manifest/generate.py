#!/usr/bin/env python3
"""Generate inert offline artwork and ZIP fixtures; never install on a head unit."""
import json
import struct
import zlib
import zipfile
import io
from pathlib import Path

ROOT = Path(__file__).resolve().parent
def png(width, height, index):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    pixels = b"".join(b"\0" + b"".join(bytes(((x*255//width+index*23)%256, (y*255//height+index*41)%256, ((x//32+y//32+index)%2)*180+40)) for x in range(width)) for y in range(height))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width,height,8,2,0,0,0)) + chunk(b"IDAT",zlib.compress(pixels)) + chunk(b"IEND",b"")

def archive(entries):
    out = io.BytesIO()
    with zipfile.ZipFile(out,"w",zipfile.ZIP_DEFLATED) as z:
        for name,data in entries.items():
            info=zipfile.ZipInfo(name,(2020,1,1,0,0,0))
            info.compress_type=zipfile.ZIP_DEFLATED
            z.writestr(info,data)
    return out.getvalue()

def package(identity, version, material=False):
    entries={"mod.json":json.dumps({"id":identity,"name":"INERT TEST FIXTURE","version":version,"hmgapi":"*","authors":["Fixture"]})}
    if material:
        entries.update({"META-HMGAPI/manifest.json":"{}","META-HMGAPI/signature":"INVALID TEST MATERIAL - NOT A SIGNATURE"})
    return archive(entries)

def main():
    art=ROOT/"art"; art.mkdir(exist_ok=True)
    for name,w,h,i in [("icon",256,256,10),("tile",600,200,11)]+[(f"preview_{i}",960,360,i) for i in range(10)]:
        (art/f"{name}.png").write_bytes(png(w,h,i))
    releases=ROOT/"releases"
    for version in ("1.0.0","1.1.0-rc.1"):
        out=releases/version;out.mkdir(parents=True,exist_ok=True)
        (out/f"ui-{version}.zip").write_bytes(package("fixture-ui-internal",version,version=="1.1.0-rc.1"))
        (out/f"bundle-{version}.zip").write_bytes(archive({"core.zip":package("fixture-core",version),"nested/addon.zip":package("fixture-addon",version)}))
        (out/f"wrapper-{version}.zip").write_bytes(archive({"wrapper.zip":package("fixture-wrapper",version)}))
    print("Generated inert artwork and archives. Never deploy to vehicle.")
if __name__=="__main__":
    main()
