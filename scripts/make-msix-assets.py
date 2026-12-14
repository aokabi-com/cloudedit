"""MSIX パッケージのロゴ（PNG）を、exe に埋め込んでいるアイコン（.ico）から作る。

    uv run --with pillow python scripts/make-msix-assets.py

packaging/assets/*.png を書き出す。アイコンを変えたら（scripts/make-file-icons.py のあとに）
もう一度実行する。

- アプリ: Square44x44Logo（タスクバー・スタートメニューの一覧）、Square150x150Logo（スタートの
  タイル）、StoreLogo
- 関連付けたファイルの種類: file-<種類>（エクスプローラーのアイコン）

ファイル名の修飾子（scale-200、targetsize-16 など）は、パッケージを作るときに makepri が
resources.pri にまとめ、Windows が表示する大きさに合うものを選ぶ。
.ico に同じ大きさの画像があればそれを使い（小さいサイズ用に描き分けてある）、なければ
いちばん大きい画像を縮小する。
"""

from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "crates" / "app" / "assets"
OUT = ROOT / "packaging" / "assets"

# タスクバーなどで使われる、プレートなし（altform-unplated）の大きさ。
TARGET_SIZES = [16, 24, 32, 48, 256]
FILE_KINDS = ["document", "spreadsheet", "presentation", "csv", "tsv"]


def frame(ico: Path, size: int) -> Image.Image:
    img = Image.open(ico)
    if (size, size) in img.info.get("sizes", set()):
        return img.ico.getimage((size, size)).convert("RGBA")
    largest = img.ico.getimage(max(img.info["sizes"])).convert("RGBA")
    return largest.resize((size, size), Image.Resampling.LANCZOS)


def save(img: Image.Image, name: str) -> None:
    img.save(OUT / name, optimize=True)


def square44(ico: Path, base: str) -> None:
    """一覧用の小さいロゴ。scale と targetsize（プレートあり・なし）を出す。"""
    for scale, size in [(100, 44), (200, 88)]:
        save(frame(ico, size), f"{base}.scale-{scale}.png")
    for size in TARGET_SIZES:
        img = frame(ico, size)
        save(img, f"{base}.targetsize-{size}.png")
        save(img, f"{base}.targetsize-{size}_altform-unplated.png")


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for old in OUT.glob("*.png"):
        old.unlink()

    app = ICONS / "icon.ico"
    square44(app, "Square44x44Logo")
    for scale, size in [(100, 150), (200, 300)]:
        # タイルの中に余白を取り、アイコンは 6 割の大きさで中央に置く。
        tile = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        inner = round(size * 0.6)
        tile.alpha_composite(frame(app, inner), ((size - inner) // 2, (size - inner) // 2))
        save(tile, f"Square150x150Logo.scale-{scale}.png")
    for scale, size in [(100, 50), (200, 100)]:
        save(frame(app, size), f"StoreLogo.scale-{scale}.png")

    for kind in FILE_KINDS:
        square44(ICONS / f"file-{kind}.ico", f"file-{kind}")

    print(f"{len(list(OUT.glob('*.png')))} 個の PNG を {OUT} に書き出しました")


if __name__ == "__main__":
    main()
