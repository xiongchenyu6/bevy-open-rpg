// What a player meets on the page, in a real browser and from a real host; only the game is a stand-in
// (tools/page/engine.js):  node --test tools/test_page.cjs
const test = require('node:test'), assert = require('node:assert/strict'), fs = require('node:fs/promises'), path = require('node:path');
const {chromium} = require('playwright-core');
const {open, visitor} = require('./page/site.cjs');

const ROOT = path.resolve(__dirname, '..');
const ENGINE = 'pkg/love_rpg_bg.wasm.gz';
const asset = file => 'assets/' + file;

let browser;
test.before(async () => { browser = await chromium.launch({executablePath: process.env.CHROMIUM_EXECUTABLE_PATH, headless: true}); });
test.after(() => browser.close());

/** One visit. `who` tells what the visitor brings along (`visitor` in tools/page/site.cjs) and how heavy the files are. */
function story(what, who, run = who) {
  test(what, {timeout: 120_000}, async () => {
    const {weights, ...visit} = run === who ? {} : who;
    const site = await open({weights}), context = await visitor(browser, visit), faults = [];
    context.setDefaultTimeout(20_000);
    context.on('page', page => page.on('pageerror', error => faults.push(error.message)));
    context.on('request', request => { if (!/^(data|blob):/.test(request.url()) && !request.url().startsWith(site.url)) faults.push('asked elsewhere: ' + request.url()); });
    // Which sheets have opened, for the stories in which none should.
    await context.addInitScript(() => {
      const {showModal} = HTMLDialogElement.prototype;
      window.sheets = [];
      HTMLDialogElement.prototype.showModal = function () { window.sheets.push(this.id); showModal.call(this); };
    });
    try {
      const page = await context.newPage();
      await page.goto(site.url);
      await run(page, site, context);
      assert.deepEqual(faults, []);
    } finally {
      await context.close();
      await site.close();
    }
  });
}

/** Waits until all of these words can be read there. */
const says = (page, place, ...words) => page.waitForFunction(([place, words]) => {
  const node = document.querySelector(place);
  return node?.checkVisibility() && words.every(word => node.innerText.includes(word));
}, [place, words]);
const read = (page, place) => page.locator(place).innerText();
const has = (page, name, value) => page.waitForFunction(([name, value]) => window[name] === value, [name, value]);
/** Waits until what is saved of some groups is as wanted: `waitForFunction` would take the first answer of an asynchronous question. */
async function savedAs(page, wanted, groups) {
  const end = Date.now() + 20_000;
  while (!wanted(await page.evaluate(async groups => (await import('./store.js')).look(groups), groups))) {
    assert.ok(Date.now() < end, `still waiting for ${groups}`);
    await page.waitForTimeout(50);
  }
}
const here = (page, ...groups) => savedAs(page, saved => saved?.ready, groups);
/** Breaks the line in the middle of one file, when everything else of these groups has arrived. */
async function breakOff(page, site, gate, name, ...groups) {
  const {bytes} = site.releases[0].list.find(file => file.path === name);
  await gate.reached;
  await savedAs(page, ({downloadBytes}) => downloadBytes === bytes, groups);
  gate.cut();
}
const level = (page, stroke) => page.locator(stroke).evaluate(node => Number(node.style.getPropertyValue('--level')));

async function begin(page) {
  await page.click('#begin');
  await page.waitForSelector('body.playing');
}
const setOut = (page, stage, place) => page.evaluate(([stage, place]) => window.play.setOut(stage, place), [stage, place]);
const travelled = (page, stage) => page.waitForFunction(stage => window.play.stage === stage && window.loveState === 'RunScene', stage);
const files = (site, stage) => site.stages[stage].map(asset);
const stageFiles = names => names.filter(name => /^assets\/(?!ui|fonts|sound|licenses)/.test(name));
/** What some groups of files weigh together, as the page writes it. */
function weight(site, ...groups) {
  const files = site.releases[0].list.filter(file => file.encoding !== 'raw' && file.groups.some(group => groups.includes(group)));
  return `${([...new Map(files.map(({sha256, bytes}) => [sha256, bytes])).values()].reduce((sum, bytes) => sum + bytes) / 1e6).toFixed(1)} MB`;
}

// --- opening ----------------------------------------------------------------------------------------------------

story('one press brings what starts the game, and opens it', async (page, site) => {
  await says(page, '#begin', '入画', '首次下载');
  assert.ok(!site.take().some(name => name.startsWith('pkg/')), 'nothing heavy comes before the press');
  await begin(page);
  await page.waitForSelector('#cover', {state: 'detached'});
  assert.equal(await page.evaluate(() => document.activeElement.id), 'bevy-canvas');
});

