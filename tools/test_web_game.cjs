#!/usr/bin/env node
// Plays the real, compiled game on the real page, with what a player has: a pointer, keys and a finger.
//   bash scripts/build_web.sh && node tools/test_web_game.cjs     what has just been built into web/
//   GAME_URL=https://... EXPECT_REVISION=... node tools/test_web_game.cjs     what is published
// Pictures, a film of the phone and result.json go to $OUTPUT; HEADED=1 shows the window. It needs a graphics card,
// because where the processor draws, Chrome shows nothing of WebGPU. The waits are long and a press lasts a while,
// for a machine that has other work too.
const assert = require('node:assert/strict'), fs = require('node:fs/promises'), http = require('node:http'), os = require('node:os'), path = require('node:path');
const {chromium} = require('playwright-core');

const ROOT = path.resolve(__dirname, '..'), OUT = path.resolve(process.env.OUTPUT || 'target/web-game-proof');
const PATIENCE = {timeout: 180_000}, HOLD_MS = 300;
const DESK = {width: 1280, height: 720}, LYING = {width: 844, height: 390}, UPRIGHT = {width: 390, height: 844};
const TYPES = {html: 'text/html', js: 'text/javascript', css: 'text/css', wasm: 'application/wasm', webmanifest: 'application/manifest+json'};
// All that Chrome is started with: with Playwright's own flags it finds no graphics card.
const DRAWS = [
  '--remote-debugging-pipe', '--no-first-run', '--no-sandbox', '--enable-unsafe-webgpu', '--ignore-gpu-blocklist', '--enable-gpu',
  '--enable-features=Vulkan,UseSkiaRenderer,WebGPU', '--use-angle=vulkan', '--disable-gpu-watchdog', '--mute-audio', '--hide-scrollbars',
  '--disable-backgrounding-occluded-windows', '--disable-renderer-backgrounding', '--disable-background-timer-throttling',
];

const asked = []; // {name, status} of everything that has come from the host
const faults = [];

/** Serves web/ as it was built. */
async function serve() {
  const server = http.createServer(async (request, response) => {
    const name = decodeURIComponent(new URL(request.url, 'http://host').pathname.slice(1)) || 'index.html';
    const content = await fs.readFile(path.join(ROOT, 'web', name)).catch(() => null);
    asked.push({name, status: content ? 200 : 404});
    response.writeHead(content ? 200 : 404, {'Content-Type': TYPES[name.split('.').pop()] ?? 'application/octet-stream'}).end(content);
  });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  return {url: `http://127.0.0.1:${server.address().port}/`, close: () => server.close()};
}

const is = (page, name, value) => page.waitForFunction(([name, value]) => Boolean(window[name]) === value, [name, value], PATIENCE);
const press = (page, key, ms = HOLD_MS) => page.keyboard.press(key, {delay: ms});
/** Whether there is anything to see: a browser that cannot show what the game draws leaves the window black. */
const visible = (page, png) => page.evaluate(async data => {
  const image = await createImageBitmap(new Blob([Uint8Array.from(atob(data), c => c.charCodeAt(0))])), side = 64;
  const paper = new OffscreenCanvas(side, side).getContext('2d');
  paper.drawImage(image, 0, 0, side, side);
  const {data: pixels} = paper.getImageData(0, 0, side, side), shades = new Set();
  for (let i = 0; i < pixels.length; i += 4) shades.add([pixels[i], pixels[i + 1], pixels[i + 2]].map(c => c >> 4).join());
  return shades.size > 12;
}, png.toString('base64'));
const picture = async (page, name) => {
  for (let i = 0; i < 40; i++) {
    await page.waitForTimeout(1500); // what has just opened is still fading in
    const png = await page.screenshot({path: path.join(OUT, name + '.png'), scale: 'css', timeout: 90_000});
    if (await visible(page, png)) return;
  }
  throw Error(`nothing to see in ${name}.png`);
};
const passed = what => console.log('PASS', what);

