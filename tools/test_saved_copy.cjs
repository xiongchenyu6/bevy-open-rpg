// What the service worker promises: the game that is saved is whole, opens without a connection, and changes only
// when the player agrees. A real browser and a real host, without the engine: node tools/test_saved_copy.cjs
const test = require('node:test'), assert = require('node:assert/strict');
const {chromium} = require('playwright-core');
const {open} = require('./page/site.cjs');

let browser;
test.before(async () => { browser = await chromium.launch({executablePath: process.env.CHROMIUM_EXECUTABLE_PATH, headless: true}); });
test.after(() => browser.close());

/** The page keeps still, so that only the worker is looked at. */
const still = put => put('launcher.js', '');

function promise(what, options, run = options) {
  test(what, {timeout: 120_000}, async () => {
    const site = await open({change: still, ...(run === options ? {} : options)}), context = await browser.newContext();
    try { await run(site, context, await tab(context, site)); } finally { await context.close(); await site.close(); }
  });
}

/** A tab that the worker looks after. */
async function tab(context, site) {
  const page = await context.newPage();
  await page.goto(site.url);
  await page.evaluate(async () => {
    await navigator.serviceWorker.register('./sw.js', {scope: './', updateViaCache: 'none'});
    while (!navigator.serviceWorker.controller) await new Promise(done => setTimeout(done, 10));
  });
  return page;
}

/** Speaks with the worker as web/store.js does, and gives its last word. */
const ask = (page, type, {newest = false, ...more} = {}) => page.evaluate(async ({type, newest, more}) => {
  const registration = await navigator.serviceWorker.getRegistration('./'), {port1, port2} = new MessageChannel();
  const answer = new Promise(resolve => { port1.onmessage = ({data}) => { if (['DONE', 'ERROR'].includes(data.type)) resolve(data); }; });
  registration[newest ? 'waiting' : 'active'].postMessage({type, ...(newest && {target: 'latest'}), ...more}, [port2]);
  return answer;
}, {type, newest, more});

async function save(page, groups, more) {
  const {type, message} = await ask(page, 'PREPARE', {groups, ...more});
  assert.equal(type, 'DONE', message);
}

const release = page => page.evaluate(() => document.body.dataset.release);
const asset = (page, file) => page.evaluate(file => fetch('assets/' + file).then(answer => answer.text(), () => 'nothing'), file);
const lookForUpdate = page => page.evaluate(async () => {
  const registration = await navigator.serviceWorker.getRegistration('./');
  await registration.update();
  while (registration.installing) await new Promise(done => setTimeout(done, 10));
});
/** What a browser remembers by itself on this kind of host is worth nothing after ten minutes. */
const tenMinutesLater = async (context, page) => (await context.newCDPSession(page)).send('Network.clearBrowserCache');

promise('what is saved opens and plays without a connection', async (site, context, page) => {
  const [first] = site.stages['1.1'], [second] = site.stages['2.1'];
  await save(page, ['stage1.1']);
  await tenMinutesLater(context, page);
  await context.setOffline(true);
  await page.reload();
  assert.equal(await release(page), 'first');
  assert.match(await asset(page, first), new RegExp(first));
  assert.equal(await asset(page, second), 'nothing');
});

promise('who has never started gets the newest release, however long ago the first visit was', async (site, context, page) => {
  await page.close();
  await site.publish('second');
  await site.publish('third');
  site.forget('first');
  page = await context.newPage();
  await tenMinutesLater(context, page);
  await page.goto(site.url);
  assert.equal(await release(page), 'third');
});

for (const fault of ['cut', 'altered']) promise(`a file that arrives ${fault} is not kept, and the next try gets it whole`, async (site, context, page) => {
  await save(page, ['common']);
  const [damaged] = site.stages['1.1'];
  site.fault = name => name === 'assets/' + damaged ? fault : undefined;
  assert.equal((await ask(page, 'PREPARE', {groups: ['stage1.1']})).reason, 'network');
  site.fault = () => undefined;
  site.take();
  await save(page, ['stage1.1', 'common']);
  const again = site.take();
  assert.ok(again.includes('assets/' + damaged));
  assert.ok(!again.some(name => name.includes('for_all')), 'what was here has been kept');
  assert.match(await asset(page, damaged), new RegExp('^' + damaged));
});

promise('what the page has loaded by itself is not loaded a second time', async (site, context, page) => {
  const shown = site.take().filter(name => name !== 'index.html'); // it was opened under another address
  await save(page, ['core']);
  assert.deepEqual(site.take().filter(name => shown.includes(name)), []);
});

promise('the music that begins with the first press is kept, though nothing else is saved yet', async (site, context, page) => {
  assert.match(await asset(page, 'sound/music/title.mp3'), /title/);
  await tenMinutesLater(context, page);
  site.fault = () => 'gone';
  await page.waitForFunction(() => fetch('assets/sound/music/title.mp3').then(answer => answer.ok, () => false));
});

