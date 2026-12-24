# 09 — Testing Strategy

- **Rust unit/integration:** `cargo test --workspace` covers parser,
  model and every emitter; `examples/petstore.yaml` is the canonical
  fixture.
- **Golden outputs:** `examples.sh` regenerates committed sample
  collections/docs — diffs in generated output are the reviewable signal
  for format changes.
- **WASM:** exercised through the landing web apps; typecheck + vitest
  cover the JS boundary.
- **Editor extensions:** manual/CI lint per package; conversion correctness
  is inherited from `open-api-core` tests.
- **Acceptance:** a new client format is done when it round-trips a real
  spec and its emitted artifact imports into the target client.