/** One finger on the glass; `to` is where it has gone when it leaves. */
async function touch(page, from, to = from, ms = HOLD_MS) {
  const session = await page.context().newCDPSession(page), send = (type, ...touchPoints) => session.send('Input.dispatchTouchEvent', {type, touchPoints});
  await send('touchStart', {...from, id: 1});
  await page.waitForTimeout(ms / 2);
  await send('touchMove', {...to, id: 1});
  await page.waitForTimeout(ms / 2);
  await send('touchEnd');
  await session.detach();
}

/** The game measures its interface in units that never get too small on a phone (src/game/ui/mod.rs, `Canvas::fit`). */
const unit = ({width, height}) => Math.max(Math.min(width / DESK.width, height / DESK.height), Math.min(width, height, 480) / 480);
/** Where the bag hangs, in the lower right corner (src/game/roguelike/hud.rs, `stand`). */
const bag = size => ({x: size.width - 50 * unit(size), y: size.height - 48 * unit(size)});

/** From the page to the title of the game. */
async function enter(page, pressBegin) {
  await page.waitForSelector('#begin.told');
  await pressBegin();
  await page.waitForSelector('body.playing', PATIENCE);
  await page.waitForSelector('#cover', {state: 'detached'});
}

/** Reads or taps on until nobody speaks any more. */
async function hear(page, goOn) {
  for (let i = 0; i < 40; i++) {
    if (!await page.evaluate(() => window.loveDialogue)) {
      await page.waitForTimeout(3000); // the next one may be about to speak
      if (!await page.evaluate(() => window.loveDialogue)) return;
    }
    await goOn(i);
    await page.waitForTimeout(1000);
  }
  throw Error('the conversation does not end');
}

const journeyBegins = page => page.waitForFunction(() => window.loveState === 'RunScene' && window.loveStageDownload?.status === 'ready', null, PATIENCE);

/** The first visit, on a desk. */
async function firstVisit(page, site) {
  await page.goto(site.url);
  await page.waitForSelector('#begin.told');
  assert.equal(asked.some(({name}) => /\.wasm/.test(name)), false, 'the game is not loaded before anybody wants it');
  await picture(page, 'desk-first');
  await page.click('#language');
  assert.match(await page.locator('#begin').innerText(), /Begin/);
  await page.click('#language');
  assert.match(await page.locator('#begin').innerText(), /入画/);
  await enter(page, () => page.click('#begin'));
  await picture(page, 'desk-title');
  passed('one press leads to the title of the game');

  await press(page, 'Enter');
  await page.waitForTimeout(1000);
  if (await page.locator('#chapter').isVisible()) await picture(page, 'desk-chapter-comes');
  await journeyBegins(page);
  await picture(page, 'desk-arrival');
  assert.equal(await page.evaluate(() => window.loveUiError), undefined);
  passed('the next one leads into the first chapter');

  await hear(page, () => press(page, 'Space'));
  await picture(page, 'desk-place');
  for (const key of ['ArrowRight', 'ArrowDown', 'ArrowLeft', 'ArrowUp']) await press(page, key, 2000);
  await hear(page, () => press(page, 'Space'));
  await picture(page, 'desk-walked');
  passed('keys lead through a conversation and through the place');

  await press(page, 'Escape');
  await is(page, 'loveReading', true);
  await picture(page, 'desk-bag');
  assert.equal(await page.locator('#open-settings').isVisible(), false);
  await press(page, 'Escape');
  await is(page, 'loveReading', false);
  await page.click('#open-settings');
  await is(page, 'loveMenuOpen', true);
  await picture(page, 'desk-settings');
  // The next visit is without a connection, and this page has fetched the first stage already.
  const saved = () => page.evaluate(async () => (await (await import('./store.js')).look(['common', 'stage1.1'])).ready);
  for (const end = Date.now() + PATIENCE.timeout; !await saved(); await page.waitForTimeout(200)) assert.ok(Date.now() < end, 'the first stage has not been saved');
  await page.keyboard.press('Escape');
  await is(page, 'loveMenuOpen', false);
  passed('the bag and the settings open and close');

  for (const [name, size] of [['lying', LYING], ['upright', UPRIGHT]]) {
    await page.setViewportSize(size);
    await picture(page, 'desk-window-' + name);
  }
}

