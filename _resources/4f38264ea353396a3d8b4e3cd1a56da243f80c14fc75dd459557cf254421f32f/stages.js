// The files of the stages. What the first step needs comes while the title stands there. The game asks for a stage when
// it is about to begin; if something is missing, a sheet shows how far it is. The stages after it are fetched ahead of
// time without a word.
// The other side of this is src/game/web_runtime.rs.
import {callOff, fetchGroups, fetchQuietly, look, stopQuietly, use} from './store.js';
import {write} from './stroke.js';
import {megabytes, name, onLanguage, say, size, text} from './texts.js';

const JOURNEY = 'love-rpg-run-v3'; // where the game keeps it, see src/game/roguelike/save.rs
const AHEAD = 6; // so many stages are here before they are wanted: more than a chapter
const APPEARS_MS = 400; // what is here sooner needs no sheet
const $ = id => document.getElementById(id);
const sheet = $('chapter'), stroke = $('chapter-stroke');
const groupsOf = stage => ['common', 'stage' + stage]; // stages are called 1.1 to 7.11
const chapterOf = stage => Number(stage.split('.')[0]);

window.loveDownloadsOpen = false;

/** Where the saved journey stands: {stage, chapter, place}, or null before the first one. */
export function journey() {
  let saved = null;
  try { saved = localStorage.getItem(JOURNEY); } catch { /* the browser keeps nothing */ }
  if (!saved) return null;
  const read = key => saved.match(new RegExp(`^${key}=(.*)$`, 'm'))?.[1], chapter = Number(read('chapter'));
  return {stage: `${chapter + 1}.${Number(read('stage')) + 1}`, chapter, place: read('place')};
}

let request = null; // what the game waits for: {stage, onTheWay, state, got, all}
let paidFor = 0; // the chapter that may come although the line costs money

window.lovePrepareStage = (stage, onTheWay = false) => {
  // The game looks at this at once.
  window.loveStageDownload = {stage, status: 'downloading'};
  void prepare(request = {stage, onTheWay, state: 'looking', got: 0, all: 0});
};
window.loveReleaseStages = () => {
  request = null;
  void use([]).catch(error => console.warn(error));
};

async function prepare(mine) {
  const saved = await look(groupsOf(mine.stage)).catch(error => console.warn(error));
  if (mine !== request) return;
  if (!saved || saved.ready) return begin(mine);
  const free = mayBring(mine.stage);
  // One question for a whole chapter, or there would be one at every stage.
  const {totalBytes, downloadBytes} = free ? saved : await look(['common', `chapter${chapterOf(mine.stage)}`]);
  Object.assign(mine, {got: totalBytes - downloadBytes, all: totalBytes});
  if (free) await bring(mine);
  else turn(mine, 'asking');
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
  window.loveStageDownload = {stage: mine.stage, status: 'ready'};
  putAway();
  void use(['common', `chapter${chapterOf(mine.stage)}`]).catch(error => console.warn(error));
  [from, ahead] = [mine.stage, AHEAD];
  void fetchAhead();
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
  const {stage, onTheWay, state, got, all} = request, amount = text('amount', megabytes(got), megabytes(all));
  $('chapter-volume').textContent = text('volumes')[chapterOf(stage) - 1];
  $('chapter-name').textContent = name('chapters')[chapterOf(stage) - 1];
  const words = {asking: text('ask', size(all - got)), fetching: text('onItsWay'), paused: text('paused'), broken: text('noConnection'), gone: text('gone')}[state] ?? '';
  // Otherwise a screen reader would say it again with every megabyte.
  if ($('chapter-text').textContent !== words) say($('chapter-text'), words);
  if (state === 'asking') write(stroke, name('fetch'), text('now'));
  else if (state === 'gone') write(stroke, name('reopen'));
  else write(stroke, name({fetching: onTheWay ? 'pause' : 'coming'}[state] ?? 'resume'), amount, '', got / all);
  stroke.disabled = state === 'fetching' && !onTheWay;
  sheet.querySelector('.close').hidden = onTheWay;
}
onLanguage(show);

stroke.onclick = () => {
  if (request.state === 'fetching') stop();
  else if (request.state === 'gone') location.reload();
  else {
    if (request.state === 'asking') paidFor = chapterOf(request.stage);
    void bring(request);
  }
};
sheet.querySelector('.close').onclick = stop;
sheet.oncancel = event => { event.preventDefault(); stop(); };
/** The browser tells of it later, when something else may be wanted already. */
let closing = false;
function putAway() {
  closing = sheet.open;
  sheet.close();
}
sheet.onclose = () => {
  window.loveDownloadsOpen = sheet.open;
  // At the second Escape in a row a browser closes a sheet without asking.
  if (!closing && request) stop();
  closing = false;
};

/** On the title that means going back. Between two stages there is no way back, only a rest. */
function stop() {
  const mine = request;
  if (mine.onTheWay) turn(mine, 'paused');
  else {
    request = null;
    window.loveStageDownload = {stage: mine.stage, status: 'cancelled'};
    putAway();
  }
  void callOff();
}

// --- fetching ahead -----------------------------------------------------------------------------------------------

const line = navigator.connection; // only some browsers tell
const metered = () => Boolean(line?.saveData || line?.type === 'cellular');

// On the title only the stage on which the journey goes on, or begins.
let from = journey()?.stage ?? '1.1', ahead = 0;

/** All that has to be here before the first step. */
export const firstStep = ['core', ...groupsOf(from)];

// The button of the page has said how much that is before it was pressed. Everything else asks first if it costs money.
const mayBring = stage => stage === from || !metered() || chapterOf(stage) === paidFor;

let going = false;

/** Brings the stages that will be wanted next, one after the other, unless that costs the player money. */
export async function fetchAhead() {
  if (going) return;
  going = true;
  for (let stage; (stage = await nextMissing()) && mayBring(stage) && await fetchQuietly(groupsOf(stage)););
  going = false;
}

async function nextMissing() {
  const {groups} = await look([]).catch(error => console.warn(error)) ?? {groups: []};
  const stages = groups.filter(({id}) => id.startsWith('stage')).map(({id, ready}) => ({stage: id.slice('stage'.length), ready}));
  stages.sort((a, b) => a.stage.localeCompare(b.stage, 'en', {numeric: true}));
  const first = stages.findIndex(({stage}) => stage === from);
  return stages.slice(Math.max(first, 0)).slice(0, 1 + ahead).find(({ready}) => !ready)?.stage;
}

line?.addEventListener('change', () => { if (metered()) void stopQuietly(); else if (window.loveState) void fetchAhead(); });
addEventListener('online', () => { if (request?.state === 'broken') void bring(request); else if (window.loveState) void fetchAhead(); });
