"""Build the BeeRoll Screen Recorder Windows installer and its source zip.

Run on Windows after `bun install` and `bun run cap-setup` have fetched the
native libraries into target/:

    python scripts/build-beeroll-windows.py build notices package source

Uses only what a normal build already needs, plus the C# compiler that is part
of Windows (.NET Framework 4). Output goes to ../release beside this checkout.
"""

import hashlib
import os
import re
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

NAME = "BeeRoll Screen Recorder"
REPO = Path(__file__).resolve().parent.parent
APP = REPO / "apps" / "desktop-gpui"
OUT = REPO.parent / "release"
TARGET = REPO / "target"
WINDOWS = APP / "packaging" / "windows"
CSC = Path(os.environ["WINDIR"]) / "Microsoft.NET" / "Framework64" / "v4.0.30319" / "csc.exe"
SETUP = OUT / f"{NAME} Setup.exe"
SOURCE_ZIP = OUT / "BeeRoll-Screen-Recorder-source.zip"


def run(command, **options):
    print(">", " ".join(str(part) for part in command), flush=True)
    subprocess.run([str(part) for part in command], check=True, **options)


def build():
    env = dict(os.environ)
    # Keep this computer's user name and folders out of the shipped program.
    flags = [
        f"--remap-path-prefix={Path.home() / '.cargo'}=cargo",
        f"--remap-path-prefix={REPO.parent}=build",
    ]
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    env.pop("RUSTUP_TOOLCHAIN", None)
    run(["cargo", "build", "--release", "--locked"], cwd=APP, env=env)
    run(["cargo", "build", "--release", "--locked", "-p", "cap-muxer"], cwd=REPO, env=env)
    # The `beeroll` command tool. Echo removal (sonora) needs Rust 1.91+, newer than this folder's pin.
    run(["cargo", "+stable", "build", "--release", "--locked", "-p", "cap"], cwd=REPO, env=env)
    run(["node", REPO / "scripts" / "verify-windows-stack.mjs", APP / "target" / "release" / "cap-gpui.exe"])


CARGO_HOME = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
ZED = REPO.parent / "zed-cap"
RUST_NOTICES = APP / "licenses" / "rust" / "THIRD-PARTY-RUST-NOTICES.txt"
LICENSE_NAMES = re.compile(r"(licen[cs]e|copying|notice|copyright|unlicense)", re.I)


def rust_libraries():
    """{"name version": (spdx, repository, source folder)} for what Windows builds."""
    env = {key: value for key, value in os.environ.items() if key != "RUSTUP_TOOLCHAIN"}
    found = {}
    for cwd, extra in ((APP, []), (REPO, ["-p", "cap-muxer"]), (REPO, ["-p", "cap"])):
        listing = subprocess.check_output(
            ["cargo", "tree", "--locked", "--offline", "--target", "x86_64-pc-windows-msvc",
             "-e", "normal", "--prefix", "none", "-f", "{p}|{l}|{r}", *extra],
            cwd=cwd, env=env, text=True, encoding="utf-8")
        for line in listing.splitlines():
            if not line.strip():
                continue
            package, spdx, repository = line.replace(" (*)", "").split("|")
            name, version = package.split()[:2]
            version = version.lstrip("v")
            where = re.findall(r"\(([^()]*(?:[\\/]|://)[^()]*)\)", package)
            if not where:
                folders = list(CARGO_HOME.glob(f"registry/src/*/{name}-{version}"))
            elif "://" in where[-1]:
                repo_name = where[-1].split("?")[0].split("#")[0].rstrip("/").split("/")[-1]
                revision = where[-1].split("#")[-1][:7]
                folders = [
                    manifest.parent
                    for checkout in CARGO_HOME.glob(f"git/checkouts/{repo_name.removesuffix('.git')}-*/{revision}")
                    for manifest in checkout.rglob("Cargo.toml")
                    if re.search(rf'^name\s*=\s*"{re.escape(name)}"', manifest.read_text("utf-8", "replace"), re.M)
                ]
            else:
                folders = [Path(where[-1])]
            found[f"{name} {version}"] = (spdx, repository, folders[0] if folders else None)
    return found


