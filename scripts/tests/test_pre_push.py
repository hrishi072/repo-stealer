"""Fail-closed guards: failed suites stop, dirty/wrong trees never authorize a push."""
import os,pathlib,shutil,subprocess,sys,tempfile,unittest
from unittest.mock import patch
sys.path.insert(0,str(pathlib.Path(__file__).resolve().parents[1]))
import pre_push

class PrePush(unittest.TestCase):
    @unittest.skipUnless(shutil.which('ssh-keygen') and shutil.which('git'),'Git/OpenSSH required')
    def test_actual_signed_and_unsigned_commits(self):
        with tempfile.TemporaryDirectory(prefix='rs-hook-signature-') as temporary:
            root=pathlib.Path(temporary);key=root/'fixture-key';repo=root/'repo';repo.mkdir()
            env={k:v for k,v in os.environ.items() if not k.startswith('GIT_')}
            env.update(GIT_CONFIG_NOSYSTEM='1',GIT_CONFIG_GLOBAL=os.devnull)
            def git(*args):return subprocess.check_output(['git','-C',str(repo),*args],env=env,text=True).strip()
            subprocess.run(['ssh-keygen','-t','ed25519','-N','','-f',str(key)],env=env,capture_output=True,check=True)
            allowed=root/'allowed';allowed.write_text('fixture@example.invalid '+key.with_suffix('.pub').read_text())
            git('init','--quiet')
            for name,value in [('user.name','Fixture'),('user.email','fixture@example.invalid'),('gpg.format','ssh'),('user.signingkey',str(key)),('gpg.ssh.allowedSignersFile',str(allowed)),('core.hooksPath',str(root/'no-hooks'))]:git('config',name,value)
            git('commit','-S','--allow-empty','-m','signed fixture')
            signed=git('rev-parse','HEAD')
            with patch.object(pre_push,'ROOT',repo),patch.dict(os.environ,env,clear=True):
                self.assertEqual(pre_push.source_state('local '+signed+' remote '+'0'*40),git('rev-parse','HEAD^{tree}'))
                git('-c','commit.gpgsign=false','commit','--allow-empty','-m','unsigned fixture')
                with self.assertRaises(subprocess.CalledProcessError):pre_push.source_state('local '+git('rev-parse','HEAD')+' remote '+'0'*40)

    def test_failed_suite_stops_later_checks(self):
        calls=[]
        def fail(command):
            calls.append(command)
            raise subprocess.CalledProcessError(1,command)
        with self.assertRaises(subprocess.CalledProcessError):pre_push.validate([['test'],['build']],fail)
        self.assertEqual(calls,[['test']])

    def test_invalid_reference_input_is_rejected_before_skipping(self):
        with patch('sys.stdin') as stream:
            stream.read.return_value='malformed input'
            with self.assertRaisesRegex(RuntimeError,'reference'):pre_push.main()

    def test_deletions_require_no_build(self):
        with patch('sys.stdin') as stream,patch.object(pre_push,'source_state') as state:
            stream.read.return_value='refs/heads/old '+'0'*40+' refs/heads/old '+'a'*40
            pre_push.main();state.assert_not_called()

    def test_dirty_tree_is_rejected(self):
        with patch.object(pre_push,'output',return_value=' M source.rs'):
            with self.assertRaisesRegex(RuntimeError,'Commit or stash'):pre_push.source_state('local abc remote def')

    def test_wrong_tree_is_rejected(self):
        with patch.object(pre_push,'output',side_effect=['','current','commit','abc','different']):
            with self.assertRaisesRegex(RuntimeError,'target tree'):pre_push.source_state('local abc remote def')

    def test_source_changed_during_checks_cannot_write_receipt(self):
        with patch('sys.stdin') as stream,patch.object(pre_push,'source_state',side_effect=['tree','changed']),patch.object(pre_push,'output',return_value='tool'),patch.object(pre_push,'validate'),patch.object(pathlib.Path,'read_text',side_effect=OSError),patch.object(pathlib.Path,'write_text') as write,patch.dict(os.environ,{},clear=True):
            stream.read.return_value='local abc remote def'
            with self.assertRaisesRegex(RuntimeError,'changed during validation'):pre_push.main()
            write.assert_not_called()

    def test_failed_checks_cannot_write_success_receipt(self):
        with patch('sys.stdin') as stream,patch.object(pre_push,'source_state',return_value='tree'),patch.object(pre_push,'output',return_value='tool'),patch.object(pre_push,'validate',side_effect=RuntimeError('suite failed')),patch.object(pathlib.Path,'read_text',side_effect=OSError),patch.object(pathlib.Path,'write_text') as write:
            stream.read.return_value='local abc remote def'
            with self.assertRaisesRegex(RuntimeError,'suite failed'):pre_push.main()
            write.assert_not_called()

if __name__=='__main__':unittest.main()
