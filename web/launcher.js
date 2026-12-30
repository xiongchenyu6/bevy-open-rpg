// The way into the game: brings what starts it, opens it behind the title painting, and steps aside.
import {fetchAhead, firstStep, journey} from './stages.js';
import {compileEngine, startEngine} from './engine.js';
import {createSound} from './sound.js';
import {fetchGroups, look, onUpdate, update} from './store.js';
import {write} from './stroke.js';
import {language, megabytes, name, onLanguage, say, size, text} from './texts.js';
import './install.js';
import './settings.js';

const WRITING_MS = 900, GAME_OPENS_MS = 350; // how long the name is written here, and how long the game draws its own title
const PATIENCE_MS = 2500; // for the pictures of the title; without them it is still a page with a button
const $ = id => document.getElementById(id);
const wait = ms => new Promise(done => setTimeout(done, ms));
const cover = $('cover'), begin = $('begin'), notice = $('notice');
const touch = matchMedia('(pointer: coarse)').matches;

window.loveSound = createSound();

let state = 'rest'; // fetching, starting, updating, notUpdated, interrupted, or a dead end: outdated, incomplete, broken, noGraphics, noDevice
let got = 0, all = 0; // bytes of all that the first step needs
let engine = null;
const saved = journey();

// --- what the stroke says ---------------------------------------------------------------------------------------

function show() {
  const amount = text('amount', megabytes(got), megabytes(all)), level = all && got / all;
  // The story is told in Chinese, and only its chapters have names in other languages.
  const start = saved ? [name('goOn'), language === 'zh-CN' && saved.place || name('chapters')[saved.chapter]] : [name('begin'), text('begin')];
  write(begin, ...{
    rest: [...start, all > got ? text(saved ? 'missing' : 'first', size(all - got)) : ''],
    notUpdated: start,
    fetching: [name('fetching'), amount, '', level],
    updating: [name('updating'), amount, '', level],
    starting: [name('starting'), text('soon')],
    interrupted: [name('again'), text('goOn'), amount, level],
    noGraphics: [name('copy')],
  }[state] ?? [name('reopen')]);
  notice.hidden = ['rest', 'fetching', 'starting', 'updating'].includes(state);
  if (!notice.hidden) say(notice, state === 'noGraphics' ? text(state)[device()] : text(state));
  // Another browser would not help where the system is too old.
  begin.hidden = state === 'noGraphics' && ['ios', 'ipad'].includes(device());
}
onLanguage(show);

function enter(next) {
  state = begin.dataset.state = next;
  $('update').hidden = true;
  show();
}

function progress(bytes, total) {
  [got, all] = [bytes, total];
  show();
}

/** What to say where the game cannot be drawn depends on the device. */
function device() {
  const agent = navigator.userAgent;
  if (/MicroMessenger/.test(agent)) return 'wechat';
  if (/iPhone/.test(agent)) return 'ios';
  if (/iPad/.test(agent) || (/Macintosh/.test(agent) && navigator.maxTouchPoints > 1)) return 'ipad';
  return /Android/.test(agent) ? 'android' : 'other';
}

// --- from the painting into the game ----------------------------------------------------------------------------

begin.onclick = async () => {
  if (['rest', 'notUpdated', 'interrupted'].includes(state)) {
    window.loveSound.overture();
    if (touch) document.documentElement.requestFullscreen?.({navigationUI: 'hide'}).catch(() => {});
    await go();
  } else if (state === 'noGraphics') {
    await navigator.clipboard.writeText(location.href);
    write(begin, name('copied'));
  } else if (!['fetching', 'starting', 'updating'].includes(state)) location.reload();
};

async function go() {
  enter('fetching');
  if (all > got) $('said').textContent = text('fetching', size(all - got));
  try {
    // Where nothing can be saved, the engine comes from the network now, and that takes just as long.
    const kept = await bringTitle();
    engine ??= compileEngine(kept ? null : progress);
    if (!kept) await engine;
  } catch (error) {
    console.warn(error);
    engine = null;
    return enter(error.reason === 'gone' ? 'outdated' : 'interrupted');
  }
  enter('starting');
  $('said').textContent = text('starting');
  void fetchAhead();
  try { await startEngine(await engine); }
  catch (error) {
    console.error(error);
    return enter(error.reason === 'incomplete' ? 'incomplete' : 'broken');
  }
  await wait(GAME_OPENS_MS);
  stepAside();
}