def license_texts(folder):
    """License files beside the library, or else beside the workspace that holds it."""
    for directory in (folder, *folder.parents):
        if directory in (CARGO_HOME, REPO.parent) or directory.name in ("src", "checkouts"):
            break
        files = [f for f in sorted(directory.iterdir()) if LICENSE_NAMES.match(f.name)]
        files += [f for d in files if d.is_dir() for f in sorted(d.iterdir())]
        files = [f for f in files if f.is_file() and f.suffix not in (".rs", ".toml")]
        if files:
            return [(f.name, f.read_text("utf-8", "replace").replace("\r\n", "\n").strip()) for f in files]
        if (directory / ".git").exists() or directory.parent.name.startswith("index."):
            break
    return []


def notices():
    """Collect the license texts of every Rust library in the Windows program."""
    rows, texts, bare = [], {}, []
    for package, (spdx, repository, folder) in sorted(rust_libraries().items()):
        if folder and folder.is_relative_to(REPO):
            continue  # this project's own crates, covered by LICENSE
        rows.append(f"{package} | {spdx or 'see license text'} | {repository}")
        own = license_texts(folder) if folder else []
        if not own:
            bare.append(package)
        for filename, text in own:
            entry = texts.setdefault(hashlib.sha256(text.encode()).hexdigest(), (text, []))
            entry[1].append(f"{package} ({filename})")
    out = [
        "Rust libraries built into BeeRoll Screen Recorder for Windows",
        f"{len(rows)} libraries. Format: name version | license | home page",
        "", *rows, "",
        f"No license file was shipped with these {len(bare)}; the license named above applies:",
        *bare,
    ]
    for text, users in texts.values():
        out += ["", "=" * 78, "Applies to: " + ", ".join(users), "=" * 78, "", text]
    RUST_NOTICES.parent.mkdir(parents=True, exist_ok=True)
    RUST_NOTICES.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
    print(f"notices: {len(rows)} libraries, {len(texts)} license texts, {len(bare)} without a file")


def extra_sources():
    """(file, path in the source zip) for GPL-family code that lives outside this folder."""
    prefix = "BeeRoll-Screen-Recorder-source/third-party-source"
    revision = subprocess.check_output(["git", "-C", str(ZED), "rev-parse", "HEAD"], text=True).strip()[:8]
    for entry in sorted(ZED.iterdir()):
        # The patched GPUI base: its crates and license files, not the editor's art.
        if entry.name == "crates" or (entry.is_file() and entry.name.startswith(("Cargo.", "LICENSE", "rust-toolchain"))):
            for file in sorted([entry] if entry.is_file() else entry.rglob("*")):
                if file.is_file() and "target" not in file.parts:
                    yield file, f"{prefix}/zed-gpui-{revision}/{file.relative_to(ZED).as_posix()}"
    # FFmpeg 7.1 + x264 + x265 source archives and the version list (GPL v3 duty).
    ffmpeg_source = REPO.parent / "ffmpeg-source"
    assert (ffmpeg_source / "ffmpeg-7.1.tar.xz").is_file(), "ffmpeg source missing"
    for file in sorted(ffmpeg_source.iterdir()):
        yield file, f"{prefix}/ffmpeg/{file.name}"
    for package, (spdx, _, folder) in sorted(rust_libraries().items()):
        if folder and "GPL" in spdx and " OR " not in spdx and folder.is_relative_to(CARGO_HOME):
            name = package.replace(" ", "-")
            for file in sorted(folder.rglob("*")):
                if file.is_file():
                    yield file, f"{prefix}/{name}/{file.relative_to(folder).as_posix()}"


