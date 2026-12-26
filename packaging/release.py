"""Assemble the native Windows package from Cargo outputs and pinned redistributables."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from zipfile import ZIP_DEFLATED, ZipFile


MOONSHOT_SHA256 = "34c116ac915a5f92837eb8f46fc3e67650c3c96d0df014c5ce8ea36ea7a47516"
MOONSHOT_ROOT = "LarpMoreBetter-0.9.0/"
RUNTIME_FILES = {
    "tools/larp_hal.dll",
    "dstorage.dll",
    "dstoragecore.dll",
    "D3D12/D3D12Core.dll",
    "SDL3.dll",
    "msvcp140.dll",
    "vcruntime140.dll",
    "vcruntime140_1.dll",
    "THIRD-PARTY.txt",
}
ROOT = Path(__file__).resolve().parents[1]


def file_hash(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def package(base):
    if file_hash(base) != MOONSHOT_SHA256:
        raise ValueError("Unexpected v0.9.0 Moonshot archive SHA-256")

    commit = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    tag = os.environ.get("RELEASE_TAG") or f"v0.9.0-dev.g{commit[:10]}"
    version = tag.removeprefix("v")
    target = Path(os.environ["CARGO_TARGET_DIR"])
    build = target / os.environ["CARGO_BUILD_TARGET"]
    tools = ROOT / "tools" / "scarlett-gut" / "manifests"
    recomp = ROOT / "crates" / "larp-recomp" / "manifests"
    local = {
        "LICENSE": ROOT / "LICENSE",
        "README.txt": ROOT / "launcher" / "distribution" / "README.txt",
        "larp-launcher.exe": build / "release" / "larp-launcher.exe",
        "tools/larp-convert.exe": build / "release" / "larp-convert.exe",
        "tools/larp-baker.exe": build / "release" / "larp-baker.exe",
        "tools/scarlett-gut.exe": build / "release" / "scarlett-gut.exe",
        "tools/larp-shader-baker.exe": build / "dist" / "larp-shader-baker.exe",
        "tools/larp_runtime.dll": build / "dist" / "larp_runtime.dll",
        "tools/larp_runtime_znver5.dll": build / "release-znver5" / "larp_runtime.dll",
        "tools/sga_157_detours.json": tools / "sga_157_detours.json",
        "tools/cut10_runtime_entry_detours.json": tools / "cut10_runtime_entry_detours.json",
        "tools/cut10c_calls.json": tools / "cut10c_calls.json",
        "tools/cut10c_fixed.json": tools / "cut10c_fixed.json",
        "tools/m6_1_ring_rmw_detours.json": recomp / "m6_1_ring_rmw_detours.json",
        "tools/m6_1b_escaped_rmw_detours.json": recomp / "m6_1b_escaped_rmw_detours.json",
        "tools/m6_2_readbacks_detours.json": tools / "m6_2_readbacks_detours.json",
    }
    for path in local.values():
        if path.suffix == ".exe":
            flag = "--self-test" if path.name == "larp-launcher.exe" else "--version"
            subprocess.run([path, flag], check=True, timeout=120)

    output = target / "release-assets"
    output.mkdir()
    name = f"LarpMoreBetter-{version}"
    archive = output / f"{name}.zip"
    with ZipFile(base) as source, ZipFile(archive, "w", ZIP_DEFLATED) as dest:
        manifest = json.loads(source.read(MOONSHOT_ROOT + "release-manifest.json"))
        manifest.update(version=version, compat_version=tag, commit=commit)
        for component in ("launcher", "runtime", "shader_baker"):
            manifest["components"][component]["commit"] = commit

        # The converter pins the exact HAL and conversion data, not a generic HAL build.
        files = manifest["files"]
        missing = (local.keys() | RUNTIME_FILES) - files.keys()
        if missing:
            raise ValueError(f"Missing release files: {sorted(missing)}")
        for path in sorted(files):
            if path in local:
                data = local[path].read_bytes()
                if path == "README.txt":
                    data = data.replace(b"v0.9.0", tag.encode(), 1)
                if path.endswith(".json") and data != source.read(MOONSHOT_ROOT + path):
                    raise ValueError(f"{path} differs from the pinned HAL package; check line endings")
            elif path in RUNTIME_FILES or (
                path.startswith(("bin/fsr/", "bin/streamline/", "bin/xess/"))
                and path.endswith((".dll", ".txt"))
            ):
                data = source.read(MOONSHOT_ROOT + path)
            else:
                raise ValueError(f"Unexpected upstream file: {path}")
            if not data:
                raise ValueError(f"Empty release file: {path}")
            files[path] = {"sha256": hashlib.sha256(data).hexdigest(), "size": len(data)}
            dest.writestr(f"{name}/{path}", data)
        dest.writestr(f"{name}/release-manifest.json", json.dumps(manifest, indent=2) + "\n")

    with ZipFile(archive) as result:
        bad = result.testzip()
        if bad:
            raise ValueError(f"Corrupt archive entry: {bad}")
    (output / "SHA256SUMS.txt").write_bytes(f"{file_hash(archive)}  {archive.name}\n".encode())


if __name__ == "__main__":
    package(Path(sys.argv[1]))