for (const line of [undefined, {saveData: true}]) {
  story(`the button names all that the first step needs, and it comes while the title stands there (${Object.keys(line ?? {none: 0})})`, {phone: true, width: 390, height: 844, line, weights: {engine: 2e6, stage: 1e6, common: 3e6}}, async (page, site) => {
    const amount = weight(site, 'core', 'common', 'stage1.1');
    await says(page, '#begin', '首次下载', amount);
    const gate = site.hold(ENGINE);
    await page.click('#begin');
    await gate.reached;
    await says(page, '#begin', '/ ' + amount);
    gate.open();
    await page.waitForSelector('body.playing');
    await here(page, 'common', 'stage1.1');
    assert.equal(await page.evaluate(() => window.loveState), 'Title');
    await page.waitForTimeout(300);
    assert.deepEqual(site.take().filter(name => files(site, '1.2').includes(name)), [], 'nothing that the button has not named');
    await setOut(page, '1.1');
    await travelled(page, '1.1');
    assert.deepEqual(await page.evaluate(() => window.sheets), []);
  });
}

story('however long the engine takes, the painting stays until the game listens', {standIn: {busy: [900, 900, 900]}}, async page => {
  await page.evaluate(() => new MutationObserver(() => { window.early ??= !window.loveUiReady; }).observe(document.body, {attributes: true, attributeFilter: ['class']}));
  await begin(page);
  assert.equal(await page.evaluate(() => window.early), false);
});

story('nothing is loaded twice on the way into the game', async (page, site) => {
  await page.waitForLoadState('networkidle');
  await begin(page);
  await here(page, 'common', 'stage1.1');
  const names = site.take().filter(name => name !== 'index.html'); // it was opened under another address
  assert.deepEqual(names.filter((name, i) => names.indexOf(name) !== i), []);
});

story('the stroke tells how much has arrived', {weights: {engine: 4e6}}, async (page, site) => {
  const gate = site.hold(ENGINE);
  await page.click('#begin');
  await gate.reached;
  await says(page, '#begin', '研墨', 'MB');
  await page.waitForFunction(() => Number(document.querySelector('#begin').style.getPropertyValue('--level')) > 0.3);
  assert.ok(await level(page, '#begin') < 0.9);
  gate.open();
  await page.waitForSelector('body.playing');
});

story('the second visit needs nothing from the host, and not even a connection', async (page, site, context) => {
  await begin(page);
  await here(page, 'common', 'stage1.1');
  await page.reload();
  site.take();
  await page.waitForSelector('#begin.told');
  assert.doesNotMatch(await read(page, '#begin'), /下载/);
  await begin(page);
  assert.deepEqual(site.take(), []);
  await context.setOffline(true);
  await page.reload();
  await begin(page);
  await setOut(page, '1.1');
  await travelled(page, '1.1');
});

story('a download that breaks off says so, and goes on from there', async (page, site) => {
  const gate = site.hold(ENGINE);
  await page.click('#begin');
  await breakOff(page, site, gate, ENGINE, 'core');
  await says(page, '#notice', '下载中断了');
  await says(page, '#begin', '续笔');
  const before = site.take();
  await begin(page);
  assert.deepEqual(site.take().filter(name => before.includes(name)), [ENGINE], 'only the broken file comes again');
});

story('it also goes on by itself once the connection is back', async (page, site) => {
  site.fault = name => name === ENGINE ? 'cut' : undefined;
  await page.click('#begin');
  await says(page, '#begin', '续笔');
  site.fault = () => undefined;
  await page.evaluate(() => dispatchEvent(new Event('online')));
  await page.waitForSelector('body.playing');
});

story('who comes back to a page of yesterday, whose files are gone, is asked to open it again', async (page, site) => {
  await page.waitForSelector('#begin.told');
  await site.publish('second');
  site.fault = name => name === ENGINE ? 404 : undefined;
  await page.click('#begin');
  await says(page, '#notice', '刚刚更新过');
  site.fault = () => undefined;
  await page.click('#begin');
  await page.waitForFunction(() => document.body.dataset.release === 'second');
  await begin(page);
});

story('a game that does not open says what can be done', {standIn: {breaks: true}}, async page => {
  await page.click('#begin');
  await says(page, '#notice', '画面没能打开');
  await says(page, '#begin', '重新打开');
});

