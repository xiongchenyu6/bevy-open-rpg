// Starts the game itself: compiles its engine and runs it on the canvas.

const failure = (reason, message) => Object.assign(new Error(message), {reason});

/** Reading and compiling go on side by side, away from what the page draws. */
export async function compileEngine(onProgress) {
  const packed = await fetch('./pkg/love_rpg_bg.wasm.gz').catch(error => { throw failure('network', error.message); });
  if (!packed.ok) throw failure('network', `the engine is not there: ${packed.status}`);
  const all = Number(packed.headers.get('Content-Length'));
  let got = 0;
  const counted = new TransformStream({transform(part, out) {
    onProgress?.(got += part.length, all);
    out.enqueue(part);
  }});
  const engine = packed.body.pipeThrough(counted).pipeThrough(new DecompressionStream('gzip'));
  try { return await WebAssembly.compileStreaming(new Response(engine, {headers: {'Content-Type': 'application/wasm'}})); }
  catch (error) { throw got < all ? failure('network', error.message) : error; }
}

/** Chrome's device mode calls CSS pixels device pixels, and fingers would land elsewhere. Without them the engine multiplies for itself, as on Safari. */
async function checkPixels(canvas) {
  if (!('devicePixelContentBoxSize' in ResizeObserverEntry.prototype)) return;
  const entry = await new Promise(seen => {
    const watch = new ResizeObserver(([entry]) => { watch.disconnect(); seen(entry); });
    watch.observe(canvas, {box: 'device-pixel-content-box'});
  });
  const told = entry.devicePixelContentBoxSize[0].inlineSize, due = entry.contentBoxSize[0].inlineSize * devicePixelRatio;
  if (Math.abs(told - due) > 1) delete ResizeObserverEntry.prototype.devicePixelContentBoxSize;
}

/** Resolves when the game shows its title and takes the first press. */
export async function startEngine(engine) {
  await checkPixels(document.getElementById('bevy-canvas'));
  const {default: start} = await import('./pkg/love_rpg.js');
  try { await start({module_or_path: engine}); }
  catch (error) {
    // This is how the game leaves its main function in a browser, where nothing may wait for its end.
    if (!String(error).includes('Using exceptions for control flow')) throw error;
  }
  while (!window.loveUiReady) {
    if (window.loveUiError) throw failure('incomplete', window.loveUiError);
    await new Promise(requestAnimationFrame);
  }
}
