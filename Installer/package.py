"""Build and verify the multilingual base ZIP for the offline download builder. No release, site write or game execution."""
import argparse
import json
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path
from build import ENGINE, HERE, ROOT, output, PIN, check, digest, run

SLUG = "the-murder-of-sonic-the-hedgehog"
REPO = f"Master1C8/{SLUG}-localization"
URL = f"https://github.com/{REPO}"


def git(root, *args):
    return run("git", *args, cwd=root, capture=True).strip()


def verify_source():
    check(ROOT == Path.home()/"Desktop"/"The Murder of Sonic the Hedgehog Localization",
          "Use the canonical checkout")
    check(git(ROOT, "remote", "get-url", "origin").removesuffix(".git") == URL, "Unexpected remote")
    commit = git(ROOT, "rev-parse", "HEAD")
    for folder, pin in ((ROOT, commit), (ENGINE, PIN)):
        check(git(folder, "branch", "--show-current") == "main" and
              git(folder, "rev-parse", "HEAD") == pin and not git(folder, "status", "--porcelain"),
              "Expected clean, pinned sources")
    auth = subprocess.run(["gh", "auth", "status", "--hostname", "github.com"], capture_output=True)
    check(auth.returncode == 0 and run("gh", "api", "user", "--jq", ".login", capture=True).strip()
          == "Master1C8", "Check the canonical GitHub account")
    check(run("gh", "repo", "view", REPO, "--json", "visibility", "-q", ".visibility",
              capture=True).strip() == "PUBLIC", "Check repository visibility")
    check(git(ROOT, "ls-remote", "origin", "refs/heads/main").split()[0] == commit,
          "Push the reviewed source before packaging")
    return commit


def inventory(product):
    paths = [product] if product.is_file() else sorted(product.rglob("*"))
    result = {}
    for path in paths:
        check(not path.is_symlink(), "No links in the package")
        if path.is_file():
            result[path.relative_to(product.parent).as_posix()] = digest(path.read_bytes())
    return result


def package(platform):
    commit = verify_source()
    run(sys.executable, "-B", HERE/"build.py", platform)
    check(verify_source() == commit, "Source changed during build")
    mac = platform == "macos"
    out = output(platform)
    product = out/("Murder of Sonic — VN Revival.app" if mac else "VN Revival Sonic Installer.exe")
    plan = json.loads((HERE/f"acceptance-{platform}.json").read_text())
    check(plan["installerRevision"] == out.name, "Installer revision mismatch")
    index = json.loads((ROOT/".build/native"/platform/"index.json").read_text())
    check(plan["locales"] == [row["code"] for row in index["languages"]], "Incorrect page inventory")
    manifest = {"downloadLanguage": "basename-v1", "locales": plan["locales"],
                "schemaVersion": 1, "platform": platform, "gameSlug": SLUG,
                "repositoryUrl": URL, "version": "0.2.1", "installerRevision": plan["installerRevision"],
                "sourceCommit": commit, "sourceTreeClean": True, "engineCommit": PIN}
    name = "vnrevival-release.json"
    expected = inventory(product)
    archive = out/f"Sonic-{platform}-0.2.1-{out.name}-{commit[:12]}.vnr-base.zip"
    check(not archive.exists(), "Preserve the existing archive")
    with tempfile.TemporaryDirectory(dir=out) as stage:
        tmp = Path(stage)/archive.name
        with zipfile.ZipFile(tmp, "x", zipfile.ZIP_DEFLATED, compresslevel=6) as z:
            for path in expected:
                z.write(out/path, path)
            z.writestr(name, json.dumps(manifest, indent=2) + "\n")
        with zipfile.ZipFile(tmp) as z:
            check(len(z.namelist()) == len(expected)+1 and set(z.namelist()) == set(expected) | {name},
                  "Unexpected or duplicate files")
            check(json.loads(z.read(name)) == manifest and
                  all(digest(z.read(path)) == pin for path, pin in expected.items()), "ZIP mismatch")
        extracted = Path(stage)/"extracted"
        run("ditto", "-x", "-k", tmp, extracted)
        check(inventory(extracted/product.name) == expected, "Extraction mismatch")
        if mac:
            run("codesign", "--verify", "--strict", "--all-architectures", extracted/product.name)
        check(tmp.stat().st_size <= 100_000_000, "Review archive size")
        tmp.rename(archive)
    print(json.dumps({"path": str(archive), "size": archive.stat().st_size,
                      "sha256": digest(archive.read_bytes()), **manifest}, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=["macos", "windows"])
    package(parser.parse_args().platform)
