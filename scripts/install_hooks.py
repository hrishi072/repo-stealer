"""Install the tracked repository hook without changing identity/signing settings."""
import pathlib,subprocess
root=pathlib.Path(__file__).resolve().parents[1]
configured=subprocess.run(['git','config','--get','core.hooksPath'],cwd=root,capture_output=True,text=True).stdout.strip()
if configured and configured!='.githooks':raise SystemExit('Existing custom hooks found; preserve/chain them before installing .githooks.')
subprocess.run(['git','config','--local','core.hooksPath','.githooks'],cwd=root,check=True)
print('Installed .githooks/pre-push. Sign commits before pushing; checks run against the clean pushed tree.')
