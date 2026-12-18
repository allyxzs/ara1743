#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL, mirroring the UI:
dark premium dashboard, boulder wall holds, accent #f472b6."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
ACCENT = (244, 114, 182); BG = (7, 9, 15); CARD = (16, 20, 30)
TEXT = (244, 247, 251); MUTED = (184, 196, 212)
BARS = [('Problems', '7'), ('Send rate %', '71.43%'), ('Flash rate %', '28.57%'), ('Hardest sent (V)', '5'), ('Total attempts', '67'), ('Skin load index', '129')]
MOTIF = "holds"

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for p in (f"/usr/share/fonts/truetype/dejavu/{name}", name):
        try: return ImageFont.truetype(p, size)
        except OSError: pass
    return ImageFont.load_default()

def motif(d, box, t=0.0):
    x0, y0, x1, y1 = box; w, h = x1 - x0, y1 - y0
    d.rounded_rectangle(box, 22, fill=(10, 14, 22), outline=ACCENT, width=3)
    if MOTIF == "court":
        d.polygon([(x0+40,y1-30),(x1-40,y1-30),(x1-110,y0+40),(x0+110,y0+40)], outline=ACCENT, width=3)
        d.line([x0+70,(y0+y1)/2,x1-70,(y0+y1)/2], fill=TEXT, width=2)
        d.line([(x0+x1)/2,(y0+y1)/2,(x0+x1)/2,y1-30], fill=TEXT, width=2)
        d.rectangle([x0+110,y0+40,x1-110,y0+86], outline=(250,204,21), width=3)
        bx = x0 + 80 + t * (w - 160); by = y1 - 90 - abs(t - 0.5) * -160
        d.ellipse([bx-11,by-11,bx+11,by+11], fill=(250,204,21))
        d.ellipse([x0+90,y1-70,x0+114,y1-46], fill=ACCENT)
    elif MOTIF == "rock":
        d.polygon([(x0+60,y1-20),(x0+w*0.42,y0+40),(x0+w*0.62,y0+24),(x1-60,y1-20)], fill=(42,28,8), outline=ACCENT, width=3)
        pts = [(x0+110,y1-40),(x0+w*0.45,y0+h*0.62),(x0+w*0.38,y0+h*0.42),(x0+w*0.62,y0+h*0.28),(x0+w*0.55,y0+44)]
        d.line(pts, fill=ACCENT, width=4)
        for px, py in pts: d.ellipse([px-8,py-8,px+8,py+8], fill=TEXT)
        k = min(len(pts)-2, int(t * (len(pts)-1))); f = t * (len(pts)-1) - k
        bx = pts[k][0] + (pts[k+1][0]-pts[k][0]) * f; by = pts[k][1] + (pts[k+1][1]-pts[k][1]) * f
        d.ellipse([bx-12,by-12,bx+12,by+12], outline=(244,114,182), width=4)
    elif MOTIF == "holds":
        import random; random.seed(1743)
        for _ in range(26):
            cx, cy, r = x0+random.uniform(40,w-40), y0+random.uniform(40,h-60), random.uniform(12,30)
            d.ellipse([cx-r,cy-r,cx+r,cy+r], fill=(60,18,40))
        pts = [(x0+70,y1-50),(x0+w*0.36,y0+h*0.64),(x0+w*0.32,y0+h*0.4),(x0+w*0.58,y0+h*0.28),(x0+w*0.78,y0+52)]
        d.line(pts, fill=ACCENT, width=4)
        for px, py in pts: d.ellipse([px-16,py-16,px+16,py+16], fill=ACCENT)
        k = min(len(pts)-2, int(t * (len(pts)-1))); f = t * (len(pts)-1) - k
        bx = pts[k][0] + (pts[k+1][0]-pts[k][0]) * f; by = pts[k][1] + (pts[k+1][1]-pts[k][1]) * f
        d.ellipse([bx-10,by-10,bx+10,by+10], fill=TEXT)
        d.rounded_rectangle([x0+30,y1-34,x1-30,y1-16], 8, fill=(131,24,67))
    elif MOTIF == "ridge":
        pts = [(x0+20,y1-40),(x0+w*0.24,y0+h*0.55),(x0+w*0.37,y0+h*0.66),(x0+w*0.54,y0+h*0.34),(x0+w*0.68,y0+h*0.48),(x0+w*0.86,y0+52),(x1-16,y0+h*0.42)]
        d.polygon(pts + [(x1-16,y1-16),(x0+20,y1-16)], fill=(38,28,66))
        d.line(pts, fill=ACCENT, width=5)
        d.line([x0+20,y0+h*0.5,x1-16,y0+h*0.5], fill=(244,114,182), width=2)
        k = min(len(pts)-2, int(t * (len(pts)-1))); f = t * (len(pts)-1) - k
        bx = pts[k][0] + (pts[k+1][0]-pts[k][0]) * f; by = pts[k][1] + (pts[k+1][1]-pts[k][1]) * f
        d.ellipse([bx-11,by-11,bx+11,by+11], fill=(250,204,21))
    elif MOTIF == "trail":
        pts = [(x0+20+ (w-40)*i/40, y1-60-(h-150)*(0.15+0.7*abs(__import__("math").sin(i/40*3.4)))) for i in range(41)]
        d.polygon(pts + [(x1-20,y1-16),(x0+20,y1-16)], fill=(8,42,28))
        d.line(pts, fill=ACCENT, width=5)
        d.ellipse([x1-90,y0+26,x1-42,y0+74], fill=(250,204,21))
        i = min(40, int(t*40)); bx, by = pts[i]
        d.ellipse([bx-11,by-11,bx+11,by+11], fill=TEXT)
    else:  # compass
        cx, cy, r = (x0+x1)/2, (y0+y1)/2, min(w,h)*0.36
        d.ellipse([cx-r,cy-r,cx+r,cy+r], outline=ACCENT, width=3)
        d.ellipse([cx-r*0.72,cy-r*0.72,cx+r*0.72,cy+r*0.72], outline=(120,72,30), width=2)
        d.polygon([(cx,cy-r),(cx+22,cy),(cx,cy+r),(cx-22,cy)], fill=ACCENT)
        d.polygon([(cx-r,cy),(cx,cy+22),(cx+r,cy),(cx,cy-22)], fill=(120,72,30))
        d.text((cx-8,cy-r-34), "N", font=font(24, True), fill=(254,215,170))
        import math; ang = math.radians(-50 + t*110)
        bx, by = cx + r*0.85*math.sin(ang), cy - r*0.85*math.cos(ang)
        d.line([cx,cy,bx,by], fill=(56,189,248), width=4)
        d.ellipse([bx-10,by-10,bx+10,by+10], fill=(56,189,248))

