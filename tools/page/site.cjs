// The page as it is published, with a stand-in for the engine and stages whose weight is chosen by the test.
const fs = require('node:fs/promises'), http = require('node:http'), os = require('node:os'), path = require('node:path');
const {spawnSync} = require('node:child_process'), {gzipSync} = require('node:zlib');

const ROOT = path.resolve(__dirname, '../..'), HOME = '/game/';
const TYPES = {html: 'text/html', js: 'text/javascript', css: 'text/css', webp: 'image/webp', png: 'image/png', woff2: 'font/woff2', webmanifest: 'application/manifest+json'};
const BUILT = /^(pkg|assets|sw\.js|build\.json|asset-manifest\.json|_|\.)/; // what a build leaves in web/

/** What the page and the title show. Tests do not look at pictures, so any small one will do. */
const SHOWN = require('node:fs').readFileSync(path.join(ROOT, 'tools/title_assets.txt'), 'utf8').split('\n').filter(line => line.endsWith('.webp'))
  .concat('ui/title/wide.webp', 'ui/title/tall.webp', 'fonts/brush.ttf');
const DOT = Buffer.from('UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==', 'base64');

/** For every stage two files that only it shows, and one that others show too. */
async function stageFiles() {
  const list = await fs.readFile(path.join(ROOT, 'tools/stage_files.txt'), 'utf8'), files = {};
  for (const line of list.trim().split('\n')) {
    const [stages, file] = line.split(' '), [first, ...others] = stages.split(',');
    const {own, shared} = files[first] ??= {own: [], shared: []};
    (others.length ? shared : own).push(file);
  }
  return Object.fromEntries(Object.entries(files).map(([stage, {own, shared}]) => [stage, [...own.slice(0, 2), ...shared.slice(0, 1)]]));
}

/** An engine without any function, as heavy as wanted. */
function engineOf(bytes) {
  const filling = Buffer.alloc(bytes);
  for (let i = 0, x = 7; i < bytes; i++) filling[i] = x = (x * 73 + 41 + (i >> 8)) & 255;
  const length = bytes + 1, size = [];
  for (let rest = length; ; rest >>>= 7) { size.push(rest > 127 ? (rest & 127) | 128 : rest); if (rest < 128) break; }
  return Buffer.concat([Buffer.from([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 0, ...size, 0]), filling]);
}

/**
 * Serves the page. `weights` are bytes: {engine, stage, common, sound}; `pictures` is a folder like assets/ with real ones;
 * `change` alters the files of every release, `first` is how the first one is made.
 * Under HOME, like the real page, which is not at the root of its host either.
 */
