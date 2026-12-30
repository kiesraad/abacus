#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.12"
# dependencies = ["fonttools==4.63.0", "brotli==1.2.0"]
# ///
"""Add the Teletex characters missing from DM Sans: Ĉ ĉ Ĝ ĝ Ĥ ĥ Ĵ ĵ Ŝ ŝ ĸ ŉ Ŧ ŧ

Also adds U+FFFD, which filter_input.rs substitutes for unsupported characters, and an empty
soft hyphen (U+00AD), so that filter_input.rs keeps it.

Usage: ./add_teletex_glyphs.py IN OUT

IN is an original DM Sans 4.004 file (static or variable, .ttf or .woff2), see modifications.md
for the source.

In a variable font, each glyph is built at every master and the differences are stored in gvar.
"""
import math
import sys
from copy import deepcopy
from itertools import product

from fontTools.pens.ttGlyphPen import TTGlyphPointPen
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables._g_l_y_f import GlyphCoordinates, flagOverlapSimple
from fontTools.ttLib.tables.TupleVariation import TupleVariation
from fontTools.varLib.hvar import add_HVAR
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools.varLib.models import VariationModel, piecewiseLinearMap

CIRCUMFLEX = {
    "Ĉ": "C", "ĉ": "c", "Ĝ": "G", "ĝ": "g", "Ĥ": "H", "ĥ": "h",
    "Ĵ": "J", "ĵ": "uni0237", "Ŝ": "S", "ŝ": "s",
}
# New glyph -> glyph to copy the kerning from. The italics kern accented letters less tightly than
# plain ones, so use an accented letter if there is one.
KERNING = {
    "Ccircumflex": "Ccaron", "ccircumflex": "ccaron", "Gcircumflex": "Gbreve", "gcircumflex": "gbreve",
    "Hcircumflex": "H", "hcircumflex": "h", "Jcircumflex": "J", "jcircumflex": "j",
    "Scircumflex": "Scaron", "scircumflex": "scaron",
}
ADDED = [*CIRCUMFLEX, "ĸ", "ŉ", "Ŧ", "ŧ", "\u00ad", "\ufffd"]


def outline(font, name):
    """Return the contours of a glyph as lists of (x, y, on_curve)."""
    coords, ends, flags = font["glyf"][name].getCoordinates(font["glyf"])
    contours, start = [], 0
    for end in ends:
        contours.append([(x, y, f & 1) for (x, y), f in zip(coords[start:end + 1], flags[start:end + 1])])
        start = end + 1
    return contours


def bar(x_min, x_max, y_centre, thickness, slant):
    dy = thickness / 2
    dx = dy * slant
    y0, y1 = y_centre - dy, y_centre + dy
    return [(x_min - dx, y0, 1), (x_min + dx, y1, 1), (x_max + dx, y1, 1), (x_max - dx, y0, 1)]


def gpos_subtables(font, feature_tag):
    gpos = font["GPOS"].table
    lookups = {i for f in gpos.FeatureList.FeatureRecord if f.FeatureTag == feature_tag for i in f.Feature.LookupListIndex}
    for index in sorted(lookups):
        for table in gpos.LookupList.Lookup[index].SubTable:
            yield getattr(table, "ExtSubTable", table)


def mark_position(font, base, mark_name):
    """Return the offset of an accent on a base glyph from GPOS mark-to-base, or None."""
    for table in gpos_subtables(font, "mark"):
        if table.LookupType != 4 or mark_name not in table.MarkCoverage.glyphs or base not in table.BaseCoverage.glyphs:
            continue
        mark = table.MarkArray.MarkRecord[table.MarkCoverage.glyphs.index(mark_name)]
        anchor = table.BaseArray.BaseRecord[table.BaseCoverage.glyphs.index(base)].BaseAnchor[mark.Class]
        if anchor:
            return anchor.XCoordinate - mark.MarkAnchor.XCoordinate, anchor.YCoordinate - mark.MarkAnchor.YCoordinate
    return None


def build_teletex(font):
    """Build the new glyphs for a static font: name -> (codepoint, kind, data, advance width)."""
    glyf, hmtx = font["glyf"], font["hmtx"]
    slant = math.tan(math.radians(-font["post"].italicAngle))

    result = {}
    for char, base in CIRCUMFLEX.items():
        mark_name = "uni0302.case" if char.isupper() else "uni0302"
        position = mark_position(font, base, mark_name)
        if position is None:  # no anchor
            b = glyf[base]
            centre = (b.xMin + b.xMax) / 2
            if base == "J":  # centre on the stem, which is as wide as an I (the italics have an anchor)
                centre = b.xMax - (glyf["I"].xMax - glyf["I"].xMin) / 2
            elif base == "uni0237":  # centre on the dot of the j
                dot = max(outline(font, "j"), key=lambda contour: min(y for _, y, _ in contour))
                centre = (min(x for x, _, _ in dot) + max(x for x, _, _ in dot)) / 2
            mark = glyf[mark_name]
            position = centre - (mark.xMin + mark.xMax) / 2, 0
        name = ("j" if base == "uni0237" else base) + "circumflex"
        result[name] = ord(char), "composite", [(base, 0, 0), (mark_name, *position)], hmtx[base][0]

    quote = hmtx["quoteright"][0]
    result["napostrophe"] = ord("ŉ"), "composite", [("quoteright", 0, 0), ("n", quote, 0)], quote + hmtx["n"][0]

    x_height = glyf["x"].yMax
    thickness = 0.8 * (glyf["hyphen"].yMax - glyf["hyphen"].yMin)
    t = glyf["T"]
    width = t.xMax - t.xMin
    result["Tbar"] = ord("Ŧ"), "outline", outline(font, "T") + [
        bar(t.xMin + 0.14 * width, t.xMax - 0.14 * width, 0.5 * t.yMax, thickness, slant)], hmtx["T"][0]
    t = glyf["t"]
    result["tbar"] = ord("ŧ"), "outline", outline(font, "t") + [
        bar(t.xMin, t.xMax, 0.52 * x_height, thickness, slant)], hmtx["t"][0]

    top = glyf["k"].yMax  # kra is a k with its ascender lowered to x-height
    kra = [[(x - (y - x_height) * slant, x_height, on) if y > top - 2 else (x, y, on) for x, y, on in contour]
           for contour in outline(font, "k")]
    result["kgreenlandic"] = ord("ĸ"), "outline", kra, hmtx["k"][0]

    result["uni00AD"] = 0x00AD, "outline", [], 0
    result["uniFFFD"] = 0xFFFD, "outline", outline(font, ".notdef"), hmtx[".notdef"][0]
    return result


