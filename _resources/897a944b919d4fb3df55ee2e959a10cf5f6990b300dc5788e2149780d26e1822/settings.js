// The settings: a sheet of paper with the sound, the pace of the writing, the language and the saved chapters, the way
// back to the title, and the button that opens it all.
import {language, name, onLanguage, speak, label, text} from './texts.js';
import {countSaved} from './saved.js';
import {closes} from './sheet.js';
import {write} from './stroke.js';

const $ = id => document.getElementById(id);
const sheet = $('settings'), button = $('open-settings');

window.loveMenuOpen = false; // the game rests while it is true

button.onclick = () => {
  window.loveMenuOpen = true;
  sheet.showModal();
  for (const slider of sliders) showLevel(slider);
  showGoHome();
  void countSaved();
};
closes(sheet);
sheet.onclose = () => {
  window.loveMenuOpen = false;
  if (window.loveState) $('bevy-canvas').focus();
};

// The game keeps every key for itself; this one still leads to the button.
addEventListener('keydown', event => { if (event.key === 'Tab') event.stopPropagation(); }, true);
// From there every key that does nothing to a button leads back into the game, and means there what it says.
addEventListener('keydown', event => {
  const game = $('bevy-canvas');
  const stays = ['Tab', 'Shift', 'Enter', ' '].includes(event.key) || document.querySelector('dialog[open]');
  if (stays || !event.isTrusted || !window.loveState || document.activeElement === game) return;
  game.focus();
  game.dispatchEvent(new KeyboardEvent('keydown', event));
});

/** Where the button stands depends on what the game shows; over a dialogue or a book there is none. */
setInterval(() => {
  const {dataset} = document.body, scene = window.loveReading || window.loveDialogue ? 'Reading' : window.loveState ?? '';
  if (dataset.scene !== scene) dataset.scene = scene;
}, 200);

// sound.js reads and sets them; what is drawn is only the red as far as the thumb.
const sliders = sheet.querySelectorAll('[type=range]');
const showLevel = slider => slider.parentElement.style.setProperty('--level', slider.value / slider.max);
for (const slider of sliders) slider.addEventListener('input', () => showLevel(slider));

// How fast the game writes what is said, as a multiple of its usual speed. The last one shows a page at once.
const PACES = [0.3, 0.6, 1, 2, 1000], PACE = 'love-rpg-pace', LETTERS = 44; // a second, as in src/game/roguelike/dialogue_ui.rs
const pace = $('pace'), [written, unwritten] = $('sample').children;
let writing;
try { pace.value = localStorage.getItem(PACE) ?? 2; } catch { pace.value = 2; }
window.loveWritingPace = PACES[pace.value];
pace.addEventListener('input', () => {
  window.loveWritingPace = PACES[pace.value];
  try { localStorage.setItem(PACE, pace.value); } catch { /* it holds for this visit */ }
  const began = performance.now();
  clearInterval(writing);
  writing = setInterval(() => showSample((performance.now() - began) / 1000 * LETTERS * window.loveWritingPace), 16);
});
/** What tells how to run through the words is an example of the writing, as far as it has come. The rest is there unseen, so that nothing moves. */
function showSample(letters) {
  const words = text('sample');
  if (letters >= words.length) clearInterval(writing);
  [written.textContent, unwritten.textContent] = [words.slice(0, letters), words.slice(letters)];
}

const goHome = $('go-home');
goHome.onclick = () => {
  window.loveGoHome = true; // src/game/web_runtime.rs takes it back
  sheet.close();
};
function showGoHome() {
  goHome.hidden = !window.loveState || window.loveState === 'Title';
  write(goHome, name('goHome'), text(window.loveState === 'Battle' ? 'fightAnew' : 'kept'));
}

const widen = $('widen'), wide = widen.querySelector('input');
widen.hidden = !document.fullscreenEnabled;
wide.onchange = () => wide.checked ? document.documentElement.requestFullscreen() : document.exitFullscreen();
addEventListener('fullscreenchange', () => { wide.checked = Boolean(document.fullscreenElement); });

const choices = $('languages').querySelectorAll('button');
for (const choice of choices) choice.onclick = () => speak(choice.value);
$('language').onclick = () => speak(language === 'en' ? 'zh-CN' : 'en');
onLanguage(() => {
  showSample(Infinity);
  showGoHome();
  for (const choice of choices) choice.setAttribute('aria-pressed', choice.value === language);
  $('language').textContent = language === 'en' ? '中' : 'EN';
  label($('language'), text('otherLanguage'));
});
