"""Build native development artifacts. No game launch, release ZIP or upload."""
import argparse
import hashlib
import json
import os
import plistlib
import re
import shutil
import subprocess
import tempfile
from pathlib import Path
from prepare import ROOT, WORK, prepare, check, digest

HERE = ROOT / "Installer"
ENGINE = ROOT.parent / "VNRevival-Installer"
PIN = "fd35d78ee14824ced7a566a4b5dd8455c564345e"
WIN = "x86_64-pc-windows-gnu"
TARGET = ROOT / ".build/sonic-rust"
ENV = dict(os.environ, MACOSX_DEPLOYMENT_TARGET="14.0", CARGO_TARGET_DIR=str(TARGET))


def output(platform):
    return ROOT / "dist/native" / ("r6" if platform == "windows" else "r8")


def run(*args, cwd=HERE, capture=False):
    return subprocess.run(args, cwd=cwd, env=ENV, text=True, check=True,
                          stdout=subprocess.PIPE if capture else None).stdout


def verify_inputs(platform):
    data = WORK / platform
    index = json.loads((data / "index.json").read_text())
    bank = data / "Languages.vnr"
    check(index["platform"] == platform and index["bank"] == digest(bank.read_bytes()),
          "Resource digest mismatch")
    return bank


def windows(stage):
    bank = verify_inputs("windows")
    with tempfile.TemporaryDirectory(dir=WORK) as tmp:
        tmp = Path(tmp)
        run("sips", "-s", "format", "png", ROOT/"App/App.icns", "--out", tmp/"Game.png")
        run("magick", tmp/"Game.png", "-define", "icon:auto-resize=256,128,64,48,32,16", tmp/"Game.ico")
        for name in ("globe", "discord", "telegram", "mail", "github", "steam"):
            run("magick", "-background", "none", "-density", "192", HERE/"icons"/(name+".svg"),
                "-define", "icon:auto-resize=96,72,64,56,48,40,36,32,28,24,20,18,17,16", tmp/(name+".ico"))
        shutil.copyfile(HERE/"Windows.rc", tmp/"Installer.rc")
        manifest = (ROOT/"Windows/Installer.manifest").read_text().replace(
            "</assembly>", """<application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
<dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
<longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
</windowsSettings></application></assembly>""")
        (tmp/"Installer.manifest").write_text(manifest)
        shutil.copyfile(bank, tmp/"Languages.vnr")
        run("x86_64-w64-mingw32-windres", "Installer.rc", "-O", "coff", "-o", "installer.o", cwd=tmp)
        run("cargo", "rustc", "--locked", "--release", "--target", WIN, "--bin", "sonic-installer",
            "--", "-C", "link-arg="+str(tmp/"installer.o"))
    exe = stage/"VN Revival Sonic Installer.exe"
    shutil.copyfile(TARGET/WIN/"release/sonic-installer.exe", exe)
    pe = run("x86_64-w64-mingw32-objdump", "-p", exe, capture=True)
    check("file format pei-x86-64" in pe and "(Windows GUI)" in pe, "Expected a Windows GUI EXE")
    imports = set(re.findall(r"DLL Name:\s+(\S+)", pe.lower(), re.I))
    allowed = set("kernel32 user32 ntdll gdi32 ole32 oleaut32 advapi32 shell32 comdlg32 comctl32 "
                  "winhttp bcrypt bcryptprimitives ws2_32 msvcrt userenv combase ucrtbase shlwapi".split())
    check(imports and all(name.startswith("api-ms-win-") or name.removesuffix(".dll") in allowed
                          for name in imports), f"Review PE dependencies {sorted(imports)}")
    binary = exe.read_bytes()
    check(bank.read_bytes() in binary and manifest.encode() in binary and
          "Download Update".encode("utf-16le") in binary, "Missing Windows resources")
    check(b"install.ps1" not in binary, "Legacy installer reference")
    print("PE imports", sorted(imports))
    return exe


