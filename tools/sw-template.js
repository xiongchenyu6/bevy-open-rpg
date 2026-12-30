// Keeps the game for play without a connection, and lets a newer release in only when the player agrees.
// tools/generate_web_manifest.py puts the list of files in; web/store.js speaks with this worker.
//
// Files are kept by their hash, so two releases share whatever did not change. A release counts as saved
// once everything that starts the game (the group `core`) is here. From then on it is the one that opens,
// until the player takes a newer one. Before that nothing binds anybody: the newest release opens.
//
// Releases up to the end of 2026 had another page, and named one `group` for each file. Such a page gives way
// at once; only a journey that is going on in it is left to its end.

const RELEASE = /* BUILD_MANIFEST */ null;
const SCOPE = self.registration.scope;
const PREFIX = 'love-rpg-pwa-' + new URL(SCOPE).pathname;
const FILES = PREFIX + '-blobs', RELEASES = PREFIX + '-manifests', TABS = PREFIX + '-clients';
const entry = (kind, id) => new URL(`__pwa/${kind}/${encodeURIComponent(id)}`, SCOPE).href;
const keyOf = file => entry('sha256', file.sha256);
const SAVED = entry('committed', 'current');

// A large file fills the line by itself. Small ones spend most of their time waiting for the answer of the host, so many
// are asked for at once: five at a time, the small files of the first place would take eight seconds on the fastest line.
const SMALL = 256 * 1024, LARGE_AT_ONCE = 3, SMALL_AT_ONCE = 48;

const failure = (reason, message) => Object.assign(new Error(message), {reason});

async function read(cache, key) {
  return (await (await caches.open(cache)).match(key))?.json() ?? null;
}
async function write(cache, key, value) {
  const response = new Response(JSON.stringify(value), {headers: {'Content-Type': 'application/json'}});
  try { await (await caches.open(cache)).put(key, response); }
  catch (error) { throw failure('storage', String(error)); }
}

// --- releases ---------------------------------------------------------------------------------------------------

// A worker is stopped and started at will: these two only spare reading the same again.
const releases = new Map([[RELEASE.version, RELEASE]]), tabs = new Map();

const isOld = release => !release.files[0].groups;
const groupsOf = file => file.groups ?? [file.group];
const allGroups = release => [...new Set(release.files.flatMap(groupsOf))];

/** The files of some groups, each content once. The engine is kept packed. */
function filesOf(release, groups) {
  const files = release.files.filter(file => file.encoding !== 'raw' && groupsOf(file).some(group => groups.includes(group)));
  return [...new Map(files.map(file => [file.sha256, file])).values()];
}

async function releaseNamed(version) {
  const release = releases.get(version) ?? await read(RELEASES, entry('version', version));
  if (release) releases.set(version, release);
  return release;
}

const keysHere = async () => new Set((await (await caches.open(FILES)).keys()).map(request => request.url));
const isHere = (release, groups, here) => filesOf(release, groups).every(file => here.has(keyOf(file)));

/** The release that opens, if its start is complete. */
async function savedRelease() {
  const version = (await read(RELEASES, SAVED))?.version, release = version && await releaseNamed(version);
  if (!release || isOld(release)) return null;
  const files = await caches.open(FILES);
  const found = await Promise.all(filesOf(release, ['core']).map(file => files.match(keyOf(file))));
  return found.every(Boolean) ? release : null;
}

/** What an update has to bring along: the groups that are complete now. */
async function savedGroups() {
  const release = await savedRelease(), here = await keysHere();
  return release ? allGroups(release).filter(group => isHere(release, [group], here)) : [];
}

/** An open tab stays with the release it began with. */
async function releaseOf(tab) {
  const version = tabs.get(tab) ?? (tab && (await read(TABS, entry('client', tab)))?.version);
  if (version) {
    tabs.set(tab, version);
    return releaseNamed(version);
  }
  const release = await savedRelease();
  if (release && tab) await bind(tab, release);
  return release;
}

