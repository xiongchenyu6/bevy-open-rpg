"""The music. One theme, 「行」 (the way), runs through all of it: a fourth up, a step back, a fourth up again.

Every piece is original. Degrees are relative to the piece's key (the MIDI number of 1).
"""
import numpy as np

from score import Note, Piece, arp, hold, read

# --- the theme ------------------------------------------------------------------

WAY = """3:1 6:1.5~g 5:.5 6:1 | ( 2':2.5~v 1':.5 ) 6:1 / 5:1 3:.5 5:.5 ( 6:.5 1':.5 ) 5:1 | 3:3~v 0:1 /
2:1 5:1.5~g 3:.5 5:1 | ( 1':2~v 7:.5 6:.5 ) 5:1 / 3:1 5:.5 2:.5 ( 3:.5 1:.5 ) 2:1 | 6,:3~v 0:1 /"""
WAY_RISING = """3:1 6:1.5~g 5:.5 6:1 | ( 2':2.5~v 1':.5 ) 6:1 / 5:1 3:.5 5:.5 ( 6:.5 1':.5 ) 5:1 | 3:3~v 0:1 /
2:1 5:1.5~g 3:.5 5:1 | ( 1':2~v 7:.5 6:.5 ) 5:1 / 6:1 1':.5 2':.5 ( 3':.5 2':.5 ) 1':1 | 6:3~v 0:1 /"""
CLIMB = """( 6:.5 1':.5 ) 2':1 3':2~v | 5':1~d ( 3':.5 2':.5 ) 3':2~v / ( 2':.5 3':.5 ) 1':1 6:1 1':1 | 2':3~v 0:1 /
3':1~s ( 2':.5 1':.5 ) 6:1 5:1 | ( 6:1.5 1':.5 ) 5:1 3:1 / ( 2:.5 3:.5 ) 5:1 ( 3:.5 2:.5 ) 1:1 | 6,:3~v 0:1 /"""

# open sonorities: fifths, fourths and seconds rather than plain triads
C = {
    "6": "6,, 3, 6, 1 3 6", "2": "2, 6, 2 3 6 2'", "1": "1, 5, 1 3 5 1'", "3": "3, 7, 3 5 6 3'", "3q": "3, 6, 2 3 6 2'",
    "5": "5,, 2, 5, 1 2 5", "4": "4,, 1, 4, 6, 1 5", "5h": "5, 2 5 6 2' 5'", "6h": "6, 3 6 1' 3' 6'",
}  # fmt: skip


def bars(names, beats=4):
    return [(C[n], beats) for n in names.split()]


def roots(names, beats=4, vel=0.5, up=0):
    return hold([(C[n].split()[0] + "'" * up, beats) for n in names.split()], vel)


def fifths(names, beats=4, vel=0.45):
    return hold([(C[n].split()[1], beats) for n in names.split()], vel)


WAY_BASS = "6 2 1 3q 5 1 3 6"
CLIMB_BASS = "4 5 6 3q 4 5 2 6"


def title():
    """Main theme. Dawn over the road: guqin alone, then the bow takes the tune, then everyone."""
    p = Piece("title", 72, 128, 65, "hall", rubato=[(0, 0.86), (14, 0.94), (16, 0.98), (46, 1.0), (48, 0.93), (50, 1.0), (78, 1.02), (80, 0.95), (82, 1.03), (108, 1.03), (112, 0.9), (124, 0.88)])
    # question from the guqin's harmonics, answered by its low strings
    p.play("guqin", "3':1~h 6':3~h | 0:1 2'':1~h 6':2~h / 0:1 5,:1~s 3,:2~v | 6,,:4~l /", vel=0.62, gain=1.0, place=-0.15, wet=0.45)
    p.hit("gong", "g", at=0, vel=0.8, gain=0.5, wet=0.5)
    p.play("glass", "0:8 6:7 0:1 / 3':8 /", vel=0.4, gain=0.10, wet=0.6)
    a = 16
    p.play("xiao", WAY, at=a, vel=0.60, gain=0.62, place=0.12, wet=0.42)
    p.play("guqin", arp(bars(WAY_BASS), [0, None, 2, None, 4, None, 3, None], 0.5, 0.42), at=a, gain=0.55, place=-0.2, ring=2.2, wet=0.35)
    p.play("cellos", roots(WAY_BASS, up=1, vel=0.34), at=a, gain=0.26, wet=0.4, place=-0.25)
    b = 48
    p.play("erhu", WAY_RISING, at=b, vel=0.72, gain=0.60, place=0.08, wet=0.34)
    p.play("zheng", arp(bars(WAY_BASS), [0, 1, 2, 3, 4, 5, 4, 3], 0.5, 0.44), at=b, gain=0.62, place=-0.35, ring=2.4, wet=0.3)
    p.play("zheng", "0:7 6':1~z / 0:7 3':1~z / 0:7 5':1~z / 0:7 6':1~z /", at=b, vel=0.42, gain=0.40, place=-0.35, wet=0.4)
    p.play("xiao", "0:4 | 0:2 3':2 / 0:4 | 0:1 ( 6:1 1':2 ) / 0:4 | 0:2 5:2 / 0:4 | 0:1 ( 3:1 6:2 ) /", at=b, vel=0.42, gain=0.34, place=0.4, wet=0.5)
    p.play("cellos", roots(WAY_BASS, up=1, vel=0.46), at=b, gain=0.34, place=-0.25)
    p.play("violas", "3:4 2:4 1:4 6,:4 2:4 3:4 5:2 3:2 1:4", at=b, vel=0.42, gain=0.24, place=0.3, wet=0.4)
    p.play("basses", roots(WAY_BASS, vel=0.45, up=1), at=b, gain=0.26, octave=-1)
    p.hit("dagu", "o....... ....o... o....... ......o.", at=b, step=1, vel=0.5, gain=0.5, wet=0.4)
    c = 80
    p.hit("gong", "x", at=c, vel=0.8, gain=0.42, wet=0.5)
    p.play("erhu", CLIMB, at=c, vel=0.84, gain=0.62, place=0.08, wet=0.34)
    p.play("violins", CLIMB, at=c, vel=0.66, gain=0.34, place=-0.3, wet=0.42)
    p.play("horns", "4,:4 5,:4 6,:4 3,:2 2,:2 4,:4 5,:4 2,:2 3,:2 6,:4", at=c, vel=0.55, gain=0.26, place=0.25, wet=0.45)
    p.play("cellos", "( 4,:2 1:2 ) ( 5,:2 2:2 ) ( 6,:2 3:2 ) ( 3,:2 6,:2 ) / ( 4,:2 1:2 ) ( 5,:2 2:2 ) ( 2,:2 3,:2 ) 6,:4 /", at=c, vel=0.62, gain=0.40, place=-0.25)
    p.play("violas", "1:4 2:4 3:4 2:4 1:4 2:4 6,:4 1:4", at=c, vel=0.5, gain=0.26, place=0.3, wet=0.4)
    p.play("basses", roots(CLIMB_BASS, vel=0.55, up=1), at=c, octave=-1, gain=0.34)
    p.play("zheng", arp(bars(CLIMB_BASS), [0, 2, 3, 4, 5, 4, 3, 2, 1, 2, 3, 4, 5, 4, 3, 2], 0.25, 0.44), at=c, gain=0.52, place=-0.35, ring=1.8, wet=0.3)
    p.hit("dagu", "X..o..x. x..o..xo X..o..x. x.o.xoxx X..o..x. x..o..xo X..o.xx. X.......", at=c, step=0.5, vel=0.68, gain=0.62, wet=0.4)
    p.hit("cymbal", "o", at=c, vel=0.5, gain=0.22, wet=0.5)
    # the way goes on: the tune's first bar, left open, over the harmonics of the beginning
    d = 112
    p.play("xiao", "3:1 6:1.5~g 5:.5 6:1 | 2':4~v / 0:1 1':1 6:1 5:1 | 6:4~v /", at=d, vel=0.55, gain=0.55, place=0.12, wet=0.5)
    p.play("guqin", "6,,:2~l 3,:2 | 2,:4~l | 5,,:2~l 2,:2~v | 6,,:4~l /", at=d, vel=0.5, gain=0.7, place=-0.2, wet=0.4)
    p.play("cellos", "6,:4 2:4 5,:4 6,:4", at=d, vel=0.34, gain=0.26, wet=0.4, place=-0.25)
    p.play("glass", "0:8 3':8 /", at=d, vel=0.4, gain=0.08, wet=0.6)
    p.faders(xiao=-2.5, zheng=3.5, violas=3, basses=2, horns=4, violins=2.5, dagu=6, gong=7, cymbal=29, glass=5)
    return p