story('a game whose picture the browser has taken away can be opened again', async page => {
  await begin(page);
  await page.evaluate(async () => {
    await new GPUAdapter().requestDevice();
    window.takeThePicture({reason: 'unknown'});
  });
  await page.waitForSelector('#lost[open]');
  assert.match(await page.textContent('#lost-text'), /都存好了/);
  assert.equal(await page.textContent('#lost-again strong'), '重新打开');
  await Promise.all([page.waitForEvent('load'), page.click('#lost-again')]);
  await page.waitForSelector('#begin.told');
});

story('a picture of the title that does not come is told as well', async (page, site, context) => {
  await context.addInitScript(() => Object.defineProperty(navigator, 'serviceWorker', {value: undefined}));
  site.fault = name => name === 'assets/ui/title/tall.webp' ? 503 : undefined; // on a wide window only the game loads it
  await page.reload();
  await page.click('#begin');
  await says(page, '#notice', '没有送到');
  await says(page, '#begin', '重新打开');
});

for (const [who, visit, words] of [
  ['a browser that cannot draw the game', {graphics: false}, 'Chrome'],
  ['a phone whose system is too old', {graphics: false, phone: true, agent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) Safari/604.1'}, 'iOS 26'],
  ['a browser that keeps away from the graphics card', {graphics: 'blocked'}, '图形加速'],
]) story(`${who} gets one sentence that helps, and downloads nothing`, visit, async (page, site) => {
  await says(page, '#notice', words);
  await page.keyboard.press('Enter');
  assert.ok(!site.take().some(name => name.startsWith('pkg/')));
});

story('where the browser keeps nothing, the game is played from the host', async (page, site, context) => {
  await context.addInitScript(() => Object.defineProperty(navigator, 'serviceWorker', {value: undefined}));
  await page.reload();
  await begin(page);
  await setOut(page, '1.1');
  await travelled(page, '1.1');
  assert.deepEqual(await page.evaluate(() => window.sheets), []);
  await page.evaluate(() => window.play.enter('RunScene'));
  await page.click('#open-settings');
  assert.equal(await page.locator('#saved').isVisible(), false);
});

story('a full disk does not keep anybody from playing', async (page, site, context) => {
  await page.waitForSelector('#begin.told');
  const {origin} = new URL(site.url);
  await (await context.newCDPSession(page)).send('Storage.overrideQuotaForOrigin', {origin, quotaSize: 1});
  await begin(page);
  await setOut(page, '1.1');
  await travelled(page, '1.1');
});

// --- a newer release --------------------------------------------------------------------------------------------

/** Plays once and comes back when the next release is out. */
async function comeBack(page, site) {
  await begin(page);
  await here(page, 'common', 'stage1.1');
  await site.publish('second', put => put(asset(site.stages['1.1'][0]), Buffer.alloc(3e5)));
  await page.reload();
  await says(page, '#update', '更新', '0.3 MB');
  assert.equal(await page.evaluate(() => document.body.dataset.release), 'first');
}

story('a newer release is offered, and comes with one press', async (page, site) => {
  await comeBack(page, site);
  site.take();
  await page.click('#update');
  await page.waitForFunction(() => document.body.dataset.release === 'second');
  assert.deepEqual(site.take().sort(), [asset(site.stages['1.1'][0]), 'index.html'].sort(), 'what has not changed does not come again');
  await begin(page);
  assert.equal(await page.locator('#update').isVisible(), false);
});

story('who does not want it plays on with the saved one', async (page, site) => {
  await comeBack(page, site);
  await begin(page);
  assert.equal(await page.locator('#update').isVisible(), false);
  await setOut(page, '1.1');
  await travelled(page, '1.1');
  assert.equal(await page.evaluate(file => fetch(file).then(answer => answer.arrayBuffer()).then(({byteLength}) => byteLength < 1e5), asset(site.stages['1.1'][0])), true);
});

story('an update that breaks off can be tried again, and does not stand in the way', async (page, site) => {
  await comeBack(page, site);
  site.fault = name => name === asset(site.stages['1.1'][0]) ? 'cut' : undefined;
  await page.click('#update');
  await says(page, '#notice', '新版本没能下完');
  assert.ok(await page.locator('#update').isVisible());
  await begin(page);
  assert.equal(await page.evaluate(() => document.body.dataset.release), 'first');
});

// --- stages -----------------------------------------------------------------------------------------------------

story('a stage that is here begins without a word', async page => {
  await begin(page);
  await here(page, 'common', 'stage1.1');
  await setOut(page, '1.1');
  await travelled(page, '1.1');
  assert.deepEqual(await page.evaluate(() => window.sheets), []);
});

story('a missing stage comes at once, and a sheet shows how far it is', async (page, site) => {
  await begin(page);
  const gate = site.hold(files(site, '3.1')[1]);
  await setOut(page, '3.1');
  await says(page, '#chapter', '第三卷', '苏州江灯', '取画', 'MB');
  assert.equal(await page.evaluate(() => window.play.paused), true, 'the game waits');
  gate.open();
  await travelled(page, '3.1');
  assert.equal(await page.locator('#chapter').isVisible(), false);
  await page.waitForFunction(() => !window.play.paused);
});

for (const [way, close] of [['its seal', page => page.click('#chapter button.close')], ['Escape', page => page.keyboard.press('Escape')]]) {
  story(`closing the sheet with ${way} calls the stage off, and the title listens again`, async (page, site) => {
    await begin(page);
    const gate = site.hold(files(site, '3.1')[1]);
    await setOut(page, '3.1');
    await says(page, '#chapter', '苏州江灯');
    await close(page);
    await page.waitForFunction(() => window.loveStageDownload.status === 'cancelled' && !window.play.paused);
    assert.equal(await page.evaluate(() => window.loveState), 'Title');
    gate.open();
    await setOut(page, '3.1');
    await travelled(page, '3.1');
  });
}

story('a stage that was called off neither begins later nor ends the one that follows', async (page, site) => {
  await begin(page);
  await here(page, 'common', 'stage1.1');
  const late = site.hold(files(site, '3.1')[1]);
  await setOut(page, '3.1');
  await late.reached;
  await page.click('#chapter button.close');
  const next = site.hold(files(site, '5.1')[1]);
  await setOut(page, '5.1');
  await next.reached;
  late.open();
  await says(page, '#chapter', '京华镜影');
  assert.deepEqual(await page.evaluate(() => [window.loveState, window.loveStageDownload]), ['Title', {stage: '5.1', status: 'downloading'}]);
  next.open();
  await travelled(page, '5.1');
});

story('between two stages one can pause and go on, but not turn back', async (page, site) => {
  await begin(page);
  await setOut(page, '1.1');
  await travelled(page, '1.1');
  const gate = site.hold(files(site, '5.1')[1]);
  await page.evaluate(() => window.play.goOn('5.1'));
  await says(page, '#chapter', '京华镜影', '歇一歇');
  assert.equal(await page.locator('#chapter button.close').isVisible(), false);
  for (let i = 0; i < 3; i++) await page.keyboard.press('Escape');
  await says(page, '#chapter', '先停一停', '接着取');
  assert.equal(await page.evaluate(() => window.play.paused), true);
  gate.open();
  await page.click('#chapter-stroke');
  await travelled(page, '5.1');
});

story('a stage that breaks off keeps what has arrived', async (page, site) => {
  await begin(page);
  await here(page, 'common', 'stage1.1');
  const [damaged] = files(site, '3.1'), gate = site.hold(damaged);
  site.take();
  await setOut(page, '3.1');
  await breakOff(page, site, gate, damaged, 'common', 'stage3.1');
  await says(page, '#chapter', '网络断了', '接着取');
  const before = site.take();
  await page.click('#chapter-stroke');
  await travelled(page, '3.1');
  assert.deepEqual(stageFiles(site.take()).filter(name => before.includes(name)), [damaged]);
});

for (const line of [{saveData: true}, {type: 'cellular'}]) {
  story(`on a line that costs money (${Object.keys(line)}) a chapter asks first, once, and nothing else comes unasked`, {line, weights: {stage: 4e5, common: 3e6}}, async (page, site) => {
    await begin(page);
    await setOut(page, '1.1');
    await travelled(page, '1.1');
    await page.waitForTimeout(500);
    assert.deepEqual(stageFiles(site.take()).filter(name => !files(site, '1.1').includes(name) && !name.includes('/for_all_')), []);
    await page.evaluate(() => window.play.goOn('1.2'));
    await says(page, '#chapter', '流量', '1.6 MB', '展卷');
    assert.deepEqual(stageFiles(site.take()), []);
    await page.click('#chapter-stroke');
    await travelled(page, '1.2');
    await here(page, 'chapter1');
    await page.waitForTimeout(500);
    const others = [2, 3, 4, 5, 6, 7].flatMap(chapter => files(site, `${chapter}.1`).slice(0, 2));
    assert.deepEqual(site.take().filter(name => others.includes(name)), []);
    await page.evaluate(() => { window.sheets = []; window.play.goOn('1.3'); });
    await travelled(page, '1.3');
    assert.deepEqual(await page.evaluate(() => window.sheets), []);
    await page.evaluate(() => window.play.goOn('2.1'));
    await says(page, '#chapter', '水月洞天', '流量', '2.0 MB');
  });
}

story('what comes without being asked for steps aside at any moment', async page => {
  await begin(page);
  await here(page, 'common', 'stage1.1');
  const groups = await page.evaluate(async () => {
    const {fetchQuietly, stopQuietly, look} = await import('./store.js');
    void fetchQuietly(['stage5.1']);
    await new Promise(done => setTimeout(done)); // the worker is still counting what is missing
    await stopQuietly();
    return (await look([])).groups;
  });
  assert.equal(groups.find(({id}) => id === 'stage5.1').ready, false);
});

story('while a stage is played, the next ones come in their order without a word', async (page, site) => {
  await begin(page);
  await here(page, 'common', 'stage1.1');
  await page.waitForTimeout(300);
  assert.deepEqual(site.take().filter(name => files(site, '1.2').includes(name)), [], 'before a journey only its beginning');
  await setOut(page, '1.1');
  await travelled(page, '1.1');
  await here(page, 'stage2.2');
  const asked = site.take(), came = ['1.2', '1.3', '1.4', '1.5', '2.1', '2.2'].map(stage => asked.indexOf(files(site, stage)[0]));
  assert.deepEqual(came, came.toSorted((a, b) => a - b));
  assert.ok(came[0] >= 0);
  await page.evaluate(() => { window.sheets = []; window.play.goOn('1.2'); });
  await travelled(page, '1.2');
  assert.deepEqual(await page.evaluate(() => window.sheets), []);
  await here(page, 'stage2.3');
});

story('whoever comes back is told where the journey goes on, and what is missing there comes with the game', {weights: {stage: 9e5}}, async page => {
  await begin(page);
  await setOut(page, '3.4', '江心伏潮');
  await travelled(page, '3.4');
  await page.reload();
  await says(page, '#begin.told', '继续', '江心伏潮');
  assert.doesNotMatch(await read(page, '#begin'), /下载|MB/);
  await page.evaluate(() => import('./store.js').then(({free}) => free()));
  await page.reload();
  await says(page, '#begin.told', '继续', '江心伏潮', '还要下载', 'MB');
  await page.click('#language');
  await says(page, '#begin', 'Continue', 'Lanterns of Suzhou', 'to download');
  await begin(page);
  await here(page, 'common', 'stage3.4');
});

story('what the player asks for does not wait for what comes unasked', async (page, site) => {
  const gate = site.hold(files(site, '1.1')[0]);
  await begin(page);
  await gate.reached;
  await setOut(page, '3.1');
  await travelled(page, '3.1');
});

// --- settings ---------------------------------------------------------------------------------------------------

story('the settings list every chapter, and save them all for a journey without a connection', async (page, site, context) => {
  await begin(page);
  await page.click('#open-settings');
  await page.waitForSelector('#saved-list li:nth-child(9)');
  const list = await read(page, '#saved-list');
  for (const name of ['余杭夜雨', '水月洞天', '苏州江灯', '白河疫雨', '京华镜影', '南疆雷誓', '心渊照影', '人物风景', '音乐声响']) assert.match(list, new RegExp(name));
  await page.click('#save-all');
  await says(page, '#saved-text', '都存好了');
  assert.equal(await page.locator('#save-all').isVisible(), false);
  await context.setOffline(true);
  await page.reload();
  await begin(page);
  await setOut(page, '6.1');
  await travelled(page, '6.1');
});

story('saving them all can be stopped, and goes on later', async (page, site) => {
  await begin(page);
  await here(page, 'common', 'stage1.1');
  const gate = site.hold(files(site, '4.1')[0]);
  await page.click('#open-settings');
  await page.click('#save-all');
  await gate.reached;
  await says(page, '#save-all', '停下', 'MB');
  await page.click('#save-all');
  await says(page, '#save-all', '全部存下');
  gate.open();
  await page.click('#save-all');
  await says(page, '#saved-text', '都存好了');
});

story('a stage that is wanted now comes before all that is being saved, which goes on afterwards', {weights: {stage: 9e5}}, async (page, site) => {
  await begin(page);
  await here(page, 'common', 'stage1.1');
  site.speed = 5e5; // all of it takes half a minute, and one stage a second or two
  await page.click('#open-settings');
  await page.click('#save-all');
  await says(page, '#save-all', '停下');
  await page.keyboard.press('Escape');
  await setOut(page, '7.1');
  await travelled(page, '7.1');
  assert.equal(await page.evaluate(async () => (await (await import('./store.js')).look(['all'])).ready), false);
  site.speed = Infinity;
  await here(page, 'all');
});

story('making room leaves what is being played', async page => {
  await begin(page);
  await setOut(page, '1.1');
  await travelled(page, '1.1');
  await here(page, 'stage2.1');
  await page.click('#open-settings');
  await page.click('#free');
  await savedAs(page, ({ready}) => !ready, ['stage2.1']);
  await here(page, 'common', 'chapter1');
});

story('the volumes in the settings are those of the player, and stay for the next visit', async page => {
  const music = page.getByRole('slider', {name: '音乐'}), muted = page.getByRole('checkbox', {name: '静音'});
  await page.click('#open-settings');
  await music.press('Home');
  await page.getByText('静音').click();
  assert.deepEqual(await page.evaluate(() => JSON.parse(localStorage.getItem('love-rpg-sound'))), {master: 80, music: 0, effects: 80, muted: true});
  await page.reload();
  await page.click('#open-settings');
  assert.deepEqual([await music.inputValue(), await muted.isChecked()], ['0', true]);
});

story('the game rests while the settings are open, and has the keyboard again afterwards', async page => {
  await begin(page);
  await page.keyboard.press('Tab');
  assert.equal(await page.evaluate(() => document.activeElement.id), 'open-settings');
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => window.play.paused);
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !window.play.paused);
  assert.equal(await page.evaluate(() => document.activeElement.id), 'bevy-canvas');
});

