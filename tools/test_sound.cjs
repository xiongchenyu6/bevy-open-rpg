// The sound player against a small made-up catalogue: what really leaves the mixer, sample by sample.
// TEST_BROWSER=firefox and TEST_BROWSER=webkit test it there; both need a sound device, if only one that swallows everything.
const kind = process.env.TEST_BROWSER ?? 'chromium', {[kind]: engine} = require('playwright-core'), fs = require('node:fs/promises'), http = require('node:http'), assert = require('node:assert/strict');

const RATE = 48000, LEAD = 0.2, MARK = 0.1, LATE = 0.031; // the decoder of this test moves the effects by LATE seconds
const LOOK_AHEAD = 0.006; // by which the limiter delays everything alike
const sine = (hz, level = 0.2) => t => level * Math.sin(2 * Math.PI * hz * t);
const click = at => t => Math.abs(t - at) < 0.5 / RATE ? 0.9 : 0;

/** A WAV file: browsers decode by content, not by name. */
function file(seconds, wave) {
  const count = Math.round(seconds * RATE), data = Buffer.alloc(44 + count * 4);
  data.write('RIFF'); data.writeUInt32LE(36 + count * 4, 4); data.write('WAVEfmt ', 8);
  data.writeUInt32LE(16, 16); data.writeUInt16LE(3, 20); data.writeUInt16LE(1, 22); data.writeUInt32LE(RATE, 24);
  data.writeUInt32LE(RATE * 4, 28); data.writeUInt16LE(4, 32); data.writeUInt16LE(32, 34);
  data.write('data', 36); data.writeUInt32LE(count * 4, 40);
  for (let i = 0; i < count; i++) data.writeFloatLE(wave(i / RATE), 44 + i * 4);
  return data;
}
/** A loop that grows by 4 % on its way, so that its ends do not quite meet, as after an encoder. */
const loop = (length, wave) => file(length + 2 * LEAD, t => wave(t - LEAD) * (1 + 0.04 * t / (length + 2 * LEAD)));

const LENGTH = 1.5; // whole periods of every tone below, so a right loop is an endless sine
const book = {
  lead: LEAD, mark: MARK, tuned: ['bell'], heavy: ['thud'],
  music: {
    title: {length: LENGTH, starts: [0], shift: 0},
    calm: {length: LENGTH, starts: [0, 0.7], shift: -2}, fight: {length: LENGTH, fight: true, starts: [0, 0.7], shift: 3}, fight_more: {length: LENGTH},
    turned: {length: LENGTH, fight: true, starts: [0.4, 0], shift: 3, layers: ['fight_more', 'fight'], gains: [1.5, 0.5]},
    slow: {length: 2.5, starts: [0, 1.2], shift: 0}, lost: {length: LENGTH, starts: [0], shift: 0},
  },
  stings: {won: {length: 4, shift: 0}}, beds: {rain: {length: LENGTH, gain: 0.5}},
  sprites: {ui: {tick: [[0.3, 0.1, 0, 1]]}, fight: {hit: [[0.3, 0.3, 0.15, 1]], bell: [[0.7, 0.5, 0, 1]], thud: [[0.35, 0.05, 0, 1]]}, gone: {roar: [[0.3, 0.1, 0, 1]]}},
};
const files = {
  '/assets/sound/sound.json': JSON.stringify(book),
  '/assets/sound/music/title.mp3': loop(LENGTH, sine(500)),
  '/assets/sound/music/calm.mp3': loop(LENGTH, sine(440)),
  '/assets/sound/music/slow.mp3': loop(2.5, sine(440)),
  '/assets/sound/music/fight.mp3': loop(LENGTH, sine(300)),
  '/assets/sound/music/fight_more.mp3': loop(LENGTH, sine(300)),
  '/assets/sound/music/won.mp3': file(4, sine(700)),
  '/assets/sound/ambience/rain.mp3': loop(LENGTH, sine(1000)),
  '/assets/sound/effects/ui.mp3': file(0.5, click(MARK)),
  '/assets/sound/effects/fight.mp3': file(1.4, t => click(MARK + LATE)(t) + click(0.45 + LATE)(t) + (t >= 0.7 + LATE && t < 1.2 + LATE ? sine(1000)(t) : 0)),
};
const page_ = `<!doctype html><button>Start</button><input type="range" data-sound="music" min="0" max="100"><input type="checkbox" data-sound="muted">`;