def inn():
    """余杭烟雨: a courtyard in the rain. The theme's fourth turned to a major smile."""
    p = Piece("inn", 78, 80, 67, "court", rubato=[(0, 0.97), (28, 1.0), (31, 0.92), (33, 1.0), (60, 1.0), (63, 0.92), (65, 0.98), (78, 0.88)])
    p.play("zheng", """5,:1 1:1.5~g 6,:.5 1:1 | 3:2~v ( 2:.5 1:.5 ) 2:1 / 3:.5 5:1~s 6:.5 5:1 3:1 | 2:3~v 0:1 /
        5,:1 2:1.5~g 1:.5 2:1 | 5:2~v 3:.5 2:.5 3:1 / 2:.5 3:.5 1:1 6,:1 2:.5 6,:.5 | 1:3~v 0:1 /""", vel=0.62, gain=0.85, place=-0.1, ring=1.6, wet=0.3)
    ch = "1 6 4 5 5 1 2 1"
    p.play("harp", arp(bars(ch), [0, None, 2, 3, 4, None, 3, 2], 0.5, 0.36), gain=0.42, place=-0.4, ring=2.0, wet=0.35)
    p.play("bass_pluck", roots(ch, vel=0.42), octave=-1, gain=0.42, wet=0.2)
    b = 32
    p.play("xiao", """( 1':1.5 6:.5 ) 5:1 6:1 | 3:3~v 5:1 / ( 6:.5 1':.5 6:1 ) 5:1 3:1 | 2:3~v 0:1 /
        ( 3:1.5~s 5:.5 ) 6:1 1':1 | ( 2':1.5~v 1':.5 ) 6:2 / 5:1 ( 3:.5 2:.5 ) 3:1 5,:1 | 1:3~v 0:1 /""", at=b, vel=0.62, gain=0.62, place=0.15, wet=0.4)
    ch2 = "1 6 4 5 6 2 5 1"
    p.play("zheng", arp(bars(ch2), [0, 2, 3, 4, 5, 4, 3, 2], 0.5, 0.38), at=b, gain=0.62, place=-0.25, ring=2.0)
    p.play("zheng", "0:15 5':1~z / 0:15 1':1~z /", at=b, vel=0.4, gain=0.34, place=-0.25, wet=0.4)
    p.play("bass_pluck", roots(ch2, vel=0.42), octave=-1, at=b, gain=0.42, wet=0.2)
    p.play("violas", "3:4 3:4 1:4 2:4 3:4 6:4 5:2 2:2 3:4", at=b, vel=0.36, gain=0.17, place=0.35, wet=0.45)
    c = 64
    p.play("xiao", "( 5:2~s 6:1 5:1 ) | 3:3~v 0:1 / ( 3:2 5:1 2:1 ) | 1:3~v 0:1 /", at=c, vel=0.5, gain=0.55, place=0.15, wet=0.45)
    p.play("zheng", "0:4 | 0:2 1':.5 6:.5 5:1~v / 0:4 | 0:1 5,:.5 1:.5 3:1 5:1~l /", at=c, vel=0.5, gain=0.7, place=-0.2, wet=0.35, ring=2)
    p.play("harp", arp(bars("4 1 5 1"), [0, None, 2, None, 4, None, 3, None], 0.5, 0.34), at=c, gain=0.42, place=-0.4, ring=2.4, wet=0.4)
    p.play("bass_pluck", roots("4 1 5 1", vel=0.38), octave=-1, at=c, gain=0.4, wet=0.2)
    p.hit("fingerbell", "o... .... o... ....", at=0, step=4, vel=0.4, gain=0.10, wet=0.6, place=0.5)
    p.faders(xiao=-2, zheng=1, violas=3.5, fingerbell=35)
    return p


def moon():
    """月下: still water. The theme in the guqin's harmonics, so slow that it is mostly the space between."""
    p = Piece("moon", 58, 64, 62, "cave", rubato=[(0, 0.94), (16, 1.0), (30, 0.95), (34, 1.0), (62, 0.9)])
    p.play("guqin", """3':1~h 6':2.5~h 5':.5~h | 6':1~h 2'':3~h / 0:2 5':1~h 3':1~h | 0:4 /
        2':1~h 5':2.5~h 3':.5~h | 5':1~h 1'':3~h / 0:2 3':.5~h 2':.5~h 6:1~h | 0:4 /""", vel=0.6, gain=0.9, place=-0.15, wet=0.55)
    p.play("guqin", "6,,:4~l | 2,:4~l | 1,:4~l | 3,:2~v 0:2 / 5,,:4~l | 1,:4~l | 3,,:4~l | 6,,:4~v /", vel=0.42, gain=0.75, place=-0.05, wet=0.4)
    p.play("glass", "0:4 6:8 0:2 3':8 0:2 5':6 0:2 / 6:8 0:2 2':8 0:2 3':8 0:4 /", vel=0.45, gain=0.085, place=0.2, wet=0.7)
    b = 32
    p.play("xiao", "( 3:2 6:3 5:1 ) 6:2 | ( 2':4~v 1':1 ) 6:1.5 0:1.5 / ( 5:2 3:1 5:1 6:1 ) 5:1.5 0:1.5 | ( 3:2~s 5:1 ) 6:4~v 0:1 /", at=b, vel=0.52, gain=0.60, place=0.18, wet=0.6)
    p.play("guqin", "6,,:2~l 3,:2 | 0:4 | 2,:2~l 6,:2 | 0:4 | 5,,:2~l 2,:2 | 0:2 3,:2~s | 3,,:2~l 7,,:2 | 6,,:4~l /", at=b, vel=0.42, gain=0.75, place=-0.1, wet=0.4)
    p.play("harp", "0:3 6:.25 1':.25 3':.25 6':.25 / 0:7 2':.25 3':.25 6':.25 2'':.25 / 0:7 5:.25 1':.25 2':.25 5':.25 / 0:7 6:.25 3':.25 6':.25 3'':.25 /", at=b, vel=0.34, gain=0.4, place=0.35, ring=3, wet=0.6)
    p.play("vibes", "3':8 2':8 / 5:8 6:8 /", at=b, vel=0.4, gain=0.09, place=-0.3, wet=0.7)
    p.hit("bell", "o", at=16, vel=0.45, gain=0.12, wet=0.7, place=0.4)
    p.hit("bell", "o", at=48, vel=0.4, gain=0.12, wet=0.7, place=-0.4)
    p.faders(xiao=-3, glass=3.5, vibes=5, harp=4, bell=22)
    return p


