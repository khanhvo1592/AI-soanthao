# -*- coding: utf-8 -*-
"""Vẽ biểu tượng ứng dụng (app.ico) bằng Pillow."""
import sys
from PIL import Image, ImageDraw, ImageFont

out = sys.argv[1] if len(sys.argv) > 1 else "app.ico"
S = 256
im = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(im)
d.rounded_rectangle((8, 8, S - 8, S - 8), radius=44, fill=(43, 87, 154, 255))
# tờ giấy
x0, y0, x1, y1, gap = 62, 38, 194, 218, 34
d.polygon([(x0, y0), (x1 - gap, y0), (x1, y0 + gap), (x1, y1), (x0, y1)], fill=(255, 255, 255, 255))
d.polygon([(x1 - gap, y0), (x1 - gap, y0 + gap), (x1, y0 + gap)], fill=(200, 214, 236, 255))
# quốc hiệu + gạch + các dòng chữ
d.rectangle((82, 70, 150, 76), fill=(43, 87, 154))
d.rectangle((96, 84, 136, 86), fill=(43, 87, 154))
for i, w in enumerate((92, 92, 92, 70)):
    y = 112 + i * 20
    d.rectangle((82, y, 82 + w, y + 7), fill=(150, 165, 190))
# con dấu đỏ
d.ellipse((128, 168, 182, 222), outline=(196, 43, 28, 255), width=7)
im.save(out, sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
print("Đã tạo", out)
