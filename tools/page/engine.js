// Stands in for the game while the page is tested: the same signals at the same moments, and the same title picture
// in the same place. What it does follows src/game/web_runtime.rs and src/game/roguelike/title.rs.
// `window.play` moves it on, which players do in the game itself.

const canvas = document.querySelector('#bevy-canvas'), pen = canvas.getContext('2d');
const PAPER = '#eadfc6', INK = '#12181a', VERMILION = '#b5322a', TEXT = '#f1e8d6', TURN = 2 * Math.PI;
const SEEN = 0.93, SPARE = 0.025; // how much of the painting is on screen, and how far it may drift
const PICTURES = {
  wide: 'ui/title/wide.webp', tall: 'ui/title/tall.webp', name: 'ui/ink/name.webp', stroke: 'ui/ink/stroke.webp', seal: 'ui/paper/seal.webp',
};
const pictures = {};

let state = 'Title', told = null, wanted = null, began = 0, seen = 0, last = 0;

export default async function start({module_or_path: engine}) {
  if (!(engine instanceof WebAssembly.Module)) throw Error('the engine has not arrived');
  if (window.standIn?.breaks) throw Error('no device');
  began = performance.now();
  // A real engine keeps the browser busy while it starts.
  for (const ms of window.standIn?.busy ?? [30]) {
    for (const end = performance.now() + ms; performance.now() < end;);
    await new Promise(done => setTimeout(done));
  }
  void Promise.all([...Object.entries(PICTURES).map(load), loadFont()]).then(() => requestAnimationFrame(frame), error => { window.loveUiError = error.message; });
  throw Error('Using exceptions for control flow, don\'t mind me. This isn\'t actually an error!');
}

async function load([key, path]) {
  const response = await fetch('assets/' + path);
  if (!response.ok) throw Error(`${path}: ${response.status}`);
  pictures[key] = await createImageBitmap(await response.blob());
}
async function loadFont() {
  const font = new FontFace('Game Brush', 'url(assets/fonts/brush.ttf)');
  await font.load().then(() => document.fonts.add(font), () => {});
}

// --- the bridge ---------------------------------------------------------------------------------------------------

const filesOf = stage => {
  const {stage: on, status} = window.loveStageDownload ?? {};
  return on !== stage ? 'missing' : {ready: 'here', downloading: 'coming'}[status] ?? 'missing';
};
const ask = (stage, onTheWay) => {
  if (filesOf(stage) === 'missing') window.lovePrepareStage(stage, onTheWay);
  return filesOf(stage);
};

/** The journey is kept as soon as a stage begins, like src/game/roguelike/save.rs does it. */
const keep = ({stage, place}) => {
  const [chapter, number] = stage.split('.');
  localStorage.setItem('love-rpg-run-v3', ['LOVE_RPG_SAVE_V3', 'name=逍遥', `chapter=${chapter - 1}`, `stage=${number - 1}`, `place=${place}`].join('\n'));
};

window.play = {
  /** Setting out from the title: the game waits, and goes back to listening if it is called off. */
  setOut(stage = '1.1', place = '客栈夜雨') { wanted = {stage, place}; ask(stage, false); },
  /** A stage is done, and the next one follows. */
  goOn(stage, place = '十里坡旧道') { wanted = {stage, place}; state = 'NodeMap'; },
  goHome() { state = 'Title'; seen = 0; },
  enter(next) { state = next; },
  /** A dialogue or the book lies over the game. */
  talk(on) { window.play.talking = on; },
  book(open) { window.play.reading = open; },
  picture: null, talking: false, reading: false, paused: false, stage: null,
};

function frame(now) {
  const passed = Math.min(0.1, (now - last) / 1000);
  last = now;
  if (told !== state) {
    window.loveState = told = state;
    if (state === 'Title') { window.loveReleaseStages(); window.loveStageDownload = null; }
  }
  window.loveReading = window.play.reading;
  window.loveDialogue = window.play.talking;
  if (state === 'Title') {
    seen += passed;
    if (seen > 0.25) window.loveUiReady = true;
  }
  window.play.paused = window.loveMenuOpen === true || window.loveDownloadsOpen === true;
  if (window.loveGoHome) { window.loveGoHome = false; window.play.goHome(); }
  if (state === 'Title' && wanted) {
    const files = filesOf(wanted.stage);
    if (files === 'here') state = 'NodeMap'; else if (files === 'missing') wanted = null;
  }
  if (state === 'NodeMap' && ask(wanted.stage, true) === 'here') {
    window.play.stage = wanted.stage;
    keep(wanted);
    wanted = null;
    state = 'RunScene';
  }
  draw((now - began) / 1000);
  requestAnimationFrame(frame);
}

