#!/usr/bin/env python3
"""Build SF-Surf.msix (OPC zip + AppxBlockMap) without Windows SDK.
Fill REPLACE_WITH_* in AppxManifest.xml from Partner Center > Product identity
first. Store ID alone is not the package identity. Microsoft re-signs on upload."""
import hashlib, pathlib, zipfile, xml.etree.ElementTree as ET
root=pathlib.Path(__file__).resolve().parent.parent
stage_files=[("SF-Surf.exe",root.parent/"SF-Surf.exe"),("WebView2Loader.dll",root.parent/"WebView2Loader.dll"),
("AppxManifest.xml",root/"msix/AppxManifest.xml")]
stage_files+=[(f"Assets/{p.name}",p) for p in sorted((root/"msix/Assets").glob("*.png"))]
manifest=(root/"msix/AppxManifest.xml").read_text()
if "REPLACE_WITH_" in manifest:
    raise SystemExit("Fill REPLACE_WITH_* identity values from Partner Center first (Product identity page).")
def blockmap(files):
    ns='xmlns="http://schemas.microsoft.com/appx/2010/blockmap"'
    out=[f'<?xml version="1.0" encoding="UTF-8" standalone="no"?><BlockMap {ns} HashMethod="http://www.w3.org/2001/04/xmlenc#sha256">']
    for name,path in files:
        data=path.read_bytes(); out.append(f'<File Name="{name.replace("/","\\\\")}" Size="{len(data)}" LfhSize="0">')
        for i in range(0,max(len(data),1),65536):
            h=hashlib.sha256(data[i:i+65536]).digest()
            import base64; out.append(f'<Block Hash="{base64.b64encode(h).decode()}"/>')
        out.append('</File>')
    out.append('</BlockMap>'); return "".join(out)
ct='<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="exe" ContentType="application/octet-stream"/><Default Extension="dll" ContentType="application/octet-stream"/><Default Extension="png" ContentType="image/png"/><Default Extension="xml" ContentType="application/xml"/></Types>'
out=root.parent/"microsoft-store/SF-Surf.msix"; out.parent.mkdir(exist_ok=True)
with zipfile.ZipFile(out,"w",zipfile.ZIP_DEFLATED) as z:
    z.writestr("[Content_Types].xml",ct)
    for name,path in stage_files: z.write(path,name)
    z.writestr("AppxBlockMap.xml",blockmap(stage_files))
print(out, out.stat().st_size)
