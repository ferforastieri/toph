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
assert.equal(gameClassIds.length, 8);
assert.equal(tiers.length, 11);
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
  const badge = await sharp(seal).resize(Math.round(size * scale)).png().toBuffer();
  const image = sharp({ create: { width: size, height: size, channels: 3, background: ink } });
  await save(image.composite([{ input: badge }]).png(), `public/icons/${name}-${size}.png`);
}

const title = await sharp(`${media}/branding/toph.svg`).resize(790).png().toBuffer();
const view = sharp(`${media}/landing/solmar.webp`).resize(1200, 630).modulate({ brightness: .64 });
await save(view.composite([{ input: title }]).jpeg({ quality: 92 }), `${media}/social/solmar.jpg`);
