"""Create 3.3 Windows x64 ZIPs and verify every entry against the local build."""
from pathlib import Path
import hashlib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "build" / "QingFormula-3.3"
LITE = {
    "encoder_model_quantized.onnx": "7a1a0b2152f4b2fc0ab86ca1de47224724e4198ba237f3d75650175427184d12",
    "decoder_model_quantized.onnx": "e13b85a47701d8a45754a92109eea0e064d167808f34b64e3ee4a58d672d106d",
    "decoder_with_past_model_quantized.onnx": "8c872acc11d0d8dbb7a07f1da49942456c5cdd5c2fda90fdea2b56c7a35af8e1",
}

def sha(data):
    return hashlib.sha256(data).hexdigest()

def pack(tag, files):
    path = ROOT / f"QingFormula-3.3.0-Windows-x64-{tag}.zip"
    entries = {"QingFormula-3.3/"+f.relative_to(APP).as_posix(): f for f in files}
    assert all(not k.endswith((".part",".log","checks.js")) for k in entries)
    with zipfile.ZipFile(path,"w",zipfile.ZIP_DEFLATED,compresslevel=5) as z:
        for key, f in entries.items():
            z.write(f,key)
    with zipfile.ZipFile(path) as z:
        assert set(entries)==set(z.namelist())
        for k,f in entries.items():
            assert sha(z.read(k))==sha(f.read_bytes()),k
    print(path.name,len(entries),path.stat().st_size,sha(path.read_bytes()))

if __name__=="__main__":
    files=[APP/name for name in ("轻公式.exe","WebView2Loader.dll","使用说明.txt","QingFormula.Office32.dll","QingFormula.Office64.dll","功能区管理.exe")]
    for folder in ("ui","licenses"):
        for f in sorted((ROOT/folder).rglob("*")):
            if f.is_file() and f.suffix not in (".onnx",".part"):
                built=APP/f.relative_to(ROOT)
                assert sha(built.read_bytes())==sha(f.read_bytes()),f
                files.append(built)
    pack("OnDemand",files)
    lite=APP/"ui"/"ocr"/"lite"
    if lite.exists():
        for name,digest in LITE.items():
            assert sha((lite/name).read_bytes())==digest,name
            files.append(lite/name)
        pack("WithLiteModel",files)