def river():
    """雾渡: a rocking boat, six to the bar, in the mode that never quite comes home (re)."""
    p = Piece("river", 138, 156, 62, "hall", bar=6, rubato=[(0, 0.96), (46, 1.0), (48, 0.95), (52, 1.0), (94, 1.0), (96, 0.95), (100, 1.0), (150, 0.94)])
    R = {"2": "2, 6, 2 3 6", "6": "6,, 3, 6, 1 3", "5": "5,, 2, 5, 1 2", "1": "1, 5, 1 2 5", "4": "4,, 1, 4, 6, 1", "3": "3, 7, 2 3 6"}
    seq = lambda s: [(R[n], 6) for n in s.split()]
    rock = [0, 2, 3, 4, 3, 1]
    p.play("zheng", arp(seq("2 2 2 5 1 2 6 4 5 2 4 5 6 5 6 2 1 2 4 1 6 5 5 2 2 2"), rock, 1, 0.40, 0.2), gain=0.66, place=-0.3, ring=2.0, wet=0.32)
    p.play("bass_pluck", " ".join(f"{R[n].split()[0]}:6@.42" for n in "2 2 2 5 1 2 6 4 5 2 4 5 6 5 6 2 1 2 4 1 6 5 5 2 2 2".split()), gain=0.4, wet=0.2)
    p.play("erhu", """0:12 ( 2:3 5:2 6:1 ) | 5:4~v 3:2 / ( 5:2 3:1 2:2 1:1 ) | 2:5~v 0:1 / ( 6:3~g 5:2 6:1 ) | ( 1':3~v 6:2 5:1 ) / ( 3:2 5:1 2:2 3:1 ) | 2:5~v 0:1 /""", at=-6 + 6, vel=0.62, gain=0.56, place=0.12, wet=0.38)
    b = 60
    p.play("erhu", """( 2':3~s 1':2 6:1 ) | 5:4~v 6:2 / ( 1':2 6:1 5:2 3:1 ) | 5:5~v 0:1 / ( 6:2 1':1 2':2 3':1 ) | ( 2':3~v 1':2 6:1 ) / ( 5:2 3:1 5:1 1:2 ) | 2:5~v 0:1 /""", at=b, vel=0.72, gain=0.58, place=0.12, wet=0.38)
    p.play("cellos", "4,:6 5,:6 6,:6 5,:6 6,:6 2:6 1:6 2:6", at=b, vel=0.44, gain=0.30, place=-0.2)
    p.play("violas", "6:6 5:6 1':6 2':6 / 3':6 2':6 5:6 6:6", at=b, octave=-1, vel=0.4, gain=0.2, place=0.35, wet=0.45)
    # a flute somewhere in the fog has the theme, and the bow answers from the boat
    c = 108
    p.play("xiao", "( 3:2 6:3~g 5:1 ) | 6:5~v 0:1 / 0:12 / ( 6:1 2':3~v 1':2 ) | 6:5~v 0:1 / 0:12 /", at=c, octave=1, vel=0.46, gain=0.40, place=0.5, wet=0.75)
    p.play("erhu", "0:12 / ( 2:2 3:1 5:3 ) | 3:5~v 0:1 / 0:12 / ( 2:2 1:1 3:3~s ) | 2:5~v 0:1 /", at=c, vel=0.5, gain=0.52, place=0.12, wet=0.4)
    p.play("cellos", "4,:6 1:6 6,:6 5,:6 5,:6 2:6 2:6 2:6", at=c, vel=0.36, gain=0.26, place=-0.2)
    p.hit("block", "o.........o. ............", step=1, times=6, at=12, vel=0.32, gain=0.16, place=0.4, wet=0.5)
    p.faders(erhu=-2.5, zheng=1, bass_pluck=2, cellos=2.5, violas=4, block=23)
    return p


def plague():
    """瘴雨: the "bitter" tuning of the north-west, whose fourth is high and seventh low, both sliding."""
    p = Piece("plague", 54, 56, 62, "temple", rubato=[(0, 0.95), (12, 1.0), (26, 0.94), (30, 1.0), (54, 0.88)])
    p.hit("dagu", "o...g... ........ o...g... ........", step=1, times=2, at=0, vel=0.5, gain=0.6, wet=0.45, length=2.5)
    p.hit("gong", "g", at=0, vel=0.7, gain=0.32, wet=0.6)
    p.hit("gong", "g", at=28, vel=0.7, gain=0.3, wet=0.6)
    p.play("cellos_trem", "5,:8 5,:4 4,:4 / 5,:8 b7,:4 5,:4 / 1:8 4,:4 5,:4 5,:8 /", vel=0.34, gain=0.20, place=-0.25, wet=0.45)
    p.play("basses", "5,:8 5,:4 4,:4 / 5,:8 b7,,:4 5,:4 / 1,:8 4,:4 5,:4 5,:8 /", vel=0.36, gain=0.26, wet=0.3)
    p.play("guqin", "5,,:3~l b7,:1~s | 1:1.5~v b7,:.5 5,:2~v / 0:4 | 4,:1 5,:1~v 0:2 /", at=0, vel=0.6, gain=1.0, place=-0.1, wet=0.4)
    p.play("erhu", """( 5:1.5~s b7:.5 1':2~v ) | ( b7:1~v 5:.5 4:.5 5:2~v ) / ( 4:1~d 2:.5 1:.5 2:1.5~v ) 0:.5 | ( 4:.5 5:.5 2:3~v ) /""", at=12, vel=0.62, gain=0.56, place=0.12, wet=0.45)
    # the theme, gone sour
    p.play("xun", "( 5,:1 1:1.5~g b7,:.5 1:1 ) | ( 4:2.5~v 2:.5 1:1 ) / 0:4 | 0:1 ( 1:1 2:1 4:1 ) | 5:4~v /", at=28, vel=0.5, gain=0.40, place=-0.3, wet=0.55)
    p.play("erhu", """0:8 ( 2':1.5~d 1':.5 b7:1~v 1':1 ) | ( b7:.5 5:.5 4:1~v 5:2~v ) / ( 2:1~s 4:1 1:.5 2:.5 4:1 ) | 5:3~n 0:1 /""", at=32, vel=0.68, gain=0.56, place=0.12, wet=0.45)
    p.play("guqin", "5,,:2~l 0:1 5,:1~s | 4,:2~v 2,:2 | 1,:3~l 2,:1 | 5,,:4~l | b7,,:2~v 1,:2 | 5,,:3~l 4,:1~f | 5,,:4~l /", at=28, vel=0.52, gain=0.95, place=-0.1, wet=0.4)
    p.hit("bell", "o", at=20, vel=0.4, gain=0.10, wet=0.7, place=0.5, speed=2 ** (-2 / 12))
    p.faders(erhu=-3, xun=6, basses=1, cellos_trem=3, dagu=10, gong=12, bell=29)
    return p


