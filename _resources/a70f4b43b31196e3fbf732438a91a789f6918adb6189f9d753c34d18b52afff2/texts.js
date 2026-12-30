// Every word of the page in both languages, except what is written with the brush (names.js).
import {NAMES} from './names.js';

const TEXTS = {
  'zh-CN': {
    page: '御剑行', otherLanguage: 'English',
    begin: '开始游戏', first: size => `首次下载 ${size}`, missing: size => `还要下载 ${size}`, soon: '马上就好', goOn: '接着下载',
    amount: (got, all) => `${got} / ${all} MB`,
    fetching: size => `正在下载，共 ${size}`, starting: '正在打开游戏', playing: '游戏已经打开',
    interrupted: '下载中断了。请看看网络是否通畅；已经下载的都留着，按一下就接着来。',
    notUpdated: '新版本没能下完，已经下载的都留着。可以先接着玩，等网络通畅了再更新。',
    outdated: '游戏刚刚更新过，请重新打开这个页面。',
    incomplete: '有些画面没有送到。请看看网络是否通畅，再打开一次。',
    broken: '画面没能打开。请关掉其他占用显卡的网页或程序，再打开一次。',
    lost: '画面中断了。走到这里，都存好了，重新打开就能接着走。',
    noGraphics: {
      wechat: '在微信里还玩不了：请点右上角的“…”，选“在浏览器打开”。',
      ios: '要玩《御剑行》，请先把系统升级到 iOS 26 或更新的版本。',
      ipad: '要玩《御剑行》，请先把系统升级到 iPadOS 26 或更新的版本。',
      android: '要玩《御剑行》，请用新版的 Chrome 打开。',
      other: '要玩《御剑行》，请用新版的 Chrome 或 Edge 打开。',
    },
    noDevice: '浏览器用不上这台设备的显卡。请在浏览器设置里打开“图形加速”，再重新打开页面。',
    update: '更新到新的版本',
    settings: '设置', close: '关闭',
    master: '总音量', music: '音乐', effects: '音效', muted: '静音',
    pace: '出字', sample: '按住空格、鼠标或屏幕，对白一路翻到下一个选择。',
    language: '语言', chinese: '中文', english: 'English', toldIn: '只换这一页的文字，故事都用中文讲。', widen: '全屏',
    kept: '走到这里，都存好了', fightAnew: '这一战要重新打',
    offline: '存下的画卷，没有网络也能玩。', allSaved: '画卷都存好了，没有网络也能玩。', here: '已存下', notHere: '还没存下',
    volumes: ['第一卷', '第二卷', '第三卷', '第四卷', '第五卷', '第六卷', '终卷'],
    ask: size => `你现在用的是流量，这一卷还要下载 ${size}。`, now: '现在下载',
    onItsWay: '画卷正在送来，到齐就启程。', paused: '先停一停，取来的都留着。',
    noConnection: '网络断了。取来的都留着，按一下就接着取。', full: '这台设备的空间不够，没能全部存下。没存下的画卷，玩到时再从网上取。',
    gone: '游戏已经更新，这一版没存下的画卷取不到了。重新打开页面就能更新，旅程不会丢。',
    installApp: '添加到主屏幕',
    installSteps: {
      ios: ['在 Safari 里打开这个页面', '点“分享”，有时在“…”里', '选“添加到主屏幕”，再点“添加”'],
      android: ['打开浏览器的菜单', '选“安装应用”或“添加到主屏幕”', '以后从桌面上的图标打开'],
    },
  },
  en: {
    page: 'Love RPG', otherLanguage: '中文',
    begin: 'Told in Chinese', first: size => `${size} the first time`, missing: size => `${size} to download`, soon: 'Just a moment', goOn: 'Continue the download',
    amount: (got, all) => `${got} of ${all} MB`,
    fetching: size => `Downloading ${size}`, starting: 'The game is opening', playing: 'The game is open',
    interrupted: 'The download was interrupted. What you already have is kept: check your connection, then press to carry on.',
    notUpdated: 'The update did not finish, but what has arrived is kept. Play on as it is, or update when the connection is better.',
    outdated: 'The game has just been updated. Please open this page again.',
    incomplete: 'Some of the pictures have not arrived. Check your connection, then open the page again.',
    broken: 'The picture could not be opened. Close other pages or programs that use the graphics card, then try again.',
    lost: 'The picture was interrupted. Your journey is saved: open the page again to carry on.',
    noGraphics: {
      wechat: 'The game cannot run inside WeChat: tap “…” at the top right and open the page in your browser.',
      ios: 'To play, please update this iPhone to iOS 26 or later.',
      ipad: 'To play, please update this iPad to iPadOS 26 or later.',
      android: 'To play, please open this page in an up-to-date Chrome.',
      other: 'To play, please open this page in an up-to-date Chrome or Edge.',
    },
    noDevice: 'The browser cannot use the graphics card. Turn on “graphics acceleration” in its settings, then open this page again.',
    update: 'Update to the new version',
    settings: 'Settings', close: 'Close',
    master: 'Volume', music: 'Music', effects: 'Sounds', muted: 'Mute',
    pace: 'Text', sample: 'Hold Space, the mouse or the screen to run on to the next choice.',
    language: 'Language', chinese: '中文', english: 'English', toldIn: 'For this page only: the story is told in Chinese.', widen: 'Full screen',
    kept: 'Your journey is saved', fightAnew: 'This fight starts over',
    offline: 'Saved chapters play without a connection.', allSaved: 'All is saved and plays without a connection.', here: 'Saved', notHere: 'Not saved',
    volumes: ['Chapter 1', 'Chapter 2', 'Chapter 3', 'Chapter 4', 'Chapter 5', 'Chapter 6', 'The last chapter'],
    ask: size => `You are on mobile data, and this chapter takes another ${size}.`, now: 'Download now',
    onItsWay: 'It begins as soon as everything has arrived.', paused: 'Paused. What has arrived is kept.',
    noConnection: 'The connection was lost. What has arrived is kept: press to carry on.', full: 'This device has no room for all of it. The rest comes from the network while you play.',
    gone: 'The game has been updated, and the rest of this version is no longer there. Open the page again to update. Your journey is kept.',
    installApp: 'Add to the home screen',
    installSteps: {
      ios: ['Open this page in Safari', 'Tap “Share”, which may be behind “…”', 'Choose “Add to Home Screen”, then “Add”'],
      android: ['Open the menu of your browser', 'Choose “Install app” or “Add to home screen”', 'From now on, start from the icon'],
    },
  },
};

