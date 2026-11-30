"""Real ENOSPC and permission/lock failures, confined to a new disposable volume."""
import argparse,contextlib,hashlib,os,pathlib,shutil,subprocess,tempfile
from test_git import app
@contextlib.contextmanager
def limited_volume(root):
    mount=root/'limited';mount.mkdir()
    if os.name=='nt':
        image=root/'synthetic-limits.vhd';script=root/'diskpart.txt'
        def diskpart(lines):
            script.write_text('\n'.join(lines)+'\n',encoding='ascii')
            result=subprocess.run(['diskpart','/s',str(script)],capture_output=True,timeout=90)
            assert result.returncode==0,('Disposable VHD setup/cleanup failed',result.stdout.decode(errors='replace')[-2000:])
        try:
            diskpart([f'create vdisk file="{image}" maximum=32 type=fixed',f'select vdisk file="{image}"','attach vdisk','create partition primary','format fs=ntfs label=RS-LIMITS quick',f'assign mount="{mount}"'])
            assert shutil.disk_usage(mount).total<=64*1024*1024,'Refuse to fill a host volume: disposable VHD did not mount'
            yield mount
        finally:
            if image.exists():diskpart([f'select vdisk file="{image}"','detach vdisk'])
    else:
        subprocess.run(['sudo','mount','-t','tmpfs','-o',f'size=8m,mode=0700,uid={os.getuid()},gid={os.getgid()}','none',str(mount)],check=True,timeout=30)
        try:
            assert shutil.disk_usage(mount).total<=8*1024*1024,'Refuse to fill a host volume: disposable tmpfs did not mount'
            yield mount
        finally:subprocess.run(['sudo','umount',str(mount)],check=True,timeout=30)
parser=argparse.ArgumentParser();parser.add_argument('binary',type=pathlib.Path);args=parser.parse_args();binary=args.binary.resolve()
with tempfile.TemporaryDirectory(prefix='rs-storage-limits-') as temporary:
    root=pathlib.Path(temporary);small=root/'baseline';small.write_bytes(os.urandom(1024*1024));large=root/'large';large.write_bytes(os.urandom(2*1024*1024))
    with limited_volume(root) as mount:
        vault=mount/'vault';app(binary,'vault','init',vault);app(binary,'vault','put',vault,'preserved',small)
        catalog=vault/'data/catalog.age';before=catalog.read_bytes();objects={p.name for p in (vault/'data/objects').iterdir()}
        filler=mount/'reserved-space'
        with filler.open('wb',buffering=0) as stream:
            remaining=max(0,shutil.disk_usage(mount).free-128*1024)
            while remaining:
                amount=min(1024*1024,remaining)
                try:stream.write(b'\0'*amount);remaining-=amount
                except OSError as error:
                    assert error.errno==28 or getattr(error,'winerror',None) in (39,112),error
                    break
            os.fsync(stream.fileno())
        assert shutil.disk_usage(mount).free<256*1024,'Disposable volume did not reach the tested limit'
        app(binary,'vault','put',vault,'must-not-publish',large,ok=False)
        assert catalog.read_bytes()==before and {p.name for p in (vault/'data/objects').iterdir()}==objects,'Failed write changed committed state or left staging'
        backup=mount/'must-not-publish.rsbackup';app(binary,'vault','backup',vault,backup,ok=False);assert not backup.exists()
        filler.unlink();app(binary,'vault','verify',vault)
        if os.name=='nt':
            import msvcrt
            with catalog.open('r+b') as handle:
                msvcrt.locking(handle.fileno(),msvcrt.LK_NBLCK,1)
                try:app(binary,'vault','put',vault,'must-not-publish',small,ok=False)
                finally:handle.seek(0);msvcrt.locking(handle.fileno(),msvcrt.LK_UNLCK,1)
        else:
            directory=vault/'data/objects';permissions=directory.stat().st_mode;directory.chmod(0o500)
            try:app(binary,'vault','put',vault,'must-not-publish',small,ok=False)
            finally:directory.chmod(permissions)
        assert catalog.read_bytes()==before and {p.name for p in (vault/'data/objects').iterdir()}==objects
        exported=root/'exported';app(binary,'vault','export',vault,'preserved',exported,'--plaintext');assert hashlib.sha256(exported.read_bytes()).digest()==hashlib.sha256(small.read_bytes()).digest()
        app(binary,'vault','put',vault,'after-space-recovered',small);app(binary,'vault','verify',vault)
print('Real limited-volume ENOSPC, backup non-publication, permission/lock refusal and recovery passed.')