def market():
    """灯市: lanterns and elbows. Bamboo flute, pipa, wood and a small gong."""
    p = Piece("market", 116, 96, 62, "court", rubato=[(0, 1.0), (62, 1.02), (94, 0.97)])
    A = """5:.5 6:.5 1':.5 6:.5 5:1~g 3:.5 5:.5 | 6:.5 5:.5 3:.5 2:.5 3:2~t / 5:.5 3:.5 5:.5 6:.5 1':1~g 6:.5 1':.5 | ( 2':.5 3':.5 ) 2':.5 1':.5 6:2~v /
    1':.75 2':.25 1':.5 6:.5 5:.5 6:.5 3:1 | 2:.5 3:.5 5:.5 6:.5 3:2~t / 2:.5 3:.5 2:.5 1:.5 6,:.5 1:.5 2:.5 3:.5 | 1:1~g 1:.5 5,:.5 1:1.5 0:.5 /"""
    B = """( 3':1 2':.5 3':.5 ) 1':1 6:1 | 2':1.5~v 3':.5 2':2 / 1':.5 1':.5 6:.5 5:.5 6:1~g 1':1 | 5:3.5~t 0:.5 /
    6:.75 1':.25 6:.5 5:.5 3:1 5:1 | 2:.5 5:.5 3:.5 2:.5 1:.5 2:.5 3:1 / 5:.5 6:.5 5:.5 3:.5 2:.5 3:.5 5:.5 6:.5 | 1':1~g 5:.5 6:.5 1':1.5 0:.5 /"""
    p.play("dizi", A, vel=0.7, octave=1, gain=0.44, place=0.15, wet=0.26)
    p.play("pipa", A, at=32, vel=0.68, octave=0, gain=0.80, place=-0.2, wet=0.22)
    p.play("dizi", B, at=64, vel=0.74, octave=1, gain=0.50, place=0.15, wet=0.26)
    p.play("pipa", B, at=64, vel=0.5, octave=0, gain=0.42, place=-0.25, wet=0.22)
    p.play("dizi", "0:8 / 0:4 | 0:2 6:.5 1':.5 2':1~t / 0:8 / 0:4 | 0:1 5:.5 6:.5 1':1.5 0:.5 /", at=32, vel=0.5, octave=1, gain=0.30, place=0.4, wet=0.35)
    ch = "1 6 1 6 4 1 2 1  1 6 1 5 4 1 2 1  6 5 4 5 6 5 2 1"
    comp = " ".join(" ".join(f"{t[0]}:.5@.5 {t[2]}+{t[3]}:.5@.36 {t[1]}:.5@.42 {t[2]}+{t[4]}:.5@.36" for _ in range(2)) for t in (C[n].split() for n in ch.split()))
    p.play("zheng", comp, gain=0.52, place=-0.4, ring=0.45, wet=0.22, octave=0)
    p.play("bass_pluck", " ".join(f"{C[n].split()[0]}:1@.62 0:1 {C[n].split()[1]}:1@.5 0:1" for n in ch.split()), gain=0.6, wet=0.15)
    p.hit("block", "x.xx x.x. x.xx x.xo", step=0.5, times=12, vel=0.5, gain=0.20, place=0.35, wet=0.25)
    p.hit("tanggu", "x..o x.o. x..o xoo.", step=0.5, times=12, vel=0.42, gain=0.42, place=-0.1, wet=0.25, length=0.6, speed=1.35)
    p.hit("smallgong", "........ ......x. ........ ....x.o.", step=0.5, times=6, vel=0.5, gain=0.10, place=0.5, wet=0.4)
    p.hit("shaker", "o.oo", step=0.25, times=96, at=0, vel=0.32, gain=0.10, place=-0.5, wet=0.2)
    p.faders(pipa=1, block=11, tanggu=9, smallgong=28, shaker=26)
    return p


def mirror():
    """照影: the theme and its reflection. What rises on the left falls on the right, one beat late."""
    p = Piece("mirror", 76, 64, 67, "temple", rubato=[(0, 1.0), (30, 0.97), (34, 1.0), (62, 0.92)])
    tune = "3:1 6:1.5 5:.5 6:1 | 2':2.5 1':.5 6:1 / 5:1 3:.5 5:.5 6:.5 1':.5 5:1 | 3:3 0:1 /"
    notes, _ = read(tune, 67)
    axis = 67 + 9  # la: reflected in semitones, so the mirror image is slightly wrong
    image = [Note(n.beat + 1, n.beats, 2 * axis - n.midi - 5, n.vel, n.orn, n.slur, n.end) for n in notes]
    for start, v in ((0, 0.5), (32, 0.55)):
        p.play("harp", notes, at=start, vel=v, gain=0.9, place=-0.75, ring=1.8, wet=0.4)
        p.play("harp", image, at=start, vel=v, gain=0.72, place=0.75, ring=1.8, wet=0.55)
    p.play("violins", "3':8 b2':6 0:2 / 3':8 b2':7 0:1 /", at=0, vel=0.34, gain=0.13, place=-0.4, wet=0.6)
    p.play("vibes", "0:4 6':8 b7':4 / 0:4 5':8 #4':4 /", at=0, vel=0.4, gain=0.10, place=0.4, wet=0.65)
    p.play("glass", "0:16 6:16 / 3':12 b2':4 /", at=16, vel=0.4, gain=0.07, wet=0.7)
    p.play("bass_pluck", "6,,:1.5 6,,:.5 0:2 | 6,,:1.5 b2,:.5 0:2 / 6,,:1.5 6,,:.5 0:2 | 3,,:1.5 4,,:.5 0:2 /" * 4, at=0, vel=0.55, gain=0.62, wet=0.25)
    b = 16
    p.play("erhu", "( 6:3~n b7:1 ) | ( 6:2~v 3:2 ) / ( b2':2~s 1':1 6:1 ) | 3:3~v 0:1 /", at=b, vel=0.46, gain=0.42, place=0.0, key=67, wet=0.5)
    p.play("erhu", "( 3':2~v b2':1 3':1 ) | ( 6':2.5~v 5':.5 3':1 ) / ( b2':1.5~d 1':.5 6:1 b7:1 ) | 6:3~v 0:1 /", at=48, vel=0.56, gain=0.44, place=0.0, key=67, octave=0, wet=0.5)
    p.play("cellos_trem", "6,:8 b2:4 1:4 / 6,:8 4,:4 3,:4 /", at=32, vel=0.36, gain=0.22, place=-0.2, wet=0.4)
    p.hit("clapper", "o......o ..o.....", step=0.5, times=8, vel=0.3, gain=0.10, place=0.3, wet=0.6)
    p.hit("bell", "o....... ........ ........ ........", step=1, times=2, vel=0.4, gain=0.12, place=-0.5, wet=0.7)
    p.faders(erhu=-1, violins=3, vibes=4, glass=6, clapper=25, bell=24)
    return p


def tribal():
    """鼓道: marsh drums, twelve to the bar, threes against twos, and a flute that growls."""
    p = Piece("tribal", 212, 192, 62, "court", bar=12)
    for k in range(16):
        v = 0.55 + 0.25 * min(k / 6, 1) - (0.2 if k in (8, 9) else 0)
        at = 12 * k
        p.hit("dagu", "X.....x..o.. "if k % 2 == 0 else "X..o..x..x.o", at=at, step=1, vel=v * 0.9, gain=0.62, wet=0.3, length=1.6)
        p.hit("hand", "..xo.x..xo.x" if k % 4 != 3 else "x.xox.xxoxxx", at=at, step=1, vel=v, gain=0.50, place=-0.35, wet=0.22)
        p.hit("log", "x..x..x.x.x." if k > 1 else "x.....x.....", at=at, step=1, vel=v * 0.8, gain=0.34, place=0.4, wet=0.25)
        if k >= 4:
            p.hit("frame", "...o.x...o.x", at=at, step=1, vel=v * 0.8, gain=0.34, place=0.15, wet=0.25)
        p.hit("shaker", "o.oo.oo.oo.o", at=at, step=1, vel=0.36, gain=0.12, place=-0.6, wet=0.2)
    p.play("cellos", "6,:24 6,:12 5,:12 / 6,:24 1:12 5,:12 / 6,:24 5,:24 / 2:12 1:12 5,:12 6,:12 /", at=0, vel=0.42, gain=0.34, place=-0.15, wet=0.35)
    p.play("basses", "6,:24 6,:12 5,:12 / 6,:24 1:12 5,:12 / 6,:24 5,:24 / 2:12 1:12 5,:12 6,:12 /", at=0, octave=-1, vel=0.42, gain=0.30)
    # the theme as a call, an answer in the low strings, another call
    p.play("tribal", "( 3:3 6:5~g 5:1 6:3 ) | ( 2':5~v 1':1 6:3 ) 0:3 / 0:24 / ( 6:4~s 1':2 2':3 1':3 ) | 6:6 ( 5:1 3:2 ) 0:3 /", at=24, vel=0.68, gain=0.40, place=0.2, octave=0, wet=0.42)
    p.play("zheng", "0:24 / 6,:2 1:1 2:3 3:2 2:1 1:3 | 6,:2 5,:1 6,:9~v / 0:24 /", at=24, vel=0.6, gain=0.75, place=-0.3, ring=1.0)
    p.play("tribal", "( 3':3~d 2':1 1':2 2':6~v ) | ( 1':2 6:1 5:3 6:6~v ) / ( 5:2 6:1 1':3 6:2 5:1 3:3 ) | 5:9~t 0:3 / ( 3':3~s 2':1 1':2 6:6~v ) | ( 2':2 1':1 6:3 5:3 3:3 ) / 6:12~v | 0:12 /", at=96, vel=0.78, gain=0.42, place=0.2, wet=0.42)
    p.play("zheng", ("6,:2 3:1 6:2 3:1 6,:2 3:1 5:2 3:1 | 6,:2 3:1 6:2 3:1 1:2 3:1 5:1 3:1 2:1 /" * 4), at=96, vel=0.48, gain=0.52, place=-0.35, ring=0.7)
    p.faders(dagu=3.5, hand=3.5, log=5, frame=8, shaker=24)
    return p


