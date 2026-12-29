// Plays the game's sound. src/game/sound.rs says what should be heard; this file loads it and decides how.
//
// A loop's file holds a little of its end before it and of its start after it, so any window of the loop's
// length repeats, whatever silence a decoder adds. The effects of a group share one file; a click near its
// start shows how far the decoder has shifted it. tools/sound/build.py writes both.

const ROOT = 'assets/sound/', STORE = 'love-rpg-sound';
const AS_COMPOSED = 80; // slider position at which everything plays at its written level
const DECODED_SECONDS = 160; // of music and ambience kept ready to play, about 0.4 MB each second
const VOICES = 24; // effects at a time
const RETRY_MS = 20000;
const BLEND = 0.03; // seconds over which the end of a loop turns into what comes before its start
const REST = 25; // seconds at least for which an exploration piece leaves the place to itself, after every second round

export function createSound() {
  const settings = {master: AS_COMPOSED, music: AS_COMPOSED, effects: AS_COMPOSED, muted: false};
  try {
    const saved = JSON.parse(localStorage.getItem(STORE)) ?? {};
    for (const key in settings) if (typeof saved[key] === typeof settings[key]) settings[key] = saved[key];
  } catch {}

  let ctx, buses, book; // context, mixer, catalogue: none of them exists before the first key press or tap
  let scene = null, tune = null, sting = null;
  const beds = new Map(), left = new Map(); // ambience that is playing; where each piece goes on when it is heard again
  const files = new Map(), missing = new Set();
  const effects = new Map(), voices = new Set(), shifts = new WeakMap();
  const counts = {started: 0, dropped: 0};

  // --- context and levels -------------------------------------------------------------------------------------

  const volume = key => (settings[key] / AS_COMPOSED) ** 2;
  /** Begins a moment from now: a change that reaches Firefox's audio thread too late starts with a jump. */
  const glide = (param, value, seconds) => {
    const at = ctx.currentTime + 0.02;
    param.cancelScheduledValues(at);
    param.setTargetAtTime(value, at, seconds / 3);
  };
  const node = (type, to, values) => {
    const made = new window[type + 'Node'](ctx, values);
    made.connect(to);
    for (const param of [made.gain, made.frequency]) param?.setValueAtTime(param.value, ctx.currentTime); // where a fade begins; Firefox would take the default
    return made;
  };
  /** Leaves the game's frame first. While a frame lasts Firefox's clock stands still, and what is asked for comes late. */
  const soon = work => { setTimeout(work); };

  function open() {
    ctx = new AudioContext();
    // Holds back rare pile-ups of loud effects. The compressor also raises everything by a make-up gain; the trim takes that back.
    const trim = node('Gain', ctx.destination, {gain: 0.782});
    // Always in stereo: Firefox starts it afresh, with a gap, when the first stereo sound joins a mono one.
    const limiter = node('DynamicsCompressor', trim, {threshold: -6, knee: 6, ratio: 12, attack: 0.002, release: 0.16, channelCount: 2, channelCountMode: 'explicit'});
    const master = node('Gain', limiter, {gain: volume('master')});
    const music = node('Gain', master, {gain: volume('music')}), noises = node('Gain', master, {gain: volume('effects')});
    const veils = [music, noises].map(bus => node('BiquadFilter', bus, {frequency: 20000, Q: 0.3}));
    const yielding = node('Gain', veils[0]);
    buses = {master, music, effects: noises, veils, yielding, loops: node('Gain', yielding), echo: null, tail: ''};
    ctx.onstatechange = settle;
    dress();
  }

  /** Browsers start sound only from a real key press, click or tap, and phones stop it again for calls. */
  function wake(event) {
    if (!event.isTrusted || settings.muted || document.hidden || navigator.userActivation?.isActive === false) return;
    if (!ctx) open();
    if (ctx.state !== 'running') ctx.resume().catch(() => {});
  }
  for (const type of ['pointerdown', 'pointerup', 'touchend', 'click', 'keydown']) window.addEventListener(type, wake, {capture: true, passive: true});
  document.addEventListener('visibilitychange', () => {
    if (!ctx) return;
    if (document.hidden) ctx.suspend();
    else if (!settings.muted) ctx.resume().catch(() => {});
  });

  function apply() {
    try { localStorage.setItem(STORE, JSON.stringify(settings)); } catch {}
    if (!ctx) { if (!settings.muted) open(); return; }
    for (const key of ['master', 'music', 'effects']) glide(buses[key].gain, settings.muted && key === 'master' ? 0 : volume(key), 0.1);
    if (settings.muted) setTimeout(() => { if (settings.muted) ctx.suspend(); }, 200);
    else ctx.resume().then(settle, () => {});
  }

  for (const input of document.querySelectorAll('[data-sound]')) {
    const key = input.dataset.sound, box = input.type === 'checkbox';
    if (box) input.checked = settings[key]; else input.value = settings[key];
    input.oninput = () => { settings[key] = box ? input.checked : Number(input.value); apply(); };
    if (key === 'effects') input.onchange = () => cue('ui_confirm');
  }

  // --- files ----------------------------------------------------------------------------------------------------

  /** Asks for a file once and keeps it as it came. One that cannot be had is asked for again a little later. */
  function order(path) {
    let file = files.get(path);
    if (!file) {
      files.set(path, file = {here: false});
      file.bytes = fetch(ROOT + path, {priority: 'low'}).then(response => {
        if (!response.ok) throw Error('HTTP ' + response.status);
        return response.arrayBuffer();
      }).then(bytes => { missing.delete(path); return bytes; }, error => fail(path, error));
      file.bytes.then(() => { file.here = true; settle(); });
    }
    return file;
  }

  function fail(path, error) {
    if (!missing.has(path)) console.warn('sound: no ' + path, error);
    missing.add(path);
    setTimeout(() => { files.delete(path); settle(); }, RETRY_MS);
    return null;
  }

  /** What a file holds: `undefined` while it is on its way, `null` when there is nothing to be had. */
  function content(path) {
    const file = order(path);
    file.used = performance.now();
    file.reading ??= file.bytes.then(bytes => {
      if (!bytes) return null;
      return path.endsWith('.json') ? JSON.parse(new TextDecoder().decode(bytes)) : ctx.decodeAudioData(bytes.slice(0)).then(buffer => close(buffer, path));
    }).catch(error => fail(path, error)).then(read => { file.content = read; queueMicrotask(settle); return read; });
    return file.content;
  }

  /** Makes the ends of a loop meet. Encoders do not treat two equal stretches quite equally, which leaves a small step. */
  function close(buffer, path) {
    const [, name] = path.split(/[/.]/), loop = book.music[name] ?? book.beds[name], at = seconds => Math.round(seconds * buffer.sampleRate);
    if (!loop) return buffer;
    const start = at(book.lead / 2), end = at(book.lead / 2 + loop.length), count = at(BLEND);
    for (let side = 0; side < buffer.numberOfChannels; side++) {
      const data = buffer.getChannelData(side);
      for (let i = 1; i < count; i++) data[end - i] += (data[start - i] - data[end - i]) * (1 - i / count);
    }
    return buffer;
  }

  const tracks = name => (book.stings[name] ? [name] : book.music[name]?.layers ?? [name, name + '_more'].filter(track => book.music[track])).map(track => `music/${track}.mp3`);
  const heard = () => [...tracks(scene.piece), ...[...scene.beds.keys()].map(name => `ambience/${name}.mp3`)];

  /** Brings what is playing in line with the scene. Runs again whenever a file arrives. */
  function settle() {
    if (!ctx || !scene || settings.muted) return;
    book ??= content('sound.json');
    if (!book) return;
    if (!effects.size) for (const group in book.sprites) for (const name in book.sprites[group]) effects.set(name, {path: `effects/${group}.mp3`, takes: book.sprites[group][name], tuned: book.tuned.includes(name), heavy: book.heavy.includes(name)});
    playPiece();
    playBeds();
    if (!scene.next) return;
    // files come in this order: what is heard now, the effects, what the next minutes may need
    const groups = Object.keys(book.sprites).map(group => `effects/${group}.mp3`);
    for (const batch of [[groups[0], ...heard()], groups.slice(1)]) if (batch.map(content).includes(undefined)) return;
    forget();
    scene.next.flatMap(tracks).every(path => order(path).here);
  }

  /** Lets go of decoded loops that have not been heard for a while. */
  function forget() {
    const needed = new Set([...heard(), ...[tune, ...beds.values()].flatMap(loop => loop?.paths ?? [])]);
    const loops = [...files].filter(([path, file]) => file.content?.duration && !path.startsWith('effects/'));
    let seconds = loops.reduce((sum, [, file]) => sum + file.content.duration, 0);
    for (const [path, file] of loops.sort((a, b) => a[1].used - b[1].used)) {
      if (seconds <= DECODED_SECONDS || needed.has(path)) continue;
      seconds -= file.content.duration;
      file.content = file.reading = undefined;
    }
  }

  // --- music and ambience -----------------------------------------------------------------------------------------

  function startLoop(paths, length, out, from, wait = 0.02) {
    const at = ctx.currentTime + wait;
    const layers = paths.map(path => {
      const gain = node('Gain', out, {gain: 0});
      const source = node('AudioBufferSource', gain, {buffer: content(path), loop: true, loopStart: book.lead / 2, loopEnd: book.lead / 2 + length});
      source.start(at, book.lead + Math.min(from, length - book.lead) - 0.02); // the first note comes when the fade is over
      return {gain: gain.gain, source};
    });
    counts.started += layers.length;
    return {paths, layers, length, from, at};
  }

  function stopLoop(loop, seconds) {
    for (const {gain, source} of loop.layers) {
      glide(gain, 0, seconds);
      source.stop(ctx.currentTime + seconds * 2);
    }
  }

  function playPiece() {
    const about = book.music[scene.piece];
    if (tune?.name !== scene.piece) {
      const paths = tracks(scene.piece), loaded = paths.map(content);
      if (loaded.includes(undefined)) return; // the old piece plays on until the new one is here
      const old = tune;
      if (old) {
        const {starts, fight} = book.music[old.name], reached = (old.from + Math.max(0, ctx.currentTime - old.at)) % old.length;
        // a place's piece goes on with the phrase it was left in, the next fight begins with another one
        left.set(old.name, fight ? starts[(starts.indexOf(old.from) + 1) % starts.length] : starts.findLast(start => start <= reached));
        stopLoop(old, about?.fight ? 0.35 : 1.8);
        tune = null;
      }
      if (about?.fight) endSting(0.3);
      if (!about || loaded.includes(null)) return;
      const from = left.get(scene.piece) ?? about.starts[0];
      tune = startLoop(paths, about.length, buses.loops, from, old && !about.fight ? 1.1 : 0.02);
      tune.name = scene.piece;
      tune.layers.forEach((layer, i) => { layer.level = about.gains?.[i] ?? 1; });
      for (const {gain, level} of tune.layers.slice(0, scene.more ? 2 : 1)) gain.setTargetAtTime(level, tune.at, from && !about.fight ? 0.8 : 0.005);
      if (!about.fight && scene.beds.size) breathe(tune, about.starts);
    } else if (tune?.layers[1]) glide(tune.layers[1].gain, scene.more ? tune.layers[1].level : 0, scene.more ? 0.5 : 2);
  }

  /** Lets a piece rest and come back with a phrase, for as long as anybody may stay in one place. */
  function breathe({layers: [{gain}], length, from, at}, starts) {
    const rest = starts.find(start => start >= REST) ?? length;
    for (let end = at + 2 * length - from; end < at + 7200; end += 2 * length) {
      gain.setTargetAtTime(0, end - 1.6, 0.4);
      gain.setTargetAtTime(1, end + rest - 0.3, 0.15);
    }
  }

  function playBeds() {
    for (const [name, bed] of beds) if (!scene.beds.has(name)) { stopLoop(bed, 1.8); beds.delete(name); }
    for (const [name, level] of scene.beds) {
      const about = book.beds[name], path = `ambience/${name}.mp3`;
      if (!about || !content(path)) continue;
      if (!beds.has(name)) beds.set(name, startLoop([path], about.length, buses.veils[1], Math.random() * about.length));
      glide(beds.get(name).layers[0].gain, about.gain * level, 1.8);
    }
  }

  /** A short piece for a moment. The loops step back until it is over or the scene moves on. */
  async function playSting(name) {
    if (ctx?.state !== 'running' || !book?.stings[name]) return;
    const asked = ctx.currentTime, path = `music/${name}.mp3`, buffer = content(path) ?? await files.get(path).reading;
    if (!buffer || ctx.currentTime - asked > 1.5) return;
    endSting(0.1);
    const gain = node('Gain', buses.music), source = node('AudioBufferSource', gain, {buffer}), playing = {name, gain: gain.gain, source};
    source.onended = () => { if (sting === playing) sting = null; };
    source.start();
    sting = playing;
    counts.started++;
    glide(buses.loops.gain, 0, 0.3);
    buses.loops.gain.setTargetAtTime(1, ctx.currentTime + Math.max(0.5, buffer.duration - 2), 1);
  }

  function endSting(seconds) {
    if (!sting) return;
    glide(sting.gain, 0, seconds);
    sting.source.stop(ctx.currentTime + seconds * 2);
    glide(buses.loops.gain, 1, seconds);
    sting = null;
  }

  // --- effects -------------------------------------------------------------------------------------------------------

  /** Seconds by which this browser's decoder has moved the group's sounds. */
  function shift(buffer) {
    if (!shifts.has(buffer)) {
      const head = buffer.getChannelData(0).subarray(0, Math.floor(0.25 * buffer.sampleRate));
      let click = 0;
      for (let i = 0; i < head.length; i++) if (Math.abs(head[i]) > Math.abs(head[click])) click = i;
      shifts.set(buffer, Math.abs(head[click]) > 0.3 ? click / buffer.sampleRate - book.mark : 0);
    }
    return shifts.get(buffer);
  }

  /** Bells and strings play in the key of the music, anything else a little higher or lower each time. */
  const turned = effect => effect.tuned ? 2 ** (((book.stings[sting?.name] ?? book.music[tune?.name])?.shift ?? 0) / 12) : 1 + (Math.random() - 0.5) * 0.07;

  /** The music steps back for a moment, so that a heavy blow does not have to shout. */
  function giveWay(at, much) {
    const {gain} = buses.yielding;
    gain.setTargetAtTime(1 - much, Math.max(ctx.currentTime, at - 0.02), 0.006);
    gain.setTargetAtTime(1, at + 0.14, 0.12);
  }

  /** Plays one of an effect's recordings `delay` seconds from now. With `lands` its accent falls there, not its start. */
  function cue(name, gain = 1, pitch = 1, pan = 0, delay = 0, lands = false) {
    const effect = effects.get(name);
    if (!effect || ctx?.state !== 'running') return;
    const now = ctx.currentTime, buffer = content(effect.path);
    let turn = Math.floor(Math.random() * effect.takes.length);
    if (turn === effect.turn) turn = (turn + 1) % effect.takes.length;
    const [at, length, accent, mixed] = effect.takes[turn], plain = effect.path === 'effects/ui.mp3', rate = pitch * turned(effect);
    // what comes too late for its beginning comes in softly
    const start = now + delay - (lands ? accent / rate : 0), begin = start < now ? now + 0.02 : start, skip = (begin - start) * rate;
    if (!buffer || skip >= length || Math.abs(start - effect.start) < 0.03) { counts.dropped++; return; }
    Object.assign(effect, {start, turn});
    if (voices.size >= VOICES) {
      const [oldest] = voices;
      glide(oldest.gain, 0, 0.03);
      oldest.source.stop(now + 0.08);
      voices.delete(oldest);
    }
    const loud = gain * mixed * (plain ? 1 : 10 ** ((Math.random() - 0.5) * 0.15));
    const side = node('StereoPanner', buses.effects, {pan: Math.min(0.8, Math.max(-0.8, pan))});
    const level = node('Gain', side, {gain: skip ? 0 : loud}), source = node('AudioBufferSource', level, {buffer, playbackRate: rate});
    if (skip) level.gain.setTargetAtTime(loud, begin, 0.004);
    if (buses.echo && !plain) level.connect(buses.echo.input);
    source.start(begin, at + shift(buffer) + skip, length - skip);
    if (effect.heavy) giveWay(start + accent / rate, 0.4 * Math.min(1, gain));
    counts.started++;
    const voice = {gain: level.gain, source};
    voices.add(voice);
    source.onended = () => { voices.delete(voice); level.disconnect(); side.disconnect(); };
  }

  /** The room that steps and blows ring in: a noise tail that gets darker as it dies away. */
  function setEcho(seconds, level) {
    const tail = `${seconds} ${level}`;
    if (buses.tail === tail) return;
    buses.tail = tail;
    if (buses.echo) {
      const {input, output} = buses.echo;
      glide(output.gain, 0, 0.2);
      setTimeout(() => { input.disconnect(); output.disconnect(); }, 400);
      buses.echo = null;
    }
    if (!level) return;
    const rate = ctx.sampleRate, count = Math.ceil(seconds * rate), noise = ctx.createBuffer(2, count, rate);
    for (let side = 0; side < 2; side++) {
      const data = noise.getChannelData(side);
      for (let i = 0, low = 0; i < count; i++) {
        const age = i / count, keep = 0.3 + 0.62 * age;
        low = low * keep + (Math.random() * 2 - 1) * (1 - keep);
        data[i] = low * Math.exp(-6.9 * age) * Math.min(1, i / (0.012 * rate));
      }
    }
    const output = node('Gain', buses.effects, {gain: level}), input = node('Convolver', output, {buffer: noise});
    buses.echo = {input, output};
  }

  // --- what the game calls ----------------------------------------------------------------------------------------------

  const words = text => text.split(' ').filter(Boolean);

  function dress() {
    if (!ctx || !scene) return;
    setEcho(...scene.echo);
    for (const veil of buses.veils) glide(veil.frequency, scene.veiled ? 750 : 20000, 0.4);
    settle();
  }

  return {
    cue,
    sting: name => soon(() => playSting(name)),
    /** The theme, for the wait until the game itself is here. Fetches nothing else: the game needs the line. */
    overture() {
      scene = {piece: 'title', more: false, beds: new Map(), echo: [0, 0], next: null, veiled: false};
      dress();
    },
    /** `ambience` reads "rain=1 wind=0.4"; `next` names the pieces that may be needed soon; an echo is seconds and level. */
    scene(piece, more, ambience, echoSeconds, echoLevel, next, veiled) {
      const levels = words(ambience).map(bed => bed.split('=')).map(([name, level]) => [name, Number(level)]);
      soon(() => {
        if (scene && piece !== scene.piece) endSting(1.8); // the moment is over before its music
        scene = {piece, more, beds: new Map(levels), echo: [echoSeconds, echoLevel], next: words(next), veiled};
        dress();
      });
    },
    /** For tests: what is going on. */
    report: () => ({state: ctx?.state ?? 'none', piece: tune?.name ?? '', from: tune?.from ?? 0, more: !!(tune?.layers[1] && scene.more), sting: sting?.name ?? '', beds: [...beds.keys()],
      voices: voices.size, ...counts, ready: [...files].filter(([, file]) => file.content).map(([path]) => path), fetched: [...files].filter(([, file]) => file.here).map(([path]) => path), missing: [...missing]}),
  };
}
