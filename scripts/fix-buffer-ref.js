const fs = require('fs');

const inputFile = fs.readFileSync('./rust/pkg/cardano_serialization_lib_bg.js', 'utf8').split(/\r?\n/);

const regex = /(\s*if \(cached[A-Za-z0-9]+Memory[0-9]* === null ||) (cached[A-Za-z0-9]+Memory[0-9]*)\.byteLength === 0\) {/;
const replacer = '$1 $2.buffer !== wasm.memory.buffer) {';

// wasm-bindgen 0.2.93 checks ArrayBuffer.prototype.detached for DataView,
// which stays false after wasm2js grows memory.
const dataViewRegex = /(\s*if \(cachedDataViewMemory[0-9]* === null ||) (cachedDataViewMemory[0-9]*)\.buffer\.detached === true \|\| \(\2\.buffer\.detached === undefined && \2\.buffer !== wasm\.memory\.buffer\)\) {/;

for (let i = 0; i < inputFile.length; ++i) {
    let line = inputFile[i];
    inputFile[i] = line.replace(regex, replacer).replace(dataViewRegex, replacer);
}

fs.writeFile(
    './rust/pkg/cardano_serialization_lib_bg.js',
    inputFile.join('\n'),
    (err) => {
        if (err != null) {
            console.log(`err writing file: ${err}`)
        }
    }
);