/** index.html has chosen it before the first word was painted. */
export let language = document.documentElement.lang;
const readers = [];

export const name = key => NAMES[language][key];
export function text(key, ...values) {
  const found = TEXTS[language][key];
  return typeof found === 'function' ? found(...values) : found;
}

/** Calls `write` now, and again whenever the language changes. */
export function onLanguage(write) {
  readers.push(write);
  write();
}

export function speak(next) {
  language = document.documentElement.lang = next;
  try { localStorage.setItem('love-rpg-language', next); } catch { /* it holds for this visit */ }
  for (const write of readers) write();
}

/** An icon says in words what it does, to a pointer that rests on it and to a screen reader. */
export function label(node, words) {
  node.title = words;
  node.setAttribute('aria-label', words);
}

/** Writes a sentence so that a row ends where one pauses, and not wherever it is full. */
export function say(node, words) {
  node.replaceChildren(...words.split(/(?<=[，。；：])/).map(phrase => {
    const part = document.createElement('span');
    part.textContent = phrase;
    return part;
  }));
}

onLanguage(() => {
  document.title = text('page');
  for (const node of document.querySelectorAll('[data-text]')) node.textContent = text(node.dataset.text);
  for (const node of document.querySelectorAll('[data-name]')) node.textContent = name(node.dataset.name);
  for (const node of document.querySelectorAll('[data-label]')) label(node, text(node.dataset.label));
});

/** With one digit after the point while there are few. */
export const megabytes = bytes => (bytes / 1e6).toFixed(bytes < 9.95e6 ? 1 : 0);
export const size = bytes => `${bytes < 5e4 ? '< 0.1' : megabytes(bytes)} MB`;