for (const [width, height, phone] of [[844, 390, true], [390, 844, true], [568, 320, true], [1280, 720]]) {
  story(`the settings are put away with their cross however far they are scrolled, and with a press beside them (${width} x ${height})`, {width, height, phone, language: 'en'}, async page => {
    const sheet = page.locator('#settings'), cross = page.locator('#settings > .close'), at = () => cross.boundingBox();
    await page.click('#open-settings');
    await page.waitForSelector('#saved-list li:nth-child(9)');
    const before = await at();
    await page.evaluate(() => document.querySelector('#settings .page').scrollTo(0, 9999));
    assert.deepEqual(await at(), before);
    await cross.click();
    await sheet.waitFor({state: 'hidden'});
    await page.click('#open-settings');
    const {x, y, width: wide, height: high} = await sheet.boundingBox(), music = await page.getByRole('slider', {name: 'Music'}).boundingBox();
    await page.mouse.move(music.x + music.width / 2, music.y + music.height / 2);
    await page.mouse.down();
    await page.mouse.move(2, y + high / 2, {steps: 4});
    await page.mouse.up();
    await page.mouse.click(x + wide / 2, y + 4);
    assert.equal(await sheet.isVisible(), true);
    await page.mouse.click(2, y + high / 2);
    await sheet.waitFor({state: 'hidden'});
  });
}