async function bind(tab, {version}, groups = []) {
  if (!tab) return;
  tabs.set(tab, version);
  // Without room to write it down it holds for as long as this worker lives.
  await write(TABS, entry('client', tab), {version, groups}).catch(error => console.warn(error));
}

// --- downloads --------------------------------------------------------------------------------------------------

async function status(release, groups) {
  const here = await keysHere();
  const weigh = files => {
    const totalBytes = files.reduce((sum, file) => sum + file.bytes, 0);
    const downloadBytes = files.reduce((sum, file) => sum + (here.has(keyOf(file)) ? 0 : file.bytes), 0);
    return {totalBytes, downloadBytes, ready: downloadBytes === 0};
  };
  return {
    version: release.version, savedVersion: (await savedRelease())?.version ?? null,
    groups: allGroups(release).map(id => ({id, ...weigh(filesOf(release, [id]))})),
    ...weigh(filesOf(release, groups)),
  };
}

/** Only bytes of the release itself are ever kept or handed on. */
async function checked(file, response, onBytes) {
  const bytes = new Uint8Array(file.bytes), reader = response.body.getReader();
  let size = 0;
  for (let part; !(part = await reader.read()).done; size += part.value.length) {
    if (size + part.value.length > file.bytes) {
      await reader.cancel();
      throw failure('network', `${file.path} is longer than in the release`);
    }
    bytes.set(part.value, size);
    onBytes?.(part.value.length);
  }
  const hash = [...new Uint8Array(await crypto.subtle.digest('SHA-256', bytes))].map(byte => byte.toString(16).padStart(2, '0')).join('');
  if (size !== file.bytes || hash !== file.sha256) throw failure('network', `${file.path} differs from the release`);
  const headers = new Headers(response.headers);
  headers.delete('content-encoding');
  headers.set('content-length', String(file.bytes));
  return new Response(bytes, {headers});
}

async function download(file, signal, onBytes) {
  const response = await fetch(new URL(file.url, SCOPE), {cache: 'no-store', signal});
  if (!response.ok) throw failure([404, 410].includes(response.status) ? 'gone' : 'network', `${file.path}: ${response.status}`);
  return checked(file, response, onBytes);
}

/** What the page itself has loaded a moment ago, the browser still has: `null` if it does not. */
async function loadedByPage(file) {
  try {
    const response = await fetch(new URL(file.path, SCOPE), {cache: 'only-if-cached', mode: 'same-origin'});
    return response.ok ? await checked(file, response) : null;
  } catch { return null; }
}

async function keep(file, response) {
  try { await (await caches.open(FILES)).put(keyOf(file), response); }
  catch (error) { throw failure('storage', String(error)); }
}

/**
 * Only few large files come at a time, so calling it off loses little.
 * After `end` nothing more is begun, but something comes in every turn.
 */
async function bring(files, end, stop, onBytes) {
  const brought = [];
  const lane = async queue => {
    for (let first = true; queue.length && (first || Date.now() < end); first = false) {
      stop.signal.throwIfAborted();
      const file = queue.shift(), loaded = groupsOf(file).includes('core') ? await loadedByPage(file) : null;
      if (loaded) onBytes(file.bytes);
      await keep(file, loaded ?? await download(file, stop.signal, onBytes));
      brought.push(file);
    }
  };
  const small = files.filter(file => file.bytes <= SMALL), large = files.filter(file => file.bytes > SMALL);
  const lanes = [[large, LARGE_AT_ONCE], [small, SMALL_AT_ONCE]].flatMap(([queue, count]) => Array.from({length: count}, () => lane(queue)));
  try { await Promise.all(lanes); }
  catch (error) {
    stop.abort(error);
    await Promise.allSettled(lanes);
    throw stop.signal.reason; // whoever called it off gave the reason first
  }
  return brought;
}

