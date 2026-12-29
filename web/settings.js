// The settings: a sheet of paper with the sound, the language and the saved chapters, and the button that opens it.
import {language, onLanguage, speak, label, text} from './texts.js';
import {countSaved} from './saved.js';

const $ = id => document.getElementById(id);
const sheet = $('settings'), button = $('open-settings');

window.loveMenuOpen = false; // the game rests while it is true

button.onclick = () => {
  window.loveMenuOpen = true;
  sheet.showModal();
  for (const slider of sliders) showLevel(slider);
  void countSaved();
};
sheet.querySelector('.close').onclick = () => sheet.close();
sheet.onclose = () => {
  window.loveMenuOpen = false;
  if (window.loveState) $('bevy-canvas').focus();
};

// The game keeps every key for itself; this one still leads to the button.
addEventListener('keydown', event => { if (event.key === 'Tab') event.stopPropagation(); }, true);

/** Where the button stands depends on what the game shows; over a dialogue or a book there is none. */
setInterval(() => {
  const {dataset} = document.body, scene = window.loveInventory || window.loveDialogue ? 'Reading' : window.loveState ?? '';
  if (dataset.scene !== scene) dataset.scene = scene;
}, 200);

// sound.js reads and sets them; what is drawn is only the red as far as the thumb.
const sliders = sheet.querySelectorAll('[type=range]');
const showLevel = slider => slider.parentElement.style.setProperty('--level', slider.value / slider.max);
for (const slider of sliders) slider.addEventListener('input', () => showLevel(slider));

const widen = $('widen'), wide = widen.querySelector('input');
widen.hidden = !document.fullscreenEnabled;
wide.onchange = () => wide.checked ? document.documentElement.requestFullscreen() : document.exitFullscreen();
addEventListener('fullscreenchange', () => { wide.checked = Boolean(document.fullscreenElement); });

const choices = $('languages').querySelectorAll('button');
for (const choice of choices) choice.onclick = () => speak(choice.value);
$('language').onclick = () => speak(language === 'en' ? 'zh-CN' : 'en');
onLanguage(() => {
  for (const choice of choices) choice.setAttribute('aria-pressed', choice.value === language);
  $('language').textContent = language === 'en' ? '中' : 'EN';
  label($('language'), text('otherLanguage'));
});