/** The next one, on a phone without a connection. The browser has been closed in between. */
async function nextVisit(page, site) {
  await page.goto(site.url);
  await page.waitForSelector('#begin.told');
  const {x, y, width, height} = await page.locator('#begin').boundingBox();
  await enter(page, () => page.tap('#begin'));
  await picture(page, 'phone-title');
  // The stroke that goes on with the saved journey stands above the one that begins anew, which is where the page had its own.
  await touch(page, {x: x + width / 3, y: y + height / 2 - 86 * unit(LYING)});
  await journeyBegins(page);
  await picture(page, 'phone-arrival');
  passed('a saved journey goes on without a connection');

  const middle = {x: LYING.width / 2, y: LYING.height / 2};
  await hear(page, i => touch(page, i % 3 ? middle : {x: LYING.width * 0.7, y: LYING.height * 0.3})); // the second is an answer, where there is a choice
  await touch(page, {x: middle.x + 160, y: middle.y + 40});
  await page.waitForTimeout(2500);
  await touch(page, middle, {x: middle.x - 200, y: middle.y}, 3000);
  await hear(page, () => touch(page, middle));
  await picture(page, 'phone-walked');
  passed('a finger leads through the place');

  for (const [name, size] of [['lying', LYING], ['upright', UPRIGHT]]) {
    await page.setViewportSize(size);
    await page.waitForTimeout(1500);
    await touch(page, bag(size));
    await is(page, 'loveReading', true);
    await picture(page, 'phone-bag-' + name);
    await touch(page, {x: 3, y: 3}); // beside the book
    await is(page, 'loveReading', false);
  }
  passed('a finger opens the bag and puts it away');
}

async function main() {
  await fs.mkdir(OUT, {recursive: true});
  const site = process.env.GAME_URL ? {url: process.env.GAME_URL, close() {}} : await serve();
  const read = async name => (await fetch(new URL(name, site.url))).json();
  const manifest = await read('asset-manifest.json'), build = await read('build.json');
  if (process.env.EXPECT_REVISION) assert(manifest.revision.startsWith(process.env.EXPECT_REVISION), `the host has ${manifest.revision}`);
  const profile = await fs.mkdtemp(path.join(os.tmpdir(), 'love-game-'));

  async function visit(phone, story) {
    const size = phone ? LYING : DESK;
    const context = await chromium.launchPersistentContext(profile, {
      executablePath: process.env.CHROMIUM_EXECUTABLE_PATH, ignoreDefaultArgs: true, locale: 'zh-CN',
      args: [...DRAWS, ...process.env.HEADED === '1' ? [] : ['--headless=new'], `--user-data-dir=${profile}`, `--window-size=${size.width},${size.height}`, 'about:blank'],
      viewport: size, hasTouch: phone, isMobile: phone, deviceScaleFactor: phone ? 2 : 1, recordVideo: phone ? {dir: path.join(OUT, 'film'), size} : undefined,
    });
    try {
      await context.setOffline(phone);
      const page = await context.newPage();
      page.on('pageerror', error => { if (!/Using exceptions for control flow/.test(error.message)) faults.push(error.message); });
      page.on('console', message => console.log('BROWSER', message.text().slice(0, 600)));
      if (process.env.GAME_URL) page.on('response', response => asked.push({name: response.url(), status: response.status()}));
      await story(page, site);
    } finally { await context.close(); }
  }
  try {
    await visit(false, firstVisit);
    await visit(true, nextVisit);
  } finally { site.close(); }

  const names = new Map(manifest.files.map(({url, path: name}) => [url, name]));
  await fs.writeFile(path.join(OUT, 'requests.json'), JSON.stringify(asked.map(({name, status}) => `${status} ${names.get(name) ?? name}`), null, 2));
  assert.deepEqual(faults, []);
  assert.deepEqual(asked.filter(({status}) => status >= 400), []);
  await fs.writeFile(path.join(OUT, 'result.json'), JSON.stringify({
    passed: true, revision: manifest.revision, manifestVersion: manifest.version, engineInputsSha256: build.engine_inputs_sha256, errors: faults,
  }, null, 2));
}

main().catch(error => { console.error(error); process.exitCode = 1; });
