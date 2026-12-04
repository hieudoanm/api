import * as fs from 'node:fs';
import * as path from 'node:path';
import { initSync } from '@api/wasm';

const wasmPath = path.join(__dirname, 'api_wasm_bg.wasm');

let ready = false;
export const ensureWasm = (): void => {
  if (!ready) {
    initSync(fs.readFileSync(wasmPath));
    ready = true;
  }
};
