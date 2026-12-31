// Optional maintainer tool. Normal builds consume the checked-in assets.
// With sharp 0.34.5 installed, pass the folder with the original 3/4/5/6/66.gif.
// To rebuild just one clip, append its number, e.g. node encode-clips.cjs <dir> 66
// KMA1: little-endian frame count, then (duration ms, JPEG length, JPEG) per frame.
const sharp = require('sharp');
const fs = require('node:fs');
const path = require('node:path');
const src = process.argv[2];
const dest = path.join(__dirname, 'media');

// Sample on a uniform time axis rather than dropping every nth frame.
// Slow clips and pauses keep the original timing. Never shorten a loop.
function timeline(delay, fps) {
    const times = delay.map(d => Math.max(20, d));
    const total = times.reduce((a, b) => a + b, 0);
    const count = Math.min(times.length, Math.round(total * fps / 1000));
    if (count === times.length) return times.map((ms, i) => ({i, ms}));
    const result = [];
    let i = 0, end = times[0], start = 0;
    for (let j = 0; j < count; ++j) {
        const next = Math.round((j + 1) * total / count);
        while (end <= (start + next) / 2 && i + 1 < times.length) end += times[++i];
        const previous = result[result.length - 1];
        if (previous && previous.i === i) previous.ms += next - start;
        else result.push({i, ms: next - start});
        start = next;
    }
    return result;
}

async function encode(id, outputWidth, quality) {
    const gif = sharp(path.join(src, id + '.gif'), { animated: true });
    const { width, pageHeight: height, pages, delay } = await gif.metadata();
    const { data, info } = await gif.ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    if (info.height !== pages * height || delay.length !== pages || pages < 2 || pages > 1000)
        throw Error('Invalid frame data');
    for (let i = 3; i < data.length; i += 4)
        if (data[i] !== 255) throw Error('Cannot encode transparent frames as JPEG');
    const header = Buffer.alloc(8);
    header.write('KMA1');
    const samples = timeline(delay, 24);
    header.writeUInt32LE(samples.length, 4);
    const parts = [header];
    const stride = width * height * 4;
    for (const { i, ms } of samples) {
        const { data: rgb, info: size } = await sharp(data.subarray(i * stride, (i + 1) * stride),
            { raw: { width, height, channels: 4 } })
            .removeAlpha().resize({ width: outputWidth }).raw().toBuffer({ resolveWithObject: true });
        const jpeg = await sharp(rgb, { raw: { width: size.width, height: size.height, channels: 3 } })
            .jpeg({ quality, chromaSubsampling: '4:2:0', mozjpeg: true }).toBuffer();
        if (jpeg.length > 65536 || ms > 10000) throw Error('Frame outside player limits');
        const meta = Buffer.alloc(8);
        meta.writeUInt32LE(ms, 0);
        meta.writeUInt32LE(jpeg.length, 4);
        parts.push(meta, jpeg);
    }
    const blob = Buffer.concat(parts);
    fs.writeFileSync(path.join(dest, id + '.kma'), blob);
    console.log(id, pages, samples.length, blob.length);
}

(async () => {
    if (!src) throw Error('Specify the original GIF folder');
    const only = process.argv[3];
    if (only && !['3', '4', '5', '6', '66'].includes(only)) throw Error('Unknown clip number');
    if (!only || only === '3') await encode(3, 204, 77);
    if (!only || only === '4') await encode(4, 280, 78);
    // This dithered clip is already smaller and sharper with its original palette.
    if (!only || only === '5') fs.copyFileSync(path.join(src, '5.gif'), path.join(dest, '5.gif'));
    if (!only || only === '6') await encode(6, 226, 77);
    // Keep all 112 original frame delays of the 20 fps clip.
    if (!only || only === '66') await encode(66, 280, 78);
})();