story('a key of the game leads from the settings button back into the game, and does there what it says', async page => {
  await begin(page);
  await page.evaluate(() => {
    window.pressed = [];
    document.querySelector('#bevy-canvas').addEventListener('keydown', event => window.pressed.push(event.key));
  });
  await page.keyboard.press('Tab');
  assert.equal(await page.evaluate(() => document.activeElement.id), 'open-settings');
  await page.keyboard.press('ArrowRight');
  assert.deepEqual(await page.evaluate(() => [document.activeElement.id, window.pressed]), ['bevy-canvas', ['ArrowRight']]);
});

story('the writing is as fast as the player wants it, and stays so for the next visit', async page => {
  const pace = page.getByRole('slider', {name: '出字'});
  assert.equal(await page.evaluate(() => window.loveWritingPace), 1);
  await page.click('#open-settings');
  assert.equal(await read(page, '#sample'), '按住空格、鼠标或屏幕，对白一路翻到下一个选择。');
  await pace.press('Home');
  assert.equal(await page.evaluate(() => window.loveWritingPace), 0.3);
  await page.waitForFunction(() => document.querySelector('#sample i').textContent === '');
  await page.reload();
  assert.equal(await page.evaluate(() => window.loveWritingPace), 0.3);
});

story('the settings lead back to the title, and say what becomes of the journey', async page => {
  await page.click('#open-settings');
  await page.waitForSelector('#go-home', {state: 'hidden'});
  await page.keyboard.press('Escape');
  await begin(page);
  await setOut(page, '1.1');
  await travelled(page, '1.1');
  await page.click('#open-settings');
  await says(page, '#go-home', '存好了');
  await page.keyboard.press('Escape');
  await page.evaluate(() => window.play.enter('Battle'));
  await has(page, 'loveState', 'Battle');
  await page.click('#open-settings');
  await says(page, '#go-home', '重新打');
  await page.click('#go-home');
  await has(page, 'loveState', 'Title');
  await page.waitForSelector('#settings', {state: 'hidden'});
  assert.equal(await page.evaluate(() => document.activeElement.id), 'bevy-canvas');
});