async function open({weights = {}, pictures, change: always = async () => {}, first} = {}) {
  const folder = await fs.mkdtemp(path.join(os.tmpdir(), 'love-page-')), files = new Map(), requests = [];
  const stages = await stageFiles();
  const site = {requests, folder, stages, releases: [], fault: () => undefined, latency: 0, speed: Infinity};

  /**
   * Makes another release. The files of older ones stay, as on the real host. `source` is a folder with web/ and tools/
   * of the version to publish, `worker` alters the source of its service worker.
   */
  site.publish = async (label, change = async () => {}, {source = ROOT, worker = text => text} = {}) => {
    const into = path.join(folder, label), put = async (name, content) => {
      await fs.mkdir(path.dirname(path.join(into, name)), {recursive: true});
      await fs.writeFile(path.join(into, name), content);
    };
    await fs.cp(path.join(source, 'web'), into, {recursive: true, filter: from => !BUILT.test(path.relative(path.join(source, 'web'), from))});
    await put('index.html', (await fs.readFile(path.join(into, 'index.html'), 'utf8')).replace('<body>', `<body data-release="${label}">`));
    await put('pkg/love_rpg.js', await fs.readFile(path.join(__dirname, 'engine.js')));
    const engine = engineOf(weights.engine ?? 2000);
    await put('pkg/love_rpg_bg.wasm', engine);
    await put('pkg/love_rpg_bg.wasm.gz', gzipSync(engine, {level: 1}));
    for (const file of SHOWN) await put('assets/' + file, pictures ? await fs.readFile(path.join(pictures, file)).catch(() => DOT) : Buffer.concat([DOT, Buffer.from(file)]));
    const heavy = (file, bytes) => put('assets/' + file, Buffer.concat([Buffer.from(file), Buffer.alloc(Math.max(0, bytes - file.length))]));
    for (const names of Object.values(stages)) for (const name of names) await heavy(name, Math.round((weights.stage ?? 3000) / names.length));
    for (let i = 0; i < 4; i++) await heavy(`people/for_all_${i}.glb`, (weights.common ?? 4000) / 4);
    await heavy('sound/music/title.mp3', weights.sound ?? 2000);
    await put('assets/sound/sound.json', JSON.stringify({lead: 0.2, mark: 0.1, tuned: [], heavy: [], music: {}, stings: {}, beds: {}, sprites: {}}));
    await put('assets/licenses/art.txt', 'who has painted what');
    await always(put);
    await change(put);
    const template = path.join(folder, 'worker.js');
    await fs.writeFile(template, worker(await fs.readFile(path.join(source, 'tools/sw-template.js'), 'utf8')));
    const made = spawnSync('python3', [path.join(source, 'tools/generate_web_manifest.py'), into, '--revision', label, '--template', template], {encoding: 'utf8'});
    if (made.status) throw Error(made.stderr);
    const {files: list} = JSON.parse(await fs.readFile(path.join(into, 'asset-manifest.json'), 'utf8'));
    for (const {url, path: name} of list) files.set(url, {name, from: into});
    site.releases.push({label, into, list});
    site.current = into;
  };
  /** The host keeps only the last releases. */
  site.forget = label => {
    const {list} = site.releases.find(release => release.label === label), others = site.releases.filter(release => release.label !== label);
    for (const {url} of list) if (!others.some(other => other.list.some(file => file.url === url))) files.delete(url);
  };
  /** Half of a file arrives, and the rest when the test lets it, or never if the test cuts the line. */
  site.hold = name => {
    const gate = {};
    gate.reached = new Promise((done, fail) => {
      gate.arrive = done;
      setTimeout(() => fail(Error('nobody has asked for ' + name)), 60_000).unref();
    });
    gate.reached.catch(() => {}); // not every test waits for it
    gate.opened = new Promise(done => { gate.open = done; });
    gate.cut = () => { gate.broken = true; gate.open(); };
    const before = site.fault;
    site.fault = asked => asked === name ? gate : before(asked);
    gate.opened.then(() => { site.fault = before; });
    return gate;
  };
  /** Everything asked for since the last time, by its name in the release; the worker's own file does not count. */
  site.take = () => requests.splice(0).filter(name => name !== 'sw.js');

  const server = http.createServer(async (request, response) => {
    const asked = decodeURIComponent(new URL(request.url, 'http://host').pathname);
    const url = asked.slice(HOME.length) || 'index.html', kept = files.get(url), name = kept?.name ?? url;
    if (!asked.startsWith(HOME)) return response.writeHead(404).end();
    requests.push(name);
    if (site.latency) await new Promise(done => setTimeout(done, site.latency));
    const fault = site.fault(name);
    if (fault === 'gone') return response.destroy(); // as without a connection
    const data = url.startsWith('_') && !kept ? null : await fs.readFile(path.join(kept?.from ?? site.current, name)).catch(() => null);
    if (!data || typeof fault === 'number') return response.writeHead(data ? fault : 404).end();
    response.writeHead(200, {'Content-Type': TYPES[name.split('.').pop()] ?? 'application/octet-stream', 'Content-Length': data.length, 'Cache-Control': name === 'sw.js' ? 'no-cache' : 'max-age=600'});
    if (fault === 'cut') { response.write(data.subarray(0, data.length / 2)); setTimeout(() => response.destroy(), 20); return; }
    if (fault === 'altered') return response.end(Buffer.from(data).reverse());
    if (fault) {
      response.write(data.subarray(0, data.length / 2));
      fault.arrive();
      await fault.opened;
      return fault.broken ? response.destroy() : response.end(data.subarray(data.length / 2));
    }
    let sent = 0;
    while (sent < data.length && site.speed < Infinity) {
      if (response.destroyed) return;
      const part = data.subarray(sent, sent + site.speed / 20);
      response.write(part);
      sent += part.length;
      await new Promise(done => setTimeout(done, 50));
    }
    response.end(data.subarray(sent));
  });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  site.url = `http://127.0.0.1:${server.address().port}${HOME}`;
  site.close = async () => {
    server.closeAllConnections();
    server.close();
    await fs.rm(folder, {recursive: true, force: true});
  };
  await site.publish('first', first?.change, first);
  return site;
}

/** What a visitor brings along: the size of the window, a phone or not, the language, a graphics card, the kind of connection. */
async function visitor(browser, {width = 1280, height = 720, phone = false, language = 'zh-CN', graphics = true, line, agent, standIn, ...more} = {}) {
  const context = await browser.newContext({viewport: {width, height}, hasTouch: phone, isMobile: phone, locale: language, userAgent: agent, ...more});
  await context.addInitScript(({graphics, line, standIn}) => {
    window.GPUAdapter = class { async requestDevice() { return {lost: new Promise(tell => { window.takeThePicture = tell; })}; } };
    const gpu = {all: {requestAdapter: async () => new GPUAdapter()}, none: undefined, blocked: {requestAdapter: async () => null}}[graphics === true ? 'all' : graphics || 'none'];
    Object.defineProperty(navigator, 'gpu', {value: gpu});
    if (line) Object.defineProperty(navigator, 'connection', {value: Object.assign(new EventTarget(), {saveData: false, type: 'wifi'}, line)});
    window.standIn = standIn;
  }, {graphics, line, standIn});
  return context;
}

module.exports = {open, visitor};
