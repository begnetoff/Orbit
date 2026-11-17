#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. ./scripts/cloud-env.sh
cargo build --release --locked --target x86_64-pc-windows-gnu
mkdir -p dist/Orbit
cp target/x86_64-pc-windows-gnu/release/orbit.exe README.md LICENSE dist/Orbit/
cp -R docs dist/Orbit/
rm -f dist/Orbit-Portable-x64.zip
(cd dist/Orbit && zip -q -r ../Orbit-Portable-x64.zip .)
orbit_root=$(pwd -P)
makensis -WX -V2 "-DSOURCE_ROOT=$orbit_root" "-DEXE=$orbit_root/target/x86_64-pc-windows-gnu/release/orbit.exe" "-DOUTPUT=$orbit_root/dist/Orbit-Setup-x64.exe" "$orbit_root/packaging/orbit.nsi"
(cd dist && sha256sum Orbit-Portable-x64.zip Orbit-Setup-x64.exe Orbit/orbit.exe > SHA256SUMS.txt)

python3 - <<'PYINFO'
import hashlib,json,subprocess,zipfile
from pathlib import Path
exe=Path("target/x86_64-pc-windows-gnu/release/orbit.exe")
with zipfile.ZipFile("dist/Orbit-Portable-x64.zip") as z:
    assert z.testzip() is None
    assert z.read("orbit.exe")==exe.read_bytes()
    assert "LICENSE" in z.namelist() and "docs/validation.md" in z.namelist()
info={"version":"0.1.0-alpha.1","target":"x86_64-pc-windows-gnu","source_commit":subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip(),"source_dirty":bool(subprocess.check_output(["git","status","--porcelain"])),"rustc":subprocess.check_output(["rustc","--version"],text=True).strip(),"exe_bytes":exe.stat().st_size,"artifacts":{p.name:{"bytes":p.stat().st_size,"sha256":hashlib.sha256(p.read_bytes()).hexdigest()} for p in [Path("dist/Orbit-Portable-x64.zip"),Path("dist/Orbit-Setup-x64.exe"),exe]}}
Path("dist/BUILD-INFO.json").write_text(json.dumps(info,indent=2)+"\n")
print("Verified portable ZIP contents and hashes; build provenance written")
PYINFO