// --- the picture --------------------------------------------------------------------------------------------------

function draw(time) {
  const ratio = devicePixelRatio, w = innerWidth, h = innerHeight;
  if (canvas.width !== Math.round(w * ratio) || canvas.height !== Math.round(h * ratio)) {
    canvas.width = Math.round(w * ratio);
    canvas.height = Math.round(h * ratio);
  }
  pen.setTransform(ratio, 0, 0, ratio, 0, 0);
  if (state === 'Title') title(w, h, time);
  else if (window.play.picture) pen.drawImage(window.play.picture, 0, 0, w, h);
  else { pen.fillStyle = '#31463c'; pen.fillRect(0, 0, w, h); }
}

const part = (at, wait, takes) => Math.min(1, Math.max(0, (at - wait) / takes));

function title(w, h, time) {
  const unit = Math.max(Math.min(w / 1280, h / 720), Math.min(Math.min(w, h) / 480, 1)), upright = h > w;
  const art = upright ? pictures.tall : pictures.wide, own = art.width / art.height, keep = upright ? [0, 0.5] : [0.7, 0.3];
  const size = [Math.min(w / h / own, 1) * SEEN, Math.min(own / (w / h), 1) * SEEN];
  const sway = [Math.sin(time * 38 / 3600 * TURN), Math.sin((time * 51 / 3600 + 0.2) * TURN)];
  const [x, y] = size.map((long, i) => Math.min(Math.max((1 - long) * keep[i], SPARE), 1 - long - SPARE) + 0.011 * sway[i]);
  pen.drawImage(art, x * art.width, y * art.height, size[0] * art.width, size[1] * art.height, 0, 0, w, h);
  const shade = pen.createLinearGradient(0, 0, w, 0), reach = 0.6 / Math.max(w / h, 0.6);
  for (let i = 0; i <= 40; i++) {
    const from = Math.min(1, Math.max(0, 1 - (i / 40 - 0.12) / reach)), dark = (upright ? 0.1 : 0.46) * from * from * (3 - 2 * from);
    shade.addColorStop(i / 40, `rgb(0 0 0 / ${1 - (1 - dark) ** (1 / 2.2)})`);
  }
  pen.fillStyle = shade;
  pen.fillRect(0, 0, w, h);
  const cover = 1 - part(seen, 0, 0.45) ** 2;
  pen.globalAlpha = cover;
  pen.fillStyle = INK;
  pen.fillRect(0, 0, w, h);

  const high = upright ? Math.min(h * 0.5, 620 * unit) : h * 0.88, wide = high * 382 / 1358;
  const [left, top] = upright ? [w * 0.08, h * 0.04] : [Math.max(w * 0.066, 24 * unit), h * 0.05];
  pen.globalAlpha = part(seen, 0.05, 0.5);
  pen.drawImage(tinted('name', PAPER), left, top, wide, high);
  const side = Math.max(high * 0.105, 50 * unit);
  pen.globalAlpha = part(seen, 0.5, 0.1);
  pen.save();
  pen.translate(left + high * 0.012 + side * 0.32, top + high * 0.99 - side / 2);
  pen.rotate(-4 * TURN / 360);
  pen.drawImage(pictures.seal, -side * 0.32, -side / 2, side * 0.64, side);
  pen.fillStyle = PAPER;
  pen.textAlign = 'center';
  pen.textBaseline = 'middle';
  pen.font = `${side * 0.37}px "Game Brush"`;
  pen.fillText('轮', 0, -side * 0.185);
  pen.fillText('回', 0, side * 0.185);
  pen.restore();

  const [long, tall] = [452 * unit, 74 * unit];
  const [from, down] = upright ? [Math.max((w - long) / 2, 20 * unit), h - 34 * unit - tall] : [left + wide + w * 0.035, top + high - tall];
  pen.globalAlpha = 1;
  pen.save();
  pen.beginPath();
  pen.rect(from, down, long * part(seen, 0.22, 0.26), tall);
  pen.clip();
  pen.drawImage(tinted('stroke', VERMILION), from, down, long, tall);
  pen.fillStyle = TEXT;
  pen.textBaseline = 'middle';
  pen.font = `${35 * unit}px "Game Brush"`;
  pen.fillText('新的旅程', from + 33 * unit, down + tall / 2);
  pen.restore();
}

const tints = {};
function tinted(key, colour) {
  if (!tints[key]) {
    const {width, height} = pictures[key], made = tints[key] = new OffscreenCanvas(width, height), brush = made.getContext('2d');
    brush.drawImage(pictures[key], 0, 0);
    brush.globalCompositeOperation = 'source-in';
    brush.fillStyle = colour;
    brush.fillRect(0, 0, width, height);
  }
  return tints[key];
}