story('the settings button keeps out of the way of what is read', async page => {
  await begin(page);
  await setOut(page, '1.1');
  await travelled(page, '1.1');
  await page.waitForSelector('#open-settings');
  await page.evaluate(() => window.play.talk(true));
  await page.waitForSelector('#open-settings', {state: 'hidden'});
  await page.evaluate(() => { window.play.talk(false); window.play.enter('Battle'); });
  await page.waitForSelector('#open-settings');
});

story('the page speaks the language of the browser until another one is chosen, and remembers it', {language: 'en-GB'}, async (page, site) => {
  await says(page, '#begin', 'Begin', 'Told in Chinese');
  await page.click('#language');
  await says(page, '#begin', '入画');
  await page.reload();
  await says(page, '#begin', '入画');
  await page.goto(site.url + '?lang=en');
  await says(page, '#begin', 'Begin');
});

story('no word is left in the other language', {language: 'en'}, async (page, site) => {
  await begin(page);
  await page.click('#open-settings');
  await page.waitForSelector('#saved-list li');
  const words = await page.evaluate(() => [
    document.title, document.body.innerText, ...[...document.querySelectorAll('[title], [aria-label]')].flatMap(node => [node.title, node.ariaLabel]),
  ].join('\n'));
  // The switch, and what is written on the painting.
  assert.deepEqual(words.match(/[一-鿿]+/g).filter(word => !['中', '中文', '御剑行', '逍遥'].includes(word)), []);
});

