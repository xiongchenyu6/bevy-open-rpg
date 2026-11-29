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
# Soft, engraved spell rings: colored in-engine, transparency does the shading.
for name,inner in [('spell-ring',.86),('spell-ring-wide',.70)]:
    im=Image.new('RGBA',(256,256)); pix=im.load()
    for y in range(256):
        for x in range(256):
            dx=(x-127.5)/127.5; dy=(y-127.5)/127.5; r=math.hypot(dx,dy); a=math.atan2(dy,dx)
            core=math.exp(-((r-(1+inner)/2)/((1-inner)*.27))**2)
            rim=math.exp(-((r-.98)/.008)**2)*.45
            etch=(.6+.4*math.sin(a*24+.8))*math.exp(-((r-inner)/.01)**2)
            alpha=min(1,core*.75+rim+etch*.5)*max(0,min(1,(1-r)/.012))
            pix[x,y]=(255,255,255,int(alpha*255))
    im.save(f'assets/effects/{name}.png')
im=Image.new('RGBA',(184,256));d=ImageDraw.Draw(im)
d.polygon([(92,3),(19,245),(165,245)],fill=(170,205,223,210))
d.polygon([(92,3),(92,240),(19,245)],fill=(247,252,255,235))
d.polygon([(92,3),(165,245),(112,214)],fill=(91,143,184,130))
d.line([(92,8),(92,230),(27,240)],fill=(255,255,255,230),width=3)
d.line([(92,144),(65,174),(87,213)],fill=(225,245,255,160),width=2)
im.save('assets/effects/spell-shard.png')
# Screen-edge vignette: transparent centre, ink corners; stretched over the view.
im=Image.new('RGBA',(256,144)); pix=im.load()
for y in range(144):
    for x in range(256):
        r=math.hypot((x-127.5)/127.5,(y-71.5)/71.5)/math.sqrt(2)
        t=max(0,min(1,(r-.52)/.48))
        pix[x,y]=(6,9,14,int(150*t*t*(3-2*t)))
im.save('assets/effects/vignette.png')

# Isometric diamond stone plinth under 2.5D buildings so 45-degree bases blend into terrain.
im=Image.new('RGBA',(256,160)); pix=im.load()
for y in range(160):
    for x in range(256):
        dx=(x-127.5)/116.0; dy=(y-79.5)/68.0
        # Rounded isometric diamond distance (L1 + L2 blend)
        d=0.68*(abs(dx)+abs(dy))+0.32*math.hypot(dx,dy)
        wobble=0.035*math.sin(x*0.19+y*0.11)+0.02*math.cos(x*0.37-y*0.29)
        d+=wobble
        if d<1.0:
            edge=max(0.0,min(1.0,(1.0-d)/0.22))
            alpha=edge*edge*(3.0-2.0*edge)
            # Subtle isometric flagstone joints
            u=(dx+dy)*5.5; v=(dx-dy)*5.5
            gx=abs((u-math.floor(u))-0.5); gy=abs((v-math.floor(v))-0.5)
            seam=1.0-0.24*math.exp(-((min(gx,gy))/0.055)**2)
            grain=0.94+0.06*math.sin(x*0.63+math.sin(y*0.47)*2.1)
            rim=1.0+0.12*math.exp(-((d-0.78)/0.07)**2)
            shade=seam*grain*rim
            r_c=int(max(0,min(255,96*shade)))
            g_c=int(max(0,min(255,94*shade)))
            b_c=int(max(0,min(255,88*shade)))
            pix[x,y]=(r_c,g_c,b_c,int(168*alpha))
im.save('assets/effects/courtyard-plinth.png')

# Damp muddy footprints + rainwater glint for opening stage trail.
im=Image.new('RGBA',(96,96)); d=ImageDraw.Draw(im)
for cx,cy,ang in [(32,30,-14),(62,62,-10)]:
    step=Image.new('RGBA',(36,52))
    sd=ImageDraw.Draw(step)
    sd.ellipse((8,4,28,31),fill=(24,20,18,185))
    sd.ellipse((10,33,26,48),fill=(22,18,16,170))
    sd.arc((6,2,30,33),200,340,fill=(150,175,195,95),width=2)
    rot=step.rotate(ang,resample=Image.Resampling.BICUBIC,expand=True)
    im.alpha_composite(rot,(cx-rot.width//2,cy-rot.height//2))
im.save('assets/effects/wet-footprints.png')

# Rain streak & concentric puddle ripple for rainy chapters.
im=Image.new('RGBA',(32,96)); pix=im.load()
for y in range(96):
    for x in range(32):
        dx=abs(x-15.5)/3.2
        vy=math.sin(math.pi*(y+0.5)/96.0)**1.4
        a=math.exp(-dx*dx)*vy
        pix[x,y]=(195,220,245,int(165*a))
im.save('assets/effects/rain-streak.png')

im=Image.new('RGBA',(96,64)); pix=im.load()
for y in range(64):
    for x in range(96):
        r=math.hypot((x-47.5)/44.0,(y-31.5)/27.0)
        ring1=math.exp(-((r-0.82)/0.065)**2)
        ring2=0.55*math.exp(-((r-0.48)/0.055)**2)
        fade=max(0.0,min(1.0,(1.0-r)/0.08))
        a=min(1.0,ring1+ring2)*fade
        pix[x,y]=(190,220,240,int(155*a))
im.save('assets/effects/rain-ripple.png')
