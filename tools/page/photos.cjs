// Pictures of the page in every state and on every shape of window, for looking at them; nothing is checked here.
//   node tools/page/photos.cjs <folder for the pictures> <folder like assets/ with the real ones> [what…]
// `first` is a state on three shapes of window, `first@large` on one of them in full size, `opening*tall` a film strip.
// Needs ImageMagick.
const fs = require('node:fs/promises'), os = require('node:os'), path = require('node:path');
const {spawnSync} = require('node:child_process'), {chromium} = require('playwright-core');
const {open, visitor} = require('./site.cjs');

const [out, pictures, ...wanted] = process.argv.slice(2);
const SHAPES = {
  wide: {width: 1280, height: 720}, large: {width: 1920, height: 1080},
  tall: {width: 390, height: 844, phone: true, deviceScaleFactor: 2}, low: {width: 844, height: 390, phone: true, deviceScaleFactor: 2},
  narrow: {width: 320, height: 568, phone: true, deviceScaleFactor: 2}, long: {width: 2560, height: 1080}, tablet: {width: 1024, height: 768},
};
const WEIGHTS = {engine: 6.7e6, stage: 6.5e6, common: 17e6, sound: 12e6};
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Mobile/15E148 Safari/604.1';
const wait = ms => new Promise(done => setTimeout(done, ms));

const begin = page => page.click('#begin');
const opened = async page => { await page.waitForFunction(() => !/writ/.test(document.documentElement.className)); await wait(700); };
const playing = async page => { await begin(page); await page.waitForSelector('.playing', {timeout: 60_000}); await wait(700); };
const saved = (page, ...groups) => page.evaluate(async groups => { await (await import('./store.js')).fetchGroups(groups); }, groups);
const settings = async page => { await page.click('#open-settings'); await wait(700); };
const told = async (page, place) => { await page.waitForSelector(place); await wait(500); };
const never = {arrive() {}, opened: new Promise(() => {})};
const holds = (site, file) => { site.fault = name => name === file ? never : undefined; };
const fails = (site, start, fault) => { site.fault = name => name.startsWith(start) ? fault : undefined; };
/** Somebody has played before, and a newer release is out. */
const newer = async (page, site) => {
  await saved(page, 'chapter1', 'common');
  await site.publish('second', put => put(`assets/${site.stages['1.1'][0]}`, Buffer.alloc(3.4e6)));
};

/**
 * Who comes (`visit`), what happened before (`before`, then the page is opened anew), how the host is then (`arriving`),
 * and what is done (`go`). `publishes` says that the host is of no use for other pictures afterwards.
 */
