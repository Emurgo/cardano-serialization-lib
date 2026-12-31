# Cardano Serialization Lib

This is a library, written in Rust, for serialization & deserialization of data structures used in Cardano's Haskell implementation of Alonzo along with useful utility functions.

##### NPM packages

- [NodeJS WASM package](https://www.npmjs.com/package/@emurgo/cardano-serialization-lib-nodejs)
- [Browser (chrome/firefox) WASM package](https://www.npmjs.com/package/@emurgo/cardano-serialization-lib-browser)
- [Browser (pure JS - no WASM) ASM.js package](https://www.npmjs.com/package/@emurgo/cardano-serialization-lib-asmjs)

##### NPM packages with GC support 
Note: This package uses [weak references flag from wasm-bindgen](https://rustwasm.github.io/wasm-bindgen/reference/weak-references.html).
It uses `FinalizationRegistry` under the hood to automatically call "free" for each CSL struct when it is no longer needed. However, use this feature with caution as it may have unpredictable behaviors.
- [NodeJS WASM package with GC](https://www.npmjs.com/package/@emurgo/cardano-serialization-lib-nodejs-gc)
- [Browser (chrome/firefox) WASM package with GC](https://www.npmjs.com/package/@emurgo/cardano-serialization-lib-browser-gc)
- [Browser (pure JS - no WASM) ASM.js package with GC](https://www.npmjs.com/package/@emurgo/cardano-serialization-lib-asmjs-gc)


##### Rust crates

- [cardano-serialization-lib](https://crates.io/crates/cardano-serialization-lib)

##### Mobile bindings

- [React-Native mobile bindings](https://github.com/Emurgo/react-native-haskell-shelley)

## Rust project

The `rust/` directory holds the Rust crate that implements this library. The npm scripts build, test, and publish it, and compile it to WebAssembly for the npm packages. See the [Rust README](rust/README.md) for its layout, Cargo commands, and features.

## Test, build, release

Run these commands from the repository root.

### Prepare the environment

You need [nvm](https://github.com/nvm-sh/nvm), [rustup](https://rustup.rs), CMake, and Make.

```sh
nvm i
npm i
```

`nvm i` installs and selects the Node.js version in `.nvmrc`. `npm i` installs the npm dependencies, fetches the `binaryen` submodule, and builds it with CMake and Make.

### Rust toolchain

The repository does not pin a Rust version. Builds use the latest `stable` toolchain, and tests use the latest `nightly` toolchain.

```sh
rustup update stable nightly
rustup default stable
rustup target add wasm32-unknown-unknown --toolchain stable
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
```

`rustup update` installs both toolchains or brings them up to date. `wasm-pack` uses the default toolchain, so keep it on `stable`.

### Run tests

```sh
npm run rust:test
```

This runs every test in the Rust crate with all features enabled. To also fail on compiler warnings, as CI does:

```sh
npm run rust:check-warnings
```

### Build the Rust crate

```sh
(cd rust && cargo +stable build)
```

Add `--release` for an optimized build.

### Build the npm packages

Each build writes one package to `rust/pkg` and replaces the previous one.

```sh
# Regular packages
npm run rust:build-nodejs
npm run rust:build-browser
npm run rust:build-browser-inlined
npm run rust:build-asm

# GC packages
npm run rust:build-nodejs:gc
npm run rust:build-browser:gc
npm run rust:build-browser-inlined:gc
npm run rust:build-asm:gc
```

`npm run build:all:no-gc`, `npm run build:all:gc`, and `npm run build:all` run these builds in sequence, along with the `web` target. Only the last build remains in `rust/pkg`.

To turn a build into a publishable npm package, copy it to `publish/` and set its name. This example produces `@emurgo/cardano-serialization-lib-nodejs-gc`:

```sh
npm run rust:build-nodejs:gc
npm run js:prepublish
node scripts/publish-helper.js -nodejs -gc
(cd publish && npm pack)
```

Omit `-gc` for the regular package. Use `-browser`, `-browser-inlined`, or `-asmjs` in place of `-nodejs` for the other targets.

### Release

These commands publish to npm and crates.io and are only for project maintainers. Set the new version in `rust/Cargo.toml` first.

```sh
# Dry run of the full release
node scripts/build-helper.js test-publish --env beta

# Publish all npm packages and the Rust crate
npm run publish-all:beta
npm run publish-all:prod
```

To publish a single npm package, use a script such as `npm run js:publish-nodejs:prod:no-gc` or `npm run js:publish-nodejs:prod:gc`. See `package.json` for the full list. `npm run rust:publish` publishes only the Rust crate.

## WASM

Every `rust:build-*` script, such as `rust:build-nodejs` and `rust:build-browser`, runs `scripts/build-helper.js`. The helper pins `wasm-bindgen` in the local `rust/Cargo.lock` to `0.2.103`, or to `0.2.93` for the ASM.js builds, and then runs `wasm-pack build` in `rust/`. The GC builds set `WASM_BINDGEN_WEAKREF=1` for that step.

`wasm-pack` produces the module in three steps:

1. `cargo build` compiles the crate for `wasm32-unknown-unknown` in release mode.
2. `wasm-bindgen` turns that output into `cardano_serialization_lib_bg.wasm` and writes it to `rust/pkg` with the JavaScript bindings that call it.
3. Binaryen's `wasm-opt` optimizes the `.wasm` file in place.

`wasm-pack` takes `wasm-opt` from `PATH` or downloads its own copy of Binaryen. It does not use the `binaryen/` submodule. Only the ASM.js builds then call `binaryen/bin/wasm2js` on the finished module.

## Binaryen

[Binaryen](https://github.com/WebAssembly/binaryen) is a C++ compiler and toolchain library for WebAssembly. The build uses two of its tools. `wasm-opt` optimizes the WebAssembly module of every build. `wasm2js` produces the ASM.js packages by compiling a WebAssembly module into a JavaScript ES module, so those packages run without WebAssembly.

### How the build uses it

The `postinstall` script in `package.json` runs `git submodule update --init --recursive` and then builds Binaryen in `binaryen/` with `cmake . -DENABLE_WERROR=OFF && make`. `-DENABLE_WERROR=OFF` keeps GCC 15 from treating a `std::function` false positive as a build error. This needs a C++17 compiler and places the tools in `binaryen/bin/`.

Every `wasm-pack` build runs Binaryen's `wasm-opt`, which `wasm-pack` finds on `PATH` or downloads. Only the ASM.js builds call the submodule's `wasm2js`. `scripts/build-helper.js` first pins `wasm-bindgen` to `0.2.93` for them, because `wasm2js` rejects the multi-table modules that `wasm-bindgen` `0.2.95` and later emit. After `wasm-pack` builds the browser target, `npm run asm:build` does three things:

1. `binaryen/bin/wasm2js` converts `rust/pkg/cardano_serialization_lib_bg.wasm` into `rust/pkg/cardano_serialization_lib.asm.js`.
2. `scripts/wasm-to-asm.js` points the JavaScript bindings at the new file and deletes the `.wasm` file.
3. `scripts/fix-buffer-ref.js` changes the cached memory checks in `cardano_serialization_lib_bg.js` to compare each view's buffer with `wasm.memory.buffer`.

`scripts/publish-helper.js` then lists the `.asm.js` file in the package's `files`.

### Why a git submodule

`.gitmodules` declares Binaryen as a git submodule at `binaryen/`, pinned to `version_114`. The submodule arrived with the ASM.js package in August 2020 ([#68](https://github.com/Emurgo/cardano-serialization-lib/pull/68)). At that time, the `binaryen` npm package shipped `wasm-opt` as its only command-line tool. `wasm2js` came to that package in version 103, in December 2021. Building Binaryen from source provided `wasm2js`. The repository still uses the submodule, which keeps every checkout on the same Binaryen commit.

### Moving to the `binaryen` npm package

The `binaryen` npm package now includes `wasm2js`. Version `114.0.0` of that package produced the same output as the pinned submodule, and the latest version is `134.0.0`. The build can therefore move off the git submodule and use the npm package.

Either way, the ASM.js builds still need `wasm-bindgen` pinned to `0.2.93`. `wasm2js` rejects modules with multiple tables, and `wasm-bindgen` `0.2.95` and later emit such modules.

## Asm.js

`-asmjs` is the only build that runs without WebAssembly. The builds load the library in different ways:

- `-nodejs` loads the `.wasm` file with `fs` and compiles it.
- `-browser` imports the `.wasm` file as an ES module.
- `-browser-inlined` embeds the WebAssembly module as base64 and still needs WebAssembly.
- `-asmjs` replaces the WebAssembly module with the JavaScript that `wasm2js` generates.

You may need `-asmjs` in these cases:

- WebAssembly is missing or disabled, as in Hermes, iOS Lockdown Mode, or `node --jitless`.
- A Content Security Policy (CSP) or a sandbox blocks WebAssembly compilation, including the default policy of Chrome Manifest V3 extensions.
- The runtime is too old. `-nodejs` fails on Node.js 14, and browsers need roughly Chrome 96, Firefox 79, or Safari 15.
- The loader cannot import `.wasm` files. `-browser-inlined` is the smaller fix for this case.
- `-nodejs` runs in a browser or in a bundle that drops the `.wasm` file.

`-asmjs` is about 51 MB and slower than the WebAssembly packages. Key generation calls `new Function`, so a strict CSP can still block it. This repository does not document or test `-asmjs` on React Native.

`-asmjs` is mostly historical and matters less today. It may stop being produced in the future.

## Backward compatibility guarantees (CBOR vs JSON)

The library processes protocol entities from the Shelley era onward. It keeps parsing every historical version of CBOR blocks and, where it can, produces historical versions of CBOR entities as well.

**Roundtrip Guarantee.** An entity parsed from CBOR must serialize back to exactly the same CBOR bytes. An entity serialized to CBOR by any major version of the library can always be parsed by any other major version, because CBOR is the protocol format.

JSON serialization and parsing exist for debugging and convenience only. JSON has no compatibility guarantee across major versions, largely because named JSON fields make even a simple field rename costly for serde. The only JSON guarantee is compatibility within the same major library version. Any change that creates a JSON incompatibility comes with a major version bump, and a major version bump is a signal to look for JSON incompatibilities.

Storing chain entities as JSON for later parsing and processing is discouraged. Storing JSON is fine for debugging, tracing, logging, informational use, or human reading. In every other case, parse JSON with the same exact major library version that produced it.
