"""Generate CelCraft window/exe icon assets from an original mark.

Draws the same design as ../celcraft-icon.svg (indigo rounded square,
cream C-ring, two coral peg-bar holes) at 256px, then writes:
  - icon-256.png (runtime window icon, RGBA)
  - app.ico (Explorer exe icon, 16/32/48/256, PNG-compressed)
Run: python gen-cel-icon.py  (from this directory)
"""
from PIL import Image, ImageDraw

SIZE = 256
INDIGO = (38, 38, 78, 255)
CREAM = (245, 239, 224, 255)
CORAL = (255, 107, 74, 255)

img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
d = ImageDraw.Draw(img)
d.rounded_rectangle([8, 8, 248, 248], radius=52, fill=INDIGO)
for cx in (88, 168):
    d.ellipse([cx - 11, 53, cx + 11, 75], fill=CORAL)
# C-ring opening to the right: gap centred on 3 o'clock.
d.arc([76, 100, 180, 204], start=35, end=325, fill=CREAM, width=30)

img.save("icon-256.png")
master = img.convert("RGBA")
master.save(
    "app.ico",
    sizes=[(16, 16), (32, 32), (48, 48), (256, 256)],
)
print("wrote icon-256.png and app.ico")
