# Scope

A classic Chinese xianxia romance: an inn at night, a fateful meeting, a road, companions, a drowned kingdom at its end.
One journey is seven chapters with 41 stages, told in order. Places, dialogue and events are original.

| Chapter | Stages | Places | Boss | Joins |
|---|---|---|---|---|
| 第一卷 · 余杭夜雨 | 5 | the inn, the pass, the shoal, the moon cave, a ruined temple | 赤鬼山妖 | 赵灵儿, after the opening story |
| 第二卷 · 水月洞天 | 5 | herb garden, harbour, moon stair, moon cave | 月魄妖 | |
| 第三卷 · 苏州江灯 | 5 | ferry, red water, reed bay, river islet, whirlpool | 河魇蛟 | |
| 第四卷 · 白河疫雨 | 5 | plague village, Buddha steps, drowned town, miasma pool | 瘴母根 | 林月衡 |
| 第五卷 · 京华镜影 | 5 | night market, mansion gate, mirror gallery, plank road, mirror court | 照影国师 | |
| 第六卷 · 南疆雷誓 | 5 | outpost, drum path, stockade, drum altar, storm slope | 雷麟 | 南瑶 |
| 终卷 · 心渊照影 | 11 | ruined wall, water palace, dream waterway, altar, old palace, the inn in a dream, final steps, final pool | 宿命水影 | |

## Story

What happened to a medicine boat leads from chapter to chapter: the boat lost in the mist, the men who followed a voice
into the cave, the lamps that drift upstream, the poisoned wells, the minister who had it carried, the chained qilin, and
the water gate at the bottom of it all. `cargo run --bin capture -- <out> 60000 rogue-audit` writes every word of a
journey to `told.txt`, in the order it is told.

Decisions are paid for when they are made, say what they cost and may bring, and are never settled twice. They move
道心 (resolve) and 情缘 (affection); whichever leads decides the ending, both at 20 open a third one. Two side stories
run through the journey: 阿狸 the white fox (three meetings, and she can be won back) and 苏弦 the musician (two).

A defeat ends nothing: the journey can be taken up again before the lost fight, and the ending remembers how often.

## Growth

No levels. 22 treasures, 20 arts, 14 demon marks that cost something, gifts, a seal and a breakthrough for every
chapter, and steps of 道心 and 情缘.

## Fights

The foe shows what it will do next. Every blow has an element, every foe two that it fears; pressure breaks its stance
and takes its turn. Guarding a heavy blow opens it for a riposte. Seven bosses fight by rules of their own and change
once. Simulated players, from careless to careful, are the measure (`scripts/balance.sh`); no human has tested it.