/** The title opens as soon as it can. What else the first step needs comes while it stands there. */
async function bringTitle() {
  const wanted = await look(firstStep);
  if (!wanted) return false;
  const {totalBytes, downloadBytes} = wanted.groups.find(({id}) => id === 'core');
  const others = wanted.totalBytes - wanted.downloadBytes - (totalBytes - downloadBytes);
  return fetchGroups(['core'], bytes => progress(others + bytes, wanted.totalBytes));
}

function stepAside() {
  document.body.classList.add('playing');
  cover.inert = true;
  $('said').textContent = text('playing');
  $('bevy-canvas').focus();
  cover.addEventListener('transitionend', event => { if (event.target === cover) cover.remove(); });
}

// Now and then a browser takes the graphics away from a page, above all from one that waited in the background of a
// phone. The game cannot draw after that.
const requestDevice = window.GPUAdapter?.prototype.requestDevice;
if (requestDevice) GPUAdapter.prototype.requestDevice = async function (...wishes) {
  const device = await requestDevice.apply(this, wishes);
  void device.lost.then(({reason}) => { if (reason !== 'destroyed') $('lost').showModal(); });
  return device;
};
onLanguage(() => {
  say($('lost-text'), text('lost'));
  write($('lost-again'), name('reopen'));
});
$('lost').oncancel = event => event.preventDefault();
$('lost-again').onclick = () => location.reload();

// Whoever had lost the connection does not have to press again when it is back.
addEventListener('online', () => { if (state === 'interrupted') void go(); });
// Before anything has been chosen, the keyboard means the one large button.
addEventListener('keydown', event => {
  if (event.key === 'Enter' && document.activeElement === document.body && !event.repeat) begin.click();
});

// --- before the first press -------------------------------------------------------------------------------------

const pictures = (...names) => Promise.allSettled(names.map(name => Object.assign(new Image(), {src: `assets/ui/${name}.webp`}).decode()));

async function openTheTitle() {
  const page = document.documentElement.classList, ink = document.querySelector('#writing feColorMatrix');
  const values = ink.getAttribute('values').trim().split(/\s+/);
  await Promise.race([Promise.all([pictures('ink/name', 'ink/stroke', 'ink/dab', 'paper/seal'), document.fonts.ready]), wait(PATIENCE_MS)]);
  page.remove('unwritten');
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  page.add('writing');
  const start = performance.now();
  for (let part = 0; part < 1;) {
    part = Math.min(1, (await new Promise(requestAnimationFrame) - start) / WRITING_MS);
    ink.setAttribute('values', [...values.slice(0, -1), part * 10].join(' '));
  }
  page.remove('writing');
}

async function checkGraphics() {
  if (!navigator.gpu) enter('noGraphics');
  else if (!await navigator.gpu.requestAdapter()) enter('noDevice');
}

async function checkSaved() {
  const here = await look(firstStep);
  if (here && state === 'rest') progress(here.totalBytes - here.downloadBytes, here.totalBytes);
  begin.classList.add('told');
  if (here?.groups.find(({id}) => id === 'core').ready && navigator.gpu) compileAhead();
}

/** Saves most of what is left to wait for. Should it fail, it is done again after the press, which then tells why. */
function compileAhead() {
  engine ??= compileEngine();
  engine.catch(() => { engine = null; });
}

// What the sheets show comes after the title, and before anybody opens one. With the game it comes anyway.
void openTheTitle().then(() => {
  if (state === 'rest') void pictures('paper/sheet', 'ink/line', 'icons/close', 'icons/confirm', 'icons/map', 'icons/sound');
});
void checkGraphics();
void checkSaved();
void onUpdate(bytes => {
  if (state !== 'rest') return;
  onLanguage(() => {
    write($('update'), name('update'), bytes ? size(bytes) : '');
    $('update').title = text('update');
  });
  $('update').hidden = false;
});
$('update').onclick = async () => {
  enter('updating');
  try { await update(progress); }
  catch (error) {
    console.warn(error);
    // What is saved can still be played.
    [got, all] = [0, 0];
    enter('notUpdated');
    $('update').hidden = false;
  }
};
