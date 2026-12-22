import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import sharp from "sharp";
import { gameClassIds, prestigeTiers } from "../src/components/game/model.ts";

const check = process.argv.includes("--check");
const media = "public/media";
const ink = "#04212b";

// Keep the runtime assets self-contained, including every layer of a crest.
const files = await readdir(media, { recursive: true });
const views = ["aurora", "corsaria", "serena", "solmar"];
assert.deepEqual((await readdir(`${media}/landing`)).sort(), views.map(name => `${name}.webp`));
for (const name of views) {
  const scene = await sharp(`${media}/landing/${name}.webp`).metadata();
  assert.equal(scene.format, "webp");
  assert.equal(scene.width, 1920);
  assert.equal(scene.height, 1080);
}
for (const file of files.filter(path => path.endsWith(".svg"))) {
  const svg = await readFile(`${media}/${file}`, "utf8");
  assert.doesNotMatch(svg, /<(?:image|script|foreignObject)\b|href="(?!#)/i, file);
  for (const [, id] of svg.matchAll(/(?:url\(#|href="#)([\w-]+)/g)) {
    assert(svg.includes(`id="${id}"`), `${file}: missing #${id}`);
  }
  await sharp(Buffer.from(svg)).resize(128).png().toBuffer();
}
const tiers = prestigeTiers.map(tier => tier.id);
assert.equal(gameClassIds.length, 9);
assert.equal(tiers.length, 11);

// The frame is centred at (200,186). The level plate covers the bottom
// of the circle, leaving a visible area centred slightly higher, at y=180.
for (const id of gameClassIds) {
  const alpha = await sharp(`${media}/classes/${id}.svg`).extractChannel("alpha").raw().toBuffer();
  let left = 400, top = 400, right = 0, bottom = 0;
  for (const [i, opacity] of alpha.entries()) {
    if (opacity < 128) continue;
    const x = i % 400, y = Math.floor(i / 400);
    assert(Math.hypot(x - 200, y - 186) < 132, `${id}: touches the inner ring`);
    left = Math.min(left, x);
    top = Math.min(top, y);
    right = Math.max(right, x);
    bottom = Math.max(bottom, y);
  }
  assert(bottom < 290, `${id}: overlaps the level plate`);
  assert(Math.abs((left + right) / 2 - 200) <= 6, `${id}: off centre horizontally`);
  assert(Math.abs((top + bottom) / 2 - 180) <= 6, `${id}: off centre vertically`);
}

for (const [folder, names] of [["classes", gameClassIds], ["prestige", [...tiers, "selected", "plaque"]]]) {
  for (const name of names) {
    const svg = await readFile(`${media}/${folder}/${name}.svg`, "utf8");
    assert.match(svg, /viewBox="0 0 400 400"/, name);
  }
}

async function save(image, target) {
  if (check) {
    const actual = await sharp(target).metadata();
    const expected = await sharp(await image.toBuffer()).metadata();
    assert.equal(actual.width, expected.width, target);
    assert.equal(actual.height, expected.height, target);
  } else {
    await image.toFile(target);
  }
}

const seal = `${media}/branding/seal.svg`;
for (const [name, size, scale] of [
  ["tab", 48, 1], ["touch", 180, .9], ["app", 192, .9], ["app", 512, .9], ["safe", 512, .72],
]) {
  if (name === "tab") {
    await save(sharp(`${media}/branding/t.svg`).resize(size).png(), `public/icons/tab-${size}.png`);
    continue;
  }
  const badge = await sharp(seal).resize(Math.round(size * scale)).png().toBuffer();
  const image = sharp({ create: { width: size, height: size, channels: 3, background: ink } });
  await save(image.composite([{ input: badge }]).png(), `public/icons/${name}-${size}.png`);
}

const title = await sharp(`${media}/branding/toph.svg`).resize(790).png().toBuffer();
const view = sharp(`${media}/landing/solmar.webp`).resize(1200, 630).modulate({ brightness: .64 });
await save(view.composite([{ input: title }]).jpeg({ quality: 92 }), `${media}/social/solmar.jpg`);
