"""Real encrypted profile/queue records, Git captures and same-key recovery."""
import argparse,json,os,pathlib,signal,subprocess,tempfile,time
from test_git import PASSWORD,app,fixture,inventory,encrypted_files
from test_remote import HTTPSFixture,TOKEN,USERNAME

def apply(binary,vault,request,work=None,ok=True):
    args=[str(binary),'workflows','apply',str(vault),'--secrets-stdin']
    if work:args+=['--work-root',str(work)]
    result=subprocess.run(args,input=json.dumps({'vault_passphrase':PASSWORD.decode().strip(),'request':request}).encode(),capture_output=True,timeout=180)
    assert (result.returncode==0)==ok,(request['kind'],result.returncode,result.stdout,result.stderr)
    return json.loads(result.stdout) if result.returncode==0 else result

def read(binary,vault,command,*args):
    result=subprocess.run([str(binary),'workflows',command,str(vault),*map(str,args),'--password-stdin'],input=PASSWORD,capture_output=True,timeout=60)
    assert result.returncode==0,(result.stdout,result.stderr)
    return json.loads(result.stdout)

def draft(name,source,mode='local',profile=None):
    return {'name':name,'source':{'mode':mode,'location':str(source)},'includeLfs':False,'profile':profile,'previousAttempt':None}
def run_inputs(view):
    return [{'attemptId':item['attemptId'],'reviewed':item['draft'],'username':None,'token':None,'caFile':None,'privateKey':None,'hostKey':None,'hostConfirmed':False} for item in view['record']['data']['data']['items'] if item['state']=='pending']
def normalized_inventory(path):
    refs,head,objects=inventory(path)
    return {'refs':[v.decode() for v in refs],'head':head.decode().strip(),'objects':[v.decode() for v in objects]}

def interrupted(binary,vault,root,label='Interrupted synthetic queue'):
    view=apply(binary,vault,{'kind':'create_queue','label':label,'items':[draft('uncertain-publication','opaque-source-on-another-computer'),draft('not-started','opaque-source-on-another-computer')],'retryOf':None})
    record=view['record'];record['revision']+=1;record['previousSha256']=view['reference']['sha256'];record['data']['data']['state']='running';record['data']['data']['items'][0]['state']='running'
    path=root/'synthetic-intent.json';path.write_text(json.dumps(record))
    app(binary,'vault','put',vault,f"refresh-queue-{record['id']}-{record['revision']:08}",path)
    return record['id']

def recover(binary,backup,root,work):
    vault=root/'recovered';app(binary,'vault','restore',backup,vault)
    overview=read(binary,vault,'list');assert overview['profiles'] and not overview['unreadable'],overview
    interrupted_rows=[q for q in overview['queues'] if q['state']=='interrupted'];assert len(interrupted_rows)==1,overview
    queued=read(binary,vault,'inspect',interrupted_rows[0]['reference']['id']);q=queued['record']['data']['data'];assert q['items'][0]['state']=='needs_review' and q['items'][0]['snapshot'] is None
    # Runtime workspace is explicit, but an interrupted record still cannot run.
    apply(binary,vault,{'kind':'run_queue','reference':queued['reference'],'inputs':run_inputs(queued)},work,ok=False)
    listing=app(binary,'vault','list',vault).stdout;assert b'uncertain-publication\t' not in listing
    if any(row['state']=='completed' for row in overview['queues']):
        expected_file=root/'expected.json';app(binary,'vault','export',vault,'workflow-expected-inventory',expected_file,'--plaintext')
        expected=json.loads(expected_file.read_text());dest=work/'recovered-workflow.git';app(binary,'git','restore',vault,'workflow-local-first',dest,'--work-root',work);assert normalized_inventory(dest)==expected
        for summary in overview['queues']:
            if summary['state']!='completed':continue
            view=read(binary,vault,'inspect',summary['reference']['id'])
            for item in view['record']['data']['data']['items']:
                assert item['snapshot']['name']==item['draft']['name'] and len(item['snapshot']['id'])==32 and len(item['snapshot']['sha256'])==64
    assert b'uncertain-publication\t' not in app(binary,'vault','list',vault).stdout
    app(binary,'vault','inspect-records',vault);records=[json.loads(line) for line in app(binary,'vault','records',vault).stdout.splitlines()];assert any(r['kind']=='connection_profile' for r in records) and any(r['kind']=='refresh_queue' for r in records)
    encrypted_files(work)

