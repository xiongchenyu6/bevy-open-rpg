import json
import tempfile
import unittest
from pathlib import Path
from generate_web_manifest import generate, resource_group

class ManifestTest(unittest.TestCase):
    def test_actual_runtime_chapter_partition(self):
        self.assertEqual(resource_group('assets/actors/hero.png'), 'common')
        for chapter in range(2, 8):
            self.assertEqual(resource_group(f'assets/ui/anim/chapter{chapter}_sheet.png'), f'chapter{chapter}')
            self.assertEqual(resource_group(f'assets/ui/chapter{chapter}_art.png'), f'chapter{chapter}')

    def test_only_what_the_title_shows_is_downloaded_before_the_game_starts(self):
        for path in ('fonts/body.ttf', 'shaders/vista.wgsl', 'ui/ink/name.webp', 'ui/paper/seal.webp'):
            self.assertEqual(resource_group('assets/' + path), 'core')
        for path in ('shaders/place.wgsl', 'ui/ink/namesake.webp', 'ui/paper/scroll.webp', 'ui/ending/love.webp'):
            self.assertEqual(resource_group('assets/' + path), 'common')

    def test_the_game_fetches_the_one_painting_of_the_title_that_fits_the_screen(self):
        self.assertEqual(resource_group('assets/ui/title/wide.webp'), 'common')
        self.assertEqual(resource_group('assets/ui/title/tall.webp'), 'common')

    def test_one_changed_file_retains_all_other_addresses(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'index.html').write_text('launcher')
            (root / 'engine.wasm').write_bytes(b'engine')
            (root / 'art.png').write_bytes(b'art-v1')
            template = Path(__file__).parent / 'sw-template.js'
            first = generate(root, 'first', template)
            (root / 'art.png').write_bytes(b'art-v2')
            second = generate(root, 'second', template)
            a = {f['path']: f['url'] for f in first['files']}
            b = {f['path']: f['url'] for f in second['files']}
            self.assertEqual([p for p in a if a[p] != b[p]], ['art.png'])
            self.assertNotEqual(first['version'], second['version'])
            self.assertEqual(second['version'], generate(root, 'different-git-revision', template)['version'])
            for f in second['files']:
                self.assertEqual((root / f['url']).read_bytes(), (root / f['path']).read_bytes())

if __name__ == '__main__':
    unittest.main()