promise('the engine is kept packed only', async (site, context, page) => {
  site.take();
  await save(page, ['all']);
  assert.deepEqual(site.take().filter(name => name.includes('.wasm')), ['pkg/love_rpg_bg.wasm.gz']);
});

promise('the same content under two names is fetched once', {change: async put => {
  await still(put);
  for (const name of ['one', 'two']) await put(`assets/people/${name}.webp`, 'twins');
}}, async (site, context, page) => {
  await save(page, ['common']);
  assert.equal(site.take().filter(name => /(one|two)\.webp/.test(name)).length, 1);
  assert.deepEqual([await asset(page, 'people/one.webp'), await asset(page, 'people/two.webp')], ['twins', 'twins']);
});

promise('a newer release waits until the player takes it, and brings along just what was saved', async (site, context, page) => {
  const [mine] = site.stages['1.1'], [notMine] = site.stages['2.1'];
  await save(page, ['stage1.1']);
  await site.publish('second', async put => {
    await put('assets/' + mine, 'repainted');
    await put('assets/' + notMine, 'repainted too');
  });
  await lookForUpdate(page);
  await page.reload();
  assert.equal(await release(page), 'first');
  assert.equal((await ask(page, 'ACTIVATE', {newest: true})).type, 'ERROR', 'it is not here yet');

  site.take();
  await save(page, undefined, {newest: true});
  assert.deepEqual(site.take().sort(), ['assets/' + mine, 'index.html'].sort());
  await ask(page, 'ACTIVATE', {newest: true});
  await tenMinutesLater(context, page);
  await context.setOffline(true);
  await page.reload();
  assert.equal(await release(page), 'second');
  assert.equal(await asset(page, mine), 'repainted');
});

promise('an open tab stays with the release it began with', async (site, context, page) => {
  const [file] = site.stages['1.1'];
  await save(page, ['core']);
  await site.publish('second', put => put('assets/' + file, 'repainted'));
  const other = await context.newPage();
  await other.goto(site.url);
  await lookForUpdate(other);
  await save(other, undefined, {newest: true});
  await ask(other, 'ACTIVATE', {newest: true});
  await other.reload();
  assert.equal(await asset(other, file), 'repainted');
  assert.match(await asset(page, file), new RegExp(file));
});

promise('a newer release that cannot be had leaves the saved one as it is', async (site, context, page) => {
  const [file] = site.stages['1.1'];
  await save(page, ['stage1.1']);
  await site.publish('second', put => put('assets/' + file, 'repainted'));
  await lookForUpdate(page);
  site.fault = name => name === 'assets/' + file ? 500 : undefined;
  assert.equal((await ask(page, 'PREPARE', {newest: true})).reason, 'network');
  assert.equal((await ask(page, 'ACTIVATE', {newest: true})).type, 'ERROR');
  await page.reload();
  assert.equal(await release(page), 'first');
  assert.match(await asset(page, file), new RegExp(file));
});

promise('calling a download off loses nothing but the file on its way', {weights: {stage: 1.5e6}}, async (site, context, page) => {
  await save(page, ['core', 'common']);
  const held = 'assets/' + site.stages['1.1'][1], gate = site.hold(held), {bytes} = site.releases[0].list.find(({path}) => path === held);
  site.take();
  const download = ask(page, 'PREPARE', {groups: ['stage1.1']});
  await gate.reached;
  while ((await ask(page, 'STATUS', {groups: ['stage1.1']})).downloadBytes > bytes) await page.waitForTimeout(20);
  await ask(page, 'CANCEL');
  assert.equal((await download).reason, 'cancelled');
  gate.open();
  const before = site.take();
  await save(page, ['stage1.1']);
  assert.deepEqual(site.take().filter(name => before.includes(name)), [held]);
});

promise('calling off means what was asked for before it, and nothing that is asked for after it', async (site, context, page) => {
  await save(page, ['core']);
  // In one breath: the worker hears all three before it has looked at a single file.
  const [before, , after] = await page.evaluate(async () => {
    const {active} = await navigator.serviceWorker.getRegistration('./');
    return Promise.all([['PREPARE', ['stage3.1']], ['CANCEL'], ['PREPARE', ['stage5.1']]].map(([type, groups]) => new Promise(resolve => {
      const {port1, port2} = new MessageChannel();
      port1.onmessage = ({data}) => { if (['DONE', 'ERROR'].includes(data.type)) resolve(data); };
      active.postMessage({type, groups}, [port2]);
    })));
  });
  assert.equal(before.reason, 'cancelled');
  assert.equal(after.type, 'DONE', after.message);
});

