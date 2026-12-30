# 御剑行 (Love RPG)

水墨画风的**仙侠回合制 RPG**，用 Bevy 0.19 写成，桌面和浏览器都能玩。

[![御剑行实机演示：地图探索、剧情抉择与读招战斗](docs/showcase.webp)](https://xiongchenyu6.github.io/bevy-open-rpg/)

**▶ 点上面的画面，或直接[在浏览器里玩](https://xiongchenyu6.github.io/bevy-open-rpg/)**
（需要支持 WebGPU 的浏览器：新版 Chrome / Edge，或 iOS / iPadOS / macOS 26 起的 Safari。玩过的卷没有网络也能接着玩，还可以放到主屏幕。）

## 怎么玩

余杭的客栈伙计李逍遥，雨夜里在后院遇见一个受伤的姑娘。一条药船在雾里丢了，从这里起，七卷四十一程，一路走到水底的王城。

- **走进画里**：每一处都是一幅能走的画。水是水，墙是墙，人会走到檐下、树后。要做的事在画面上看得见：该找谁说话，该赶走谁，该点亮什么；
  做完了，路就开了。沿途的宝箱、灵泉和托你办事的乡人，去不去随你。
- **读招**：妖物头上写着它下一步要做什么。重击可以御守，守住了还能反击；每只妖物怕两种元素；打乱它的架势，它就少一回合。
  选招之前，屏幕会先告诉你这一下大概能打掉多少、自己又会挨多少。
- **二十式仙术、二十二件法宝、十四道妖纹**：没有等级。仙术按你的攻击算威力，妖纹给得多，也要得狠。每卷的首领各有各的打法，
  打到一半还会变。
- **抉择算数**：每个选择都写明要付什么、可能换来什么，记在行囊的「行记」里。道心与情缘哪边更重，决定三种结局里的哪一种；
  两样都养到二十，还有另一条路。白狐阿狸和琴师苏弦会记得你怎么待过他们。
- **败了再来**：输掉一场，可以回到那场之前再试。

## 操作

| | 键盘、鼠标 | 手指 |
|---|---|---|
| 走路 | 方向键 / WASD，或点地面 | 点地面，或按住拖动 |
| 说话、动手 | 空格 | 点那个人、那件东西 |
| 快进对白 | 按住空格或鼠标，到下一个选择为止 | 按住屏幕 |
| 行囊 / 地图 | Esc（1–4 翻页） / M（再按看全程） | 右下的行囊 / 小地图 |
| 战斗 | 方向键选、空格使出，或 1–6 | 点一下选中，再点使出 |

看不懂的图标，把鼠标停上去，或按住不放。

## 本地运行

需要 `nix develop` 或 direnv：

```bash
cargo run                         # 桌面（Wayland）
bash scripts/build_web.sh         # 网页版，生成在 web/
python3 scripts/serve_web.py      # 在本机打开网页版
bash scripts/check.sh             # 提交前的全部检查
bash scripts/run_audit.sh         # 自动把四十一程走一遍
bash scripts/showcase.sh          # 重拍上面那段演示
```

`STRUCTURE.md` 讲架构，`GAME_SCOPE.md` 讲故事与内容，`ASSETS.md` 讲美术和声音是怎么做的、用了谁的录音。
推送到 main 会自动构建并发布网页版。

姊妹项目：[protect-carrot](https://github.com/xiongchenyu6/protect-carrot) ·
[bevy-open-rts](https://github.com/xiongchenyu6/bevy-open-rts)
