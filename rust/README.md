# cardano-serialization-lib (Rust crate)

This directory holds the Rust project for Cardano Serialization Lib. The top-level npm project wraps it: the scripts in [`../package.json`](../package.json) build, test, and publish this crate, and compile it to WebAssembly for the npm packages.

The crate is published on crates.io as [cardano-serialization-lib](https://crates.io/crates/cardano-serialization-lib). It builds as an `rlib` for Rust users and a `cdylib` for WebAssembly.

Run the commands below from this `rust/` directory unless noted otherwise. For the npm workflow, see the [root README](../README.md).

## Layout

- `Cargo.toml` and `Cargo.lock`: the crate manifest and its locked dependencies.
- `src/`: the library source. Most tests live in `src/tests/`.
- `bench/`: a separate benchmark crate.
- `json-gen/`: a separate crate that generates JSON schemas.
- `pkg/`: the output of the npm package build.
- `target/`: Cargo build output.

### bench

`bench/` is a standalone crate named `bench` that measures the library's performance with [Criterion](https://crates.io/crates/criterion). It depends on this crate by path.

`benches/benches_main.rs` is the entry point. `benches/block_bench.rs` holds the one benchmark, `decode block`, which times `Block::from_bytes` on the sample in `benches/data/block_with_certs.bin`.

The repository does not track `bench/Cargo.lock`. Copy the main lockfile first, so the benchmark builds with the same dependency versions:

```sh
cp Cargo.lock bench/Cargo.lock
(cd bench && cargo +stable bench)
```

### json-gen

`json-gen/` is a standalone crate named `cardano-serialization-lib-json-schema-gen`. It produces the TypeScript types for the JSON form of the library's types.

`src/main.rs` lists the types to cover and uses `schemars` to write one JSON schema per type to `json-gen/schemas/`. The `js:ts-json-gen` script in the root `package.json` runs this crate, converts the schemas into `json-gen/output/json-types.d.ts`, and adds those types to `pkg/cardano_serialization_lib.d.ts`. There they replace `any` as the return type of `to_js_value()`. Each npm package build runs this step.

To generate only the schemas, run the crate from its own directory, because it writes to a relative `schemas` path:

```sh
(cd json-gen && cargo +stable run)
```

When you add a public type that needs a JSON TypeScript type, add a `gen_json_schema!` entry for it in `json-gen/src/main.rs`.

### pkg

`pkg/` holds the npm package that `wasm-pack` generates from this crate. It contains the WebAssembly module, its JavaScript bindings, the TypeScript and Flow definitions, and a `package.json`. The inlined and asm.js builds replace the separate WebAssembly module with their own output.

Each npm build script, such as `npm run rust:build-nodejs` from the repository root, deletes `pkg/` and writes a new package there. `npm run js:prepublish` copies it to `publish/` at the repository root for release.

`Cargo.toml` excludes `pkg/*` from the published crate. Git tracks only `pkg/cardano_serialization_lib.js.flow`, which `npm run js:flowgen` regenerates on each npm build.

## Install dependencies

Install [rustup](https://rustup.rs). The repository has no `rust-toolchain` file, so commands name their toolchain. Builds use `stable`. Tests use `nightly`, because `--all-features` enables `with-bench`, which needs a nightly feature.

```sh
rustup update stable nightly
rustup default stable
```

Keep `stable` as the default toolchain. `wasm-pack` and the publish scripts call Cargo without naming a toolchain.

Download the crate's dependencies:

```sh
cargo +stable fetch
```

To build for WebAssembly, add the target and install `wasm-pack`:

```sh
rustup target add wasm32-unknown-unknown --toolchain stable
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
```

## Build

```sh
cargo +stable build
```

Add `--release` for an optimized build. The release profile optimizes for small code size.

To check that the crate compiles for WebAssembly:

```sh
cargo +stable build --target wasm32-unknown-unknown
```

To produce the npm package in `pkg/`, run an npm build script from the repository root:

```sh
(cd .. && npm run rust:build-nodejs)
```

The npm build scripts change the `wasm-bindgen` version in `Cargo.lock`.

## Test

```sh
cargo +nightly test --all-features --all-targets
```

This is the same command as `npm run rust:test`. To run a subset, pass a filter:

```sh
cargo +nightly test --all-features --all-targets <filter>
```

To fail on compiler warnings, as `npm run rust:check-warnings` does:

```sh
RUSTFLAGS="-D warnings" cargo +stable build
```

## Features

| Feature | Effect |
| --- | --- |
| `arbitrary-precision-json` | On by default. Enables `serde_json/arbitrary_precision` so JSON numbers keep their full precision. |
| `property-test-api` | Exposes property-testing helpers built on `quickcheck`. |
| `generic-serialization` | Derives `serde` serialization for `ByronAddressType`. |
| `with-bench` | Enables the legacy in-crate benchmarks in test builds. Needs `nightly`. |
| `dont-expose-wasm` | Turns off the `wasm-bindgen` exports in a WebAssembly build. |

## Documentation

```sh
cargo +stable doc --no-deps --open
```

## Create the crate package

Set the version in `Cargo.toml`. The npm packages take their version from this file too.

```sh
cargo +stable package
```

This writes `target/package/cardano-serialization-lib-<version>.crate` and checks that it builds. Use `cargo +stable package --list` to see which files it includes.

`Cargo.toml` sets `readme = "../README.md"`, but Cargo packages this `rust/README.md` file in its place and prints a warning.

## Publish the crate

Publishing to crates.io is for project maintainers. Sign in once with `cargo login`.

Run the tests and the warning check first, then do a dry run:

```sh
cargo +stable publish --dry-run
```

Publish:

```sh
cargo +stable publish
```

`npm run rust:publish` from the repository root runs the same publish with the default toolchain. Cargo refuses to publish with uncommitted changes. The full release in `scripts/build-helper.js` and `release.sh` uses `cargo publish --allow-dirty`.

## Clean

```sh
cargo +stable clean
```