promise('two tabs do not fetch the same file twice', async (site, context, page) => {
  const other = await context.newPage();
  await other.goto(site.url);
  await save(page, ['core']);
  site.take();
  await Promise.all([save(page, ['stage1.1']), save(other, ['stage1.1'])]);
  const names = site.take();
  assert.equal(names.length, new Set(names).size);
});

promise('one tab does not call off what another one downloads', {weights: {stage: 1.5e6}}, async (site, context, page) => {
  const other = await context.newPage();
  await other.goto(site.url);
  await save(page, ['core']);
  const gate = site.hold('assets/' + site.stages['1.1'][0]), download = ask(page, 'PREPARE', {groups: ['stage1.1']});
  await gate.reached;
  await ask(other, 'CANCEL');
  gate.open();
  assert.equal((await download).type, 'DONE');
});

promise('files that the host no longer has are told apart from a bad connection', async (site, context, page) => {
  await save(page, ['core']);
  await site.publish('second', put => put('assets/' + site.stages['1.1'][0], 'repainted'));
  site.forget('first');
  assert.equal((await ask(page, 'PREPARE', {groups: ['stage1.1']})).reason, 'gone');
});

promise('removing leaves the chapter that an open game uses, and what others share with it', async (site, context, page) => {
  const known = (await ask(page, 'STATUS', {groups: ['all']})).groups.length;
  assert.equal(known, 41 + 7 + 4, 'the stages, the chapters, core, common, sound and optional');
  await save(page, ['all']);
  await ask(page, 'PIN_GROUPS', {groups: ['chapter1', 'common']});
  await ask(page, 'REMOVE_GROUPS', {groups: ['all']});
  const {groups} = await ask(page, 'STATUS');
  assert.deepEqual(groups.filter(({ready}) => ready).map(({id}) => id).sort(), ['chapter1', 'common', 'core', 'stage1.1', 'stage1.2', 'stage1.3', 'stage1.4', 'stage1.5']);
});

promise('a full disk is reported, and the game still gets its files', async (site, context, page) => {
  await save(page, ['core']);
  await page.reload();
  const [file] = site.stages['1.1'], {origin} = new URL(site.url);
  await (await context.newCDPSession(page)).send('Storage.overrideQuotaForOrigin', {origin, quotaSize: 1});
  assert.equal((await ask(page, 'PREPARE', {groups: ['stage1.1']})).reason, 'storage');
  assert.match(await asset(page, file), new RegExp(file));
});

promise('a long download goes on turn by turn', async (site, context, page) => {
  let turns = 0;
  for (; !(await ask(page, 'STATUS', {groups: ['all']})).ready; turns++) await save(page, ['all'], {turnMs: 1});
  assert.ok(turns > 1, `${turns} turns`);
});

/** A worker of the time when a file was in one group only, with a page that is no more. */
const before = {worker: source => source
  .replace('const SCOPE', 'for (const file of RELEASE.files) [file.group, file.groups] = [file.groups[0]];\nconst SCOPE')
  .replace(/const isOld = .*/, 'const isOld = () => false;')};

promise('the page from before gives way to the new one by itself, and nothing of it is left', {first: before}, async (site, context, page) => {
  const [file] = site.stages['1.1'];
  await save(page, ['stage1.1']);
  await site.publish('second', put => put('assets/' + file, 'repainted'));
  await page.reload();
  await lookForUpdate(page).catch(() => {}); // the page may be gone before the answer is there
  await page.waitForFunction(() => document.body.dataset.release === 'second');
  assert.equal(await asset(page, file), 'repainted');
  await save(page, ['core']);
  await ask(page, 'PIN_GROUPS', {groups: []});
  const [lists, files] = await page.evaluate(() => Promise.all(['-manifests', '-blobs'].map(async end => {
    const cache = await caches.open((await caches.keys()).find(name => name.endsWith(end)));
    return (await cache.keys()).map(({url}) => url);
  })));
  assert.equal(lists.filter(url => url.includes('/version/')).length, 1);
  assert.deepEqual(files.filter(url => !site.releases[1].list.some(({sha256}) => url.endsWith(sha256))), []);
});

promise('a journey that is going on in the page from before is left to its end', {first: before}, async (site, context, page) => {
  const [file] = site.stages['1.1'];
  await save(page, ['stage1.1']);
  await ask(page, 'PIN_GROUPS', {groups: ['stage1.1']});
  await site.publish('second', put => put('assets/' + file, 'repainted'));
  const other = await context.newPage();
  await other.goto(site.url);
  await other.waitForFunction(() => document.body.dataset.release === 'second');
  assert.equal(await release(page), 'first');
  assert.match(await asset(page, file), new RegExp(file));
  assert.equal(await asset(other, file), 'repainted');
  await ask(page, 'PIN_GROUPS', {groups: []}).catch(() => {}); // the page may be gone before the answer is there
  await page.waitForFunction(() => document.body.dataset.release === 'second');
});
