// The offer to put the game on the home screen: in one press where the browser can do that, in words where it cannot.
import {name, onLanguage, say, text} from './texts.js';

const $ = id => document.getElementById(id);
const button = $('install'), sheet = $('install-steps');
const apple = /iPhone|iPad|iPod/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1);
const phone = apple || /Android/.test(navigator.userAgent);
const installed = matchMedia('(display-mode: standalone)');

let offer = null; // of the browser, to do it in one press

const show = () => { button.hidden = installed.matches || navigator.standalone === true || !(offer || phone); };
show();
installed.addEventListener('change', show);
addEventListener('beforeinstallprompt', event => {
  event.preventDefault();
  offer = event;
  show();
});
addEventListener('appinstalled', () => { button.hidden = true; });

button.onclick = async () => {
  if (!offer) return sheet.showModal();
  await offer.prompt();
  offer = null; // it can be used only once
  show();
};
sheet.querySelector('.close').onclick = () => sheet.close();

onLanguage(() => {
  sheet.querySelector('ol').replaceChildren(...text('installSteps')[apple ? 'ios' : 'android'].map((step, i) => {
    const item = document.createElement('li'), number = document.createElement('b'), words = document.createElement('span');
    number.textContent = name('numbers')[i];
    say(words, step);
    item.append(number, words);
    if (apple && i === 1) item.append(Object.assign(document.createElement('i'), {className: 'icon share'}));
    return item;
  }));
});