let running = null; // one download at a time, for all tabs together
const waiting = new Set(); // who has asked while it runs
const calledOff = new Map(); // how often each tab has called its downloads off

function callOff(tab) {
  calledOff.set(tab, (calledOff.get(tab) ?? 0) + 1);
  if (running?.tab === tab) running.stop.abort(failure('cancelled', 'called off'));
}

/** Brings what is missing, or as much of it as arrives in one turn. `times` counts how often the tab had called off before. */
async function prepare(release, groups, turnMs, {tab, port, times}) {
  waiting.add(port);
  while (running) await running.done.catch(() => {});
  waiting.delete(port);
  if (calledOff.get(tab) !== times) throw failure('cancelled', 'called off');
  const stop = new AbortController();
  running = {tab, stop, done: load(release, groups, Date.now() + turnMs, stop, port)};
  try { await running.done; } finally { running = null; }
}

async function load(release, groups, end, stop, port) {
  await write(RELEASES, entry('version', release.version), release);
  const here = await keysHere(), files = filesOf(release, groups).filter(file => !here.has(keyOf(file)));
  const total = files.reduce((sum, file) => sum + file.bytes, 0);
  let received = 0;
  const report = () => {
    port.postMessage({type: 'PROGRESS', received, total});
    for (const other of waiting) other.postMessage({type: 'PROGRESS', received: 0, total});
  };
  report();
  const brought = await bring(files, end, stop, bytes => { received += bytes; report(); });
  const now = await keysHere();
  if (!brought.every(file => now.has(keyOf(file)))) throw failure('storage', 'the browser has not kept the files');
  if (!await savedRelease() && isHere(release, ['core'], now)) await write(RELEASES, SAVED, {version: release.version});
}

/** Deletes groups, except what an open game uses and files that other groups share. */
async function remove(release, groups) {
  const open = await self.clients.matchAll({type: 'window', includeUncontrolled: true});
  const inUse = (await Promise.all(open.map(tab => read(TABS, entry('client', tab.id))))).flatMap(tab => tab?.groups ?? []);
  const gone = groups.filter(group => group !== 'core' && !inUse.includes(group));
  const needed = new Set(filesOf(release, allGroups(release).filter(group => !gone.includes(group))).map(keyOf));
  const files = await caches.open(FILES);
  for (const file of filesOf(release, gone)) if (!needed.has(keyOf(file))) await files.delete(keyOf(file));
}

/** From now on this worker's release is the one that opens. */
async function takeOver(groups) {
  if (!isHere(RELEASE, groups, await keysHere())) throw failure('network', 'the release is not complete');
  await write(RELEASES, SAVED, {version: RELEASE.version});
  await self.skipWaiting();
}

self.addEventListener('message', event => {
  const [port] = event.ports, tab = event.source?.id, {type, target, groups: wished, turnMs = Infinity} = event.data;
  if (!port) return;
  // Counted at once, in the order in which the page speaks: what it asks for afterwards must not be called off as well.
  if (type === 'CANCEL') callOff(tab);
  const times = calledOff.get(tab);
  event.waitUntil((async () => {
    try {
      const release = target === 'latest' ? RELEASE : await releaseOf(tab) ?? RELEASE;
      const known = allGroups(release), named = wished ?? await savedGroups();
      const groups = known.filter(group => group === 'core' || named.includes(group) || named.includes('all'));
      let answer = {};
      if (type === 'STATUS') answer = await status(release, groups);
      else if (type === 'PREPARE') {
        await prepare(release, groups, turnMs, {tab, port, times});
        await releaseOf(tab); // from now on the tab belongs to what it has fetched
      } else if (type === 'PIN_GROUPS') {
        await bind(tab, release, wished);
        await tidy();
        if (isOld(release) && !wished.length) openAgain(event.source); // the journey is over
      } else if (type === 'REMOVE_GROUPS') await remove(release, groups);
      else if (type === 'ACTIVATE') await takeOver(groups);
      port.postMessage({type: 'DONE', ...answer});
    } catch (error) {
      port.postMessage({type: 'ERROR', reason: error.reason ?? 'network', message: String(error.message ?? error)});
    }
  })());
});

