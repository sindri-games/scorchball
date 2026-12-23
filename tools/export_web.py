"""Build the Pages site with one WebAssembly host and device-specific scenes."""
import argparse
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def export(source, target, args):
    subprocess.run(["sindri-export", str(source), str(target), "--base", args.base,
                    "--build-id", args.build_id], check=True)


def mobile_project(source):
    shutil.copytree(ROOT / "assets", source / "assets")
    shutil.copy(ROOT / "sindri.toml", source)
    scene = source / "assets/scorchball.scene"
    data = json.loads(scene.read_text())
    match = next(e for e in data["entities"] if e["id"] == "match")
    match["components"]["sindri.script"]["properties"]["mobile"] = True
    scene.write_text(json.dumps(data, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("out", type=Path)
    parser.add_argument("--base", default="/")
    parser.add_argument("--build-id", default="dev")
    args = parser.parse_args()
    export(ROOT, args.out, args)
    with tempfile.TemporaryDirectory() as tmp:
        mobile_project(Path(tmp))
        export(Path(tmp), Path(tmp) / "dist", args)
        shutil.copytree(Path(tmp) / "dist/assets", args.out / "mobile/assets", dirs_exist_ok=True)

    # Keep the player URL shared. Only the asset loader follows the mobile base.
    index = args.out / "index.html"
    html = index.read_text()
    marker = '<script type="module">'
    if html.count(marker) != 1 or html.count('"./pkg/') != 2:
        raise RuntimeError("Check the Sindri host template before installing the mobile layout")
    html = html.replace('"./pkg/', '"' + args.base + 'pkg/')
    html = html.replace(marker, (ROOT / "tools/mobile.html").read_text() + marker)
    index.write_text(html)


if __name__ == "__main__":
    main()