const STATES = {
  bare: {arriving: site => { site.fault = name => /title\/(wide|tall)|ink\/name/.test(name) ? 503 : undefined; }},
  first: {},
  english: {visit: {language: 'en-GB'}},
  fetching: {go: async (page, site) => { holds(site, 'pkg/love_rpg_bg.wasm.gz'); await begin(page); await wait(900); }},
  fetching_first: {go: async (page, site) => { site.speed = 1.5e6; await begin(page); await wait(700); }},
  starting: {visit: {standIn: {busy: Array(400).fill(10)}}, before: page => saved(page, 'core'), go: async page => { await begin(page); await wait(1500); }},
  interrupted: {go: async (page, site) => { fails(site, 'pkg/love_rpg_bg', 'cut'); await begin(page); await told(page, '#notice'); }},
  broken: {visit: {standIn: {breaks: true}}, go: async page => { await begin(page); await told(page, '#notice'); }},
  outdated: {go: async (page, site) => { fails(site, 'pkg/love_rpg_bg', 404); await begin(page); await told(page, '#notice'); }},
  no_graphics: {visit: {graphics: false}},
  no_graphics_phone: {visit: {graphics: false, agent: IPHONE, language: 'en'}},
  again: {before: page => saved(page, 'core')},
  journey: {before: async page => { await playing(page); await page.evaluate(() => window.play.setOut('2.3', '黑水残镇')); await told(page, '.playing[data-scene=RunScene]'); }},
  journey_english: {visit: {language: 'en'}, before: async page => { await playing(page); await page.evaluate(() => window.play.setOut('5.4', '梦里客栈')); await told(page, '.playing[data-scene=RunScene]'); }},
  journey_freed: {before: async page => {
    await playing(page);
    await page.evaluate(() => window.play.setOut('2.3', '黑水残镇'));
    await told(page, '.playing[data-scene=RunScene]');
    await page.reload();
    await page.evaluate(() => import('./store.js').then(({free}) => free()));
  }},
  offline: {before: page => saved(page, 'core'), arriving: (site, page) => page.context().setOffline(true)},
  update: {publishes: true, before: newer, go: () => wait(1200)},
  updating: {publishes: true, before: newer, go: async (page, site) => {
    holds(site, 'assets/' + site.stages['1.1'][0]);
    await page.click('#update');
    await wait(900);
  }},
  not_updated: {publishes: true, before: newer, go: async (page, site) => {
    fails(site, 'assets/' + site.stages['1.1'][0], 'cut');
    await page.click('#update');
    await told(page, '#notice');
  }},
  settings: {before: page => saved(page, 'chapter1', 'common'), go: settings},
  settings_empty: {visit: {language: 'en'}, go: settings},
  settings_saving: {before: page => saved(page, 'chapter1', 'common'), go: async (page, site) => {
    holds(site, 'assets/' + site.stages['4.1'][1]);
    await settings(page);
    await page.click('#save-all');
    await wait(3000);
  }},
  chapter: {go: async (page, site) => {
    await playing(page);
    await saved(page, 'common');
    holds(site, 'assets/' + site.stages['2.1'][1]);
    await page.evaluate(() => window.play.setOut('2.1'));
    await wait(1200);
  }},
  metered: {visit: {line: {saveData: true}}, go: async page => { await playing(page); await page.evaluate(() => window.play.setOut('2.1')); await wait(900); }},
  chapter_broken: {go: async (page, site) => {
    await playing(page);
    await saved(page, 'common');
    fails(site, 'assets/' + site.stages['2.1'][1], 'cut');
    await page.evaluate(() => window.play.setOut('2.1'));
    await told(page, '#chapter-stroke:enabled');
  }},
  paused: {visit: {language: 'en'}, go: async (page, site) => {
    await scene(page, site, 'RunScene', 'walk');
    await saved(page, 'common');
    holds(site, 'assets/' + site.stages['2.1'][1]);
    await page.evaluate(() => window.play.goOn('2.1'));
    await wait(1200);
    await page.click('#chapter-stroke');
    await wait(500);
  }},
  install: {visit: {agent: IPHONE}, go: async page => { await page.click('#install'); await wait(600); }},
  walking: {go: (page, site) => scene(page, site, 'RunScene', 'walk')},
  fighting: {go: (page, site) => scene(page, site, 'Battle', 'fight')},
};

/** The game's own screens, from captures of it: `play/walk-wide.jpg` and so on beside the other pictures. */
async function scene(page, site, state, name) {
  await playing(page);
  const {width, height} = page.viewportSize(), shape = height > width ? 'tall' : height < 500 ? 'low' : 'wide';
  const data = await fs.readFile(path.join(pictures, `play/${name}-${shape}.jpg`)).catch(() => fs.readFile(path.join(pictures, `play/walk-${shape}.jpg`)));
  await page.evaluate(async ({data, state}) => {
    window.play.picture = await createImageBitmap(await (await fetch(data)).blob());
    window.play.enter(state);
  }, {data: `data:image/jpeg;base64,${data.toString('base64')}`, state});
  await wait(900);
}

/** What happens in a film, how many pictures of it are shown and how many milliseconds apart. */
const FILMS = {
  opening: {count: 12, every: 150, go: async page => {
    await page.waitForFunction(() => document.documentElement.className === 'writing', null, {polling: 'raf'});
    const written = Date.now();
    await wait(1500);
    return written - 500;
  }},
  into_game: {before: page => saved(page, 'core'), count: 12, every: 150, settled: true, go: page => pressed(page, '#begin', 2500)},
  fetching: {count: 12, every: 500, settled: true, arriving: site => { site.speed = 1.6e6; }, go: page => pressed(page, '#begin', 7000)},
  sheet: {count: 6, every: 60, settled: true, go: page => pressed(page, '#open-settings', 500)},
};
/** Tells the moment of the press, from which a film counts. */
async function pressed(page, button, then) {
  const at = await page.evaluate(button => { document.querySelector(button).click(); return Date.now(); }, button);
  await wait(then);
  return at;
}

