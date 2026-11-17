#!/usr/bin/env python3
"""Xvfb development smoke test. Requires DISPLAY, xdotool and ImageMagick import.
Checks actual pointer interactions, saved assignments, undo and on-demand exit.
Not a substitute for Windows-native acceptance tests.
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

exe=str(Path(sys.argv[1] if len(sys.argv)>1 else "target/debug/orbit").resolve())
screens=Path(sys.argv[2] if len(sys.argv)>2 else "/tmp/orbit-gui-smoke")
screens.mkdir(parents=True,exist_ok=True)

def x(*args):
    return subprocess.check_output(["xdotool",*map(str,args)],text=True).strip()

def click(px,py):
    x("mousemove",px,py,"click",1)
    time.sleep(.15)

with tempfile.TemporaryDirectory(prefix="orbit-gui-") as temp:
    config=Path(temp)/"settings.json"
    env=os.environ.copy();env["ORBIT_CONFIG"]=str(config);env["MESA_SHADER_CACHE_DIR"]=str(Path(temp)/"mesa")
    proc=subprocess.Popen([exe,"--settings"],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
    try:
        deadline=time.monotonic()+15
        window=""
        while time.monotonic()<deadline:
            result=subprocess.run(["xdotool","search","--onlyvisible","--pid",str(proc.pid)],capture_output=True,text=True)
            if result.returncode==0:
                window=result.stdout.splitlines()[0];break
            if proc.poll() is not None:
                raise AssertionError(proc.stderr.read().decode())
            time.sleep(.1)
        assert window,"Native window did not open"
        x("windowmove",window,0,0,"windowfocus",window)
        time.sleep(.3)
        subprocess.run(["import","-window",window,str(screens/"studio.png")],check=True)
        click(140,195)
        x("type","--clearmodifiers","--delay",15,"Generate UUID")
        time.sleep(.15)
        click(150,224)
        click(1090,32)
        def saved_action(index):
            return json.loads(config.read_text())["profiles"][0]["sectors"][index]["action"]
        assert saved_action(0)=="text.uuid","Action-library click was intercepted"
        x("mousemove",150,224,"mousedown",1,"mousemove",180,230,"sleep",.1,"mousemove",400,260,"sleep",.1,"mousemove",710,300,"sleep",.1,"mouseup",1)
        time.sleep(.2)
        click(1090,32)
        assert saved_action(1)=="text.uuid","Radial drop did not assign action"
        click(1100,110)
        click(1090,32)
        assert saved_action(1)=="launch.terminal","Undo did not restore assignment"
        click(1008,32)
        x("key",1)
        time.sleep(.4)
        subprocess.run(["import","-window",window,str(screens/"radial.png")],check=True)
        x("key","Escape")
        assert proc.wait(timeout=5)==0,"Escape did not exit cleanly"
        print("PASS: real window, library click/save, radial drag/drop/save, undo/save, keyboard invocation, Escape exit")
    finally:
        if proc.poll() is None:
            proc.terminate();proc.wait(timeout=5)