async function run() {
  const requests = [], script = await fs.readFile('web/sound.js');
  const server = http.createServer((request, response) => {
    if (request.url.startsWith('/assets/')) requests.push(request.url);
    const body = request.url === '/' ? page_ : request.url === '/sound.js' ? script : files[request.url];
    response.writeHead(body ? 200 : 404, {'Content-Type': request.url === '/' ? 'text/html' : request.url.endsWith('.js') ? 'text/javascript' : 'application/octet-stream'}).end(body);
  });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  const browser = await engine.launch({executablePath: process.env[kind.toUpperCase() + '_EXECUTABLE_PATH'], headless: true, args: kind === 'chromium' ? ['--disable-audio-output'] : []});
  const page = await browser.newPage(), errors = [], warnings = [];
  try {
    page.on('pageerror', error => errors.push(String(error)));
    page.on('console', message => { if (message.type() === 'warning') warnings.push(message.text()); });

    // Everything that goes to the speakers is written down together with its exact time.
    await page.addInitScript(rate => {
      const recorder = `registerProcessor('recorder', class extends AudioWorkletProcessor {
        process([input]) { this.port.postMessage([currentFrame, input[0]?.slice() ?? new Float32Array(128)]); return true; } })`;
      window.AudioContext = class extends AudioContext {
        constructor() {
          super({sampleRate: rate});
          window.context = this; window.tape = new Map();
          this.speakers = this.createGain(); this.speakers.connect(super.destination);
          this.audioWorklet.addModule(URL.createObjectURL(new Blob([recorder], {type: 'text/javascript'}))).then(() => {
            const node = new AudioWorkletNode(this, 'recorder');
            node.port.onmessage = ({data: [frame, block]}) => window.tape.set(frame, block);
            this.speakers.connect(node); window.recording = true;
          }).catch(error => window.failure = error);
        }
        get destination() { return this.speakers ?? super.destination; }
      };
      /** The recording between two times of the context, once it is complete. */
      window.recorded = async (from, to) => {
        const first = Math.floor(from * rate / 128) * 128, last = Math.ceil(to * rate / 128) * 128, sound = new Float32Array(last - first);
        await until(() => tape.has(last - 128), to - context.currentTime);
        for (let frame = first; frame < last; frame += 128) {
          if (!tape.has(frame)) throw Error('a gap in the recording at ' + frame);
          sound.set(tape.get(frame), frame - first);
        }
        return {sound, start: first / rate};
      };
      window.level = async (from, to) => { const {sound} = await recorded(from, to); return Math.sqrt(sound.reduce((sum, x) => sum + x * x, 0) / sound.length); };
      window.until = async (condition, seconds = 0) => {
        for (const end = performance.now() + 1000 * seconds + 10000; !condition(); await new Promise(done => setTimeout(done, 25))) if (performance.now() > end) throw Error('waited in vain for ' + condition);
      };
    }, RATE);
    const open = async () => {
      await page.goto('http://127.0.0.1:' + server.address().port);
      await page.evaluate(async () => { window.sound = (await import('/sound.js')).createSound(); });
    };

    await open();
    await page.evaluate(() => sound.overture());
    await page.waitForTimeout(300);
    assert.deepEqual([requests, await page.evaluate(() => sound.report().state)], [[], 'none']);
    console.log('PASS nothing is loaded or opened before somebody touches the page');

    await page.click('button');
    await page.evaluate(() => until(() => sound.report().piece === 'title'));
    await page.waitForTimeout(300);
    assert.deepEqual(requests, ['/assets/sound/sound.json', '/assets/sound/music/title.mp3']);
    console.log('PASS the theme plays while the game is loading and nothing else is fetched');

    await page.evaluate(() => sound.scene('calm', false, '', 0, 0, 'fight won', false));
    const seam = await page.evaluate(async rate => {
      await until(() => sound.report().piece === 'calm' && window.recording);
      // by then the theme has died away
      const from = context.currentTime + 4, {sound: heard} = await recorded(from, from + 4), k = 2 * Math.cos(2 * Math.PI * 440 / rate);
      let worst = 0;
      for (let i = 2; i < heard.length; i++) worst = Math.max(worst, Math.abs(heard[i] - k * heard[i - 1] + heard[i - 2])); // zero for a pure 440 Hz
      return {worst, peak: heard.reduce((top, x) => Math.max(top, x))};
    }, RATE);
    assert(seam.peak > 0.1 && seam.worst < 1e-4, JSON.stringify(seam));
    assert(Math.abs(seam.peak - 0.2) < 0.01, 'the limiter must leave ordinary levels alone: ' + seam.peak);
    console.log('PASS a loop goes round without a seam and at its written level');

    const landing = await page.evaluate(async () => {
      await until(() => sound.report().ready.includes('effects/fight.mp3'));
      const errors = [];
      for (const wait of [0.3, 0.3, 0.3, 0.08, 0.08]) { // the last two leave no time for the beginning
        const asked = context.currentTime;
        sound.cue('hit', 1, 1, 0, wait, true);
        const passed = context.currentTime - asked; // Safari's clock moves on while a script runs
        const {sound: heard, start} = await recorded(asked, asked + 0.5);
        let loudest = 0;
        for (let k = 1; k < heard.length; k++) if (Math.abs(heard[k] - heard[k - 1]) > Math.abs(heard[loudest + 1] - heard[loudest])) loudest = k - 1;
        errors.push([start + loudest / context.sampleRate - asked - wait, passed]);
      }
      return errors;
    });
    assert(landing.every(([error, passed]) => error > LOOK_AHEAD - 0.001 && error < LOOK_AHEAD + passed + 0.001), JSON.stringify(landing));
    console.log('PASS an effect lands on time, whatever its pitch and the decoder do');

    const yields = await page.evaluate(async () => {
      const at = context.currentTime + 0.4;
      sound.cue('thud', 1, 1, 0, 0.4); // says nothing itself in this file
      return [await level(at - 0.2, at - 0.05), await level(at + 0.03, at + 0.12), await level(at + 0.9, at + 1.1)];
    });
    assert(yields[1] / yields[0] > 0.5 && yields[1] / yields[0] < 0.7 && Math.abs(yields[2] / yields[0] - 1) < 0.06, JSON.stringify(yields));
    console.log('PASS the music gives way to a heavy blow and comes back');

    const jump = await page.evaluate(async rate => {
      const pause = seconds => new Promise(done => setTimeout(done, 1000 * seconds));
      sound.scene('', false, '', 0, 0, '', false);
      await pause(4);
      const from = context.currentTime, k = 2 * Math.cos(2 * Math.PI * 1000 / rate);
      sound.scene('', false, 'rain=1', 0, 0, '', false);
      await until(() => sound.report().beds.includes('rain'));
      const begun = Math.round((context.currentTime + 0.1 - from) * rate);
      const work = () => { for (const end = performance.now() + 15; performance.now() < end;); };
      for (const ambience of ['rain=0.2', 'rain=1', '']) { await pause(0.4); work(); sound.scene('', false, ambience, 0, 0, '', false); work(); } // in the middle of a frame
      const {sound: heard} = await recorded(from, context.currentTime + 0.4);
      const worst = part => part.reduce((top, x, i) => i < 2 ? top : Math.max(top, Math.abs(x - k * part[i - 1] + part[i - 2])), 0); // zero for an even 1000 Hz
      return {start: worst(heard.slice(0, begun)), later: worst(heard.slice(begun)), peak: heard.reduce((top, x) => Math.max(top, x))};
    }, RATE);
    assert(jump.peak > 0.01 && jump.start < 0.005 && jump.later < 5e-4, JSON.stringify(jump));
    console.log('PASS ambience comes, changes and goes without a jump');

    const pitch = await page.evaluate(async () => {
      sound.scene('', false, '', 0, 0, '', false);
      const silent = context.currentTime + 4;
      await until(() => context.currentTime > silent);
      const plain = await ring();
      sound.scene('calm', false, '', 0, 0, '', false);
      await until(() => sound.report().piece === 'calm');
      context.suspend(); // the bell alone, in the key of a piece that is not heard
      await context.resume();
      return {plain, tuned: await ring()};
      async function ring() {
        const at = context.currentTime + 0.1;
        sound.cue('bell', 1, 1, 0, 0.1);
        const {sound: heard} = await recorded(at + 0.05, at + 0.35), low = Math.cos(2 * Math.PI * 440 / context.sampleRate) * 2;
        const bell = heard.map((x, i) => i > 1 ? x - low * heard[i - 1] + heard[i - 2] : 0); // without the piece
        let turns = 0;
        for (let i = 3; i < bell.length; i++) if (bell[i - 1] < 0 && bell[i] >= 0) turns++;
        return turns / (heard.length / context.sampleRate);
      }
    });
    assert(Math.abs(pitch.plain - 1000) < 8 && Math.abs(pitch.tuned - 1000 * 2 ** (-2 / 12)) < 8, JSON.stringify(pitch));
    console.log('PASS bells ring in the key of the music');

    const layers = await page.evaluate(async () => {
      sound.scene('fight', false, '', 0, 0, '', false);
      await until(() => sound.report().piece === 'fight');
      let at = context.currentTime + 2;
      const calm = await level(at, at + 0.5);
      sound.scene('fight', true, '', 0, 0, '', false);
      at = context.currentTime + 3;
      return {calm, more: await level(at, at + 0.5)};
    });
    assert(Math.abs(layers.more / layers.calm - 2) < 0.02, 'both layers must run in step: ' + JSON.stringify(layers));
    console.log('PASS the second layer joins in step');

    const turned = [];
    for (const more of [false, true]) turned.push(await page.evaluate(async more => {
      sound.scene('turned', more, '', 0, 0, '', false);
      await until(() => sound.report().piece === 'turned' && sound.report().more === more);
      const at = context.currentTime + 3;
      return level(at, at + 0.5);
    }, more));
    assert.equal(await page.evaluate(() => sound.report().from), 0.4, 'the first fight begins at the first entrance');
    assert(Math.abs(turned[0] / layers.calm - 1.5) < 0.03 && Math.abs(turned[1] / layers.calm - 2) < 0.03, JSON.stringify([turned, layers]));
    console.log('PASS the same layers turned around make another arrangement');

    const again = await page.evaluate(async () => {
      const entrances = [];
      let start;
      for (const piece of ['fight', 'calm', 'fight', '', 'fight']) {
        const silent = context.currentTime + (piece ? 0 : 4);
        sound.scene(piece, true, '', 0, 0, '', false);
        await until(() => sound.report().piece === piece && context.currentTime > silent);
        if (piece === 'fight') entrances.push(sound.report().from), start = await level(context.currentTime + 0.05, context.currentTime + 0.1);
      }
      return {entrances, start};
    });
    assert.deepEqual(again.entrances, [0.7, 0, 0.7]); // it has been heard from the top before
    assert(Math.abs(again.start / layers.more - 1) < 0.1, 'both layers must be there from the first beat: ' + JSON.stringify([again.start, layers.more]));
    console.log('PASS a fight begins with other bars than the one before, and a hard one with both layers');

    const breath = await page.evaluate(async () => {
      sound.scene('slow', false, 'rain=0.001', 0, 0, '', false);
      await until(() => sound.report().piece === 'slow' && sound.report().beds.includes('rain'));
      const at = context.currentTime + 1.1; // it waits for the fight's piece to end
      return [await level(at + 2, at + 3), await level(at + 5.3, at + 7), await level(at + 7.8, at + 8.2)];
    });
    assert(breath[0] > 0.13 && breath[1] < 0.003 && breath[2] > 0.1, JSON.stringify(breath));
    console.log('PASS a piece rests after two rounds, so that the place is heard, and comes back');

    const missing = await page.evaluate(async () => {
      sound.cue('roar'); sound.cue('roar'); sound.cue('nothing');
      sound.scene('lost', false, 'rain=1', 0.4, 0.2, '', true);
      await until(() => sound.report().missing.includes('music/lost.mp3') && sound.report().beds.includes('rain'));
      sound.sting('won');
      await until(() => sound.report().sting === 'won');
      const report = sound.report(), moved = context.currentTime;
      sound.scene('', false, 'rain=1', 0.4, 0.2, '', true);
      await until(() => !sound.report().sting);
      return {...report, left: context.currentTime - moved};
    });
    assert(missing.left < 2, 'a short piece ends when the scene moves on, not after its four seconds: ' + missing.left);
    assert.deepEqual([missing.piece, missing.missing.sort()], ['', ['effects/gone.mp3', 'music/lost.mp3']]);
    assert.equal(warnings.filter(text => text.startsWith('sound: no ')).length, 2, warnings.join('\n'));
    console.log('PASS missing files cost one warning each and nothing else');

    const hidden = await page.evaluate(async () => {
      const states = [];
      for (const away of [true, false]) {
        Object.defineProperty(document, 'hidden', {value: away, configurable: true});
        document.dispatchEvent(new Event('visibilitychange'));
        await until(() => sound.report().state === (away ? 'suspended' : 'running'));
        states.push(sound.report().state);
      }
      return states;
    });
    assert.deepEqual(hidden, ['suspended', 'running']);
    console.log('PASS a hidden page is silent');

    await page.fill('[data-sound="music"]', '35');
    await page.check('[data-sound="muted"]');
    await page.evaluate(() => until(() => sound.report().state === 'suspended'));
    await open();
    assert.deepEqual([await page.inputValue('[data-sound="music"]'), await page.isChecked('[data-sound="muted"]')], ['35', true]);
    await page.evaluate(() => sound.scene('calm', false, '', 0, 0, '', false));
    await page.click('button');
    assert.equal(await page.evaluate(() => sound.report().state), 'none');
    await page.uncheck('[data-sound="muted"]');
    await page.evaluate(() => until(() => sound.report().piece === 'calm'));
    console.log('PASS settings are remembered, and muted means nothing is loaded');
    assert.deepEqual(errors, []);
  } catch (error) {
    console.error('player:', JSON.stringify(await page.evaluate(() => [window.sound?.report(), window.context?.state, window.context?.currentTime, window.recording, String(window.failure)])), errors, warnings);
    throw error;
  } finally { await browser.close(); server.close(); }
}

/** On a machine that is far too busy the recording misses blocks now and then. That says nothing about the player. */
const patiently = (tries = 3) => run().catch(error => {
  if (tries === 1 || !String(error).includes('a gap in the recording')) throw error;
  console.log('The recording has a gap, once more');
  return patiently(tries - 1);
});
patiently().catch(error => { console.error(error); process.exitCode = 1; });
