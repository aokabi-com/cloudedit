"""アプリに埋め込む、オープンソース部品のライセンス表示を作る。

    python3 scripts/make-notices.py

THIRD-PARTY-NOTICES.txt を書き出す（「設定」欄の「ライセンス」から開く）。依存する crate や
Rust を更新したら実行し直す。Windows でも WSL でも動く（WSL では Windows 側の cargo を使う）。

exe に入る部品だけを対象にする（ビルド用・テスト用の依存は除く）。MIT を選べるものは MIT を、
それ以外は crate に入っているライセンス文をすべて載せる。crate に文が入っていないものは、
元のリポジトリから取って packaging/licenses に置いてある。
"""

import html
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "THIRD-PARTY-NOTICES.txt"
TARGET = "x86_64-pc-windows-msvc"
LICENSE_FILE = re.compile(r"(?i)^(licen[sc]e|copying|copyright|notice|unlicense|ofl|ufl)")
# crate の奥に置かれているもの。
NESTED = {
    "aws-lc-sys": ["aws-lc/LICENSE", "aws-lc/third_party/fiat/LICENSE"],
    "ring": [
        "src/polyfill/once_cell/LICENSE-MIT",
        "third_party/fiat/LICENSE",
    ],
    "epaint_default_fonts": [
        "fonts/OFL.txt",
        "fonts/UFL.txt",
        "fonts/emoji-icon-font-mit-license.txt",
    ],
}
EGUI = ["egui-MIT.txt"]
ACCESSKIT = ["accesskit-MIT.txt", "accesskit-chromium.txt"]
# crate に文が入っていないもの（packaging/licenses のファイル名）。
SUPPLIED = {
    **dict.fromkeys(
        ["ecolor", "eframe", "egui", "egui-winit", "egui_glow", "egui_system_font_provider",
         "emath", "epaint", "epaint_default_fonts"], EGUI),
    **dict.fromkeys(["accesskit", "accesskit_consumer", "accesskit_windows"], ACCESSKIT),
    "accesskit_winit": ["accesskit-APACHE.txt"],
    "fluent-langneg": ["fluent-langneg-MIT.txt"],
    "intl_pluralrules": ["intl_pluralrules-MIT.txt"],
    "profiling": ["profiling-MIT.txt"],
}


def tool(name):
    found = shutil.which(name)
    if os.name != "nt":  # WSL
        profile = subprocess.run(["cmd.exe", "/c", "echo %USERPROFILE%"], capture_output=True,
                                 text=True, cwd="/mnt/c").stdout.strip()
        found = str(local(profile) / ".cargo/bin" / f"{name}.exe")
    if not found:
        sys.exit(f"{name} が見つかりません")
    return found


def local(path):
    """cargo が返す Windows のパスを、WSL でも読めるようにする。"""
    m = re.match(r"^([A-Za-z]):[\\/](.*)$", path)
    if os.name == "nt" or not m:
        return Path(path)
    return Path("/mnt") / m[1].lower() / m[2].replace("\\", "/")


def run(*args):
    return subprocess.run(args, capture_output=True, check=True, cwd=ROOT).stdout.decode("utf-8")


def clean(text):
    lines = [line.rstrip() for line in text.replace("\r\n", "\n").replace("\f", "\n").split("\n")]
    return "\n".join(lines).strip("\n")


def shipped_packages():
    meta = json.loads(run(tool("cargo"), "metadata", "--format-version", "1", "--locked",
                          "--filter-platform", TARGET))
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    todo = [i for i, p in packages.items() if p["name"] == "cloudedit" and not p["source"]]
    seen = set()
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        todo += [d["pkg"] for d in nodes[i]["deps"]
                 if any(k["kind"] is None for k in d["dep_kinds"])]
    found = [packages[i] for i in seen if packages[i]["source"]]
    return sorted(found, key=lambda p: (p["name"].lower(), p["version"]))


def mit_is_enough(expression):
    """「A OR MIT」のように、MIT だけを選べる。"""
    return "MIT" in re.split(r" OR |\s*/\s*", expression or "")


