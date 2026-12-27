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
