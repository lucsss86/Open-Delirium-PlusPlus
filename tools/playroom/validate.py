"""Validate actual native headless Playroom outputs without any game files."""
import math, os, pathlib, struct, subprocess, sys, tempfile
exe=pathlib.Path(sys.argv[1]).resolve()
env=os.environ.copy()
for k in ("DELIRIUM_CHARACTER","DELIRIUM_NUMBERS","XRT","NM_BUILD","TP","GTAIV_DIR","RDR2_DIR","HORSE_XML","DELIRIUM_SCENE","NM_DUMP"):
    env.pop(k,None)
with tempfile.TemporaryDirectory() as d:
    env.update(XDG_CONFIG_HOME=d,XDG_DATA_HOME=d,APPDATA=d,LOCALAPPDATA=d)
    for stage in ("room","stairs"):
        r=subprocess.run([str(exe),"--headless","180","--stage",stage],cwd=d,env=env,capture_output=True,text=True,timeout=180)
        if r.returncode:
            raise SystemExit(r.stdout[-4000:]+"\n"+r.stderr)
        assert "Open Delirium++ no-game profile" in r.stderr,r.stderr
        frames=[]
        for line in r.stdout.splitlines():
            rows=line.split(" | ")
            if len(rows)!=21:continue
            words=[w for row in rows for w in row.split()]
            if len(words)!=147 or any(len(w)!=8 for w in words):continue
            try: vals=[struct.unpack(">f",bytes.fromhex(w))[0] for w in words]
            except ValueError:continue
            assert all(math.isfinite(x) for x in vals),"nonfinite body transform"
            frames.append(vals)
        assert len(frames)==180,(stage,len(frames),r.stdout[-1000:],r.stderr)
        movement=max(math.dist(f[:3],frames[0][:3]) for f in frames)
        assert movement>0.005,(stage,"no physical motion",movement)
        print(f"PASS {stage}: 180 native frames, 21 bodies, pelvis displacement {movement:.4f} m")
print("PASS standalone Playroom startup and native simulation (no external game assets)")
