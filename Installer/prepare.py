"""Convert the two pinned legacy inventories into selected-language resource banks."""
import base64
import gzip
import hashlib
import json
import subprocess
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / ".build" / "native"
PREFIX = "StreamingAssets/VNRevival/"
LOCALES = "zh ru es es-419 pt-BR ja de ko fr tr pl zh-TW it th vi id uk ar cs hu nl fa ro hi fil el bg sr sw he".split()


def check(ok, what):
    if not ok:
        raise ValueError(what)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def prepare(platform):
    pin, = [p for p in json.loads((ROOT / "archival-inputs.json").read_text())["inputs"]
            if p["id"] == platform + "-payload"]
    subprocess.run([sys.executable, "-B", ROOT / "Scripts/restore_archival_inputs.py",
                    "--input", pin["id"]], check=True)
    payload = ROOT / pin["destination"]
    config = json.loads((payload.parent / "PackageConfig.json").read_text())
    manifest = json.loads((payload / "BuildManifest.json").read_text())
    check(config["payloadReady"] and config["steamAppID"] == "2324650" and
          config["steamBuildID"] == "20535215" and config["sourceLocale"] == "en"
          and not manifest["imagesModified"], "Unexpected baseline")
    files = {row["path"]: row for row in config["files"]}
    check(len(files) == len(config["files"]) == 73, "Incomplete shared files")
    check([row["siteLocale"] for row in config["languages"]] == LOCALES == manifest["locales"],
          "Unexpected language inventory")
    blob = bytearray()
    entries = {}

    def add(name, source, expected):
        check(source in pin["files"] and pin["files"][source] == expected, source)
        data = (payload / source).read_bytes()
        check(digest(data) == expected and name not in entries, name)
        packed = zlib.compress(data, 6)
        entries[name] = dict(offset=len(blob), length=len(packed), size=len(data), sha=expected)
        blob.extend(packed)

    assembly = files.pop("Managed/Assembly-CSharp.dll")
    delta, = assembly["artifacts"]
    add("delta", delta["path"], delta["sha256"])
    tool = manifest["deltaTool"]
    add("tool", "Tools/" + tool["name"], tool["sha256"])
    add("license", "Tools/XDELTA-LICENSE", pin["files"]["Tools/XDELTA-LICENSE"])
    for path, row in files.items():
        check(row["originalSHA256"] is None and row["payloadSHA256"] == row["artifactSHA256"], path)
        add(path, row["payloadPath"], row["payloadSHA256"])
    languages = []
    used = set()
    for language in config["languages"]:
        code = language["siteLocale"]
        marker, = language["files"]
        check(language["ready"] and code == language["runtimeCode"] and
              marker["path"] == PREFIX + "active-locale.txt", code)
        add("active/" + code, marker["payloadPath"], marker["payloadSHA256"])
        check((payload / marker["payloadPath"]).read_bytes() == (code + "\n").encode(), code)
        runtime = PREFIX + "Locales/" + code + ".runtime.tsv.gz"
        story = PREFIX + "Locales/" + code + ".story.json.gz"
        with gzip.open(payload / files[runtime]["payloadPath"], "rt", encoding="utf-8-sig") as inp:
            header = inp.readline().rstrip("\r\n").split("\t")
        check(len(header) == 6 and header[:2] == ["VNREVIVAL2", code], code)
        font = PREFIX + "Fonts/" + base64.b64decode(header[4], validate=True).decode()
        check(font in files and story in files and "/" not in font[len(PREFIX + "Fonts/"):], code)
        used.update([runtime, story, font])
        languages.append(dict(code=code, label=language["nativeLanguageName"], font=font))
    check(used | {"Managed/VNRevival.Runtime.dll", PREFIX + "Fonts/OFL-1.1.txt"} == set(files),
          "Unclassified resource")
    target = WORK / platform
    target.mkdir(parents=True, exist_ok=True)
    (target / "Languages.vnr").write_bytes(blob)
    index = dict(entries=entries, languages=languages, original=assembly["originalSHA256"],
                 patched=assembly["payloadSHA256"], bank=digest(blob), platform=platform)
    (target / "index.json").write_text(json.dumps(index, ensure_ascii=False, separators=(",", ":")))
    print(platform, "30 locales,", len(entries), "verified resources,", len(blob), "bytes", digest(blob))


if __name__ == "__main__":
    for name in ("macos", "windows"):
        prepare(name)
