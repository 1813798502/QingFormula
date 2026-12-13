"""Pack the verified Rust build. Run from the root with the runtime directory as argv[1]."""
import hashlib
import sys
import zipfile
from pathlib import Path

def digest(stream):
    sha=hashlib.sha256()
    for buf in iter(lambda: stream.read(1024*1024), b""):
        sha.update(buf)
    return sha.hexdigest()

def files(root):
    for path in sorted(root.rglob("*")):
        if path.is_file():
            yield path.relative_to(root).as_posix(),path

def package(full, runtime):
    tag = "Offline" if full else "Lite"
    name = f"QingFormula-3.0.0-Windows-x64-{tag}.zip"
    folder = Path("release")
    assert {p.name for p in folder.iterdir()}=={"ui","licenses","轻公式.exe","WebView2Loader.dll","使用说明.txt"}
    assert not (folder/"ui"/"checks.js").exists()
    mapping = dict(files(folder))
    if full:
        assert (runtime/"msedgewebview2.exe").is_file()
        mapping.update(("WebView2/"+key,path) for key,path in files(runtime))
    prefix="QingFormula-3.0/"
    with zipfile.ZipFile(name,"w",zipfile.ZIP_DEFLATED,compresslevel=5) as z:
        for key,path in mapping.items():
            z.write(path,prefix+key)
    with zipfile.ZipFile(name) as z:
        assert len(z.namelist())==len(mapping)
        for key,path in mapping.items():
            with z.open(prefix+key) as remote,path.open("rb") as local:
                if digest(remote)!=digest(local):
                    raise ValueError(key)
    with open(name,"rb") as f:
        print(name,len(mapping),Path(name).stat().st_size,digest(f),flush=True)

if __name__=="__main__":
    for full in [False,True]:
        package(full,Path(sys.argv[1]))

