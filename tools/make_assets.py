#!/usr/bin/env python3
"""Generate print.png, demo.gif and logo.svg with PIL (vendored tool)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","assets")
os.makedirs(ROOT,exist_ok=True)
def font(sz,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    try: return ImageFont.truetype(p,sz)
    except Exception: return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
BG,AC=hx("#14201a"),hx("#a8c3a0"); FG=(244,246,248); MUT=(180,190,200); CARD=(255,255,255)
def frame(t=1.0):
    im=Image.new("RGB",(1200,675),BG); d=ImageDraw.Draw(im,"RGBA")
    for i in range(28): d.ellipse([880-i*14,-260+i*7,1420-i*14,280-i*7],fill=AC+(4,))
    d.rounded_rectangle([48,40,300,78],19,outline=AC,width=2); d.text((66,50),"ARA 1231 · LOCAL",font=font(19,True),fill=AC)
    d.text((48,96),"Factory Quality Consultant",font=font(44,True),fill=FG); d.text((48,152),"Bottlenecks · Pareto · EN/PT/ES",font=font(22),fill=MUT)
    for i,(lab,val) in enumerate([('bottleneck', 'Welding'), ('top cause', '46%'), ('actions', 'prioritized')]):
        x=48+i*278; d.rounded_rectangle([x,205,x+252,330],20,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((x+22,228),val,font=font(38,True),fill=AC); d.text((x+22,282),lab,font=font(19),fill=MUT)
    d.rounded_rectangle([48,365,1152,610],22,fill=(255,255,255,14),outline=(255,255,255,40))
    kind="pareto"; bars=[('Misalign.', 46), ('Porosity', 28), ('Scratches', 15), ('Missing', 7)]
    if kind=="spc":
        pts=[(110+i*52,500-int(v*t)) for i,v in enumerate(bars)]
        for y,c in [(425,(248,113,113)),(500,AC),(575,(248,113,113))]: d.line([90,y,1110,y],fill=c,width=2)
        d.line(pts,fill=AC,width=4)
        for x,y in pts: d.ellipse([x-7,y-7,x+7,y+7],fill=FG)
    elif kind=="shifts":
        for i,(lab,v) in enumerate(bars):
            x=90+i*350; d.rounded_rectangle([x,420,x+300,560],18,fill=AC+(70,),outline=AC,width=2)
            d.text((x+24,445),lab,font=font(26,True),fill=FG); d.text((x+24,495),str(v),font=font(30,True),fill=AC)
            if i<2: d.text((x+308,475),">",font=font(34,True),fill=MUT)
    elif kind=="stamp":
        for i,(lab,v) in enumerate(bars):
            y=400+i*52; d.rounded_rectangle([90,y,90+int(v*t*13),y+34],10,fill=AC+(190,))
            d.text((100,y+5),lab,font=font(19,True),fill=(16,19,26))
        d.rounded_rectangle([880,410,1110,545],16,outline=AC,width=5); d.text((915,445),"QC OK",font=font(44,True),fill=AC); d.text((930,500),"INSPECTED",font=font(19,True),fill=AC)
    else:
        for i,(lab,v) in enumerate(bars):
            y=400+i*52; d.text((90,y+4),lab,font=font(19),fill=MUT)
            d.rounded_rectangle([330,y,330+int(v*t*13),y+34],10,fill=AC+(200,)); d.text((345+int(v*t*13),y+5),str(v),font=font(19,True),fill=FG)
    d.rounded_rectangle([48,618,48+int(1104*t),626],4,fill=AC)
    d.text((48,632),"EN / PT / ES · 127.0.0.1 · offline demo",font=font(18),fill=MUT)
    return im
frame(1.0).save(os.path.join(ROOT,"print.png"))
frames=[frame(0.15+0.85*i/11) for i in range(12)]
frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
print("assets ok")
