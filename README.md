# skwd-iced-wgpu

Minimal downstream `iced_wgpu` patch used by Skwd Wall. The crate name and
public API remain compatible with `iced_wgpu` 0.14.0 and wgpu 27.

This is not an upstream release. Prefer upstream unless you need the BC texture
capability policy described below.

## Baseline

- Package: `iced_wgpu 0.14.0`
- Packaged source SHA-256:
  `ff144a999b0ca0f8a10257934500060240825c42e950ec0ebee9c8ae30561c13`
- Upstream VCS revision recorded by the package:
  `3997291f318a8bc06fa522f5579836fb3feb94df`
- Upstream package path: `wgpu`
- Upstream project: <https://github.com/iced-rs/iced>

This source was reconstructed from the exact package archive and overlaid with
the device-feature patch required by Skwd Wall. It also restores Iced's omitted
workspace rustfmt configuration.

## Patch set

- Add the opt-in `texture-compression-bc` feature.
- When enabled, require BC texture compression for windowed and headless
  renderers. An unsupported adapter fails device creation instead of leaving a
  consumer's compressed resources out of sync with the device.
- Expose `set_texture_compression_bc_required(false)` as a process-startup
  switch for consumers that deliberately select an uncompressed profile. Call
  it before creating any compositor or headless device.

`Cargo.toml`, `Cargo.toml.orig`, `src/lib.rs`, `src/tests.rs`, and
`src/window/compositor.rs` differ from the packaged baseline.

## Build and verify

```sh
git clone https://github.com/liixini/skwd-iced-wgpu.git
cd skwd-iced-wgpu
cargo fmt --check
cargo check --all-targets
cargo check --all-targets --features texture-compression-bc
cargo test
cargo test --features texture-compression-bc
```

Consumers should pin the published commit used by their Skwd Wall checkout:

```toml
[dependencies]
iced_wgpu = { version = "0.14", default-features = false, features = ["texture-compression-bc"] }

[patch.crates-io]
iced_wgpu = { git = "https://github.com/liixini/skwd-iced-wgpu.git", rev = "<40-character-commit>" }
```

Do not use a branch-only Cargo dependency.

## License

The upstream MIT license is preserved in `LICENSE`.
