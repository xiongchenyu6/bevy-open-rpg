#!/usr/bin/env python3
"""Seal the deployed runtime files into a reproducible service-worker manifest."""
import argparse
import hashlib
import json
from pathlib import Path

TOKEN = '/* BUILD_MANIFEST */ null'
EXCLUDED = {'sw.js', 'asset-manifest.json', 'build.json', 'release-index.json', '.nojekyll'}


TOOLS = Path(__file__).parent
# what the title screen shows: files and folders under assets/; the game reads the same list
TITLE = tuple(f'assets/{line}' for line in (TOOLS / 'title_assets.txt').read_text().split())
# one painting for each shape of screen: the game asks for the one it needs, so nobody waits for the other
PAINTINGS = 'assets/ui/title/'
# what only some chapters show: "2,7 people/monk.glb"
CHAPTERS = {f'assets/{path}': [f'chapter{n}' for n in chapters.split(',')]
            for chapters, path in map(str.split, (TOOLS / 'chapter_files.txt').read_text().splitlines())}


def resource_groups(path: str):
    """When a file is loaded: core before the title, common before the first chapter, a chapter's own before it begins; nobody waits for sound."""
    if path.startswith(PAINTINGS):
        return ['common']
    if not path.startswith('assets/') or any(path == file or path.startswith(file + '/') for file in TITLE):
        return ['core']
    if path.startswith('assets/sound/'):
        return ['sound']
    if path.endswith(('.txt', '.md', '.json')):
        return ['optional']
    return CHAPTERS.get(path, ['common'])


def generate(root: Path, revision: str, template: Path):
    files = []
    for path in sorted(root.rglob('*')):
        if not path.is_file():
            continue
        relative = path.relative_to(root).as_posix()
        if relative in EXCLUDED or relative.startswith(('_resources/', '_releases/')):
            continue
        data = path.read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        url = f'_resources/{digest}/{path.name}'
        entry = {'path': relative, 'sha256': digest, 'bytes': len(data),
                 'groups': resource_groups(relative), 'url': url}
        immutable = root / url
        immutable.parent.mkdir(parents=True, exist_ok=True)
        immutable.write_bytes(data)
        if relative.endswith('.wasm'):
            entry['encoding'] = 'raw'
        elif relative.endswith('.wasm.gz'):
            entry['encoding'] = 'gzip'
        files.append(entry)
    if not any(f['path'] == 'index.html' for f in files):
        raise ValueError('index.html is required')
    source = template.read_text()
    canonical = json.dumps({'files': files, 'worker': hashlib.sha256(source.encode()).hexdigest()}, sort_keys=True, separators=(',', ':'))
    manifest = {'version': hashlib.sha256(canonical.encode()).hexdigest(),
                'revision': revision, 'files': files}
    if source.count(TOKEN) != 1:
        raise ValueError('SW template must contain exactly one manifest placeholder')
    serialized = json.dumps(manifest, separators=(',', ':'))
    (root / 'asset-manifest.json').write_text(serialized + '\n')
    (root / '_releases').mkdir(exist_ok=True)
    (root / '_releases' / (manifest['version'] + '.json')).write_text(serialized + '\n')
    (root / 'sw.js').write_text(source.replace(TOKEN, serialized))
    return manifest


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path)
    parser.add_argument('--revision', required=True)
    parser.add_argument('--template', type=Path, default=Path('web/sw.js'))
    args = parser.parse_args()
    generate(args.root, args.revision, args.template)
