#!/usr/bin/env bash
set -euo pipefail

TMP="/data/data/com.termux/files/usr/tmp/opencode"
SRC="crates/desktop/icons/source"
OUT="crates/desktop/icons"
AND="crates/desktop/icons/android"

mkdir -p "$TMP"

rsvg-convert -w 32  -h 32   "$SRC/icon.svg" -o "$OUT/32x32.png"
rsvg-convert -w 64  -h 64   "$SRC/icon.svg" -o "$OUT/64x64.png"
rsvg-convert -w 128 -h 128  "$SRC/icon.svg" -o "$OUT/128x128.png"
rsvg-convert -w 256 -h 256  "$SRC/icon.svg" -o "$OUT/128x128@2x.png"
rsvg-convert -w 512 -h 512  "$SRC/icon.svg" -o "$OUT/icon.png"
rsvg-convert -w 30  -h 30   "$SRC/icon.svg" -o "$OUT/Square30x30Logo.png"
rsvg-convert -w 44  -h 44   "$SRC/icon.svg" -o "$OUT/Square44x44Logo.png"
rsvg-convert -w 71  -h 71   "$SRC/icon.svg" -o "$OUT/Square71x71Logo.png"
rsvg-convert -w 89  -h 89   "$SRC/icon.svg" -o "$OUT/Square89x89Logo.png"
rsvg-convert -w 107 -h 107  "$SRC/icon.svg" -o "$OUT/Square107x107Logo.png"
rsvg-convert -w 142 -h 142  "$SRC/icon.svg" -o "$OUT/Square142x142Logo.png"
rsvg-convert -w 150 -h 150  "$SRC/icon.svg" -o "$OUT/Square150x150Logo.png"
rsvg-convert -w 284 -h 284  "$SRC/icon.svg" -o "$OUT/Square284x284Logo.png"
rsvg-convert -w 310 -h 310  "$SRC/icon.svg" -o "$OUT/Square310x310Logo.png"
rsvg-convert -w 50  -h 50   "$SRC/icon.svg" -o "$OUT/StoreLogo.png"

rsvg-convert -w 20   -h 20   "$SRC/icon.svg" -o "$OUT/ios/AppIcon-20x20@1x.png"
rsvg-convert -w 40   -h 40   "$SRC/icon.svg" -o "$OUT/ios/AppIcon-20x20@2x.png"
rsvg-convert -w 60   -h 60   "$SRC/icon.svg" -o "$OUT/ios/AppIcon-20x20@3x.png"
rsvg-convert -w 29   -h 29   "$SRC/icon.svg" -o "$OUT/ios/AppIcon-29x29@1x.png"
rsvg-convert -w 58   -h 58   "$SRC/icon.svg" -o "$OUT/ios/AppIcon-29x29@2x.png"
rsvg-convert -w 87   -h 87   "$SRC/icon.svg" -o "$OUT/ios/AppIcon-29x29@3x.png"
rsvg-convert -w 40   -h 40   "$SRC/icon.svg" -o "$OUT/ios/AppIcon-40x40@1x.png"
rsvg-convert -w 80   -h 80   "$SRC/icon.svg" -o "$OUT/ios/AppIcon-40x40@2x.png"
rsvg-convert -w 120  -h 120  "$SRC/icon.svg" -o "$OUT/ios/AppIcon-40x40@3x.png"
rsvg-convert -w 120  -h 120  "$SRC/icon.svg" -o "$OUT/ios/AppIcon-60x60@2x.png"
rsvg-convert -w 180  -h 180  "$SRC/icon.svg" -o "$OUT/ios/AppIcon-60x60@3x.png"
rsvg-convert -w 76   -h 76   "$SRC/icon.svg" -o "$OUT/ios/AppIcon-76x76@1x.png"
rsvg-convert -w 152  -h 152  "$SRC/icon.svg" -o "$OUT/ios/AppIcon-76x76@2x.png"
rsvg-convert -w 167  -h 167  "$SRC/icon.svg" -o "$OUT/ios/AppIcon-83.5x83.5@2x.png"
rsvg-convert -w 1024 -h 1024 "$SRC/icon.svg" -o "$OUT/ios/AppIcon-512@2x.png"

magick convert "$OUT/128x128@2x.png" \
  -define icon:auto-resize=256,128,64,48,32,24,16 \
  "$OUT/icon.ico"

cp "$SRC/icon.svg" ui/static/favicon.svg

python3 - "$SRC/icon.svg" "$OUT/icon.icns" <<'PYICNS'
import struct, subprocess, sys, tempfile
from pathlib import Path
src, dest = sys.argv[1], sys.argv[2]
tmp = Path(tempfile.mkdtemp(prefix='icns-'))
elements = [('icp4', 16), ('icp5', 32), ('icp6', 64),
            ('ic07', 128), ('ic08', 256), ('ic09', 512), ('ic10', 1024),
            ('ic11', 32), ('ic12', 64), ('ic13', 256), ('ic14', 512)]
chunks = []
for typ, px in elements:
    out = tmp / f'{typ}.png'
    subprocess.run(['rsvg-convert', '-w', str(px), '-h', str(px), src, '-o', str(out)], check=True)
    data = out.read_bytes()
    chunks.append(typ.encode('ascii') + struct.pack('>I', len(data) + 8) + data)
total = 8 + sum(len(c) for c in chunks)
Path(dest).write_bytes(b'icns' + struct.pack('>I', total) + b''.join(chunks))
PYICNS

for pair in "mdpi 48 108" "hdpi 72 162" "xhdpi 96 216" "xxhdpi 144 324" "xxxhdpi 192 432"; do
  set -- $pair
  den="$1"; icon_px="$2"; fg_px="$3"
  mdir="$AND/mipmap-$den"
  mkdir -p "$mdir"
  rsvg-convert -w "$icon_px" -h "$icon_px" "$SRC/icon.svg" -o "$mdir/ic_launcher.png"
  cp "$mdir/ic_launcher.png" "$mdir/ic_launcher_round.png"
  rsvg-convert -w "$fg_px" -h "$fg_px" "$SRC/android-foreground.svg" -o "$mdir/ic_launcher_foreground.png"
  rsvg-convert -w "$fg_px" -h "$fg_px" "$SRC/android-monochrome.svg" -o "$mdir/ic_launcher_monochrome.png"
done

echo "All icons generated"