#!/usr/bin/env python3
"""Génère le fond d'écran et les citations de PSP-OS pour le firmware.

    gen-lockscreen.py assets/wallpaper.png assets/quotes.txt sortie.h [code_points.h]

- le fond d'écran est réduit à 160x120 (RGB565, 38 Ko de flash) ; le firmware
  l'agrandit x2 en lissant, pour remplir l'écran 320x240 ;
- une citation par ligne de quotes.txt ; les lettres accentuées sont écrites
  « lettre + accent combinant » parce que la police de la NumWorks n'a pas de
  lettres accentuées toutes faites (c'est pour ça que le menu écrit
  « Parame\\u0300tres »).

Utilise pypng, déjà installé dans l'environnement de compilation.
"""
import re
import sys
import unicodedata

import png

W, H = 160, 120


def wallpaper(path):
    width, height, rows, _ = png.Reader(filename=path).asRGB8()
    px = [list(r) for r in rows]
    out = []
    for y in range(H):
        y0, y1 = y * height // H, max((y + 1) * height // H, y * height // H + 1)
        for x in range(W):
            x0, x1 = x * width // W, max((x + 1) * width // W, x * width // W + 1)
            n = (y1 - y0) * (x1 - x0)
            r = g = b = 0
            for yy in range(y0, y1):
                row = px[yy]
                for xx in range(x0, x1):
                    r += row[3 * xx]
                    g += row[3 * xx + 1]
                    b += row[3 * xx + 2]
            r, g, b = r // n, g // n, b // n
            out.append((r >> 3) << 11 | (g >> 2) << 5 | b >> 3)
    return out


def quotes(path, code_points):
    lines = []
    for raw in open(path, encoding="utf-8").read().splitlines():
        text = unicodedata.normalize("NFD", raw.strip().replace("’", "'"))
        if not text:
            continue
        bad = sorted({c for c in text if code_points and ord(c) not in code_points})
        if bad:
            sys.exit(f"Caractère absent de la police de la calculatrice {bad} dans : {raw}")
        lines.append(text)
    if not lines:
        sys.exit("quotes.txt est vide")
    return lines


def main():
    png_path, quotes_path, out_path = sys.argv[1:4]
    code_points = None
    if len(sys.argv) > 4:
        code_points = {int(m, 16) for m in re.findall(r"^\s*0x([0-9a-f]+),", open(sys.argv[4]).read(), re.M)}
    pixels = wallpaper(png_path)
    lines = quotes(quotes_path, code_points)
    with open(out_path, "w", encoding="utf-8") as f:
        f.write("// Généré par scripts/gen-lockscreen.py : ne pas modifier.\n#pragma once\n#include <stdint.h>\n\n")
        f.write(f"namespace PSPLock {{\n\nconstexpr int k_wallpaperWidth = {W};\nconstexpr int k_wallpaperHeight = {H};\n")
        f.write("// RGB565, ligne par ligne\nconstexpr uint16_t k_wallpaper[k_wallpaperWidth * k_wallpaperHeight] = {\n")
        for i in range(0, len(pixels), W):
            f.write("    " + ",".join(f"0x{p:04x}" for p in pixels[i:i + W]) + ",\n")
        f.write("};\n\n")
        f.write(f"constexpr int k_numberOfQuotes = {len(lines)};\nconstexpr const char* k_quotes[k_numberOfQuotes] = {{\n")
        for q in lines:
            f.write('    "' + q.replace("\\", "\\\\").replace('"', '\\"') + '",\n')
        f.write("};\n\n}  // namespace PSPLock\n")
    print(f"{len(lines)} citations, fond d'écran {W}x{H} -> {out_path}")


if __name__ == "__main__":
    main()
