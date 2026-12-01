"""Fail closed unless the complete, version-consistent desktop/CLI release is present."""
import hashlib
import json
import os
import pathlib
import subprocess


def expected_assets(version):
    base, _, suffix = version.partition('-')
    rpm_release = '0.' + suffix if suffix else '1'
    return {
        f'repo-stealer-{base}-{rpm_release}.x86_64.rpm',
        f'repo-stealer-{version}-amd64.deb',
        f'repo-stealer-{version}-linux-x86_64.tar.gz',
        f'repo-stealer-{version}-windows-x86_64.zip',
        f'repo-stealer-{version}-x86_64.AppImage',
        'repo-stealer-windows-x86_64.exe',
        *(f'repo-stealer-desktop-{version}-linux-x86_64{ext}' for ext in ('.deb', '.rpm', '.AppImage')),
        f'repo-stealer-desktop-{version}-windows-x86_64-setup.exe',
    }


def write_checksums(directory, version):
    directory = pathlib.Path(directory)
    paths = {p.name: p for p in directory.iterdir() if p.name != 'SHA256SUMS'}
    expected = expected_assets(version)
    if set(paths) != expected:
        raise ValueError(f'Release assets differ: missing={sorted(expected-set(paths))}, unexpected={sorted(set(paths)-expected)}')
    for path in paths.values():
        if path.is_symlink() or not path.is_file() or path.stat().st_size == 0:
            raise ValueError(f'Release asset must be a nonempty regular file: {path.name}')
    lines = []
    for name, path in sorted(paths.items()):
        digest = hashlib.sha256()
        with path.open('rb') as stream:
            for chunk in iter(lambda: stream.read(1024*1024), b''):
                digest.update(chunk)
        lines.append(f'{digest.hexdigest()}  {name}\n')
    target = directory/'SHA256SUMS'
    if target.is_symlink() or (target.exists() and not target.is_file()):
        raise ValueError('SHA256SUMS must be a regular output file')
    target.write_text(''.join(lines), encoding='utf-8')


def release_version(root, tag):
    versions = set()
    for manifest in ('Cargo.toml', 'apps/desktop/src-tauri/Cargo.toml'):
        metadata = json.loads(subprocess.check_output(['cargo', 'metadata', '--manifest-path', str(root/manifest), '--no-deps', '--format-version', '1', '--locked'], cwd=root))
        members = set(metadata['workspace_members'])
        versions.update(p['version'] for p in metadata['packages'] if p['id'] in members)
    if len(versions) != 1:
        raise ValueError('Root/desktop Cargo package versions differ')
    version = versions.pop()
    if tag != 'v'+version:
        raise ValueError('Tag and Cargo version differ')
    desktop = root/'apps/desktop'
    package = json.loads((desktop/'package.json').read_text())
    lock = json.loads((desktop/'package-lock.json').read_text())
    tauri = json.loads((desktop/'src-tauri/tauri.conf.json').read_text())
    if any(v != version for v in (package['version'], lock['version'], lock['packages']['']['version'], tauri['version'])):
        raise ValueError('Desktop npm/lock/Tauri versions differ')
    return version


if __name__ == '__main__':
    root = pathlib.Path(__file__).resolve().parents[1]
    write_checksums(root/'dist', release_version(root, os.environ['RELEASE_TAG']))
