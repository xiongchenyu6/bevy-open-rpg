// The files of the chapters. The game asks for a chapter when it is about to begin; if something is missing,
// a sheet shows how far it is. The chapter after it is fetched ahead of time without a word.
// The other side of this is src/game/web_runtime.rs.
import {callOff, fetchGroups, fetchQuietly, look, stopQuietly, use} from './store.js';
import {write} from './stroke.js';
import {megabytes, name, onLanguage, say, size, text} from './texts.js';

const LAST = 6, REACHED = 'love-rpg-chapter';
const APPEARS_MS = 400; // what is here sooner needs no sheet
const $ = id => document.getElementById(id);
const sheet = $('chapter'), stroke = $('chapter-stroke');
const groupsOf = stage => ['common', `chapter${stage + 1}`];

window.loveDownloadsOpen = false;

let request = null; // what the game waits for: {stage, between, state, got, all}

window.lovePrepareChapter = (stage, between = false) => {
  // The game looks at this at once.
  window.loveChapterDownload = {stage, status: 'downloading'};
  void prepare(request = {stage, between, state: 'looking', got: 0, all: 0});
};
window.loveReleaseChapter = () => {
  request = null;
  void use([]).catch(error => console.warn(error));
};

async function prepare(mine) {
  const saved = await look(groupsOf(mine.stage)).catch(error => console.warn(error));
  if (mine !== request) return;
  if (!saved || saved.ready) return begin(mine);
  Object.assign(mine, {got: saved.totalBytes - saved.downloadBytes, all: saved.totalBytes});
  if (metered()) turn(mine, 'asking');
  else await bring(mine);
}

async function bring(mine) {
  mine.state = 'fetching';
  const appears = setTimeout(() => turn(mine, 'fetching'), sheet.open ? 0 : APPEARS_MS);
  try {
    await fetchGroups(groupsOf(mine.stage), (got, all) => {
      Object.assign(mine, {got, all});
      if (sheet.open) show();
    });
    if (mine === request) begin(mine);
  } catch (error) {
    if (mine !== request || error.reason === 'cancelled') return;
    console.warn(error);
    turn(mine, error.reason === 'gone' ? 'gone' : 'broken');
  } finally { clearTimeout(appears); }
}

function begin(mine) {
  window.loveChapterDownload = {stage: mine.stage, status: 'ready'};
  sheet.close();
  void use(groupsOf(mine.stage)).catch(error => console.warn(error));
  try { localStorage.setItem(REACHED, mine.stage); } catch { /* the next visit fetches the first chapter ahead */ }
  next = mine.stage + 1;
  fetchAhead();
}

// --- the sheet ----------------------------------------------------------------------------------------------------

function turn(mine, state) {
  if (mine !== request) return;
  mine.state = state;
  show();
  if (!sheet.open) {
    window.loveDownloadsOpen = true;
    sheet.showModal();
  }
}

function show() {
  if (!request) return;
  const {stage, between, state, got, all} = request, amount = text('amount', megabytes(got), megabytes(all));
  $('chapter-volume').textContent = text('volumes')[stage];
  $('chapter-name').textContent = name('chapters')[stage];
  const words = {asking: text('ask', size(all - got)), fetching: text('onItsWay'), paused: text('paused'), broken: text('noConnection'), gone: text('gone')}[state] ?? '';
  // Otherwise a screen reader would say it again with every megabyte.
  if ($('chapter-text').textContent !== words) say($('chapter-text'), words);
  if (state === 'asking') write(stroke, name('fetch'), text('now'));
  else if (state === 'gone') write(stroke, name('reopen'));
  else write(stroke, name({fetching: between ? 'pause' : 'coming'}[state] ?? 'resume'), amount, '', got / all);
  stroke.disabled = state === 'fetching' && !between;
  sheet.querySelector('.close').hidden = between;
}
onLanguage(show);

stroke.onclick = () => {
  if (request.state === 'fetching') stop();
  else if (request.state === 'gone') location.reload();
  else void bring(request);
};
sheet.querySelector('.close').onclick = stop;
sheet.oncancel = event => { event.preventDefault(); stop(); };
sheet.onclose = () => {
  window.loveDownloadsOpen = false;
  // At the second Escape in a row a browser closes a sheet without asking.
  if (request && window.loveChapterDownload.status === 'downloading') stop();
};

/** On the title that means going back. Between two chapters there is no way back, only a rest. */
function stop() {
  const mine = request;
  if (mine.between) turn(mine, 'paused');
  else {
    request = null;
    window.loveChapterDownload = {stage: mine.stage, status: 'cancelled'};
    sheet.close();
  }
  void callOff();
}

// --- fetching ahead -----------------------------------------------------------------------------------------------

const line = navigator.connection; // only some browsers tell
const metered = () => Boolean(line?.saveData || line?.type === 'cellular');
const phone = matchMedia('(pointer: coarse)').matches;

let next = 0;
try { next = Math.min(LAST, Number(localStorage.getItem(REACHED))); } catch { /* the first one it is */ }

/** Brings the chapter that will be wanted next, unless that costs the player money. */
export function fetchAhead() {
  // A phone that does not tell what line it is on fetches nothing before a journey has begun.
  const known = line || !phone || window.loveChapterDownload;
  if (next <= LAST && known && !metered()) void fetchQuietly(groupsOf(next));
}
line?.addEventListener('change', () => { if (metered()) void stopQuietly(); else if (window.loveState) fetchAhead(); });
addEventListener('online', () => { if (request?.state === 'broken') void bring(request); else if (window.loveState) fetchAhead(); });