def dream():
    """旧梦: the theme walks backwards. Memory gets the notes right and the order wrong."""
    p = Piece("dream", 60, 72, 63, "dream", rubato=[(0, 0.95), (30, 1.0), (36, 0.94), (40, 1.0), (70, 0.88)])
    back = "6,:3 2:1 | ( 1:.5 3:.5 2:.5 5:.5 ) 3:2~v / 5:1 ( 6:.5 7:.5 1':2~v ) | 5:1 3:.5 5:1.5 2:1 / 0:2 3:2 | 5:1 ( 1':.5 6:.5 5:.5 3:.5 ) 5:1 / 6:1 ( 1':.5 2':2.5~v ) | 6:1 5:.5 6:1.5 3:1 | 3:4~v /"
    p.play("xiao", back, at=0, vel=0.46, gain=0.52, place=0.1, wet=0.62)
    ch = "6h 1 4 5h 3q 1 2 6h 6h"
    p.play("harp", arp([(C[n], 4) for n in ch.split()], [0, 2, 3, 4, 5, 4, 3, 2], 0.5, 0.36), gain=0.55, place=-0.3, ring=3.2, wet=0.5)
    p.play("violins", "3':8 1':4 2':4 / 3':4 5':4 6':8 3':4 /", at=0, vel=0.3, gain=0.12, place=-0.35, wet=0.7)
    p.play("violas", "1:4 3:4 1:4 2:4 / 2:4 3:4 6:4 3:8 /", at=0, vel=0.34, gain=0.17, place=0.35, wet=0.6)
    c = 36
    # the right way round, for once, but higher and far away
    p.play("glass", "3:2 6:2.5 5:.5 6:1 | 2':5 1':1 / 6:4 5:4 3:7 0:9 /", at=c, octave=1, vel=0.5, gain=0.12, place=0.3, wet=0.7)
    p.play("erhu", "0:12 / 0:2 ( 3:1 5:1 | 6:3~v 5:.5 3:.5 | 2:2~s 3:2~v ) / 0:1 ( 5:1 3:1 2:1 | 1:2~v 2:1 6,:1 | 6,:4~v ) /", at=c, vel=0.42, gain=0.46, place=0.05, octave=1, wet=0.55)
    p.play("harp", arp([(C[n], 4) for n in ("6 2 4 6h 5 1 4 2 6").split()], [0, None, 2, 4, None, 3, 5, None], 0.5, 0.36), at=c, gain=0.55, place=-0.3, ring=3.2, wet=0.5)
    p.play("cellos", roots("6 2 4 6 5 1 4 2 6", up=1, vel=0.36), at=c, gain=0.24, place=-0.2, wet=0.45)
    p.play("vibes", "0:4 #4':4 5':4 0:4 6':8 0:4 3':8 /", at=c, vel=0.4, gain=0.08, place=-0.5, wet=0.7)
    p.hit("bell", "o......... ........", step=2, times=2, vel=0.35, gain=0.10, place=0.5, wet=0.7, speed=2 ** (1 / 12))
    p.faders(glass=4, vibes=3.5, violins=3, bell=22)
    return p


