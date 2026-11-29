"""Recreate full-coverage static Noto faces and the existing Makudon Lucide paths.

Design-time only: fontTools 4.67.0. No fonts are downloaded at application runtime.
"""
from pathlib import Path
import argparse
import hashlib
import io
import json
import shutil
import xml.etree.ElementTree as ET
import zlib

import fontTools
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

parser = argparse.ArgumentParser()
parser.add_argument('--makudon', type=Path, required=True)
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
source = args.makudon / 'app/src/main/res/font/noto_sans_sc.ttf'
font_dir = root / 'assets/fonts'
ui_dir = root / 'assets/ui'
font_dir.mkdir(exist_ok=True)
ui_dir.mkdir(exist_ok=True)
records = {}
for label, weight in [('regular', 400), ('medium', 500)]:
    font = TTFont(source, recalcTimestamp=False)
    static = instantiateVariableFont(font, {'wght': weight}, inplace=True, updateFontNames=True)
    data = io.BytesIO()
    static.save(data, reorderTables=True)
    raw = data.getvalue()
    packed = zlib.compress(raw, 9)
    output = font_dir / f'noto-sans-sc-{label}.ttf.zlib'
    output.write_bytes(packed)
    records[label] = {'weight': weight, 'bytes': len(raw), 'compressed_bytes': len(packed), 'sha256': hashlib.sha256(raw).hexdigest()}
for license_name in ['notosanssc-OFL.txt', 'lucide-LICENSE.txt']:
    shutil.copyfile(args.makudon / 'docs/licenses' / license_name, root / 'docs/licenses' / license_name)
icons = {'folder': 'ic_folder', 'folder-open': 'ic_folder_open', 'folder-plus': 'ic_folder_plus', 'file-text': 'ic_file_text', 'file-plus': 'ic_file_plus_2', 'image': 'ic_image', 'settings': 'ic_settings_2', 'check': 'ic_check', 'close': 'ic_x', 'search': 'ic_search', 'chevron-right': 'ic_chevron_right', 'chevron-down': 'ic_chevron_down', 'back': 'ic_arrow_left', 'history': 'ic_clock'}
ns = '{http://schemas.android.com/apk/res/android}'
icon_records = {}
for name, filename in icons.items():
    path = args.makudon / 'app/src/main/res/drawable' / f'{filename}.xml'
    if not path.exists():
        if name == 'history':
            continue
        raise FileNotFoundError(path)
    vector = ET.parse(path).getroot()
    svg = ET.Element('svg', {'xmlns':'http://www.w3.org/2000/svg', 'viewBox':'0 0 24 24', 'fill':'none'})
    for node in vector:
        assert node.tag == 'path'
        ET.SubElement(svg, 'path', {'d':node.attrib[ns+'pathData'], 'fill':'none', 'stroke':'currentColor', 'stroke-width':node.attrib.get(ns+'strokeWidth','2'), 'stroke-linecap':'round', 'stroke-linejoin':'round'})
    output = ui_dir / f'{name}.svg'
    ET.indent(svg)
    output.write_bytes(ET.tostring(svg, encoding='utf-8') + b'\n')
    icon_records[name] = hashlib.sha256(path.read_bytes()).hexdigest()
(font_dir / 'provenance.json').write_text(json.dumps({'family':'Noto Sans SC', 'source_sha256':hashlib.sha256(source.read_bytes()).hexdigest(), 'fonttools':fontTools.__version__, 'coverage':'Full original cmap; no character subset', 'format':'Static TrueType, zlib compressed for embedding', 'faces':records}, indent=2)+'\n', encoding='utf-8')
(ui_dir / 'provenance.json').write_text(json.dumps({'source':'Makudon Android Lucide vector paths', 'icons':icon_records}, indent=2)+'\n',encoding='utf-8')
print(json.dumps(records))
