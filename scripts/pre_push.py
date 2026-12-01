"""Fail-closed pre-push validation. Checks the exact clean tree being pushed."""
import hashlib,json,os,pathlib,platform,subprocess,sys
ROOT=pathlib.Path(__file__).resolve().parents[1]
SCHEMA=1

def output(args):return subprocess.check_output(args,cwd=ROOT,text=True).strip()
def run(args):
 print('Checking:', ' '.join(map(str,args)),flush=True)
 subprocess.run(list(map(str,args)),cwd=ROOT,check=True)
def parse_refs(refs):
 rows=[line.split() for line in refs.splitlines() if line.strip()]
 if any(len(row)!=4 for row in rows):raise RuntimeError('Invalid Git pre-push reference input')
 return rows

def source_state(refs):
 if output(['git','status','--porcelain','--untracked-files=normal']):raise RuntimeError('Commit or stash changes first: checks must match the pushed tree.')
 tree=output(['git','rev-parse','HEAD^{tree}'])
 for parts in parse_refs(refs):
  _,local,_,remote=parts
  if set(local)=={'0'}:continue
  kind=output(['git','cat-file','-t',local])
  if kind=='tag':run(['git','verify-tag','--raw',local])
  commit=output(['git','rev-parse',local+'^{commit}'])
  if output(['git','rev-parse',commit+'^{tree}'])!=tree:raise RuntimeError('Checkout the target tree before pushing another revision.')
  revisions=output(['git','rev-list',commit,'--not','--remotes']).splitlines()
  for revision in revisions or [commit]:run(['git','verify-commit',revision])
 return tree

def steps():
 npm='npm.cmd' if os.name=='nt' else 'npm'
 return [
  [sys.executable,'scripts/check_workflows.py'],
  [sys.executable,'-m','unittest','discover','-s','scripts/tests','-v'],
  ['cargo','fmt','--all','--','--check'],
  ['cargo','fmt','--manifest-path','apps/desktop/src-tauri/Cargo.toml','--','--check'],
  ['cargo','clippy','--workspace','--all-targets','--locked','--','-D','warnings'],
  ['cargo','test','--workspace','--release','--locked','--','--test-threads=1'],
  [npm,'--prefix','apps/desktop','run','build'],
  [npm,'--prefix','apps/desktop','test'],
 ]
def validate(commands,runner=run):
 for command in commands:runner(command)
def main():
 refs=sys.stdin.read()
 rows=parse_refs(refs)
 if not rows or all(set(row[1])=={'0'} for row in rows):return
 tree=source_state(refs)
 versions=[output([tool,'--version']) for tool in ('git','cargo','rustc','node',('npm.cmd' if os.name=='nt' else 'npm'))]
 key=hashlib.sha256(json.dumps([SCHEMA,tree,sys.version,platform.platform(),versions,os.environ.get('RS_ENCRYPTED_PARENT')]).encode()).hexdigest()
 cache=pathlib.Path(output(['git','rev-parse','--git-path','repo-stealer-prepush.json']))
 if not cache.is_absolute():cache=ROOT/cache
 try:
  if json.loads(cache.read_text())=={'key':key,'passed':True}:print('Pre-push checks already passed for this exact tree and toolchain.');return
 except (OSError,ValueError):pass
 # Parse every maintained Python fixture without creating bytecode in the tree.
 for file in (ROOT/'scripts').rglob('*.py'):compile(file.read_bytes(),str(file),'exec')
 validate(steps())
 parent=os.environ.get('RS_ENCRYPTED_PARENT')
 if parent:
  run(['cargo','build','--release','--locked','-p','repo-stealer-cli'])
  binary=ROOT/'target/release'/('repo-stealer.exe' if os.name=='nt' else 'repo-stealer')
  run([sys.executable,'scripts/test_readiness.py',binary])
 else:print('Native encrypted-workspace/Windows/RPM gates remain required in CI; no local encryption bypass is used.')
 if source_state(refs)!=tree:raise RuntimeError('Source tree changed during validation; rerun checks.')
 cache.write_text(json.dumps({'key':key,'passed':True}))
 print('Pre-push validation passed. Signed push may proceed.')
if __name__=='__main__':
 try:main()
 except (RuntimeError,subprocess.CalledProcessError,OSError,ValueError) as error:
  print('Push blocked:',error,file=sys.stderr);sys.exit(1)