def payload_files():
    """(file on this computer, path inside the install folder)"""
    yield APP / "target" / "release" / "cap-gpui.exe", f"{NAME}.exe"
    yield TARGET / "release" / "cap-muxer.exe", "cap-muxer.exe"
    yield TARGET / "release" / "beeroll.exe", "beeroll.exe"
    for folder in ("ffmpeg/bin", "native-deps/dxc", "native-deps/onnxruntime/lib", "native-deps/vcruntime"):
        found = sorted((TARGET / folder).glob("*.dll"))
        assert found, f"no libraries in target/{folder}"
        for dll in found:
            yield dll, dll.name
    for file in sorted(APP.glob("assets/backgrounds/*/*")):
        if file.is_file():
            yield file, file.relative_to(APP).as_posix()
    yield REPO / "LICENSE", "LICENSE.txt"
    yield REPO / "NOTICE-BEEROLL.md", "NOTICE-BeeRoll.txt"
    yield REPO / "licenses" / "LICENSE-MIT", "licenses/LICENSE-MIT.txt"
    yield TARGET / "ffmpeg" / "LICENSE", "licenses/ffmpeg/LICENSE.txt"
    yield TARGET / "ffmpeg" / "README.txt", "licenses/ffmpeg/README.txt"
    for file in sorted((TARGET / "native-deps" / "dxc").glob("LICENSE-*.txt")):
        yield file, f"licenses/dxc/{file.name}"
    for folder in sorted((APP / "licenses").iterdir()):
        for file in sorted(folder.iterdir()):
            yield file, f"licenses/{folder.name}/{file.name}"


def compile_setup(output, payload=None):
    command = [
        CSC, "/nologo", "/target:winexe", "/optimize+", f"/out:{output}",
        f"/win32icon:{APP / 'icons' / 'icon.ico'}",
        f"/win32manifest:{WINDOWS / 'beeroll-setup.manifest'}",
        "/r:System.Windows.Forms.dll", "/r:System.Drawing.dll",
        "/r:System.IO.Compression.dll", "/r:System.IO.Compression.FileSystem.dll",
    ]
    if payload:
        command.append(f"/resource:{payload},payload.zip")
    run(command + [WINDOWS / "beeroll-setup.cs"])


def package():
    OUT.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as scratch:
        scratch = Path(scratch)
        uninstaller = scratch / "Uninstall.exe"
        compile_setup(uninstaller)
        payload = scratch / "payload.zip"
        with zipfile.ZipFile(payload, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
            for source, inside in payload_files():
                archive.write(source, inside)
            for folder, pattern, members in (
                ("onnxruntime", "microsoft.ml.onnxruntime.directml.*.zip", ("LICENSE", "ThirdPartyNotices.txt")),
                ("directml", "microsoft.ai.directml.*.zip",
                 ("LICENSE.txt", "LICENSE-CODE.txt", "ThirdPartyNotices.txt")),
            ):
                with zipfile.ZipFile(next(TARGET.glob(pattern))) as package_zip:
                    for member in members:
                        name = member if member.endswith(".txt") else member + ".txt"
                        archive.writestr(f"licenses/{folder}/{name}", package_zip.read(member))
            archive.write(uninstaller, "Uninstall.exe")
        compile_setup(SETUP, payload)
    print(f"installer: {SETUP} ({SETUP.stat().st_size / 1048576:.1f} MB)")


def source():
    """Zip the working tree as it is now, without committing anything."""
    OUT.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as scratch:
        index = Path(scratch) / "index"
        shutil.copyfile(REPO / ".git" / "index", index)
        env = dict(os.environ, GIT_INDEX_FILE=str(index))
        git = ["git", "-C", REPO, "-c", "core.autocrlf=false"]
        run(git + ["add", "-A"], env=env)
        tree = subprocess.check_output(
            [str(part) for part in git + ["write-tree"]], env=env, text=True
        ).strip()
        run(git + ["archive", "--format=zip", "--prefix=BeeRoll-Screen-Recorder-source/",
                   f"--output={SOURCE_ZIP}", tree], env=env)
    with zipfile.ZipFile(SOURCE_ZIP, "a", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for file, inside in extra_sources():
            archive.write(file, inside)
    print(f"source zip: {SOURCE_ZIP} ({SOURCE_ZIP.stat().st_size / 1048576:.1f} MB)")


if __name__ == "__main__":
    steps = {"build": build, "notices": notices, "package": package, "source": source}
    chosen = sys.argv[1:] or list(steps)
    for step in chosen:
        steps[step]()
