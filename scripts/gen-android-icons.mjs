import { Resvg } from '../ui/node_modules/@resvg/resvg-js/index.js';
import { writeFileSync, mkdirSync, readFileSync } from 'fs';
import { join } from 'path';

const SCRIPT_DIR = import.meta.dirname;
const ROOT = join(SCRIPT_DIR, '..');
const SOURCE_DIR = join(ROOT, 'crates/desktop/icons/source');
const OUT_DIR = join(ROOT, 'crates/desktop/gen/android/app/src/main/res');

const iconSvg = readFileSync(join(SOURCE_DIR, 'icon.svg'), 'utf8');
const foregroundSvg = readFileSync(join(SOURCE_DIR, 'android-foreground.svg'), 'utf8');
const monochromeSvg = readFileSync(join(SOURCE_DIR, 'android-monochrome.svg'), 'utf8');

const MIPMAPS = {
  'mipmap-mdpi': 48,
  'mipmap-hdpi': 72,
  'mipmap-xhdpi': 96,
  'mipmap-xxhdpi': 144,
  'mipmap-xxxhdpi': 192,
};

function render(svg, size) {
  const resvg = new Resvg(svg, {
    fitTo: { mode: 'width', value: size },
    background: 'transparent',
  });
  return resvg.render().asPng();
}

for (const dir of Object.keys(MIPMAPS)) {
  mkdirSync(join(OUT_DIR, dir), { recursive: true });
}

for (const [dir, size] of Object.entries(MIPMAPS)) {
  for (const [name, svg] of [
    ['ic_launcher.png', iconSvg],
    ['ic_launcher_round.png', iconSvg],
    ['ic_launcher_foreground.png', foregroundSvg],
    ['ic_launcher_monochrome.png', monochromeSvg],
  ]) {
    const png = render(svg, size);
    writeFileSync(join(OUT_DIR, dir, name), png);
  }
  console.log(`wrote ${dir}/ (4 icons @${size}px)`);
}

const bgXml = `<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="ic_launcher_background">#f2f3ef</color>
</resources>
`;
writeFileSync(join(OUT_DIR, 'values', 'ic_launcher_background.xml'), bgXml);
console.log('wrote values/ic_launcher_background.xml');
console.log('All Android icons regenerated.');