def crate_texts(package):
    folder = local(package["manifest_path"]).parent
    files = sorted(f for f in folder.iterdir() if f.is_file() and LICENSE_FILE.match(f.name))
    if mit_is_enough(package["license"]):
        mit = [f for f in files if "mit" in f.name.lower()]
        notices = [f for f in files if re.match(r"(?i)(notice|copyright)", f.name)]
        files = (mit + notices) if mit else files
    files += [folder / n for n in NESTED.get(package["name"], [])]
    files += [ROOT / "packaging/licenses" / n for n in SUPPLIED.get(package["name"], [])]
    if not files:
        sys.exit(f"{package['name']} {package['version']} のライセンス文がありません。"
                 f"{package['repository']} から取って packaging/licenses に置いてください")
    return [clean(f.read_text(encoding="utf-8", errors="replace")) for f in files]


def rust_library():
    """Rust の標準ライブラリと、それに組み込まれている crate。"""
    sysroot = local(run(tool("rustc"), "--print", "sysroot").strip())
    linked = {f.name[3:].rsplit("-", 1)[0]
              for f in (sysroot / "lib/rustlib" / TARGET / "lib").glob("lib*.rlib")}
    page = (sysroot / "share/doc/rust/COPYRIGHT-library.html").read_text(encoding="utf-8")
    entries = []
    for section in page.split("<h3>")[1:]:
        title = html.unescape(re.match(r"[^\w]*(.*?)</h3>", section, re.S)[1])
        name, version = re.match(r"(.+?)-(\d.*)", title).groups()
        if name.replace("-", "_") not in linked:
            continue
        license = html.unescape(re.search(r"<b>License:</b>(.*?)</p>", section, re.S)[1]).strip()
        files = re.findall(r"<code>(.*?)</code></summary>\s*<pre>(.*?)</pre>", section, re.S)
        mit = [f for f in files if "MIT" in f[0].upper()]
        if mit_is_enough(license) and mit:
            files = mit
        entries.append((f"{name} {version}", license, None, [clean(html.unescape(t)) for _, t in files]))
    mit = clean((sysroot / "share/doc/rust/licenses/MIT.txt").read_text(encoding="utf-8"))
    version = run(tool("rustc"), "--version").split()[1]
    rust = "Copyright (c) The Rust Project Developers (see https://thanks.rust-lang.org)\n\n" + mit
    return [(f"Rust standard library {version}", "MIT OR Apache-2.0", "https://www.rust-lang.org", [rust])] + entries


def main():
    entries = [(f"{p['name']} {p['version']}", p["license"], p["repository"], crate_texts(p))
               for p in shipped_packages()]
    entries += rust_library()
    # 同じ文は 1 回だけ載せ、使っている部品を並べる。
    texts, components = {}, []
    for name, license, url, bodies in entries:
        numbers = []
        for body in bodies:
            _, users = texts.setdefault(" ".join(body.split()), (body, []))
            if name not in users:
                users.append(name)
            number = list(texts).index(" ".join(body.split())) + 1
            if number not in numbers:
                numbers.append(number)
        refs = ", ".join(f"[{n}]" for n in numbers)
        components.append(f"{name}\n    {license}  {refs}" + (f"\n    {url}" if url else ""))
    rule = "=" * 78
    out = ["CloudEdit - Third-party notices", "",
           "CloudEdit includes the open source components listed below. The numbers in",
           "brackets refer to the license texts that follow the list.", "", rule,
           "COMPONENTS", rule, "", "\n".join(components), "", rule, "LICENSE TEXTS", rule]
    for n, (body, users) in enumerate(texts.values(), 1):
        out += ["", f"[{n}] " + ", ".join(users), "-" * 78, "", body, ""]
    OUT.write_text("\n".join(out).rstrip() + "\n", encoding="utf-8", newline="\n")
    print(f"{OUT.name}: 部品 {len(entries)}、ライセンス文 {len(texts)}、{OUT.stat().st_size // 1024} KB")


main()
