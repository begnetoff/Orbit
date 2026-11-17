#!/usr/bin/env python3
"""Run against a built orbit executable; no fixture changes inside the repository."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

exe = str(Path(sys.argv[1] if len(sys.argv)>1 else "target/debug/orbit").resolve())
def run(*args, success=True):
    p = subprocess.run([exe,*map(str,args)],capture_output=True,text=True)
    assert (p.returncode == 0) == success, (args,p.returncode,p.stdout,p.stderr)
    return p

with tempfile.TemporaryDirectory(prefix="orbit-cli-") as d:
    root=Path(d)
    source=root/"Документ with spaces.json"
    source.write_text('{"name":"Привет","value":3}',encoding="utf-8")
    before=source.read_bytes()
    formatted=json.loads(run("run","text.json","--file",source).stdout)
    assert not formatted["failures"]
    out=Path(formatted["outputs"][0])
    assert json.loads(out.read_text(encoding="utf-8"))["name"]=="Привет"
    assert out.read_bytes()!=before and source.read_bytes()==before
    first=json.loads(run("run","file.duplicate","--file",source).stdout)
    second=json.loads(run("run","file.duplicate","--file",source).stdout)
    assert first["outputs"]!=second["outputs"]
    sha=json.loads(run("run","file.sha256","--file",source).stdout)
    assert sha["clipboard"]==hashlib.sha256(before).hexdigest()
    run("run","file.delete","--file",source,success=False)
    assert source.exists()
    run("run","text.json","--text","broken",success=False)
    partial=json.loads(run("run","file.duplicate","--file",source,"--file",root,success=False).stdout)
    assert len(partial["outputs"])==1 and len(partial["failures"])==1
    run("run","unknown.action",success=False)
    if os.name=="posix":
        config=root/"settings.json"
        config.write_text(json.dumps({"schema":1,"commands":{"Literal":{"program":"/usr/bin/printf","args":["%s","a b;$(literal)"],"directory":None,"env":{},"timeout_secs":30,"trusted":True}}}))
        os.environ["ORBIT_CONFIG"]=str(config)
        direct=json.loads(run("run","command:Literal","--confirm").stdout)
        assert direct["clipboard"]=="a b;$(literal)"
        run("run","command:Literal",success=False)
    print("PASS: CLI Unicode paths, real JSON conversion, preserved source, collisions, SHA-256, confirmation, partial failure and error exit status")
