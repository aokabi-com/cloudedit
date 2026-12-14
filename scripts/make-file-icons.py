"""関連付けたファイルのアイコン（文書・表計算・プレゼン・CSV・TSV）を作る。

    uv run --with pillow python scripts/make-file-icons.py

crates/app/assets/file-*.ico を書き出す（exe に埋め込まれる）。

デザイン: 種類の色の角丸タイルに白い図柄（アプリのアイコンと同じ形）。
CSV・TSV は表計算と同じ表の図柄を灰色のタイルに描く（書式のない表、という意味）。
小さいサイズで潰れないよう、直線は整数のピクセルに揃えてから 4 倍で描いて縮小する
（直線はくっきり、曲線だけがなめらかになる）。
"""

from pathlib import Path

from PIL import Image, ImageDraw

SIZES = [16, 20, 24, 32, 40, 48, 64, 256]
SS = 4  # 縮小前の倍率
OUT = Path(__file__).resolve().parent.parent / "crates" / "app" / "assets"

WHITE = (255, 255, 255, 255)

# 上と下のグラデーションの色。Office の色（青・緑・橙赤）と見分けがつくよう、色合いをずらしている。
COLORS = {
    "document": ((60, 128, 245, 255), (36, 92, 214, 255)),
    "spreadsheet": ((24, 168, 150, 255), (12, 128, 118, 255)),
    "presentation": ((246, 158, 52, 255), (222, 112, 24, 255)),
    "csv": ((112, 128, 150, 255), (74, 88, 110, 255)),
    "tsv": ((112, 128, 150, 255), (74, 88, 110, 255)),  # CSV と同じアイコン
}

class Canvas:
    """目標サイズのピクセル単位で描く。"""

    def __init__(self, size):
        self.s = size
        self.img = Image.new("RGBA", (size * SS, size * SS), (0, 0, 0, 0))
        self.draw = ImageDraw.Draw(self.img)

    @staticmethod
    def box(x0, y0, x1, y1):
        return [round(x0 * SS), round(y0 * SS), round(x1 * SS) - 1, round(y1 * SS) - 1]

    def rect(self, x0, y0, x1, y1, fill=WHITE):
        """[x0, x1) × [y0, y1) を塗る。"""
        if x1 > x0 and y1 > y0:
            self.draw.rectangle(self.box(x0, y0, x1, y1), fill=fill)

    def pie(self, cx, cy, r, start, end, fill=WHITE):
        self.draw.pieslice(
            [(cx - r) * SS, (cy - r) * SS, (cx + r) * SS, (cy + r) * SS], start, end, fill=fill
        )

    def gradient(self, mask, top, bottom):
        """mask（4 倍の大きさの L 画像）の形に、縦のグラデーションを塗る。"""
        h = mask.height
        column = Image.new("RGBA", (1, h))
        for y in range(h):
            k = y / max(1, h - 1)
            column.putpixel((0, y), tuple(round(a + (b - a) * k) for a, b in zip(top, bottom)))
        self.img.paste(column.resize(mask.size), (0, 0), mask)

    def result(self):
        return self.img.reduce(SS)


def stroke(s):
    """図柄の線の太さ。"""
    return max(1, round(s / 24))


def margin(s):
    return 1 if s <= 24 else round(s * 0.06)


def glyph_box(s):
    """白い図柄を描く範囲（左, 上, 右, 下）。"""
    p = {16: 3, 20: 4, 24: 5}.get(s, round(s * 0.22))
    return p, p, s - p, s - p


# ---- 図柄 --------------------------------------------------------------


def draw_lines(c, box):
    """文書: 横線。最後の行は短い。"""
    x0, y0, x1, y1 = box
    s = c.s
    w = stroke(s) if s < 48 else round(s / 18)
    gap = w + (1 if s < 24 else max(2, round(s / 14)))
    rows = list(range(y0, y1 - w + 1, gap))[:5]
    for i, y in enumerate(rows):
        end = x1 if i < len(rows) - 1 else x0 + round((x1 - x0) * 0.6)
        c.rect(x0, y, end, y + w)


def draw_grid(c, box):
    """表計算: 見出しの行を塗った表。"""
    x0, y0, x1, y1 = box
    s = c.s
    w = stroke(s) if s < 48 else round(s / 28)
    cols = 2 if s < 24 else 3
    rows = 3
    xs = [x0 + round((x1 - w - x0) * i / cols) for i in range(cols + 1)]
    ys = [y0 + round((y1 - w - y0) * i / rows) for i in range(rows + 1)]
    c.rect(x0, y0, x1, ys[1] + w)
    for x in xs:
        c.rect(x, y0, x + w, y1)
    for y in ys:
        c.rect(x0, y, x1, y + w)


def draw_slide(c, box):
    """プレゼン: 横長の枠と、その中の円グラフと横線。"""
    x0, y0, x1, y1 = box
    s = c.s
    w = stroke(s) if s < 48 else round(s / 28)
    h = min(y1 - y0, round((x1 - x0) * 0.75))
    y0 = round((y0 + y1 - h) / 2)
    y1 = y0 + h
    c.rect(x0, y0, x1, y0 + w)
    c.rect(x0, y1 - w, x1, y1)
    c.rect(x0, y0, x0 + w, y1)
    c.rect(x1 - w, y0, x1, y1)
    cy = (y0 + y1) / 2
    if s < 20:
        # 16px は横線 1 本だけ
        c.rect(x0 + 2, round(cy) - 1, x1 - 2, round(cy))
        return
    r = (h - 2 * w) * 0.3
    cx = x0 + (x1 - x0) * 0.36
    c.pie(cx, cy, r, 0, 270)
    c.pie(cx + r * 0.15, cy - r * 0.15, r, 270, 360)
    tx = round(cx + r + max(1, s * 0.05))
    tx1 = x1 - w - max(1, round(s * 0.05))
    if tx1 > tx:
        for k in (-1, 1):
            ty = round(cy + k * r * 0.5 - w / 2)
            c.rect(tx, ty, tx1, ty + w)


# ---- 組み立て ----------------------------------------------------------


def render(kind, s):
    c = Canvas(s)
    top, bottom = COLORS[kind]
    m = margin(s)
    mask = Image.new("L", c.img.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        c.box(m, m, s - m, s - m), radius=max(2, s * 0.2) * SS, fill=255
    )
    c.gradient(mask, top, bottom)

    box = glyph_box(s)
    if kind == "document":
        draw_lines(c, box)
    elif kind == "presentation":
        draw_slide(c, box)
    else:
        draw_grid(c, box)  # 表計算・CSV・TSV
    return c.result()


def main():
    for kind in COLORS:
        images = [render(kind, s) for s in SIZES]
        path = OUT / f"file-{kind}.ico"
        images[-1].save(
            path,
            format="ICO",
            sizes=[(s, s) for s in SIZES],
            append_images=images[:-1],
        )
        print(path)


if __name__ == "__main__":
    main()