def header(d, width):
    d.text((48, 34), "ARA 1743 · BOULDER PLANNER", font=font(15, True), fill=ACCENT)
    d.text((48, 60), "Bouldering Project Planner", font=font(40, True), fill=TEXT)
    for i, (label, on) in enumerate([("EN", True), ("PT", False), ("ES", False)]):
        x = width - 230 + i * 62
        d.rounded_rectangle([x, 42, x+54, 80], 19, fill=ACCENT if on else CARD, outline=ACCENT)
        d.text((x+14, 52), label, font=font(15, True), fill=(16,19,26) if on else MUTED)

def print_png():
    img = Image.new("RGB", (1280, 800), BG); d = ImageDraw.Draw(img)
    header(d, 1280)
    d.text((48, 114), 'Plan boulder projects, beta and skin care across the holds wall.', font=font(17), fill=MUTED)
    motif(d, (48, 160, 620, 752), t=0.62)
    d.rounded_rectangle([648, 160, 1232, 752], 22, fill=CARD, outline=ACCENT, width=2)
    d.text((684, 188), "Demo results (fictional data)", font=font(24, True), fill=TEXT)
    y = 244
    vals = []
    for lab, val in BARS:
        try: vals.append(abs(float("".join(c for c in val if c.isdigit() or c in ".-"))))
        except ValueError: vals.append(0)
    mx = max(vals + [1])
    for (lab, val), num in zip(BARS, vals):
        d.text((684, y), lab, font=font(16), fill=MUTED)
        d.rounded_rectangle([684, y+26, 1064, y+42], 8, fill=(35,43,61))
        d.rounded_rectangle([684, y+26, 684+max(18,380*num/mx), y+42], 8, fill=ACCENT)
        d.text((1080, y+22), val, font=font(17, True), fill=TEXT)
        y += 74
    d.text((684, y+6), "Local only · 127.0.0.1:17430", font=font(16, True), fill=ACCENT)
    img.save(ASSETS / "print.png")

def demo_gif():
    frames = []
    for k in range(24):
        t = k / 23
        img = Image.new("RGB", (720, 540), BG); d = ImageDraw.Draw(img)
        d.text((32, 22), "ARA 1743 · Bouldering Project Planner", font=font(24, True), fill=TEXT)
        d.text((32, 56), 'Boulder wall — pink holds mark the project line', font=font(16, True), fill=ACCENT)
        motif(d, (60, 100, 660, 470), t=t)
        d.rounded_rectangle([60, 486, 660, 506], 10, fill=(35,43,61))
        d.rounded_rectangle([60, 486, 60+600*t, 506], 10, fill=ACCENT)
        frames.append(img)
    frames[0].save(ASSETS / "demo.gif", save_all=True, append_images=frames[1:], duration=110, loop=0)

if __name__ == "__main__":
    ASSETS.mkdir(exist_ok=True)
    print_png(); demo_gif()
    print("wrote assets/print.png and assets/demo.gif")
