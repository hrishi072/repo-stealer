"""Native diagnostics and supported Unicode/path/permission edges on actual encrypted storage."""
import argparse,json,os,pathlib,shutil,subprocess,tempfile
from test_git import app,fixture,inventory,encrypted_files,git
def restore_scenarios(work):
    """Rejected outer workspace and accepted direct-child workspace for the same target."""
    nested=work/'nested'
    destination=nested/('unicode-café-'+('x'*35)+'.git')
    return [(work,destination,False),(nested,destination,True)]

def report(*args,env=None,ready=False):
    result=subprocess.run([str(binary),'readiness',*map(str,args)],capture_output=True,env=env,timeout=45);data=json.loads(result.stdout)
    assert data['captureReady']==ready and (result.returncode==0)==ready,(data,result.stderr)
    assert 'SHA256:' not in result.stdout.decode() and 'SSH_AUTH_SOCK' not in result.stdout.decode()
    return data
def main():
    global binary
    parser=argparse.ArgumentParser();parser.add_argument('binary',type=pathlib.Path);args=parser.parse_args();binary=args.binary.resolve()
    with tempfile.TemporaryDirectory(prefix='rs-readiness-') as temporary:
        root=pathlib.Path(temporary);plain=root/'plain';plain.mkdir()
        assert any(check['code']=='workspace_not_selected' for check in report()['checks'])
        assert any(check['code']=='workspace_not_verified' for check in report('--work-root',plain)['checks'])
        poisoned=dict(os.environ,PATH=str(plain),GIT_TRACE='1',GIT_CONFIG_COUNT='1',GIT_CONFIG_KEY_0='alias.version',GIT_CONFIG_VALUE_0='!echo synthetic-secret')
        missing=report(env=poisoned);assert next(c for c in missing['checks'] if c['id']=='git')['code']=='git_unavailable'
        assert 'synthetic-secret' not in json.dumps(missing)
        parent=pathlib.Path(os.environ.get('RS_ENCRYPTED_PARENT',tempfile.gettempdir()))
        with tempfile.TemporaryDirectory(prefix='rs-ready-encrypted-',dir=parent) as encrypted:
            work=pathlib.Path(encrypted)/'work';app(binary,'workspace','init',work)
            valid=report('--work-root',work,ready=True);assert valid['availableBytes']>0 and str(work) not in json.dumps(valid)
            source=fixture(root/'source café 日本');(source/'naïve-日本.txt').write_text('Synthetic Unicode file\n',encoding='utf-8');git(source,'add','.');git(source,'commit','-m','Unicode file');vault=root/'vault';app(binary,'vault','init',vault)
            app(binary,'git','capture',vault,'unicode source',source,'--work-root',work)
            # Keep the complete destination below classic Windows MAX_PATH while
            # exercising several long components and non-ASCII metadata.
            app(binary,'workspace','init',work/'nested')
            for workspace,destination,accepted in restore_scenarios(work):
                app(binary,'git','restore',vault,'unicode source',destination,'--work-root',workspace,ok=accepted)
                if accepted:assert inventory(source)==inventory(destination)
                else:assert not destination.exists()
            if os.name=='nt':
                import msvcrt
                locked=source/'.git/HEAD'
                with locked.open('r+b') as handle:
                    msvcrt.locking(handle.fileno(),msvcrt.LK_NBLCK,1)
                    try:app(binary,'git','capture',vault,'locked-source',source,'--work-root',work,ok=False)
                    finally:handle.seek(0);msvcrt.locking(handle.fileno(),msvcrt.LK_UNLCK,1)
                assert b'locked-source\t' not in app(binary,'vault','list',vault).stdout
            else:
                # Non-root fixture: an encrypted volume with no write permission
                # must fail the same empty-file inheritance probe used by capture.
                before=work.stat().st_mode;work.chmod(0o500)
                try:assert any(c['code']=='workspace_not_verified' for c in report('--work-root',work)['checks'])
                finally:work.chmod(before)
            assert not list(work.glob('.rs-git-*'))
            encrypted_files(work)
    print('Native readiness, missing tools, Unicode/nested paths, access refusal and staging cleanup passed.')

if __name__=='__main__':main()