def battle():
    """交锋. Layer 0 carries any fight; layer 1 comes in when it turns serious."""
    p = Piece("battle", 144, 128, 65, "court")
    p.entrances = (28, 60, 92)  # a bar before each of its three tunes
    # the pipa turns around each chord without ever letting go of its root
    turn = {
        "6": "6, 6, 3 6, 5 6, 3 2 6, 6, 1 6, 2 6, 1 5,", "4": "4, 4, 1 4, 5 4, 1 6, 4, 4, 1 4, 3 1 2 1",
        "5": "5, 5, 2 5, 6 5, 2 1 5, 5, 2 5, 3 2 5 3", "2": "2, 2, 6, 2, 3 2, 1 6, 2, 2, 6, 2, 1 6, 2 3",
        "1": "1, 1, 5, 1, 3 1, 5, 6, 1, 1, 5, 1, 2 1 5, 6,", "3": "3, 3, 7, 3, 5 3, 3 2 3, 3, 7, 3, 2 7, 5, 7,",
    }  # fmt: skip
    root = "6 6 4 6 6 6 2 6  6 2 1 3 5 1 3 6  4 5 6 6 4 5 2 3  6 6 4 5 6 1 2 3"
    for k, (name, v) in enumerate(zip(root.split(), [0.6] * 8 + [0.48] * 8 + [0.54] * 16)):
        accents = (1.25, 0.8, 1.0, 0.8, 1.1, 0.8, 1.0, 0.85) * 2
        p.play("pipa", " ".join(f"{t}:.25@{v * a:.2f}" for t, a in zip(turn[name].split(), accents)), at=4 * k, gain=0.55, place=-0.3, wet=0.16, tight=0.004, shape=0.5)
    chug = lambda n: " ".join(f"{C[n].split()[0]}:.5@{v}" for v in (0.8, 0.45, 0.5, 0.72, 0.45, 0.5, 0.75, 0.5))
    p.play("cello_short", " / ".join(chug(n) for n in root.split()) + " /", gain=0.62, place=0.2, wet=0.16, tight=0.004, voice="spic")
    # the theme at a run
    fast = "3:.5 6:1~g 5:.25 6:.25 2':1.5 1':.5 | 6:1 5:.5 3:.5 5:2~v / 3:.5 6:1~g 5:.25 6:.25 3':1.5 2':.5 | ( 1':.5 2':.5 ) 6:3~v / 2:.5 5:1~g 3:.25 5:.25 1':1.5 6:.5 | 5:1 3:.5 2:.5 3:2~v / 3:.5 5:.5 2:.5 3:.5 1:.5 2:.5 5,:1 | 6,:3~v 0:1 /"
    p.play("dizi", fast, at=32, vel=0.72, gain=0.34, place=0.2, octave=1, wet=0.22, tight=0.005)
    p.play("dizi", "( 6:1 1':1 ) 2':2~v | ( 5':.5 3':.5 ) 2':1 3':2~t / ( 3':.5 2':.5 ) 1':1 6:1 1':1 | 6:3.5~v 0:.5 / ( 6:1 1':1 ) 4':2~v | ( 3':.5 2':.5 ) 1':1 2':2~t / 3':.5 2':.5 1':.5 6:.5 5:.5 3:.5 5:.5 6:.5 | 3:3.5~v 0:.5 /", at=64, vel=0.74, gain=0.42, place=0.2, wet=0.22, tight=0.005)
    p.play("pipa", """6:.5 1':.5 2':1 3':2~r | 2':.5 1':.5 6:1 1':2~r / 1':.5 2':.5 4':1 3':1 1':1 | 2':3~r 0:1 /
        6:.5 1':.5 3':1 2':.5 3':.5 1':1 | 2':.5 3':.5 5':3~r / 4':.5 3':.5 2':1 6:1 1':1 | 3':3.5~r 0:.5 /""", at=96, vel=0.78, gain=0.85, place=0.2, wet=0.22, tight=0.004)
    beats = ("X..xx.X. x.X.x.xo", "X..xx.X. xoX.xx.o", "X.oxx.X. x.X.x.xo", "X..xx.Xo x.X.xxxo")
    fills = ("X..xx.X. xxX.xxXX", "X.xxX.xx X.xxXxXX", "X..xx.X. xXxXxXXX", "X.X.xxXx xxxxXXXX")
    edges = ("..o...o. ..o..oo.", "..o..oo. ..o.o.o.", "..o.o.o. o.o..oo.", "..o.xxo. xxxxxxxx")
    for k in range(16):
        p.hit("tanggu", fills[k // 4] if k % 4 == 3 else beats[(k + k // 4) % 4], at=k * 8, step=0.5, vel=0.66, gain=0.60, wet=0.2, length=0.9, tight=0.004)
        p.hit("tanggu_edge", edges[k % 4], at=k * 8, step=0.5, vel=0.5, gain=0.30, place=0.3, wet=0.2)
    p.hit("block", "x.x.x.xx", step=0.5, times=32, vel=0.4, gain=0.14, place=0.45, wet=0.2)
    p.hit("smallgong", "x...............", step=2, times=4, vel=0.6, gain=0.14, place=0.5, wet=0.4)
    # --- layer 1 -----------------------------------------------------------------
    L = dict(layer=1)
    dbl = ("XoxoxoXo xoXoxoxx", "XoxoXoxo XoxoxoXx", "XooxooXo oxooXoxo")
    low = ("X..X..X. ..X.X...", "X..X..X. ..X...X.", "X..X.X.. X..X.X..", "X..X..X. X.X.XXXX")
    for k in range(16):
        p.hit("dagu", low[k % 4], at=k * 8, step=0.5, vel=0.78, gain=0.75, wet=0.25, length=1.0, **L)
        p.hit("tanggu_rim", dbl[k % 3], at=k * 8, step=0.5, vel=0.5, gain=0.18, place=-0.4, wet=0.2, **L)
    p.hit("gong", "x", at=0, vel=0.95, gain=0.40, wet=0.4, **L)
    p.hit("gong", "o", at=64, vel=0.9, gain=0.34, wet=0.4, **L)
    p.hit("cymbal", "o...............", at=32, step=2, times=3, vel=0.6, gain=0.20, wet=0.4, place=-0.3, **L)
    p.play("violins", fast, at=32, vel=0.74, gain=0.40, place=-0.25, wet=0.28, octave=0, tight=0.005, **L)
    p.play("erhu", "( 6:1 1':1 ) 2':2~v | ( 5':.5 3':.5 ) 2':1 3':2~v / ( 3':.5 2':.5 ) 1':1 6:1 1':1 | 6:3.5~v 0:.5 / ( 6:1 1':1 ) 4':2~v | ( 3':.5 2':.5 ) 1':1 2':2~v / 3':.5 2':.5 1':.5 6:.5 5:.5 3:.5 2:.5 1:.5 | 3:3.5~v 0:.5 /", at=64, vel=0.85, gain=0.56, place=0.1, wet=0.26, tight=0.005, **L)
    p.play("horns", "0:32 / 6,:4 2:4 1:4 3:4 5,:4 1:4 3:2 7,:2 6,:4 / 4:4 5:4 6:8 4:4 5:4 2:4 3:4 / 6,:6 6,:2 4,:4 5,:4 / 6,:4 1:4 2:4 3:3 0:1 /", at=0, vel=0.7, gain=0.32, place=-0.15, wet=0.35, **L)
    p.play("trombones", " ".join(f"{C[n].split()[0]}'{':1@.8'} 0:1 {C[n].split()[0]}'{':.5@.7'} 0:1.5" for n in root.split()), octave=-1, gain=0.26, place=0.3, wet=0.3, **L)
    p.play("cellos_trem", "6,:16 6,:4 1:4 2:4 3:4", octave=-1, at=96, vel=0.6, gain=0.30, wet=0.3, **L)
    p.play("violins", "3':8~n 4':4 5':4 / 6':4 5':4 2':4 #5':3.5 0:.5 /", at=96, vel=0.62, gain=0.28, place=-0.3, wet=0.35, **L)
    p.play("zheng", "0:15 6':1~z / 0:15 3':1~z / 0:15 6':1~z / 0:15 5':1~z /" * 2, at=0, vel=0.6, gain=0.44, place=-0.45, wet=0.25, **L)
    p.faders(dizi=3, cello_short=-2, tanggu=2.5, tanggu_edge=7.5, block=15, smallgong=28)
    p.faders(layer=1, erhu=2, violins=1, zheng=3.5, gong=5, tanggu_rim=12, cymbal=25)
    return p


def boss():
    """魔障: seven to the bar, a flat second that will not resolve, bronze and low brass."""
    p = Piece("boss", 276, 252, 61, "temple", bar=7)
    p.entrances = (0, 105, 161)
    low = {"a": "6,, 6,, 3, 6,, b7,, 6,, 3,", "b": "6,, 6,, 3, 6,, 1, b7,, 6,,", "c": "4,, 4,, 1, 4,, 5,, 4,, 1,", "d": "b7,, b7,, 4, b7,, 1, b7,, 4,", "e": "3,, 3,, 7,, 3,, 4,, 3,, 7,,"}
    form = "aaab aaab ccaa ddee aaab ccdd aaab ddee ccde"
    line = " / ".join(" ".join(f"{t}:1@{v}" for t, v in zip(low[c].split(), (0.9, 0.5, 0.75, 0.5, 0.85, 0.55, 0.6))) for c in form.replace(" ", ""))
    p.play("cello_short", line + " /", gain=0.66, place=0.2, wet=0.18, tight=0.004, voice="spic")
    p.play("pipa", line + " /", octave=1, gain=0.42, place=-0.35, wet=0.2, tight=0.004)
    for k in range(36):
        p.hit("dagu", ("X.x.XxX", "X.X.XXX", "X.xXxXX")[k // 4 % 3] if k % 4 == 3 else ("X.x.X.o", "X.x.X.x", "X.xoX.o")[k % 3], at=k * 7, step=1, vel=0.74, gain=0.72, wet=0.3, length=1.1)
        p.hit("tanggu_edge", "..o.o.o" if k % 2 == 0 else "..o.oxo", at=k * 7, step=1, vel=0.5, gain=0.26, place=0.35, wet=0.25)
    p.hit("gong", "x", at=0, vel=0.85, gain=0.42, wet=0.45)
    p.hit("gong", "o", at=112, vel=0.85, gain=0.34, wet=0.45)
    omen = "( 6:7~v b7:4 6:3 ) | 3:12~v 0:2 / ( 6:7 b7:4 1':3 ) | b7:7 6:5~v 0:2 /"
    p.play("xun", omen, at=28, vel=0.62, gain=0.42, place=-0.2, wet=0.5)
    p.play("erhu", omen, at=28, vel=0.76, gain=0.50, place=0.1, wet=0.32)
    tune = "3:4 6:7~g 5:3 | 6:4 b7:10~v / 6:4 5:3 3:4 4:3 | 3:12~v 0:2 /"
    tune2 = "3':4 6':7~d 5':3 | 4':4 3':10~v / 1':4 b7:3 6:4 b7:3 | 6:12~v 0:2 /"
    p.play("dizi", tune, at=112, vel=0.7, gain=0.36, place=0.25, wet=0.35, octave=1)
    p.play("dizi", tune2, at=168, vel=0.72, gain=0.36, place=0.25, wet=0.35, octave=0)
    L = dict(layer=1)
    for k in range(36):
        p.hit("tanggu", ("XxxxXXX", "XoXxXxX", "xXxXxXX")[k // 4 % 3] if k % 4 == 3 else ("XoxoXox", "XoxxXox", "XoxoXxo", "XxoxXox", "XoxoXoX")[k % 5], at=k * 7, step=1, vel=0.72, gain=0.52, place=-0.2, wet=0.25, length=0.7, **L)
        if k % 2 == 0:
            p.hit("tanggu_rim", "x...x..", at=k * 7, step=1, vel=0.6, gain=0.2, place=0.4, wet=0.3, **L)
    br = {"a": "6,", "b": "6,", "c": "4,", "d": "b7,", "e": "3,"}
    p.play("trombones", " / ".join(f"{br[c]}:4@.85 {br[c]}:2@.65 0:1" for c in form.replace(" ", "")), octave=-1, gain=0.34, place=0.25, wet=0.35, **L)
    p.play("horns", "0:56 / 1:14 1:14 6,:14 6,:14 / 2:14 b2:14 3:14 7,:14 / 1:14 1:14 2:14 4:14 / 3:14 3:14 2:14 7,:14 / 1:14 4:7 3:7 /", at=0, vel=0.7, gain=0.32, place=-0.2, wet=0.4, **L)
    p.play("violins", tune, at=112, vel=0.8, gain=0.40, place=-0.3, wet=0.35, octave=0, **L)
    p.play("erhu", tune2, at=168, vel=0.88, gain=0.55, place=0.1, wet=0.32, key=61, octave=0, **L)
    p.play("violins", "6':7 b7':7 6':14 / 5':7 b7':7 6':7 #5':7 /", at=0, octave=-1, vel=0.6, gain=0.26, place=-0.3, wet=0.4, **L)
    p.play("cellos_trem", "6,:28 4,:14 3,:14", at=196, vel=0.6, gain=0.32, wet=0.35, **L)
    p.play("violins", "4':14 3':14 b2':14 3':7 #5':6 0:1 /", at=196, octave=0, vel=0.7, gain=0.30, place=-0.3, wet=0.4, **L)
    p.hit("cymbal", "o", at=112, vel=0.7, gain=0.24, wet=0.4, **L)
    p.hit("cymbal", "o", at=196, vel=0.7, gain=0.24, wet=0.4, **L)
    p.hit("gong", "x", at=56, vel=0.95, gain=0.36, wet=0.45, **L)
    p.faders(dizi=3.5, xun=6, cello_short=-2.5, tanggu_edge=10)
    p.faders(layer=1, erhu=2, violins=1, tanggu=4, tanggu_rim=12, gong=3, cymbal=19)
    return p


def fate():
    """宿命: the last fight. The whole theme, for once unafraid, over the drums of every chapter before."""
    p = Piece("fate", 126, 136, 65, "hall")
    p.entrances = (0,)
    WAY_FULL = WAY_RISING.replace("~g", "")
    root = "6 6 " + WAY_BASS + " " + WAY_BASS + " " + CLIMB_BASS + " 4 5 6 6 4 5 2 3"
    names = root.split()
    chug = lambda n: " ".join(f"{C[n].split()[k]}:.5@{v}" for k, v in ((0, 0.85), (0, 0.45), (1, 0.6), (0, 0.45), (0, 0.8), (0, 0.45), (1, 0.7), (0, 0.5)))
    p.play("cello_short", " / ".join(chug(n) for n in names) + " /", gain=0.58, place=0.2, wet=0.2, tight=0.004, voice="spic")
    p.play("basses", roots(" ".join(names), vel=0.6, up=1), octave=-1, gain=0.34)
    for k in range(17):
        p.hit("dagu", "X..x..X. x.x.X.x." if k % 4 != 0 else "X..x..X. x.X.XXXX", at=k * 8, step=0.5, vel=0.76, gain=0.72, wet=0.3, length=1.2)
        p.hit("tanggu_edge", "o.oxo.ox o.oxoxox", at=k * 8, step=0.5, vel=0.5, gain=0.26, place=0.35, wet=0.25)
    p.hit("gong", "X", at=0, vel=0.9, gain=0.44, wet=0.45)
    a = 8
    p.play("erhu", WAY_FULL, at=a, vel=0.8, gain=0.60, place=0.08, wet=0.32)
    p.play("zheng", arp([(C[n], 4) for n in WAY_BASS.split()], [0, 2, 3, 4, 5, 4, 3, 2], 0.25, 0.5), at=a, gain=0.46, place=-0.4, ring=1.2)
    p.play("horns", roots(WAY_BASS, vel=0.55, up=1), at=a, gain=0.26, place=-0.2, wet=0.4)
    b = 40
    p.play("violins", WAY_FULL, at=b, octave=0, vel=0.8, gain=0.44, place=-0.25, wet=0.34)
    p.play("dizi", WAY_FULL, at=b, octave=0, vel=0.66, gain=0.28, place=0.3, wet=0.34)
    p.play("horns", "6,:2 3:2 2:4 1:2 5:2 3:4 / 5,:2 2:2 1:4 3:2 5,:2 6,:4 /", at=b, vel=0.7, gain=0.34, place=-0.2, wet=0.4)
    p.play("violas", "3:4 6:4 5:4 3:4 2:4 5:4 5:2 6,:2 3:4", at=b, vel=0.55, gain=0.26, place=0.3)
    p.hit("cymbal", "x", at=b, vel=0.7, gain=0.26, wet=0.45)
    c = 72
    p.hit("gong", "x", at=c, vel=0.9, gain=0.36, wet=0.45)
    p.play("erhu", CLIMB, at=c, vel=0.88, gain=0.56, place=0.08, wet=0.32)
    p.play("violins", CLIMB, at=c, vel=0.84, gain=0.44, place=-0.25, wet=0.36)
    p.play("horns", "4,:4 5,:4 6,:4 3,:4 4,:4 5,:4 2:2 3:2 6,:4", at=c, vel=0.75, gain=0.34, place=-0.2, wet=0.4)
    p.play("trombones", "4,:4 5,:4 6,:4 3,:4 4,:4 5,:4 2,:2 3,:2 6,:4", octave=-1, at=c, vel=0.7, gain=0.28, place=0.25, wet=0.4)
    p.play("zheng", arp([(C[n], 4) for n in CLIMB_BASS.split()], [0, 2, 3, 4, 5, 4, 3, 2], 0.25, 0.55), at=c, gain=0.46, place=-0.4, ring=1.2)
    # the drums stop pushing; the water looks back
    d = 104
    p.play("glass", "1':8 6:8 / 4':4 5':4 2':4 3':4 /", at=d, octave=0, vel=0.5, gain=0.14, wet=0.7)
    p.play("erhu", "( 1':4~v 2':4 ) | ( 3':6~v 1':1 6:1 ) / ( 4:4 5:4 ) | ( 6:4~v #5:3.5 ) 0:.5 /", at=d, vel=0.7, gain=0.56, place=0.08, wet=0.4)
    p.play("cellos_trem", "4,:4 5,:4 6,:8 4,:4 5,:4 2:4 3:4", at=d, vel=0.55, gain=0.34, place=-0.2, wet=0.35)
    p.play("violins", "4':4 5':4 6':8 / 4':4 5':4 6':4 #5':3.5 0:.5 /", at=d, octave=-1, vel=0.6, gain=0.26, place=-0.3, wet=0.4)
    p.faders(erhu=1, dizi=2, cello_short=2, horns=1.5, trombones=2, zheng=2, dagu=3, tanggu_edge=12, cymbal=21, glass=6)
    return p


def shop():
    """货郎: the pedlar's rattle, a pipa that haggles."""
    p = Piece("shop", 100, 64, 67, "court")
    p.play("pipa", """5:.5 3:.5 5:.5 6:.5 1':1 5:1 | 6:.5 5:.5 3:.5 2:.5 5:1.5~r 0:.5 / 3:.5 5:.5 2:.5 3:.5 1:.5 6,:.5 1:1 | 2:.5 3:.5 5:.5 3:.5 2:1.5~r 0:.5 /
        5:.5 3:.5 5:.5 6:.5 1':1 2':1 | 3':.5 2':.5 1':.5 6:.5 1':1.5~r 0:.5 / 6:.5 1':.5 5:.5 3:.5 2:.5 5:.5 3:.5 2:.5 | 1:1 5,:.5 1:.5 1:1.5 0:.5 /""", vel=0.62, gain=0.78, place=-0.12, wet=0.22)
    p.play("dizi", """0:4 | 0:2 3:.5 5:.5 6:1~t / 0:4 | 0:2 5:.5 3:.5 2:1 / 0:4 | 0:2 6:.5 5:.5 6:1~t / 0:8 /""", vel=0.5, octave=0, gain=0.34, place=0.35, wet=0.35)
    b = 32
    p.play("dizi", "( 1':1.5 2':.5 ) 6:1 5:1 | ( 6:.5 1':.5 ) 5:1 3:2~v / 5:1 ( 6:.5 5:.5 ) 3:1 2:1 | 5:3~t 0:1 / ( 1':1.5 2':.5 ) 3':1 1':1 | 6:1 ( 1':.5 6:.5 ) 5:2~v / 3:1 5:1 2:1 3:.5 2:.5 | 1:3~v 0:1 /", at=b, vel=0.6, gain=0.44, place=0.2, wet=0.32)
    ch = "1 6 1 5 1 4 5 1 1 1 4 5 1 6 2 1"
    p.play("zheng", " ".join(f"{t[0]}:.5@.5 {t[2]}:.5@.32 {t[3]}+{t[4]}:.5@.4 {t[2]}:.5@.32 {t[1]}:.5@.44 {t[2]}:.5@.32 {t[3]}+{t[4]}:.5@.4 {t[2]}:.5@.3" for t in (C[n].split() for n in ch.split())), gain=0.55, place=-0.4, ring=0.9, wet=0.25)
    p.play("bass_pluck", " ".join(f"{C[n].split()[0]}:1.5@.55 {C[n].split()[0]}:.5@.35 {C[n].split()[1]}:1@.5 0:1" for n in ch.split()), octave=-1, gain=0.5, wet=0.15)
    p.hit("clapper", "x..x..x. ..x.x...", step=0.5, times=8, vel=0.4, gain=0.16, place=0.4, wet=0.3)
    p.hit("block", "..o...o. ..o..oo.", step=0.5, times=8, vel=0.36, gain=0.14, place=-0.5, wet=0.3)
    p.hit("tanggu", "o.....o. o.......", step=0.5, times=8, vel=0.34, gain=0.30, wet=0.25, length=0.5, speed=1.4)
    p.faders(dizi=2.5, bass_pluck=-1.5, block=21, clapper=15, tanggu=15)
    return p


def sorrow():
    """别: what the theme sounds like when someone does not come back."""
    p = Piece("sorrow", 52, 52, 65, "hall", rubato=[(0, 0.92), (4, 1.0), (18, 0.96), (20, 1.0), (34, 0.95), (36, 1.0), (50, 0.85)])
    ch = "6 2 1 3q 4 1 2 3 4 5 2 6 6"
    p.play("guqin", arp(bars(ch), [0, None, 2, None, 3, None, None, None], 0.5, 0.46), gain=0.75, place=-0.15, ring=3, wet=0.38)
    p.play("cellos", roots(ch, up=1, vel=0.36), gain=0.28, place=-0.2, wet=0.45)
    p.play("violas", "0:8 3:4 3:4 1:4 3:4 / 2:4 7,:4 1:4 2:4 / 6,:2 7,:2 1:4 1:4 /", vel=0.32, gain=0.18, place=0.3, wet=0.5)
    p.play("erhu", """0:2 ( 3:1~s 6:1 | 5:1.5~v 3:.5 2:2~v ) / ( 3:1 5:.5 3:.5 2:.5 1:.5 2:1 ) | 3:3~v 0:1 / ( 6:1.5~s 5:.5 6:1 1':1 ) | ( 7:.5 6:.5 5:1 3:2~v ) /
        ( 2:1 3:.5 5:.5 6:1~v 5:1 ) | ( 3:3~v 2:.5 ) 0:.5 / ( 1':1~s 2':1 3':2~v ) | ( 2':1~d 1':.5 6:.5 5:2~v ) / ( 3:1 5:.5 2:.5 3:.5~v 1:.5 2:1 ) | 6,:4~v | 0:4 /""", vel=0.66, gain=0.62, place=0.08, wet=0.42)
    p.play("xiao", "( 3:1 6:2 5:1 ) | 6:3~v 0:1 /", at=44, vel=0.36, gain=0.34, place=0.45, wet=0.7)
    p.faders(erhu=-3.5, violas=2.5)
    return p


# --- stings ----------------------------------------------------------------------


def victory():
    p = Piece("victory", 132, 9, 65, "court")
    p.hit("tanggu", "X.xxX...X.......", step=0.5, vel=0.8, gain=0.7, length=1.2)
    p.hit("smallgong", "x...x...X", step=0.5, vel=0.6, gain=0.16, place=0.4, wet=0.4)
    p.play("dizi", "3:.5 6:.5 5:.5 6:.5 2':2~v | 3':3~t 0:1 /", vel=0.75, gain=0.42, place=0.15, wet=0.3)
    p.play("pipa", "3:.5 6:.5 5:.5 6:.5 2':2~r | 3':3~r 0:1 /", vel=0.7, gain=0.6, place=-0.3)
    p.play("zheng", "6,:2~l 2:1.5~l 6':.5~z | 6,+3+6:4~l /", vel=0.65, gain=0.7, place=-0.35)
    p.play("horns", "6,:2 2:2 | 6,:3.5 0:.5", vel=0.6, gain=0.3, wet=0.4)
    p.faders(dizi=1.5, tanggu=3.5, smallgong=26)
    return p, -17, 2.5


def triumph():
    """A guardian has fallen and the way opens: chapter cleared."""
    p = Piece("triumph", 92, 16, 65, "hall")
    p.hit("gong", "x", vel=0.9, gain=0.5, wet=0.5)
    p.hit("dagu", "X.....xxX.....xxX...X.xxX", step=0.5, vel=0.75, gain=0.7, wet=0.35)
    for v, g, pl in (("violins", 0.44, -0.3), ("erhu", 0.55, 0.1)):
        p.play(v, "3:1 6:1.5 5:.5 6:1 | ( 2':3~v 3':1 ) | ( 5':2 3':1 2':1 ) | 3':4~v /", vel=0.8, gain=g, place=pl, wet=0.4)
    p.play("horns", "6,:4 2:4 4:2 5:2 6:4", vel=0.7, gain=0.34, place=0.2, wet=0.45)
    p.play("cellos", "6,:4 2:4 4,:2 5,:2 6,:4", vel=0.65, gain=0.42, place=-0.2)
    p.play("basses", "6,:4 2,:4 4,:2 5,:2 6,:4", octave=-1, vel=0.6, gain=0.34)
    p.play("zheng", arp(bars("6 2") + [(C["4"], 2), (C["5"], 2), (C["6"], 2)], [0, 2, 3, 4, 5, 4, 3, 2], 0.25, 0.5) + " 6':1~z", gain=0.5, place=-0.4, ring=2)
    p.faders(erhu=1, gong=6, dagu=5)
    return p, -17, 3.0


def defeat():
    p = Piece("defeat", 56, 10, 65, "temple", rubato=[(0, 1.0), (8, 0.8)])
    p.hit("gong", "o", vel=0.8, gain=0.4, wet=0.6)
    p.hit("dagu", "o...o.......g...", step=0.5, vel=0.6, gain=0.6, wet=0.4)
    p.play("erhu", "( 3':1~d 1':.5 6:.5 | 5:1~v 3:.5 2:.5 ) / ( 3:.5 1:.5 6,:4~v ) /", vel=0.66, gain=0.62, wet=0.45)
    p.play("guqin", "6,,:2~l 2,:2~l 3,:1 6,,:4~l /", vel=0.55, gain=0.9, wet=0.4, place=-0.15)
    p.play("cellos", "6,:2 2:2 3:1 6,:5", vel=0.4, gain=0.32, wet=0.45)
    p.faders(erhu=-2.5, gong=12, dagu=12)
    return p, -19, 2.5


# The later chapters' fights: the same music with its layers in the other order. Drums, brass and strings begin,
# the plucked ones join in when it turns serious.
TURNED = {"onslaught": "battle", "siege": "boss"}
LOOPS = [title, inn, moon, river, plague, market, mirror, tribal, dream, battle, boss, fate, shop, sorrow]
STINGS = [victory, triumph, defeat]
