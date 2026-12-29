from PIL import Image, ImageDraw
from pathlib import Path
out=Path('assets/ui/icons')
S=4
for name in ['attack','guard','spell','combo','item','flee','health','spirit','coin','market','camp','story','event']:
    im=Image.new('RGBA',(64*S,64*S)); d=ImageDraw.Draw(im)
    gold=(225,195,135,255); pale=(242,232,204,255)
    def line(p,c=gold,w=3): d.line([(x*S,y*S) for x,y in p],fill=c,width=w*S,joint='curve')
    def poly(p,c=pale): d.polygon([(x*S,y*S) for x,y in p],fill=c)
    def ellipse(b,c=gold,w=2): d.ellipse(tuple(v*S for v in b),outline=c,width=w*S)
    if name=='attack':
        poly([(27,37),(43,12),(51,9),(49,18),(33,42)]); line([(21,34),(39,46)]); line([(28,42),(20,54)],w=5); ellipse((15,50,23,58))
    elif name=='guard':
        line([(32,9),(50,17),(48,37),(42,47),(32,55),(22,47),(16,37),(14,17),(32,9)],w=3); line([(32,19),(32,43)]); line([(22,30),(42,30)])
    elif name=='spell':
        ellipse((11,11,53,53)); ellipse((17,17,47,47),w=1); poly([(32,19),(38,32),(32,45),(26,32)]); line([(6,32),(15,32)]); line([(49,32),(58,32)]); line([(32,6),(32,15)])
    elif name=='combo':
        poly([(36,8),(20,34),(31,34),(25,56),(46,27),(34,27)]); line([(13,19),(8,27)],w=2); line([(51,40),(56,32)],w=2)
    elif name=='item':
        line([(25,11),(39,11)],w=4); line([(26,15),(26,25),(16,36),(16,49),(22,55),(42,55),(48,49),(48,36),(38,25),(38,15)],w=3); line([(20,40),(44,40)],w=2); line([(32,33),(32,49)],pale); line([(25,41),(39,41)],pale)
    elif name=='health':
        line([(32,53),(12,32),(10,22),(15,14),(23,12),(32,20),(41,12),(49,14),(54,22),(52,32),(32,53)],w=3); poly([(32,27),(39,33),(32,42),(25,33)])
    elif name=='spirit':
        line([(32,8),(46,30),(48,40),(42,50),(32,54),(22,50),(16,40),(18,30),(32,8)],w=3); poly([(32,27),(38,39),(32,47),(26,39)])
    elif name=='coin':
        ellipse((9,9,55,55),w=3); line([(25,25),(39,25),(39,39),(25,39),(25,25)],pale,w=3)
    elif name=='market':
        # Stall awning + pillars + copper coin emblem (集市)
        poly([(10,23),(18,12),(46,12),(54,23)],gold)
        line([(8,23),(56,23)],pale,w=3)
        line([(15,23),(15,52)],gold,w=3); line([(49,23),(49,52)],gold,w=3)
        line([(11,52),(53,52)],gold,w=3)
        ellipse((22,28,42,48),pale,w=2)
        line([(29,35),(35,35),(35,41),(29,41),(29,35)],gold,w=2)
    elif name=='camp':
        # Campfire flame over crossed logs (营地)
        poly([(32,10),(43,26),(41,39),(32,45),(23,39),(21,26)],gold)
        poly([(32,21),(37,31),(36,39),(32,43),(28,39),(27,31)],pale)
        line([(14,47),(50,55)],gold,w=3); line([(14,55),(50,47)],gold,w=3)
    elif name=='story':
        # Open bamboo/silk scroll with destiny diamond (剧情)
        line([(15,14),(15,50)],pale,w=3); line([(49,14),(49,50)],pale,w=3)
        line([(15,17),(49,17)],gold,w=2); line([(15,47),(49,47)],gold,w=2)
        poly([(32,23),(38,32),(32,41),(26,32)],pale)
        line([(22,26),(22,38)],gold,w=2); line([(42,26),(42,38)],gold,w=2)
    elif name=='event':
        # Auspicious compass star with outer ring (奇遇)
        ellipse((12,12,52,52),gold,w=2)
        poly([(32,9),(36,28),(55,32),(36,36),(32,55),(28,36),(9,32),(28,28)],pale)
        ellipse((27,27,37,37),gold,w=2)
    else:
        line([(28,10),(15,10),(15,54),(28,54)]); line([(25,32),(55,32)],pale); line([(45,21),(56,32),(45,43)],pale); line([(20,16),(28,20),(28,47),(20,50)],w=2)
    im.resize((64,64),Image.Resampling.LANCZOS).save(out/f'{name}.png')
# Code-owned soft contact shadow, independent of character artwork.
im=Image.new('RGBA',(128,64)); pix=im.load()
for y in range(64):
    for x in range(128):
        r=((x-63.5)/63.5)**2+((y-31.5)/31.5)**2
        pix[x,y]=(4,8,12,int(218*max(0,1-r)**1.65))
im.save('assets/effects/contact_shadow.png')
import math
# Screen-edge vignette: transparent centre, ink corners; stretched over the view.
im=Image.new('RGBA',(256,144)); pix=im.load()
for y in range(144):
    for x in range(256):
        r=math.hypot((x-127.5)/127.5,(y-71.5)/71.5)/math.sqrt(2)
        t=max(0,min(1,(r-.52)/.48))
        pix[x,y]=(6,9,14,int(150*t*t*(3-2*t)))
im.save('assets/effects/vignette.png')
