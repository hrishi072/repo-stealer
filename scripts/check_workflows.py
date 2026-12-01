"""Pinned, checksum-verified actionlint on Linux/Windows; no global tool install."""
import hashlib,io,json,os,pathlib,platform,subprocess,tarfile,urllib.request,zipfile
ROOT=pathlib.Path(__file__).resolve().parents[1]
VERSION='1.7.12'
ASSETS={
 'linux':('actionlint_1.7.12_linux_amd64.tar.gz','8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8'),
 'win32':('actionlint_1.7.12_windows_amd64.zip','6e7241b51e6817ea6a047693d8e6fed13b31819c9a0dd6c5a726e1592d22f6e9'),
}
def actionlint():
 import sys
 if sys.platform not in ASSETS or platform.machine().lower() not in ('x86_64','amd64'):raise RuntimeError('Workflow checks support Linux/Windows x86_64; use CI on another host.')
 asset,expected=ASSETS[sys.platform];name='actionlint.exe' if os.name=='nt' else 'actionlint';directory=ROOT/'.dev-tools/actionlint'/VERSION/sys.platform;binary=directory/name;receipt=directory/'verified.json'
 if binary.is_file() and receipt.is_file():
  data=json.loads(receipt.read_text());actual=hashlib.sha256(binary.read_bytes()).hexdigest()
  if data=={'archiveSha256':expected,'binarySha256':actual}:return binary
 url=f'https://github.com/rhysd/actionlint/releases/download/v{VERSION}/{asset}'
 with urllib.request.urlopen(url,timeout=30) as response:archive=response.read(32*1024*1024+1)
 if len(archive)>32*1024*1024 or hashlib.sha256(archive).hexdigest()!=expected:raise RuntimeError('Workflow checker checksum mismatch')
 if asset.endswith('.zip'):
  with zipfile.ZipFile(io.BytesIO(archive)) as source:payload=source.read(name)
 else:
  with tarfile.open(fileobj=io.BytesIO(archive),mode='r:gz') as source:
   member=source.getmember(name)
   if not member.isfile():raise RuntimeError('Invalid checker archive member')
   payload=source.extractfile(member).read(20*1024*1024+1)
 if len(payload)>20*1024*1024:raise RuntimeError('Workflow checker exceeds limit')
 directory.mkdir(parents=True,exist_ok=True);temporary=binary.with_suffix('.installing');temporary.write_bytes(payload);temporary.chmod(0o755);os.replace(temporary,binary)
 receipt.write_text(json.dumps({'archiveSha256':expected,'binarySha256':hashlib.sha256(payload).hexdigest()}))
 return binary
if __name__=='__main__':
 subprocess.run([str(actionlint()),'-shellcheck=','-pyflakes=',*map(str,sorted((ROOT/'.github/workflows').glob('*.yml')))],cwd=ROOT,check=True)
