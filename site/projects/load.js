/// Tries 3 times to download a wasm file
export async function load(file) {
  for (let tries = 1; ; tries++) {
    try {
      // The browser may have kept a damaged copy,
      // so later tries download it again.
      const cache = tries === 1 ? "default" : "reload";
      return await WebAssembly.compileStreaming(fetch(file, { cache }));
    } catch (error) {
      if (tries === 3) throw error;
    }
  }
}