def main():
    parser=argparse.ArgumentParser();parser.add_argument('binary',type=pathlib.Path);parser.add_argument('--fixture-out',type=pathlib.Path);parser.add_argument('--restore-fixture',type=pathlib.Path);parser.add_argument('--write-golden',type=pathlib.Path);args=parser.parse_args();binary=args.binary.resolve()
    parent=pathlib.Path(os.environ.get('RS_ENCRYPTED_PARENT',tempfile.gettempdir()))
    with tempfile.TemporaryDirectory(prefix='rs-workflow-test-') as temporary:
        root=pathlib.Path(temporary)
        if args.write_golden:
            vault=root/'vault';app(binary,'vault','init',vault)
            apply(binary,vault,{'kind':'save_profile','id':None,'expectedRevision':None,'label':'Golden GitLab connection','provider':'gitlab','instance':'https://git.example.invalid/platform'})
            interrupted(binary,vault,root,'Golden interrupted refresh')
            args.write_golden.parent.mkdir(parents=True,exist_ok=True);app(binary,'vault','backup',vault,args.write_golden.resolve());print('Wrote synthetic encrypted workflow schema-1 fixture.');return
        with tempfile.TemporaryDirectory(prefix='rs-workflow-encrypted-',dir=parent) as encrypted:
            work=pathlib.Path(encrypted)/'work';app(binary,'workspace','init',work)
            if args.restore_fixture:recover(binary,args.restore_fixture.resolve(),root,work);print('Cross-OS workflows restored without automatic replay.');return
            vault=root/'vault';app(binary,'vault','init',vault);source=fixture(root/'source');expected=root/'expected.json';expected.write_text(json.dumps(normalized_inventory(source)));app(binary,'vault','put',vault,'workflow-expected-inventory',expected)
            profile=apply(binary,vault,{'kind':'save_profile','id':None,'expectedRevision':None,'label':'Synthetic cloud connection','provider':'github','instance':None})
            edited=apply(binary,vault,{'kind':'save_profile','id':profile['reference']['id'],'expectedRevision':0,'label':'Synthetic edited connection','provider':'github','instance':None});assert edited['reference']['revision']==1
            apply(binary,vault,{'kind':'remove_profile','id':profile['reference']['id'],'expectedRevision':0},ok=False)
            apply(binary,vault,{'kind':'remove_profile','id':profile['reference']['id'],'expectedRevision':1});assert not read(binary,vault,'list')['profiles']
            q=apply(binary,vault,{'kind':'create_queue','label':'Two local captures','items':[draft('workflow-local-first',source),draft('workflow-local-second',source)],'retryOf':None})
            result=apply(binary,vault,{'kind':'run_queue','reference':q['reference'],'inputs':run_inputs(q)},work);assert result['record']['data']['data']['state']=='completed'
            apply(binary,vault,{'kind':'run_queue','reference':q['reference'],'inputs':run_inputs(q)},work,ok=False)
            dest=work/'latest.git';app(binary,'git','restore',vault,'workflow-local-first',dest,'--work-root',work);assert normalized_inventory(dest)==json.loads(expected.read_text())
            failing=apply(binary,vault,{'kind':'create_queue','label':'Stop after failure','items':[draft('failed-source',root/'does-not-exist'),draft('must-not-run',source)],'retryOf':None})
            failed=apply(binary,vault,{'kind':'run_queue','reference':failing['reference'],'inputs':run_inputs(failing)},work,ok=False)
            failed=json.loads(failed.stdout)['record']['data']['data'];assert [item['state'] for item in failed['items']]==['failed','pending']
            with HTTPSFixture(root/'cancel-host') as host:
                slow=host.url.replace('/project.git','/slow.git')
                q=apply(binary,vault,{'kind':'create_queue','label':'Cancel active capture','items':[draft('cancel-current',slow,'https'),draft('cancel-later',source)],'retryOf':None});inputs=run_inputs(q);inputs[0]['caFile']=str(host.certificate)
                body=json.dumps({'vault_passphrase':PASSWORD.decode().strip(),'request':{'kind':'run_queue','reference':q['reference'],'inputs':inputs}}).encode()
                process=subprocess.Popen([str(binary),'workflows','apply',str(vault),'--secrets-stdin','--work-root',str(work)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name=='nt' else 0)
                try:
                    process.stdin.write(body);process.stdin.close();process.stdin=None
                    deadline=time.monotonic()+30
                    while not any('/slow.git/' in path for _,path in host.requests):
                        assert process.poll() is None,'Queue exited before entering the synthetic request'
                        assert time.monotonic()<deadline,'Queue did not reach synthetic source';time.sleep(.02)
                    process.send_signal(signal.CTRL_BREAK_EVENT if os.name=='nt' else signal.SIGINT)
                    output,error=process.communicate(timeout=30);assert process.returncode!=0,(output,error)
                    stopped=json.loads(output)['record']['data']['data'];assert stopped['state']=='stopped' and [i['state'] for i in stopped['items']]==['cancelled','pending'],stopped
                    assert b'cancel-current\t' not in app(binary,'vault','list',vault).stdout
                    assert not list(work.glob('.rs-git-*')),'Cancelled queue left staging behind'
                finally:
                    if process.poll() is None:process.kill();process.wait()
            with HTTPSFixture(root/'source-host') as host:
                p=apply(binary,vault,{'kind':'save_profile','id':None,'expectedRevision':None,'label':'Synthetic private source','provider':'gitlab','instance':host.url.removesuffix('/project.git')})
                d=draft('workflow-private-source',host.url,'https',p['reference']);q=apply(binary,vault,{'kind':'create_queue','label':'Private HTTPS','items':[d],'retryOf':None});inputs=run_inputs(q);inputs[0].update(username=USERNAME,token=TOKEN,caFile=str(host.certificate))
                body=json.dumps(q);assert TOKEN not in body and 'caFile' not in body and 'hostKey' not in body
                apply(binary,vault,{'kind':'run_queue','reference':q['reference'],'inputs':inputs},work)
                raw=read(binary,vault,'inspect',q['reference']['id']);assert TOKEN not in json.dumps(raw)
                # A changed profile rejects its pending queue before traffic.
                d=draft('must-not-contact',host.url,'https',p['reference']);q=apply(binary,vault,{'kind':'create_queue','label':'Stale profile','items':[d],'retryOf':None})
                apply(binary,vault,{'kind':'save_profile','id':p['reference']['id'],'expectedRevision':0,'label':'New source revision','provider':'gitlab','instance':host.url.removesuffix('/project.git')})
                inputs=run_inputs(q);inputs[0].update(username=USERNAME,token=TOKEN,caFile=str(host.certificate));before=len(host.rpc_bodies);apply(binary,vault,{'kind':'run_queue','reference':q['reference'],'inputs':inputs},work,ok=False);assert len(host.rpc_bodies)==before
            interrupted(binary,vault,root)
            for file in (vault/'data').rglob('*'):
                if file.is_file():assert TOKEN.encode() not in file.read_bytes() and b'synthetic cloud connection' not in file.read_bytes()
            backup=args.fixture_out.resolve() if args.fixture_out else root/'workflow.rsbackup';backup.parent.mkdir(parents=True,exist_ok=True);app(binary,'vault','backup',vault,backup)
            recovered_root=root/'offline';recovered_root.mkdir();recover(binary,backup,recovered_root,work)
            print('Encrypted profiles, durable queues, immutable capture results, stale binding refusal and same-key recovery passed.')
if __name__=='__main__':main()
