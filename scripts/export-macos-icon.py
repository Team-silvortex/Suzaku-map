#!/usr/bin/env python3
"""Compile both macOS bundles' shared ICNS from the project's SVGs.

Run with system Python, PyGObject, librsvg and Pycairo. These are maintainer
tools only. Use --check with the same renderer versions for a byte comparison.
"""
import argparse
from io import BytesIO
from pathlib import Path
from struct import pack

import cairo
import gi

gi.require_version("Rsvg", "2.0")
from gi.repository import Rsvg


ICONS = Path(__file__).resolve().parents[1] / "src/assets/icons"
# ICNS tags encode both point size and scale. Render each pixel size once.
SLOTS = (
    (b"icp4", 16), (b"ic11", 32),     # 16 pt, 1x and 2x
    (b"icp5", 32), (b"ic12", 64),     # 32 pt
    (b"ic07", 128), (b"ic13", 256),   # 128 pt
    (b"ic08", 256), (b"ic14", 512),   # 256 pt
    (b"ic09", 512), (b"ic10", 1024),  # 512 pt
)


def render(handle, size):
    surface = cairo.ImageSurface(cairo.FORMAT_ARGB32, size, size)
    viewport = Rsvg.Rectangle()
    viewport.width = viewport.height = size
    if not handle.render_document(cairo.Context(surface), viewport):
        raise ValueError(f"SVG rendering failed at {size} px")
    png = BytesIO()
    surface.write_to_png(png)
    return png.getvalue()


def chunk(tag, data):
    return pack(">4sI", tag, len(data) + 8) + data


def compile_icon(directory):
    small = Rsvg.Handle.new_from_data((directory / "suzaku-small.svg").read_bytes())
    full = Rsvg.Handle.new_from_data((directory / "suzaku-bird.svg").read_bytes())
    sizes = {size for _, size in SLOTS}
    images = {size: render(small if size <= 32 else full, size) for size in sizes}
    entries = [chunk(tag, images[size]) for tag, size in SLOTS]
    contents = chunk(b"TOC ", b"".join(entry[:8] for entry in entries))
    return chunk(b"icns", contents + b"".join(entries))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--icons", type=Path, default=ICONS, help="SVG source and ICNS output directory")
    parser.add_argument("--check", action="store_true", help="compare the compiled icon without writing")
    args = parser.parse_args()
    target = args.icons / "SuzakuPanel.icns"
    data = compile_icon(args.icons)
    if args.check:
        if not target.is_file() or target.read_bytes() != data:
            parser.exit(1, "SuzakuPanel.icns is missing or differs from the compiled SVGs.\n")
    else:
        target.write_bytes(data)
    print(f"{target.name}: {len(SLOTS)} representations, {len(data)} bytes")


if __name__ == "__main__":
    main()