// --- the life of a worker ---------------------------------------------------------------------------------------

self.addEventListener('install', event => event.waitUntil((async () => {
  if (!await savedRelease()) await self.skipWaiting();
})()));

self.addEventListener('activate', event => event.waitUntil((async () => {
  const old = await oldPages();
  // The browser itself may still remember the old page for some minutes.
  if (old.length) await Promise.all(RELEASE.files.filter(({path}) => !/^(assets|pkg)\//.test(path)).map(file => fetch(new URL(file.path, SCOPE), {cache: 'reload'})));
  await self.clients.claim();
  await tidy();
  old.forEach(openAgain);
})()));

/** It opens as soon as this worker is active, so nothing in here may wait for it. */
const openAgain = tab => void tab.navigate(tab.url).catch(error => console.warn(error));

/** The tabs with the old page, except where somebody plays: such a tab has groups in use. */
async function oldPages() {
  const saved = (await read(RELEASES, SAVED))?.version, old = [];
  for (const tab of await self.clients.matchAll({type: 'window'})) {
    const {version, groups} = await read(TABS, entry('client', tab.id)) ?? {version: saved, groups: []};
    const release = version && await releaseNamed(version);
    if (release && isOld(release) && !groups.length) old.push(tab);
  }
  return old;
}

/** Forgets closed tabs, and the releases and files that nobody needs any more. */
async function tidy() {
  // The next release may be on its way already, and only its own worker knows its files.
  if (self.registration.waiting) return;
  const open = (await self.clients.matchAll({type: 'window', includeUncontrolled: true})).map(tab => entry('client', tab.id));
  const versions = new Set([RELEASE.version, (await savedRelease())?.version]);
  const bound = await caches.open(TABS);
  for (const {url} of await bound.keys()) {
    if (open.includes(url)) versions.add((await read(TABS, url)).version); else await bound.delete(url);
  }
  const lists = await caches.open(RELEASES), needed = new Set(RELEASE.files.map(keyOf));
  for (const {url} of await lists.keys()) {
    if (!url.startsWith(entry('version', ''))) continue;
    const release = await read(RELEASES, url);
    if (versions.has(release.version)) release.files.forEach(file => needed.add(keyOf(file))); else await lists.delete(url);
  }
  const files = await caches.open(FILES);
  for (const {url} of await files.keys()) if (!needed.has(url)) await files.delete(url);
}

self.addEventListener('fetch', event => {
  const {request} = event, url = new URL(request.url), home = new URL(SCOPE);
  if (request.method !== 'GET' || !url.href.startsWith(SCOPE)) return;
  const path = decodeURIComponent(url.pathname.slice(home.pathname.length)) || 'index.html';
  const opening = request.mode === 'navigate';
  if (opening ? path !== 'index.html' : /^(sw\.js$|build\.json$|_resources\/|_releases\/)/.test(path)) return;
  event.respondWith(answer(event, path, opening));
});

async function answer(event, path, opening) {
  // The first press begins the music before anything is saved. Without this the next visit would be silent offline.
  const early = path.startsWith('assets/sound/') ? RELEASE : null;
  const release = opening ? await savedRelease() : await releaseOf(event.clientId) ?? early;
  const file = release?.files.find(file => file.path === path);
  if (!file) return fetch(event.request);
  if (opening) await bind(event.resultingClientId, release);
  const kept = await (await caches.open(FILES)).match(keyOf(file));
  if (kept) return kept;
  const response = await download(file);
  // A full disk must not stop the game: then it goes on from the network.
  event.waitUntil(keep(file, response.clone()).catch(error => console.warn(error)));
  return response;
}