def make_glyph(glyf, kind, data):
    pen = TTGlyphPointPen(glyf)
    if kind == "composite":
        for name, x, y in data:
            pen.addComponent(name, (1, 0, 0, 1, round(x), round(y)))
        return pen.glyph()
    for contour in data:
        pen.beginPath()
        for x, y, on in contour:
            pen.addPoint((round(x), round(y)), "line" if on else None)
        pen.endPath()
    glyph = pen.glyph()
    if data:
        glyph.flags[0] |= flagOverlapSimple
    return glyph


def positions(kind, data, advance):
    """Return the points or component offsets, followed by the four phantom points, as in gvar."""
    points = [(x, y) for _, x, y in data] if kind == "composite" else [(x, y) for c in data for x, y, _ in c]
    return GlyphCoordinates([(round(x), round(y)) for x, y in points] + [(0, 0), (round(advance), 0), (0, 0), (0, 0)])


def copy_kerning(font):
    """Copy kerning to the new glyphs, as first and second glyph of a pair.

    Coverage and pair records must be sorted by glyph ID. The new glyphs come last in the font, in
    the order of KERNING, so appending is enough.
    """
    for table in gpos_subtables(font, "kern"):
        assert table.LookupType == 2, "only pair kerning is supported"
        covered = table.Coverage.glyphs
        if table.Format == 1:
            for pair_set in table.PairSet:
                records = {record.SecondGlyph: record for record in pair_set.PairValueRecord}
                for name, source in KERNING.items():
                    if source in records:
                        record = deepcopy(records[source])
                        record.SecondGlyph = name
                        pair_set.PairValueRecord.append(record)
            table.PairSet += [deepcopy(table.PairSet[covered.index(s)]) for s in KERNING.values() if s in covered]
        else:
            for classes in (table.ClassDef1.classDefs, table.ClassDef2.classDefs):
                classes.update({name: classes[source] for name, source in KERNING.items() if source in classes})
        covered += [name for name, source in KERNING.items() if source in covered]


def install(font, default, masters=None, model=None):
    glyf = font["glyf"]
    for name, (codepoint, kind, data, advance) in default.items():
        glyph = make_glyph(glyf, kind, data)
        glyf[name] = glyph
        glyph.recalcBounds(glyf)
        font["hmtx"][name] = (round(advance), getattr(glyph, "xMin", 0))
        for table in font["cmap"].tables:
            if table.isUnicode():
                table.cmap[codepoint] = name
        font["GDEF"].table.GlyphClassDef.classDefs[name] = 1
        if masters:
            values = [positions(*m[name][1:]) for m in masters]
            assert len({len(v) for v in values}) == 1, name
            font["gvar"].variations[name] = [
                TupleVariation(support, delta)
                for delta, support in zip(*model.getDeltasAndSupports(values, round=round)) if support
            ]
    if masters:
        add_HVAR(font)
    copy_kerning(font)


def master_locations(font):
    """Return the normalised coordinates of the masters, based on the peaks in gvar."""
    peaks = {axis.axisTag: {0.0} for axis in font["fvar"].axes}
    for variations in font["gvar"].variations.values():
        for v in variations:
            for tag, (_, peak, _) in v.axes.items():
                peaks[tag].add(peak)
    return [dict(zip(peaks, values)) for values in product(*(sorted(p) for p in peaks.values()))]


def to_user(font, location):
    """Convert normalised coordinates to weight and optical size."""
    result = {}
    for axis in font["fvar"].axes:
        segments = font["avar"].segments[axis.axisTag]
        value = location[axis.axisTag]
        value = piecewiseLinearMap(value, {v: k for k, v in segments.items()})
        low, default, high = axis.minValue, axis.defaultValue, axis.maxValue
        result[axis.axisTag] = default + value * ((high - default) if value > 0 else (default - low))
    return result


def main(source, target):
    font = TTFont(source, recalcTimestamp=False)
    present = [char for char in ADDED if ord(char) in font.getBestCmap()]
    if present:
        sys.exit(f"{source} already contains {' '.join(f'U+{ord(char):04X}' for char in present)}")

    default = build_teletex(font)
    if "fvar" in font:
        locations = master_locations(font)
        model = VariationModel(locations, [axis.axisTag for axis in font["fvar"].axes])
        masters = [build_teletex(instantiateVariableFont(font, to_user(font, location))) for location in locations]
        install(font, default, masters, model)
    else:
        install(font, default)
    font.save(target)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(*sys.argv[1:])
