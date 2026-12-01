"""Release packages cannot substitute for missing CLI or desktop assets."""
import hashlib,json,pathlib,sys,tempfile,unittest
from unittest.mock import patch
sys.path.insert(0,str(pathlib.Path(__file__).resolve().parents[1]))
from release_checksums import expected_assets,write_checksums,release_version
VERSION='0.1.0-alpha.9'

class ReleaseAssets(unittest.TestCase):
    def setUp(self):
        self.temporary=tempfile.TemporaryDirectory(prefix='rs-release-contract-')
        self.addCleanup(self.temporary.cleanup)
        self.root=pathlib.Path(self.temporary.name)
        for name in expected_assets(VERSION):(self.root/name).write_bytes(('fixture '+name).encode())

    def test_tag_and_all_desktop_versions_are_checked(self):
        desktop=self.root/'apps/desktop';(desktop/'src-tauri').mkdir(parents=True)
        (desktop/'package.json').write_text(json.dumps({'version':VERSION}))
        (desktop/'package-lock.json').write_text(json.dumps({'version':VERSION,'packages':{'':{'version':VERSION}}}))
        (desktop/'src-tauri/tauri.conf.json').write_text(json.dumps({'version':VERSION}))
        def metadata(version):return json.dumps({'workspace_members':['member'],'packages':[{'id':'member','version':version},{'id':'dependency','version':'9.9.9'}]})
        with patch('release_checksums.subprocess.check_output',return_value=metadata(VERSION)):
            self.assertEqual(release_version(self.root,'v'+VERSION),VERSION)
            with self.assertRaisesRegex(ValueError,'Tag and Cargo'):release_version(self.root,'v0.1.0-alpha.8')
            (desktop/'package-lock.json').write_text(json.dumps({'version':VERSION,'packages':{'':{'version':'wrong'}}}))
            with self.assertRaisesRegex(ValueError,'npm/lock/Tauri'):release_version(self.root,'v'+VERSION)
        with patch('release_checksums.subprocess.check_output',side_effect=[metadata(VERSION),metadata('0.1.0-alpha.8')]):
            with self.assertRaisesRegex(ValueError,'Cargo package versions'):release_version(self.root,'v'+VERSION)

    def test_exact_ten_packages_and_repeatable_manifest(self):
        self.assertEqual(len(expected_assets(VERSION)),10)
        write_checksums(self.root,VERSION)
        first=(self.root/'SHA256SUMS').read_bytes()
        write_checksums(self.root,VERSION)
        self.assertEqual(first,(self.root/'SHA256SUMS').read_bytes())
        for line in first.decode().splitlines():
            digest,name=line.split('  ')
            self.assertEqual(digest,hashlib.sha256((self.root/name).read_bytes()).hexdigest())

    def test_every_package_is_required(self):
        for name in expected_assets(VERSION):
            with self.subTest(name=name):
                path=self.root/name;content=path.read_bytes();path.unlink()
                with self.assertRaisesRegex(ValueError,'missing='):write_checksums(self.root,VERSION)
                self.assertFalse((self.root/'SHA256SUMS').exists())
                path.write_bytes(content)

    def test_extra_or_wrong_version_package_is_rejected(self):
        for name in ('repo-stealer-desktop-0.1.0-alpha.8-linux-x86_64.deb','unexpected.txt'):
            path=self.root/name;path.write_bytes(b'old')
            with self.assertRaisesRegex(ValueError,'unexpected='):write_checksums(self.root,VERSION)
            path.unlink()

    def test_empty_directory_and_link_are_rejected(self):
        path=self.root/'repo-stealer-windows-x86_64.exe';path.write_bytes(b'')
        with self.assertRaisesRegex(ValueError,'nonempty regular'):write_checksums(self.root,VERSION)
        path.unlink();path.mkdir()
        with self.assertRaisesRegex(ValueError,'nonempty regular'):write_checksums(self.root,VERSION)
        path.rmdir()
        try:path.symlink_to(next(p for p in self.root.iterdir() if p.is_file()))
        except OSError:return # Windows may lack symlink privilege; other checks remain mandatory.
        with self.assertRaisesRegex(ValueError,'nonempty regular'):write_checksums(self.root,VERSION)

if __name__=='__main__':unittest.main()