let shared; // the host of most visits

async function visit(browser, name, shape, {visit = {}, arriving, before, publishes}, look) {
  const site = publishes ? await open({weights: WEIGHTS, pictures}) : shared ??= await open({weights: WEIGHTS, pictures});
  Object.assign(site, {fault: () => undefined, speed: Infinity});
  const context = await visitor(browser, {...SHAPES[shape], ...visit});
  try {
    const page = await context.newPage();
    page.on('pageerror', error => console.log(name, shape, 'error:', error.message));
    if (before) {
      await page.goto(site.url);
      await before(page, site);
    }
    await arriving?.(site, page);
    await look(page, site);
  } finally {
    await context.close();
    if (site !== shared) await site.close();
  }
}

const photograph = (browser, name, shape, folder) => visit(browser, name, shape, STATES[name], async (page, site) => {
  await page.goto(site.url);
  await opened(page);
  await STATES[name].go?.(page, site);
  await page.screenshot({path: path.join(folder, `${name}-${shape}.png`)});
});

/** A strip of pictures as the browser has drawn them, each with its moment in milliseconds. */
const film = (browser, name, shape, folder) => visit(browser, name, shape, FILMS[name], async (page, site) => {
  const {count, every, settled, go} = FILMS[name], frames = [], session = await page.context().newCDPSession(page);
  if (settled) {
    await page.goto(site.url);
    await opened(page);
  }
  session.on('Page.screencastFrame', ({data, metadata, sessionId}) => {
    frames.push({data, at: metadata.timestamp * 1000});
    void session.send('Page.screencastFrameAck', {sessionId});
  });
  await session.send('Page.startScreencast', {format: 'jpeg', quality: 92, maxWidth: 960, maxHeight: 960});
  let start = Date.now();
  if (!settled) await page.goto(site.url, {waitUntil: 'commit'});
  start = await go(page, site) ?? start;
  await session.send('Page.stopScreencast');
  const parts = [];
  for (let i = 0; i < count; i++) {
    const frame = frames.findLast(({at}) => at <= start + i * every) ?? frames[0], file = path.join(folder, `${name}-${shape}-${i}.jpg`);
    await fs.writeFile(file, Buffer.from(frame.data, 'base64'));
    parts.push('-label', `${i * every} ms`, file);
  }
  console.log(name, shape, frames.length, 'pictures drawn');
  const across = shape === 'tall' ? 6 : 3, made = spawnSync('magick', ['montage', ...parts, '-tile', `${across}x`, '-geometry', shape === 'tall' ? '300x+4+4' : '620x+4+4', '-quality', '86', path.join(out, `${name}-${shape}.jpg`)]);
  if (made.status) throw Error(String(made.stderr));
});

/** One picture of three shapes, each about as large as the others. */
function sheet(name, folder) {
  const one = (shape, size) => ['(', path.join(folder, `${name}-${shape}.png`), '-resize', size, ')'];
  const parts = ['(', ...one('wide', '1280x'), ...one('low', '1280x'), '-append', ')', ...one('tall', 'x1311')];
  const made = spawnSync('magick', [...parts, '-background', '#808080', '+append', '-quality', '86', path.join(out, `${name}.jpg`)]);
  if (made.status) throw Error(String(made.stderr));
}

(async () => {
  await fs.mkdir(out, {recursive: true});
  const folder = await fs.mkdtemp(path.join(os.tmpdir(), 'love-photos-'));
  const browser = await chromium.launch({executablePath: process.env.CHROMIUM_EXECUTABLE_PATH, headless: true});
  try {
    for (const wish of wanted.length ? wanted : Object.keys(STATES)) {
      const [name, shape] = wish.split(/[@*]/);
      if (wish.includes('*')) await film(browser, name, shape, folder);
      else if (shape) {
        await photograph(browser, name, shape, folder);
        spawnSync('magick', [path.join(folder, `${name}-${shape}.png`), '-quality', '90', path.join(out, `${name}-${shape}.jpg`)]);
      } else {
        for (const shape of ['wide', 'tall', 'low']) await photograph(browser, name, shape, folder);
        sheet(name, folder);
      }
    }
  } finally {
    await browser.close();
    await shared?.close();
    await fs.rm(folder, {recursive: true, force: true});
  }
})();
