// What of the game is saved for play without a connection: the list in the settings, saving it all, making room.
import {callOff, fetchGroups, free, look} from './store.js';
import {write} from './stroke.js';
import {megabytes, name, onLanguage, say, size, text} from './texts.js';

const $ = id => document.getElementById(id);
const list = $('saved-list'), saveAll = $('save-all'), makeRoom = $('free');
const ICONS = {common: 'map', sound: 'sound'}; // the other groups are chapters and have numbers

let saved = null, trouble = ''; // why not everything could be saved: noConnection or full
let coming = null; // {got, all} while everything is being saved

export async function countSaved() {
  saved = await look(['all']);
  show();
}

function show() {
  $('saved').hidden = !saved;
  if (!saved) return;
  const rows = saved.groups.filter(({id}) => ICONS[id] || id.startsWith('chapter'));
  list.replaceChildren(...rows.sort((a, b) => a.id.localeCompare(b.id)).map(row));
  say($('saved-text'), text(saved.ready ? 'allSaved' : trouble || 'offline'));
  const removable = rows.reduce((sum, {totalBytes, downloadBytes}) => sum + totalBytes - downloadBytes, 0);
  makeRoom.hidden = coming || !removable;
  write(makeRoom, name('free'), size(removable));
  saveAll.hidden = saved.ready;
  showSaving();
}
onLanguage(show);

function showSaving() {
  if (coming) write(saveAll, name('stop'), text('amount', megabytes(coming.got), megabytes(coming.all)), '', coming.got / coming.all);
  else write(saveAll, name('saveAll'), size(saved.downloadBytes));
}

function row({id, totalBytes, downloadBytes, ready}) {
  const chapter = Number(id.slice('chapter'.length)) - 1, had = totalBytes - downloadBytes;
  const item = document.createElement('li'), number = add(item, 'span', '', 'number');
  number.style.setProperty('--level', had / totalBytes);
  number.setAttribute('role', 'img');
  number.setAttribute('aria-label', text(ready ? 'here' : 'notHere'));
  // Written once in ink and once more on the seal, which covers it from below.
  for (let i = 0; i < 2; i++) {
    const letter = add(number, 'b', ICONS[id] ? '' : name('numbers')[chapter]);
    if (ICONS[id]) add(letter, 'i', '', `icon ${ICONS[id]}`);
  }
  add(item, 'strong', ICONS[id] ? name(id) : name('chapters')[chapter]);
  const some = !ready && megabytes(had) > 0; // the first sounds are here as soon as they have been heard
  add(item, 'small', some ? text('amount', megabytes(had), megabytes(totalBytes)) : size(totalBytes));
  return item;
}

function add(parent, tag, words, look = '') {
  const part = document.createElement(tag);
  part.className = look;
  part.textContent = words;
  parent.append(part);
  return part;
}

saveAll.onclick = async () => {
  if (coming) return callOff();
  [coming, trouble] = [{got: saved.totalBytes - saved.downloadBytes, all: saved.totalBytes}, ''];
  show();
  void navigator.storage.persist?.();
  const counting = setInterval(countSaved, 1000);
  try {
    const kept = await fetchGroups(['all'], (got, all) => {
      coming = {got, all};
      showSaving();
    }, {canWait: true});
    if (!kept) trouble = 'full';
  } catch (error) {
    if (error.reason !== 'cancelled') trouble = 'noConnection';
  }
  clearInterval(counting);
  coming = null;
  await countSaved();
};
makeRoom.onclick = async () => {
  await free();
  await countSaved();
};