def macos_icons(dest):
    dest.mkdir()
    for name in ("discord", "telegram", "mail", "github"):
        run("magick", "-background", "none", "-density", "192", HERE/"icons"/(name+".svg"),
            "-resize", "54x54", "PNG32:" + str(dest/(name+".png")))


def macos(stage):
    bank = verify_inputs("macos")
    bundle = stage/"Murder of Sonic — VN Revival.app"
    contents = bundle/"Contents"
    assets = contents/"Resources"
    assets.mkdir(parents=True)
    (contents/"MacOS").mkdir()
    info = plistlib.loads((ROOT/"App/Info.plist").read_bytes())
    info.update(CFBundleDevelopmentRegion="en", CFBundleVersion="208",
                CFBundleIdentifier="fun.vnrevival.sonic.native")
    (contents/"Info.plist").write_bytes(plistlib.dumps(info))
    dest = contents/"MacOS"/info["CFBundleExecutable"]
    slices = []
    for arch, target in (("arm64", "aarch64-apple-darwin"), ("x86_64", "x86_64-apple-darwin")):
        run("cargo", "build", "--locked", "--release", "--lib", "--target", target)
        library = TARGET/target/"release/libsonic_installer.a"
        output = WORK/"macos"/arch
        run("xcrun", "swiftc", "-Osize", "-parse-as-library", "-target", arch+"-apple-macosx14.0",
            "-import-objc-header", HERE/"Bridge.h", HERE/"Sonic.swift", library,
            "-Xlinker", "-dead_strip", "-o", output)
        slices.append(output)
    run("xcrun", "lipo", "-create", *slices, "-output", dest)
    check(set(run("xcrun", "lipo", "-archs", dest, capture=True).split()) == {"arm64", "x86_64"},
          "Missing macOS architecture")
    shutil.copyfile(ROOT/"App/App.icns", assets/"App.icns")
    macos_icons(assets/"InstallerIcons")
    shutil.copyfile(bank, assets/bank.name)
    run("codesign", "--force", "--sign", "-", bundle)
    run("codesign", "--verify", "--all-architectures", "--strict", bundle)
    for line in run("otool", "-arch", "all", "-L", dest, capture=True).splitlines():
        if " (compatibility version" in line:
            check(line.strip().startswith(("/System/Library/", "/usr/lib/")), line)
    check(digest((assets/bank.name).read_bytes()) == digest(bank.read_bytes()), "Missing macOS payload")
    return bundle


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("platform", choices=["windows", "macos", "all"], default="all", nargs="?")
    args = ap.parse_args()
    check(run("git", "rev-parse", "HEAD", cwd=ENGINE, capture=True).strip() == PIN and
          not run("git", "status", "--porcelain", cwd=ENGINE, capture=True), "Expected a clean pinned engine")
    for name, build in [("windows", windows), ("macos", macos)]:
        if args.platform not in ("all", name):
            continue
        out = output(name)
        out.mkdir(parents=True, exist_ok=True)
        prepare(name)
        with tempfile.TemporaryDirectory(dir=out) as tmp:
            stage = Path(tmp)
            product = build(stage)
            size = product.stat().st_size if product.is_file() else sum(
                p.stat().st_size for p in product.rglob("*") if p.is_file())
            check(size < 100_000_000, "Review installer size")
            dest = out/product.name
            if dest.exists() and dest.is_dir():
                check(not dest.is_symlink() and plistlib.loads((dest/"Contents/Info.plist").read_bytes())
                      ["CFBundleIdentifier"] == "fun.vnrevival.sonic.native", "Unrecognized bundle")
                dest.rename(stage/"previous.app")
            try:
                product.replace(dest)
            except OSError:
                if (stage/"previous.app").exists():
                    (stage/"previous.app").rename(dest)
                raise
            print(dest, size, "bytes")


if __name__ == "__main__":
    main()