story('the game can be put on the home screen in one press where the browser allows it', async page => {
  assert.equal(await page.locator('#install').isVisible(), false);
  await page.evaluate(() => dispatchEvent(Object.assign(new Event('beforeinstallprompt', {cancelable: true}), {prompt: async () => { window.asked = true; }})));
  await page.click('#install');
  await has(page, 'asked', true);
  assert.equal(await page.locator('#install').isVisible(), false);
});

// --- how it looks -----------------------------------------------------------------------------------------------

story('nothing jumps while the page opens', async (page, site, context) => {
  await context.addInitScript(() => {
    window.jumps = [];
    new PerformanceObserver(list => window.jumps.push(...list.getEntries().map(({value}) => value))).observe({type: 'layout-shift', buffered: true});
  });
  site.latency = 100;
  await page.reload();
  await page.waitForFunction(() => !/writ/.test(document.documentElement.className));
  assert.ok(await page.evaluate(() => window.jumps.reduce((sum, jump) => sum + jump, 0)) < 0.001);
});

test('no picture of the page is loaded again and again', async () => {
  const styles = await fs.readFile(path.join(ROOT, 'web/styles.css'), 'utf8');
  const variable = [...styles.matchAll(/[\w-]+:(?:url\([^)]*\)|[^;{}])*/g)].map(([declaration]) => declaration).filter(line => /url\((?!#)/.test(line) && /^--|var\(/.test(line));
  assert.deepEqual(variable, [], 'Safari does that with a picture beside a var()');
});

story('nothing moves for those who cannot bear it', {reducedMotion: 'reduce'}, async page => {
  await page.waitForFunction(() => document.documentElement.className === '');
  assert.deepEqual(await page.evaluate(() => document.getAnimations().flatMap(({animationName}) => animationName ?? [])), []); // pictures may still fade in
  await begin(page);
  await page.waitForSelector('#cover', {state: 'detached'});
});

/** What can be pressed or read has to be inside of the window, large enough, and not on or under something else. */
const misplaced = page => page.evaluate(() => {
  // Focus, screen readers and searching scroll even what cannot be scrolled by hand.
  const cover = document.querySelector('#cover');
  cover?.scrollTo(99, 99);
  if (cover?.scrollTop || cover?.scrollLeft) return ['the title can be scrolled out of its place'];
  const sheet = document.querySelector('dialog[open]'), seen = [...(sheet ?? document).querySelectorAll('button, input, .notice')].filter(node => node.checkVisibility({visibilityProperty: true}));
  const unit = parseFloat(getComputedStyle(document.body).fontSize) / 19, small = Math.min(innerWidth, innerHeight) <= 500 || innerWidth <= 700;
  return [...(sheet ? [sheet] : []), ...seen].flatMap((node, i, all) => {
    const {left, top, right, bottom, width, height} = node.getBoundingClientRect(), name = node.id || node.className || node.textContent, faults = [];
    for (const other of all.slice(i + 1)) {
      const box = other.getBoundingClientRect();
      if (node !== sheet && left < box.right && box.left < right && top < box.bottom && box.top < bottom) faults.push(`${name} and ${other.id || other.className} lie on each other`);
    }
    if (left < 0 || right > innerWidth + 0.5) faults.push(`${name} leaves the window`);
    // What is on a sheet can be scrolled to.
    if ((node === sheet || !sheet) && (top < 0 || bottom > innerHeight + 0.5)) faults.push(`${name} leaves the window above or below`);
    if (node.matches('button') && height < (small ? 60 : 44) * unit - 0.5) faults.push(`${name} is only ${height / unit} high`);
    const written = node === sheet && sheet.querySelector('.page');
    if (written && written.scrollWidth > written.clientWidth + 1) faults.push(`${name} has to be scrolled sideways`);
    for (const words of node.querySelectorAll('.stroke > :is(strong, .lines)')) if (words.getBoundingClientRect().right > words.parentElement.getBoundingClientRect().right) faults.push(`${name} is too narrow for its words`);
    const [x, y] = [left + width / 2, top + height / 2], above = document.elementFromPoint(x, y);
    if (node !== sheet && above && above !== node && !node.contains(above) && !above.contains(node)) faults.push(`${name} is under ${above.id || above.className}`);
    return faults;
  });
});

for (const language of ['zh-CN', 'en']) for (const [width, height, phone] of [[1280, 720], [2560, 1080], [1024, 768], [390, 844, true], [844, 390, true], [320, 568, true], [568, 320, true]]) {
  story(`everything has its place on ${width} x ${height} (${language})`, {width, height, phone, language, line: {saveData: true}}, async (page, site) => {
    await page.waitForSelector('#begin.told');
    assert.deepEqual(await misplaced(page), [], 'first visit');
    site.fault = name => name === ENGINE ? 'cut' : undefined;
    await page.click('#begin');
    await page.waitForSelector('#notice:not([hidden])');
    await page.evaluate(() => { document.querySelector('#update').hidden = document.querySelector('#install').hidden = false; });
    assert.deepEqual(await misplaced(page), [], 'broken off');
    await page.evaluate(() => { document.querySelector('#update').hidden = document.querySelector('#install').hidden = true; });
    await page.click('#open-settings');
    await page.waitForSelector('#saved-list li');
    assert.deepEqual(await misplaced(page), [], 'settings');
    await page.click('#settings button.close');
    site.fault = () => undefined;
    await begin(page);
    await setOut(page, '5.1');
    await page.waitForSelector('#chapter[open]');
    assert.deepEqual(await misplaced(page), [], 'chapter');
  });
}

// --- words ------------------------------------------------------------------------------------------------------

const titles = async () => [...(await fs.readFile(path.join(ROOT, 'src/game/roguelike/mod.rs'), 'utf8')).matchAll(/title: "(.+)"/g)].map(([, name]) => name);

test('the chapters have the names that the game gives them', async () => {
  const {NAMES} = await import(path.join(ROOT, 'web/names.js'));
  assert.deepEqual(NAMES['zh-CN'].chapters, (await titles()).flatMap(title => title.match(/^(?:第.卷|终卷) · (.+)/)?.[1] ?? []));
});

story('every letter of the page is in its own two fonts', async page => {
  const read = async names => (await Promise.all(names.map(name => fs.readFile(path.join(ROOT, 'web', name), 'utf8')))).join('');
  const modules = (await fs.readdir(path.join(ROOT, 'web'))).filter(name => name.endsWith('.js') && name !== 'sw.js');
  const letters = text => [...new Set(text)].filter(letter => letter > '~' || /[!-~]/.test(letter)).join('');
  // The button names the place on which the journey goes on.
  const texts = {'Page Words': letters(await read([...modules, 'index.html']) + (await titles()).join('')), 'Page Brush': letters((await read(['names.js'])).replace(/[^\p{L}\p{N}’]/gu, ''))};
  const missing = await page.evaluate(async texts => {
    const pen = new OffscreenCanvas(60, 60).getContext('2d', {willReadFrequently: true}), missing = [];
    pen.textBaseline = 'middle';
    const draw = (letter, fonts) => {
      pen.clearRect(0, 0, 60, 60);
      pen.font = `40px ${fonts}`;
      pen.fillText(letter, 8, 30);
      return pen.getImageData(0, 0, 60, 60).data.join();
    };
    for (const [font, letters] of Object.entries(texts)) {
      await document.fonts.load(`40px "${font}"`, letters);
      // Where the font has no such letter, the same comes out as without it.
      for (const letter of letters) if (draw(letter, `"${font}", monospace`) === draw(letter, 'monospace')) missing.push(letter);
    }
    return missing;
  }, texts);
  assert.deepEqual(missing, []);
});
