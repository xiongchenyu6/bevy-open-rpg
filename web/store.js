// The saved copy of the game, kept by a service worker (tools/sw-template.js) for play without a connection.

const SILENCE_MS = 30_000; // without a byte for so long, a download has broken off
// Browsers end whatever a worker does for five minutes, so it is asked again and again. What can wait has short
// turns, so that something the player waits for is soon next.
const TURN_MS = 60_000, SHORT_TURN_MS = 5_000;

/** Null in a browser that keeps nothing: then the game is played from the network. */
const registered = register().catch(error => {
  console.warn('the game cannot be saved here:', error);
  return null;
});

async function register() {
  const registration = await navigator.serviceWorker.register('./sw.js', {scope: './', updateViaCache: 'none'});
  if (registration.active) {
    const {savedVersion} = await ask(registration.active, 'STATUS', {groups: []});
    if (savedVersion) return registration;
    // While nothing is saved the newest worker takes over at once, which would cut a download short.
    await registration.update().catch(() => {});
  }
  await started(registration.installing ?? registration.waiting ?? registration.active);
  return registration;
}

function started(worker) {
  return new Promise((resolve, reject) => {
    const look = () => {
      if (worker.state === 'activated') resolve();
      if (worker.state === 'redundant') reject(Error('the worker was not installed'));
    };
    worker.addEventListener('statechange', look);
    look();
  });
}

/** Why a download failed is in `reason`: network, storage, gone (the release is no longer there) or cancelled. */
const failure = (reason, message) => Object.assign(new Error(message), {reason});

function ask(worker, type, what = {}, onProgress) {
  return new Promise((resolve, reject) => {
    const {port1, port2} = new MessageChannel();
    let timer;
    const end = (settle, value) => { clearTimeout(timer); port1.close(); settle(value); };
    const wait = () => {
      clearTimeout(timer);
      timer = setTimeout(() => document.hidden ? wait() : end(reject, failure('network', `no answer to ${type}`)), SILENCE_MS);
    };
    port1.onmessage = ({data}) => {
      if (data.type === 'ERROR') return end(reject, failure(data.reason, data.message));
      if (data.type !== 'PROGRESS') return end(resolve, data);
      wait();
      onProgress?.(data);
    };
    wait();
    worker.postMessage({type, ...what}, [port2]);
  });
}

/** Asks again until everything is here. */
async function bring(worker, what, {signal}, onProgress) {
  for (;;) {
    const {totalBytes, downloadBytes, ready, savedVersion} = await ask(worker, 'STATUS', what), had = totalBytes - downloadBytes;
    signal.throwIfAborted(); // the worker only calls off what it is asked for already
    onProgress?.(had, totalBytes);
    if (ready && savedVersion) return;
    await ask(worker, 'PREPARE', what, ({received}) => onProgress?.(had + received, totalBytes));
  }
}

/** How much of some groups is saved: {totalBytes, downloadBytes, ready, groups}, or null where nothing can be. */
export async function look(groups) {
  const registration = await registered;
  return registration && ask(registration.active, 'STATUS', {groups});
}

let asked = {count: 0, stop: new AbortController()}; // the downloads that somebody waits for
let quiet = null; // the one that nobody has asked for: {stop, done}

/**
 * Brings groups of files here. Whatever was on its way without being asked for steps aside.
 * False where nothing can be saved: then the files come from the network when the game reads them.
 */
export async function fetchGroups(groups, onProgress, {canWait = false} = {}) {
  const mine = asked, registration = await registered;
  if (!registration) return false;
  mine.count += 1;
  try {
    await stopQuietly();
    await bring(registration.active, {groups, turnMs: canWait ? SHORT_TURN_MS : TURN_MS}, mine.stop, onProgress);
  } catch (error) {
    if (error.reason === 'storage') return false;
    if (error.reason === 'network' && mine === asked) await callOff();
    throw error;
  } finally { mine.count -= 1; }
  return true;
}

export async function callOff() {
  asked.stop.abort(failure('cancelled', 'called off'));
  asked = {count: 0, stop: new AbortController()};
  await cancel();
}

async function cancel() {
  const registration = await registered;
  if (registration) await ask(registration.active, 'CANCEL');
}

/** Brings groups that nobody waits for. False when that was not to be. */
export async function fetchQuietly(groups) {
  const registration = await registered;
  if (!registration || quiet || asked.count) return false;
  const stop = new AbortController();
  const done = bring(registration.active, {groups, turnMs: SHORT_TURN_MS}, stop).then(() => true, error => {
    console.info('fetching ahead has stopped:', error.message);
    return false;
  });
  quiet = {stop, done};
  const brought = await done;
  quiet = null;
  return brought;
}

export async function stopQuietly() {
  if (!quiet) return;
  const {stop, done} = quiet;
  stop.abort(failure('cancelled', 'called off'));
  await cancel();
  await done;
}

/** The files of these groups are in use and stay, whatever is removed. */
export async function use(groups) {
  const registration = await registered;
  if (registration) await ask(registration.active, 'PIN_GROUPS', {groups});
}

/** Deletes everything but the start of the game and what is in use. */
export async function free() {
  await stopQuietly();
  await ask((await registered).active, 'REMOVE_GROUPS', {groups: ['all']});
}

/** Tells once a release newer than the saved one can be had, and how many bytes it takes. */
export async function onUpdate(tell) {
  const registration = await registered;
  if (!registration) return;
  const compare = async () => {
    const {version, savedVersion, downloadBytes} = await ask(registration.waiting ?? registration.active, 'STATUS', {target: 'latest'});
    if (savedVersion && version !== savedVersion) tell(downloadBytes);
  };
  const watch = worker => worker?.addEventListener('statechange', () => { if (worker.state === 'installed') void compare(); });
  registration.addEventListener('updatefound', () => watch(registration.installing));
  watch(registration.installing);
  await compare();
}

/** Brings the newest release here and opens it. */
export async function update(onProgress) {
  const registration = await registered, worker = registration.waiting ?? registration.active;
  await stopQuietly();
  await bring(worker, {target: 'latest', turnMs: TURN_MS}, asked.stop, onProgress);
  await ask(worker, 'ACTIVATE', {target: 'latest'});
  await started(worker);
  location.reload();
}
