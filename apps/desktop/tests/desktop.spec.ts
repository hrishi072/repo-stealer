import { expect, test, type Page } from '@playwright/test';
import type { Status, Item } from '../src/api';
import type {WorkflowView,WorkflowRequest,QueueData} from '../src/Workflows';

async function mockDesktop(page: Page, unlocked = false, workspace = false, plan = false, migration = false, platform = 'linux', records?: Item[], failureAt = 0, holdCapture = false) {
  await page.addInitScript(({ unlocked, workspace, plan, migration, platform, records, failureAt, holdCapture }) => {
    const state:Status = { version: '0.1.0-alpha.5', platform, vault: unlocked ? { path: '/synthetic/vault', itemCount: 1, totalBytes: 4096 } : null, workspace: workspace ? { path: '/synthetic/luks/work', encryption: 'LinuxLuks' } : null, busy: false, jobs: [] as unknown[], remoteCapture: true, plan: plan ? {schema:1,observedAt:10,provider:'gitlab',deployment:'self_hosted',instance:'https://git.example/platform/',requestedRepository:'group/sub/repo',sourceName:'history',sourceSha256:'a'.repeat(64),sourceVerification:'authenticated_manifest',actor:{id:1,login:'fixture'},repository:null,policies:[{endpoint:'protected_branches',complete:false,count:0,issue:{code:'access_denied',status:403,retryAfterSeconds:null}}],blockers:[],warnings:['policy_coverage_incomplete_never_assume_unprotected'],apiIssues:[],destinationFingerprint:'b'.repeat(64),destinationHead:null,sourceExcludedRefs:2,destinationExcludedRefs:1,rows:41,counts:{create_candidate:41},executionSupported:false,writeAuthorization:'unproven'} : null };
    state.newMigration=migration ? {id:'1'.repeat(32),expiresAt:Math.floor(Date.now()/1000)+900,provider:'github',instance:'https://github.com/',deployment:'cloud',repository:'fixture/new-private',actor:{id:10,login:'fixture'},sourceName:'history',sourceSha256:'a'.repeat(64),defaultBranch:'main',refCount:5,refs:{'refs/heads/main':'b'.repeat(40)},excludedRefs:2,visibility:'private',automation:'disabled',scopeProof:'classic_repo_workflow'} : null;
    let nextJob=0,captures=0,nextWorkflow=10;
    const profiles:Record<string,WorkflowView>={},queues:Record<string,WorkflowView>={};
    const calls: { command: string; args: unknown }[] = [];
    Object.assign(window, { __desktopTestWorkflows:{profiles,queues}, __desktopTestCalls: calls, __TAURI_INTERNALS__: { invoke: async (command: string, args: unknown) => {
      calls.push({ command, args });
      if (command === 'get_status') return structuredClone(state);
      if(command==='get_workflows'){const {offset,limit}=args as {offset:number;limit:number};return structuredClone({profiles:Object.values(profiles).filter(v=>v.record.data.data),queues:Object.values(queues).slice(offset,offset+limit).map(v=>{const q=v.record.data.data as QueueData;return{reference:v.reference,label:q.label,state:q.state,captured:q.items.filter(i=>i.state==='captured').length,total:q.items.length};}),totalQueues:Object.keys(queues).length,unreadable:[]});}
      if(command==='get_refresh_queue')return structuredClone(queues[(args as {id:string}).id]);
      if (command === 'inspect_ssh_host') return [{algorithm:'ssh-ed25519',key:'synthetic-public-key',fingerprint:'SHA256:synthetic-reviewed-host-key'}];
      if (command === 'get_workspace_setup') return {recommendedImage:'/synthetic/working-storage.rsworkspace',serviceAvailable:true,containerExists:false};
      if (command === 'get_migration_history') {
        const {offset,limit}=args as {offset:number;limit:number};
        return {total:21,items:Array.from({length:Math.min(limit,21-offset)},(_,i)=>({id:(offset+i+1).toString(16).padStart(32,'0'),repository:'fixture/recovered-private',createdAt:1,state:'interrupted_needs_attention'}))};
      }
      if (command === 'get_items') {
        const {query,offset,limit,snapshotsOnly}=args as {query:string;offset:number;limit:number;snapshotsOnly:boolean};
        const all=records??[{ name: '<img src=x onerror="window.untrustedRan=true">', size:4096, sha256:'a'.repeat(64),kind:'git_snapshot',migrationId:null }];
        const found=all.filter(item=>item.name.toLowerCase().includes(query.toLowerCase())&&(!snapshotsOnly||item.kind==='git_snapshot'));
        return {items:found.slice(offset,offset+limit),total:found.length};
      }
      if (command === 'get_plan_rows') { const {offset,limit}=args as {offset:number;limit:number}; return {total:41,rows:Array.from({length:Math.min(limit,41-offset)},(_,n)=>({name:`refs/heads/branch-${offset+n}`,sourceOid:'c'.repeat(40),destinationOid:state.plan?.sourceVerification==='verified_git_object_graph'?'b'.repeat(40):null,change:state.plan?.sourceVerification==='verified_git_object_graph'?'fast_forward_candidate':'create_candidate'}))}; }
      if (command === 'lock_vault') { state.vault = null; state.plan = null; state.newMigration=null;state.migrationResult=null;state.migrationHistory=null;state.workflow=null;state.discovery=null;state.readiness=null; return; }
      if (command === 'start_job') {
        const {action}=args as {action:{kind:string;verifyAncestry?:boolean;planId:string;name:string;repository:string;provider:string;instance:string;request?:WorkflowRequest}};
        if(action.kind!=='check_readiness')state.readiness=null;
        if(action.kind==='prepare_plan'&&action.verifyAncestry&&state.plan){state.plan.sourceVerification='verified_git_object_graph';state.plan.counts={fast_forward_candidate:41};}
        if(action.kind==='check_readiness')state.readiness={schema:1,captureReady:!!state.workspace,availableBytes:state.workspace?1024**3:null,checks:[{id:'git',state:'ready',code:'git_supported',message:'Git 2.48 or newer is available.'},{id:'workspace',state:state.workspace?'ready':'warning',code:state.workspace?'workspace_verified':'workspace_not_selected',message:state.workspace?'Working storage verified.':'Select encrypted working storage.'}]};
        if(action.kind==='workflow'&&action.request){
          const request=action.request,id=++nextJob;
          const view=(data:WorkflowView['record']['data'],old?:WorkflowView):WorkflowView=>{const logical=old?.reference.id??(++nextWorkflow).toString(16).padStart(32,'0'),revision=old?old.reference.revision+1:0;return{reference:{id:logical,revision,sha256:(revision+1).toString(16).padStart(64,'a')},record:{schema:1,id:logical,revision,previousSha256:old?.reference.sha256??null,data}};};
          if(request.kind==='discover'){
            const ref=request.profile,connection=profiles[ref.id];
            state.discovery={profile:ref,result:{provider:'gitlab',instance:connection.record.data.recordType==='connection_profile'?connection.record.data.data!.instance:'',page:request.page,repositories:[{id:String(request.page),path:`fixture/discovered-${request.page}`,httpsUrl:`https://git.example.invalid/platform/fixture/discovered-${request.page}.git`,sshUrl:`git@ssh.example.invalid:fixture/discovered-${request.page}.git`,archived:false,disabled:false}],hasMore:request.page===1,reachedEnd:request.page!==1,issue:null}};
          }
          if(request.kind==='save_profile'){const v=view({recordType:'connection_profile',data:{label:request.label,provider:request.provider,instance:request.instance?request.instance.replace(/\/?$/,'/'):request.provider==='github'?'https://github.com/':'https://gitlab.com/',cloud:!request.instance}},request.id?profiles[request.id]:undefined);profiles[v.reference.id]=v;state.workflow=v;}
          if(request.kind==='remove_profile'){const v=view({recordType:'connection_profile',data:null},profiles[request.id]);profiles[request.id]=v;state.workflow=v;}
          if(request.kind==='create_queue'){const v=view({recordType:'refresh_queue',data:{label:request.label,state:'paused',retryOf:request.retryOf,items:request.items.map((draft,index)=>({attemptId:(index+1).toString(16).padStart(32,'0'),draft,state:'pending',snapshot:null,failure:null}))}});queues[v.reference.id]=v;state.workflow=v;}
          let held=false,failed=false;
          if(request.kind==='run_queue'){const old=queues[request.reference.id],data=structuredClone(old.record.data.data) as QueueData;data.state=holdCapture?'running':failureAt?'needs_review':'completed';held=holdCapture;failed=failureAt>0;
            for(const item of data.items.filter(i=>i.state==='pending')){if(held){item.state='running';break;}if(failed){item.state='failed';item.failure='capture_failed';break;}item.state='captured';item.snapshot={id:'c'.repeat(32),name:item.draft.name,sha256:'d'.repeat(64),size:1};}
            const v=view({recordType:'refresh_queue',data},old);queues[v.reference.id]=v;state.workflow=v;
          }
          state.busy=held;state.jobs=[{id,label:request.kind==='run_queue'?'Run durable refresh queue':'Save encrypted workflow',state:held?'running':failed?'failed':'completed',phase:'Synthetic fixture',startedAt:Date.now(),finishedAt:held?null:Date.now(),error:failed?'Queue needs review':null,cancellable:request.kind==='run_queue'}];return id;
        }
        if(action.kind==='inspect_migration')state.migrationHistory={
          plan:{id:action.planId,expiresAt:901,provider:'github',instance:'https://github.com/',deployment:'cloud',repository:'fixture/recovered-private',actor:{id:10,login:'fixture'},sourceName:'recovered-source',sourceSha256:'a'.repeat(64),defaultBranch:'main',refCount:1,refs:{'refs/heads/main':'b'.repeat(40)},excludedRefs:0,visibility:'private',automation:'disabled',scopeProof:'classic_repo_workflow'},
          state:'interrupted_needs_attention',lastPhase:'transferred',repositoryId:91,receipts:[{phase:'intent',time:2,repositoryId:null,failureCode:null},{phase:'transferred',time:2,repositoryId:null,failureCode:null}],reconciliations:[]};
        if(action.kind==='reconcile_migration' && state.migrationHistory)state.migrationHistory.reconciliations=[{schema:1,operation:action.planId,observedAt:10,state:'discrepancies',issues:['default_branch_differs'],differences:[{name:'refs/heads/main',expectedOid:'b'.repeat(40),observedOid:null}]}];
        if(action.kind==='prepare_new_migration')state.newMigration={id:'2'.repeat(32),expiresAt:Math.floor(Date.now()/1000)+900,provider:action.provider,instance:action.instance||'https://github.com/',deployment:'cloud',repository:action.repository,actor:{id:10,login:'fixture'},sourceName:action.name,sourceSha256:'a'.repeat(64),defaultBranch:'main',refCount:1,refs:{'refs/heads/main':'b'.repeat(40)},excludedRefs:0,visibility:'private',automation:'disabled',scopeProof:'classic_repo_workflow'};
        if(action.kind==='execute_new_migration'){state.newMigration=null;state.migrationResult={id:action.planId,repository:'fixture/new-first',repositoryId:91,state:'verified',lastPhase:'verified',receiptPrefix:'synthetic-receipt'};}
        const id=++nextJob;
        if(action.kind.startsWith('capture_'))captures++;
        const failed=failureAt>0&&captures===failureAt&&action.kind.startsWith('capture_');
        const held=holdCapture&&action.kind.startsWith('capture_');
        state.busy=held;state.jobs=[{id,label:action.kind,state:held?'running':failed?'failed':'completed',phase:'Synthetic fixture',startedAt:Date.now(),finishedAt:held?null:Date.now(),error:failed?'Synthetic capture failure':null,cancellable:true}];
        return id;
      }
      if(command==='cancel_job'||command==='pause_queue'){state.busy=false;if(state.jobs[0])state.jobs[0].state=command==='pause_queue'?'paused':'cancelled';const v=state.workflow;if(v?.record.data.recordType==='refresh_queue'){v.record.data.data.state=command==='pause_queue'?'paused':'stopped';const first=v.record.data.data.items.find(i=>i.state==='running');if(first){first.state=command==='pause_queue'?'captured':'cancelled';if(first.state==='captured')first.snapshot={id:'c'.repeat(32),name:first.draft.name,sha256:'d'.repeat(64),size:1};}v.reference.revision++;v.reference.sha256='e'.repeat(64);}return;}
      if (command === 'choose_path') return '/synthetic/chosen';
      throw new Error('Unexpected test command: ' + command);
    } } });
  }, { unlocked, workspace, plan, migration, platform, records, failureAt, holdCapture });
}

async function navigate(page:Page,destination:string) {
 const transfer:Record<string,string>={'Migration plans':'Compare','New migrations':'Migrate','Migration history':'History'};
 if(transfer[destination]){await page.getByRole('button',{name:'Transfers',exact:true}).click();await page.getByRole('navigation',{name:'Transfer tools'}).getByRole('button',{name:transfer[destination],exact:true}).click();}
 else if(destination==='Backups'){await page.getByRole('button',{name:'Archive',exact:true}).click();await page.getByRole('button',{name:'Backups',exact:true}).click();}
 else await page.getByRole('button',{name:destination==='Repositories'?'Archive':destination,exact:true}).click();
}

test('browser preview is honest and capture stays gated', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByText('Browser preview', { exact: true })).toBeVisible();
  await navigate(page,'Repositories');
  await expect(page.getByRole('button', { name: 'Capture repository', exact: true }).first()).toBeDisabled();
  await navigate(page,'Home');await page.getByRole('button', { name: 'Create new', exact: false }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
  await page.getByLabel('Vault location', { exact: true }).fill('/synthetic/new-vault');
  await page.getByLabel('Vault passphrase', { exact: true }).fill('synthetic testing passphrase');
  await page.getByLabel('Confirm passphrase', { exact: true }).fill('synthetic testing passphrase');
  await page.getByRole('button', { name: 'Create vault', exact: true }).click();
  await expect(page.getByRole('alert')).toContainText('Open the desktop app');
  await expect(page.getByLabel('Vault passphrase', { exact: true })).toHaveValue('');
});

test('status polling does not steal keyboard focus while unlocking', async ({ page }) => {
  await mockDesktop(page);
  await page.goto('/');
  await page.getByRole('button', { name: 'Unlock vault', exact: true }).first().click();
  const path = page.getByLabel('Vault location', { exact: true });
  await path.fill('/synthetic/vault');
  const password = page.getByLabel('Vault passphrase', { exact: true });
  await password.fill('synthetic testing passphrase');
  await page.waitForTimeout(1600);
  await expect(password).toBeFocused();
  await page.getByRole('button', { name: 'Unlock vault', exact: true }).last().click();
  const calls = await page.evaluate(() => (window as unknown as { __desktopTestCalls: { command: string; args: { action?: unknown } }[] }).__desktopTestCalls);
  expect(calls.find(call => call.command === 'start_job')?.args.action).toEqual({ kind: 'unlock_vault', path: '/synthetic/vault', passphrase: 'synthetic testing passphrase' });
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('untrusted names render as text and locking clears the archive', async ({ page }) => {
  await mockDesktop(page, true, true);
  await page.goto('/');
  await navigate(page,'Repositories');await page.getByRole('button',{name:'Table',exact:true}).click();
  await expect(page.getByRole('cell', { name: '<img src=x', exact: false })).toBeVisible();
  expect(await page.locator('img').count()).toBe(0);
  expect(await page.evaluate(() => (window as unknown as { untrustedRan?: boolean }).untrustedRan)).toBeUndefined();
  await page.getByRole('button', { name: 'Lock vault', exact: true }).click();
  await expect(page.getByRole('cell', { name: '<img src=x', exact: false })).toHaveCount(0);
  await expect(page.getByText('Your archive stays private', { exact: true })).toBeVisible();
});

test('capture uses verified readiness and sends a typed local job', async ({ page }) => {
  await mockDesktop(page, true, true);
  await page.goto('/');
  await page.getByRole('button', { name: 'Capture repository', exact: true }).first().click();
  await page.getByLabel('Snapshot name', { exact: true }).fill('synthetic-history');
  await page.getByLabel('Local repository', { exact: true }).fill('/synthetic/source');
  await page.getByRole('button', { name: 'Capture repository', exact: true }).last().click();
  const calls = await page.evaluate(() => (window as unknown as { __desktopTestCalls: { command: string; args: { action?: unknown } }[] }).__desktopTestCalls);
  expect(calls.find(call => call.command === 'start_job')?.args.action).toEqual({ kind: 'capture_local', name: 'synthetic-history', source: '/synthetic/source', includeLfs: false });
});

test('navigation and dialogs stay usable at the minimum desktop width', async ({ page }) => {
  await page.setViewportSize({ width: 900, height: 760 });
  await page.goto('/');
  await navigate(page,'Backups');
  await expect(page.getByRole('heading', { name: 'Backups', exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Verify backup', exact: true }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
  const box = await page.getByRole('dialog').boundingBox();
  expect(box?.x).toBeGreaterThanOrEqual(0);
  expect((box?.x || 0) + (box?.width || 0)).toBeLessThanOrEqual(900);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
});


test('private HTTPS capture submits transient credentials and a custom CA', async ({ page }) => {
  await mockDesktop(page, true, true);
  await page.goto('/');
  await page.getByRole('button', { name: 'Capture repository', exact: true }).first().click();
  await page.getByRole('button', { name: 'HTTPS remote', exact: true }).click();
  await page.getByLabel('Snapshot name', { exact: true }).fill('remote-history');
  await page.getByLabel('HTTPS clone URL', { exact: true }).fill('https://git.example.invalid/group/repo.git');
  await page.getByRole('button', { name: 'Username & token', exact: true }).click();
  await page.getByLabel('Repository username', { exact: true }).fill('synthetic-user');
  await page.getByLabel('Repository access token', { exact: true }).fill('synthetic-private-token');
  await page.getByLabel('Custom CA file (optional)', { exact: true }).fill('/synthetic/ca.pem');
  await page.getByRole('button', { name: 'Capture repository', exact: true }).last().click();
  const calls = await page.evaluate(() => (window as unknown as { __desktopTestCalls: { command: string; args: { action?: unknown } }[] }).__desktopTestCalls);
  expect(calls.find(call => call.command === 'start_job')?.args.action).toEqual({ kind: 'capture_remote', name: 'remote-history', url: 'https://git.example.invalid/group/repo.git', username: 'synthetic-user', token: 'synthetic-private-token', caFile: '/synthetic/ca.pem', includeLfs: false });
  await expect(page.getByRole('dialog')).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.length + sessionStorage.length)).toBe(0);
  expect(await page.content()).not.toContain('synthetic-private-token');
});


test('migration planning sends transient scoped credentials without any apply action', async ({ page }) => {
  await mockDesktop(page, true, true);
  await page.goto('/');
  await navigate(page,'Migration plans');
  await page.getByLabel('Plan source snapshot').fill('history');
  await page.getByLabel('Destination provider').selectOption('gitlab');
  await page.getByLabel('Self-hosted instance').check();
  await page.getByLabel('Destination instance').fill('https://git.example/platform');
  await page.getByLabel('Destination repository', {exact:true}).fill('group/sub/repo');
  await page.getByLabel('Destination access token').fill('synthetic-plan-secret');
  await page.getByLabel('Destination Git username').fill('fixture');
  await page.getByLabel('Destination CA bundle', {exact:true}).fill('/synthetic/ca.pem');
  await page.getByRole('button',{name:'Prepare read-only plan'}).click();
  await expect(page.getByLabel('Destination access token')).toHaveValue('');
  const calls=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{action?:unknown}}[]}).__desktopTestCalls);
  expect(calls.find(call=>call.command==='start_job')?.args.action).toEqual({kind:'prepare_plan',name:'history',provider:'gitlab',instance:'https://git.example/platform',repository:'group/sub/repo',token:'synthetic-plan-secret',username:'fixture',caFile:'/synthetic/ca.pem'});
  expect(await page.evaluate(()=>localStorage.length+sessionStorage.length)).toBe(0);
  expect(await page.content()).not.toContain('synthetic-plan-secret');
});

test('plan refs paginate, unknown policies stay visible, and locking clears metadata', async ({ page }) => {
  await mockDesktop(page,true,true,true);
  await page.goto('/');
  await navigate(page,'Migration plans');
  await expect(page.getByRole('cell',{name:'refs/heads/branch-0',exact:true})).toBeVisible();
  await expect(page.getByText('Coverage incomplete / unknown',{exact:false})).toBeVisible();
  await expect(page.getByText('Write authorization unproven',{exact:true})).toBeVisible();
  await page.getByRole('button',{name:'Next',exact:true}).click();
  await expect(page.getByRole('cell',{name:'refs/heads/branch-20',exact:true})).toBeVisible();
  await expect(page.getByRole('cell',{name:'refs/heads/branch-0',exact:true})).toHaveCount(0);
  await page.getByRole('button',{name:'Lock vault',exact:true}).click();
  await expect(page.getByRole('region',{name:'Migration plan result'})).toHaveCount(0);
  await expect(page.getByRole('button',{name:'Prepare read-only plan'})).toBeDisabled();
});


test('new private migration preparation clears credentials and uses typed IPC',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');
 await navigate(page,'New migrations');
 await page.getByLabel('New migration source',{exact:true}).evaluate((node,value)=>{
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value')!.set!.call(node,value);
  node.dispatchEvent(new Event('input',{bubbles:true}));node.dispatchEvent(new Event('change',{bubbles:true}));
 },'history');
 await page.getByLabel('New migration repository',{exact:true}).fill('fixture/new-private');
 await page.getByLabel('New migration token',{exact:true}).fill('synthetic-new-token');
 await page.getByRole('button',{name:'Prepare private migration',exact:true}).click();
 await expect(page.getByLabel('New migration token',{exact:true})).toHaveValue('');
 const calls=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{action?:unknown}}[]}).__desktopTestCalls);
 expect(calls.find(c=>c.command==='start_job')?.args.action).toEqual({kind:'prepare_new_migration',name:'history',provider:'github',instance:null,repository:'fixture/new-private',token:'synthetic-new-token',username:null,caFile:null});
 expect(await page.evaluate(()=>localStorage.length+sessionStorage.length)).toBe(0);
});

test('execution requires exact reviewed target and locking removes its review',async({page})=>{
 await mockDesktop(page,true,true,false,true);await page.goto('/');
 await navigate(page,'New migrations');
 await expect(page.getByRole('region',{name:'New private migration review'})).toContainText('https://github.com/');
 const execute=page.getByRole('button',{name:'Create private repository and migrate',exact:true});
 await expect(execute).toBeDisabled();
 await page.getByLabel('Execute migration token',{exact:true}).fill('synthetic-new-token');
 await page.getByLabel('Confirm new repository',{exact:true}).fill('fixture/existing');await expect(execute).toBeDisabled();
 await page.getByLabel('Confirm new repository',{exact:true}).fill('fixture/new-private');await execute.click();
 await expect(page.getByLabel('Execute migration token',{exact:true})).toHaveCount(0);
 const calls=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{action?:unknown}}[]}).__desktopTestCalls);
 expect(calls.find(c=>c.command==='start_job')?.args.action).toEqual({kind:'execute_new_migration',planId:'1'.repeat(32),confirmation:'fixture/new-private',token:'synthetic-new-token',username:null,caFile:null});
 await page.getByRole('button',{name:'Lock vault',exact:true}).click();
 await expect(page.getByRole('region',{name:'New private migration review'})).toHaveCount(0);
});

test('LFS capture is explicit and sent through typed IPC', async ({ page }) => {
  await mockDesktop(page, true, true);
  await page.goto('/');
  await page.getByRole('button', { name: 'Capture repository', exact: true }).first().click();
  await page.getByLabel('Snapshot name').fill('lfs-history');
  await page.getByLabel('Local repository', { exact: true }).fill('/synthetic/source');
  await page.getByLabel('Include Git LFS payloads', { exact: true }).check();
  await page.getByRole('dialog').getByRole('button', { name: 'Capture repository', exact: true }).click();
  const calls = await page.evaluate(() => (window as unknown as { __desktopTestCalls: { command: string; args: { action?: unknown } }[] }).__desktopTestCalls);
  expect(calls.find(call => call.command === 'start_job')?.args.action).toEqual({ kind:'capture_local',name:'lfs-history',source:'/synthetic/source',includeLfs:true });
});

test('private capture keeps submit visible in a short window', async ({ page }) => {
  await mockDesktop(page, true, true);
  await page.setViewportSize({width:900,height:620});
  await page.goto('/');
  await page.getByRole('button',{name:'Capture repository',exact:true}).first().click();
  await page.getByRole('button',{name:'HTTPS remote',exact:true}).click();
  await page.getByRole('button',{name:'Username & token',exact:true}).click();
  const submit=page.getByRole('dialog').getByRole('button',{name:'Capture repository',exact:true});
  const rect=await submit.boundingBox();
  expect(rect).not.toBeNull();
  expect(rect!.y).toBeGreaterThanOrEqual(0);
  expect(rect!.y+rect!.height).toBeLessThanOrEqual(620);
  await page.getByLabel('Include Git LFS payloads',{exact:true}).check();
  await expect(submit).toBeInViewport();
});


test('recovered migration receipts paginate, reconcile read-only and clear on lock', async ({page})=>{
  await mockDesktop(page,true,true);
  await page.goto('/');
  await navigate(page,'Migration history');
  const list=page.getByRole('region',{name:'Saved migrations'});
  await expect(list.getByRole('button',{name:'Inspect migration',exact:false})).toHaveCount(20);
  await page.getByRole('button',{name:'Next migrations',exact:true}).click();
  await expect(list.getByRole('button',{name:'Inspect migration',exact:false})).toHaveCount(1);
  const id=(21).toString(16).padStart(32,'0');
  await page.getByRole('button',{name:`Inspect migration ${id}`,exact:true}).click();
  const detail=page.getByRole('region',{name:'Saved migration details'});
  await expect(detail).toContainText('recovered-source');
  await expect(detail).toContainText('interrupted needs attention');
  await page.getByLabel('Reconciliation token',{exact:true}).fill('synthetic-read-token');
  await page.getByLabel('Reconciliation CA',{exact:true}).fill('/synthetic/ca.pem');
  await page.getByRole('button',{name:'Observe destination and save encrypted report',exact:true}).click();
  await expect(page.getByLabel('Reconciliation token',{exact:true})).toHaveValue('');
  await expect(page.getByLabel('Saved reconciliation reports')).toContainText('default branch differs');
  await expect(detail).toContainText('interrupted needs attention');
  const calls=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{action?:unknown}}[]}).__desktopTestCalls);
  expect(calls.filter(c=>c.command==='start_job').map(c=>c.args.action)).toEqual([
    {kind:'inspect_migration',planId:id},
    {kind:'reconcile_migration',planId:id,token:'synthetic-read-token',username:null,caFile:'/synthetic/ca.pem'},
  ]);
  await page.getByRole('button',{name:'Lock vault',exact:true}).click();
  await expect(detail).toHaveCount(0);
  await expect(page.getByText('Unlock your vault to read migration history',{exact:true})).toBeVisible();
  await expect(page.getByText('recovered-source',{exact:false})).toHaveCount(0);
});

test('repository cards open restore and preselect a migration source',async({page})=>{
 await mockDesktop(page,true,true);
 await page.goto('/');
 await navigate(page,'Repositories');
 const library=page.getByRole('region',{name:'Repository library'});
 await expect(library.getByRole('article')).toHaveCount(1);
 await library.getByRole('button',{name:'Restore',exact:true}).click();
 await expect(page.getByRole('dialog')).toBeVisible();
 await page.keyboard.press('Escape');
 await library.getByRole('button',{name:'Migrate',exact:true}).click();
 await expect(page.getByLabel('New migration source',{exact:true})).toHaveValue('<img src=x onerror="window.untrustedRan=true">');
 await expect(page.locator('img')).toHaveCount(0);
});

test('snapshot browser selects an archived name and clears suggestions on lock',async({page})=>{
 await mockDesktop(page,true,true);
 await page.goto('/');
 await navigate(page,'New migrations');
 await page.getByRole('button',{name:'Browse saved snapshots',exact:true}).click();
 const suggestions=page.getByLabel('Saved snapshot suggestions',{exact:true});
 await expect(suggestions).toContainText('1 Git snapshots');
 await suggestions.getByRole('button',{name:'<img src=x',exact:false}).click();
 await expect(page.getByLabel('New migration source',{exact:true})).toHaveValue('<img src=x onerror="window.untrustedRan=true">');
 await expect(suggestions).toHaveCount(0);
 await page.getByRole('button',{name:'Browse saved snapshots',exact:true}).click();
 await expect(suggestions).toBeVisible();
 await page.getByRole('button',{name:'Lock vault',exact:true}).click();
 await expect(suggestions).toHaveCount(0);
 await expect(page.getByLabel('New migration source',{exact:true})).toHaveValue('');
});

test('first-run home offers vault setup without enabling capture',async({page})=>{
 await page.goto('/');
 await page.getByRole('button',{name:'Create new vault',exact:true}).click();
 await expect(page.getByRole('dialog',{name:'Create an encrypted vault'})).toBeVisible();
 await page.keyboard.press('Escape');
 await navigate(page,'Repositories');await expect(page.getByRole('button',{name:'Capture repository',exact:true}).first()).toBeDisabled();
});

test('capture suggests a repository name and preserves a custom label',async({page})=>{
 await mockDesktop(page,true,true);
 await page.goto('/');
 await page.getByRole('button',{name:'Capture repository',exact:true}).first().click();
 await page.getByLabel('Local repository',{exact:true}).fill('/synthetic/my-project.git');
 await page.getByLabel('Snapshot name',{exact:true}).focus();
 await expect(page.getByLabel('Snapshot name',{exact:true})).toHaveValue(/^my-project-\d{14}$/);
 await page.getByLabel('Snapshot name',{exact:true}).fill('my-release-archive');
 await page.getByLabel('Local repository',{exact:true}).fill('/synthetic/another.git');
 await page.getByLabel('Snapshot name',{exact:true}).focus();
 await expect(page.getByLabel('Snapshot name',{exact:true})).toHaveValue('my-release-archive');
});


test('guided Linux setup creates a new encrypted container with transient passphrases',async({page})=>{
 await mockDesktop(page,true);
 await page.goto('/');
 await page.getByRole('button',{name:'Set up workspace',exact:true}).click();
 await expect(page.getByRole('dialog',{name:'A protected place to work'})).toBeVisible();
 await expect(page.getByLabel('Protected storage file',{exact:true})).toHaveValue('/synthetic/working-storage.rsworkspace');
 await page.getByLabel('Storage passphrase',{exact:true}).fill('synthetic storage passphrase');
 await page.getByLabel('Confirm storage passphrase',{exact:true}).fill('different synthetic secret');
 await page.getByRole('button',{name:'Create and use protected storage',exact:true}).click();
 await expect(page.getByRole('alert')).toContainText('do not match');
 await page.getByLabel('Confirm storage passphrase',{exact:true}).fill('synthetic storage passphrase');
 await page.getByLabel('Protected storage capacity',{exact:true}).selectOption('8');
 await page.getByRole('button',{name:'Create and use protected storage',exact:true}).click();
 await expect(page.getByRole('dialog')).toHaveCount(0);
 const calls=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{action?:unknown}}[]}).__desktopTestCalls);
 expect(calls.find(c=>c.command==='start_job')?.args.action).toEqual({kind:'create_protected_workspace',imagePath:'/synthetic/working-storage.rsworkspace',capacityGib:8,passphrase:'synthetic storage passphrase'});
});

test('guided setup reopens images and keeps existing-folder setup available',async({page})=>{
 await mockDesktop(page,true);
 await page.goto('/');
 await page.getByRole('button',{name:'Set up workspace',exact:true}).click();
 await page.getByRole('button',{name:'Unlock an existing container',exact:false}).click();
 await page.getByLabel('Storage passphrase',{exact:true}).fill('synthetic existing secret');
 await expect(page.getByLabel('Confirm storage passphrase',{exact:true})).toHaveCount(0);
 await page.getByRole('button',{name:'Use an existing encrypted folder',exact:true}).click();
 await expect(page.getByRole('dialog',{name:'Set up Git working storage'})).toBeVisible();
 await page.getByRole('button',{name:'Create workspace',exact:true}).click();
 await expect(page.getByLabel('Encrypted workspace',{exact:true})).toBeVisible();
});

test('Windows offers one-click EFS setup without a container password',async({page})=>{
 await mockDesktop(page,true,false,false,false,'windows');
 await page.goto('/');
 await page.getByRole('button',{name:'Set up workspace',exact:true}).click();
 await expect(page.getByText('Let Windows protect the folder',{exact:true})).toBeVisible();
 await expect(page.getByLabel('Storage passphrase',{exact:true})).toHaveCount(0);
 await page.getByRole('button',{name:'Create encrypted working folder',exact:true}).click();
 const calls=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{action?:unknown}}[]}).__desktopTestCalls);
 expect(calls.find(c=>c.command==='start_job')?.args.action).toEqual({kind:'create_default_workspace'});
});

test('Monospace is bundled and the storage wizard fits a short window',async({page})=>{
 await mockDesktop(page,true);
 await page.setViewportSize({width:900,height:700});
 await page.goto('/');
 await page.evaluate(()=>document.fonts.load('14px "JetBrains Mono"'));
 await expect.poll(()=>page.evaluate(()=>document.fonts.check('14px "JetBrains Mono"'))).toBe(true);
 expect(await page.evaluate(()=>getComputedStyle(document.body).fontFamily)).toContain('sans-serif');
 await page.getByRole('button',{name:'Set up workspace',exact:true}).click();
 const submit=page.getByRole('button',{name:'Create and use protected storage',exact:true});
 await expect(submit).toBeVisible();
 const box=await submit.boundingBox();expect((box?.y??0)+(box?.height??0)).toBeLessThanOrEqual(700);
 await page.keyboard.press('Escape');await expect(page.getByRole('dialog')).toHaveCount(0);
});


test('SSH capture requires reviewed host identity and sends only the selected key path', async ({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');
 await page.getByRole('button',{name:'Capture repository',exact:true}).first().click();
 await page.getByRole('button',{name:'SSH remote',exact:true}).click();
 await page.getByLabel('SSH clone URL',{exact:true}).fill('git@github.com:org/project.git');
 await page.getByLabel('SSH clone URL',{exact:true}).blur();
 await page.getByLabel('Snapshot name',{exact:true}).fill('ssh-history');
 await expect(page.getByLabel('Include Git LFS payloads',{exact:true})).toBeDisabled();
 await page.getByRole('button',{name:'Capture repository',exact:true}).last().click();
 await expect(page.getByRole('alert')).toContainText('verify the SSH host fingerprint');
 await page.getByRole('button',{name:'Private key file',exact:true}).click();
 await page.getByLabel('SSH private key',{exact:true}).fill('/synthetic/private key');
 await page.getByRole('button',{name:'Inspect host key',exact:true}).click();
 await expect(page.locator('.ssh-fingerprint')).toHaveText('SHA256:synthetic-reviewed-host-key');
 await page.getByLabel('Confirm SSH host fingerprint',{exact:true}).check();
 await page.getByRole('button',{name:'Capture repository',exact:true}).last().click();
 const calls=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{action?:unknown}}[]}).__desktopTestCalls);
 expect(calls.find(c=>c.command==='start_job')?.args.action).toEqual({kind:'capture_ssh',name:'ssh-history',url:'git@github.com:org/project.git',privateKey:'/synthetic/private key',hostKey:{algorithm:'ssh-ed25519',key:'synthetic-public-key',fingerprint:'SHA256:synthetic-reviewed-host-key'}});
});

test('editing the SSH URL invalidates host approval and agent mode needs no key file',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');await page.getByRole('button',{name:'Capture repository',exact:true}).first().click();await page.getByRole('button',{name:'SSH remote',exact:true}).click();
 await page.getByLabel('SSH clone URL',{exact:true}).fill('ssh://git@example.com:2222/repo.git');
 await page.getByRole('button',{name:'Inspect host key',exact:true}).click();await page.getByLabel('Confirm SSH host fingerprint',{exact:true}).check();
 await page.getByLabel('SSH clone URL',{exact:true}).fill('git@other.example:repo.git');
 await expect(page.getByLabel('Confirm SSH host fingerprint',{exact:true})).toHaveCount(0);
 await page.getByRole('button',{name:'Inspect host key',exact:true}).click();await page.getByLabel('Confirm SSH host fingerprint',{exact:true}).check();
 await page.getByLabel('Snapshot name',{exact:true}).fill('agent-history');await page.getByRole('button',{name:'Capture repository',exact:true}).last().click();
 const calls=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{action?:{privateKey:string|null;kind:string}}}[]}).__desktopTestCalls);
 expect(calls.find(c=>c.command==='start_job')?.args.action).toMatchObject({kind:'capture_ssh',privateKey:null});
});


test('record types control cards and table actions despite misleading names',async({page})=>{
 await page.setViewportSize({width:1000,height:700});
 const records:Item[]=[
  {name:'migration-plan-'+ 'a'.repeat(32),size:400,sha256:'a'.repeat(64),kind:'git_snapshot',migrationId:null},
  {name:'looks-like-history.git',size:10,sha256:'b'.repeat(64),kind:'unknown',migrationId:null},
  {name:'ordinary-receipt-name',size:200,sha256:'c'.repeat(64),kind:'migration_receipt',migrationId:'b'.repeat(32)},
  {name:'damaged',size:500,sha256:'d'.repeat(64),kind:'unreadable',migrationId:null},
 ];
 await mockDesktop(page,true,true,false,false,'linux',records);
 await page.goto('/');await navigate(page,'Repositories');
 const library=page.getByRole('region',{name:'Repository library'});
 const git=library.getByRole('article').filter({has:page.getByRole('heading',{name:records[0].name,exact:true})});
 await expect(git.getByRole('button',{name:'Restore',exact:true})).toBeVisible();
 await expect(git.getByRole('button',{name:'View migration history'})).toHaveCount(0);
 for(const name of ['looks-like-history.git','damaged']){
  const card=library.getByRole('article').filter({has:page.getByRole('heading',{name,exact:true})});
  await expect(card.getByRole('button',{name:'Restore',exact:true})).toHaveCount(0);
  await expect(card.getByRole('button',{name:'Migrate',exact:true})).toHaveCount(0);
 }
 await expect(library.getByRole('button',{name:'View migration history'})).toHaveCount(1);
 await library.getByRole('button',{name:'Table',exact:true}).click();
 await expect(library.getByRole('button',{name:'Restore Git',exact:true})).toHaveCount(1);
 await library.getByRole('button',{name:'Inspect record types',exact:true}).click();
 const calls=await page.evaluate(()=> (window as unknown as {__desktopTestCalls:{command:string;args:{action?:{kind:string}}}[]}).__desktopTestCalls);
 expect(calls.some(c=>c.command==='start_job'&&c.args.action?.kind==='inspect_record_types')).toBeTruthy();
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=window.innerWidth)).toBeTruthy();
});

test('snapshot filtering occurs before paging in library tables and pickers',async({page})=>{
 const records:Item[]=Array.from({length:25},(_,n)=>[
  {name:'raw-'+n,size:20,sha256:'a'.repeat(64),kind:'unknown' as const,migrationId:null},
  {name:'snapshot-'+n,size:300,sha256:'b'.repeat(64),kind:'git_snapshot' as const,migrationId:null},
 ]).flat();
 await mockDesktop(page,true,true,false,false,'linux',records);
 await page.goto('/');await navigate(page,'Repositories');
 const library=page.getByRole('region',{name:'Repository library'});
 await library.getByLabel('Archive record type').selectOption('snapshots');
 await library.getByRole('button',{name:'Table',exact:true}).click();
 await expect(library.getByRole('button',{name:'Restore Git',exact:true})).toHaveCount(20);
 await library.getByRole('button',{name:'Next',exact:true}).click();
 await expect(library.getByRole('button',{name:'Restore Git',exact:true})).toHaveCount(5);
 await expect(library).not.toContainText('raw-');
 await navigate(page,'New migrations');
 await page.getByRole('button',{name:'Browse saved snapshots',exact:true}).click();
 const suggestions=page.getByLabel('Saved snapshot suggestions',{exact:true});
 await expect(suggestions).toContainText('25 Git snapshots');
 await expect(suggestions.locator('.snapshot-option')).toHaveCount(10);
 await suggestions.getByRole('button',{name:'More snapshots',exact:true}).click();
 await expect(suggestions.locator('.snapshot-option').first()).toContainText('snapshot-10');
 await expect(suggestions).not.toContainText('raw-');
});


async function addRefresh(page:Page,name:string,source='https://github.com/fixture/source.git') {
 await page.getByLabel('Source clone URL',{exact:true}).fill(source);
 await page.getByLabel('New snapshot name',{exact:false}).fill(name);
 await page.getByRole('button',{name:'Add to refresh list',exact:true}).click();
}
async function actions(page:Page){return page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{action?:Record<string,unknown>}}[]}).__desktopTestCalls.filter(c=>c.command==='start_job').map(c=>c.args.action!));}

test('quiet home and three complete themes work at desktop and narrow widths',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');
 await expect(page.getByRole('navigation',{name:'Main navigation'}).getByRole('button')).toHaveCount(4);
 await expect(page.getByRole('region',{name:'Repository library'})).toHaveCount(0);
 await expect(page.locator('.home-launchpad,.metrics,.privacy-card')).toHaveCount(0);
 for(const [label,theme,canvas] of [['Light','light','rgb(246, 247, 249)'],['Dark','dark','rgb(20, 23, 25)'],['AMOLED','amoled','rgb(0, 0, 0)']]){
  await page.getByRole('button',{name:`${label} theme`,exact:true}).click();
  await expect(page.locator('html')).toHaveAttribute('data-theme',theme);
  expect(await page.evaluate(()=>getComputedStyle(document.body).backgroundColor)).toBe(canvas);
  await navigate(page,'Repositories');
  await expect(page.getByRole('region',{name:'Repository library'})).toBeVisible();
  await page.setViewportSize({width:900,height:700});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  await navigate(page,'Home');
 }
 expect(await page.evaluate(()=>localStorage.length+sessionStorage.length)).toBe(0);
});

async function saveQueue(page:Page,label='Synthetic refresh'){
 await page.getByLabel('Queue label',{exact:true}).fill(label);await page.getByRole('button',{name:'Save encrypted queue',exact:true}).click();await expect(page.getByRole('region',{name:'Durable queue review'})).toBeVisible();
}

test('durable queue saves no credentials and runs only after exact review',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');await navigate(page,'Transfers');
 await addRefresh(page,'new-first');await addRefresh(page,'new-second','https://gitlab.com/fixture/source.git');await saveQueue(page);
 const region=page.getByRole('region',{name:'Durable queue review'});await expect(region.getByRole('button',{name:'Run reviewed captures'})).toBeDisabled();
 await region.getByText('Review source access: new-first',{exact:true}).click();await region.getByText('Source credentials & private CA',{exact:true}).first().click();await region.getByLabel('Source Git username',{exact:true}).first().fill('fixture');await region.getByLabel('Source access token',{exact:true}).first().fill('synthetic-source-secret');
 await region.getByLabel('Confirm reviewed queue sources').check();await region.getByRole('button',{name:'Run reviewed captures'}).click();await expect(region.getByText('captured',{exact:true})).toHaveCount(2);
 const sent=await actions(page);const saved=sent[0].request as Extract<WorkflowRequest,{kind:'create_queue'}>;expect(saved.kind).toBe('create_queue');expect(JSON.stringify(saved)).not.toContain('synthetic-source-secret');const run=sent[1].request as Extract<WorkflowRequest,{kind:'run_queue'}>;expect(run.inputs.map(i=>i.reviewed.name)).toEqual(['new-first','new-second']);expect(run.inputs[0].token).toBe('synthetic-source-secret');expect(run.inputs[1].token).toBeNull();
 expect(await page.content()).not.toContain('synthetic-source-secret');await page.getByRole('button',{name:'Lock vault',exact:true}).click();await expect(page.getByText('new-first',{exact:true})).toHaveCount(0);
});

test('durable queue failure retains pending work and requires a new review',async({page})=>{
 await mockDesktop(page,true,true,false,false,'linux',undefined,1);await page.goto('/');await navigate(page,'Transfers');await addRefresh(page,'will-fail');await addRefresh(page,'must-not-run');await saveQueue(page);
 const region=page.getByRole('region',{name:'Durable queue review'});await region.getByLabel('Confirm reviewed queue sources').check();await region.getByRole('button',{name:'Run reviewed captures'}).click();await expect(region.getByText('failed',{exact:true})).toBeVisible();await expect(region.getByText('pending',{exact:true})).toBeVisible();await expect(region.getByRole('button',{name:'Run reviewed captures'})).toBeDisabled();expect((await actions(page)).filter(a=>(a.request as WorkflowRequest)?.kind==='run_queue')).toHaveLength(1);
});

test('durable stop targets its own job and does not schedule another item',async({page})=>{
 await mockDesktop(page,true,true,false,false,'linux',undefined,0,true);await page.goto('/');await navigate(page,'Transfers');await addRefresh(page,'held');await addRefresh(page,'later');await saveQueue(page);
 const region=page.getByRole('region',{name:'Durable queue review'});await region.getByLabel('Confirm reviewed queue sources').check();await region.getByRole('button',{name:'Run reviewed captures'}).click();await expect(region.getByText('running',{exact:true})).toBeVisible();await region.getByRole('button',{name:'Stop batch',exact:true}).click();await expect(region.getByText('cancelled',{exact:true})).toBeVisible();await expect(region.getByText('pending',{exact:true})).toBeVisible();
 const call=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{expectedJob?:number}}[]}).__desktopTestCalls.find(c=>c.command==='cancel_job'));expect(call?.args.expectedJob).toBe(2);
});

test('compare captures one host then prepares read-only differences against the other',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');await navigate(page,'Migration plans');
 await page.getByLabel('Capture current source before comparing',{exact:true}).check();
 await page.getByLabel('Source clone URL',{exact:true}).fill('https://github.com/fixture/source.git');
 await page.getByLabel('New snapshot name',{exact:false}).fill('comparison-now');
 await page.getByLabel('Destination provider').selectOption('gitlab');
 await page.getByLabel('Destination repository',{exact:true}).fill('fixture/destination');await page.getByLabel('Anonymous read-only access').check();
 await page.getByRole('button',{name:'Prepare read-only plan'}).click();
 const sent=await actions(page);expect(sent.map(action=>action.kind)).toEqual(['capture_remote','prepare_plan']);expect(sent[1].name).toBe('comparison-now');expect(sent[1].provider).toBe('gitlab');
 expect(sent.some(action=>action.kind==='execute_new_migration')).toBe(false);
});

test('migration refresh binds preparation to the new snapshot without executing',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');await navigate(page,'New migrations');
 await page.getByLabel('Refresh from source before preparing migration').check();
 await page.getByLabel('Source clone URL',{exact:true}).fill('https://gitlab.com/fixture/source.git');await page.getByLabel('New snapshot name',{exact:false}).fill('before-move');
 await page.getByLabel('New migration repository',{exact:true}).fill('fixture/new-private');await page.getByLabel('New migration token',{exact:true}).fill('synthetic-destination-token');
 await page.getByRole('button',{name:'Prepare private migration'}).click();
 await expect.poll(async()=> (await actions(page)).length).toBe(2);
 const sent=await actions(page);expect(sent.map(action=>action.kind)).toEqual(['capture_remote','prepare_new_migration']);expect(sent[1].name).toBe('before-move');expect(sent[0].token).toBeNull();expect(sent[1].token).toBe('synthetic-destination-token');
 await expect(page.getByLabel('New migration token',{exact:true})).toHaveValue('');
});

test('bulk migration hands each fixed destination to independent guarded review',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');await navigate(page,'Transfers');await page.getByRole('button',{name:'Bulk migration',exact:true}).click();
 await page.getByLabel('Bulk migration snapshot').fill('history');await page.getByLabel('Bulk destination repository',{exact:true}).fill('fixture/new-first');await page.getByRole('button',{name:'Add migration',exact:true}).click();
 await page.getByLabel('Bulk migration snapshot').fill('other-history');await page.getByLabel('Bulk destination repository',{exact:true}).fill('fixture/new-second');await page.getByRole('button',{name:'Add migration',exact:true}).click();
 await page.getByRole('button',{name:'Review',exact:true}).first().click();
 await expect(page.getByLabel('New migration repository',{exact:true})).toHaveValue('fixture/new-first');await expect(page.getByLabel('New migration repository',{exact:true})).toHaveAttribute('readonly','');
 expect(await actions(page)).toHaveLength(0);
 await page.getByLabel('New migration token',{exact:true}).fill('synthetic-token');await page.getByRole('button',{name:'Prepare private migration'}).click();
 await page.getByLabel('Execute migration token',{exact:true}).fill('synthetic-token');await page.getByLabel('Confirm new repository',{exact:true}).fill('fixture/new-first');await page.getByRole('button',{name:'Create private repository and migrate'}).click();
 await expect(page.locator('.batch-row').filter({hasText:'fixture/new-first'}).getByText('Verified',{exact:true})).toBeVisible();
 await expect(page.locator('.batch-row').filter({hasText:'fixture/new-second'}).getByText('Awaiting review',{exact:true})).toBeVisible();
 await page.getByRole('button',{name:'Lock vault',exact:true}).click();await expect(page.getByText('fixture/new-first',{exact:true})).toHaveCount(0);
});


test('failed source refresh cannot prepare a migration and remains bound to its vault',async({page})=>{
 await mockDesktop(page,true,true,false,false,'linux',undefined,1);await page.goto('/');await navigate(page,'New migrations');
 await page.getByLabel('Refresh from source before preparing migration').check();await page.getByLabel('Source clone URL',{exact:true}).fill('https://github.com/fixture/source.git');await page.getByLabel('New snapshot name',{exact:true}).fill('failed-refresh');
 await page.getByLabel('New migration repository',{exact:true}).fill('fixture/new-private');await page.getByLabel('New migration token',{exact:true}).fill('synthetic-destination-token');await page.getByRole('button',{name:'Prepare private migration'}).click();
 await expect(page.locator('.plan-form .job-error')).toContainText('Synthetic capture failure');expect((await actions(page)).map(action=>action.kind)).toEqual(['capture_remote']);
 const expected=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string;args:{expectedVault?:string}}[]}).__desktopTestCalls.find(c=>c.command==='start_job')?.args.expectedVault);expect(expected).toBe('/synthetic/vault');
 await expect(page.getByLabel('New migration token',{exact:true})).toHaveValue('');
});

test('archive search cannot act on stale rows while a replacement query is pending',async({page})=>{
 await mockDesktop(page,true,true,false,false,'linux',[
  {name:'old-snapshot',size:1,sha256:'a'.repeat(64),kind:'git_snapshot',migrationId:null},
  {name:'new-snapshot',size:1,sha256:'b'.repeat(64),kind:'git_snapshot',migrationId:null},
 ]);
 await page.addInitScript(()=>{const internal=(window as unknown as {__TAURI_INTERNALS__:{invoke:(command:string,args:{query?:string})=>Promise<unknown>}}).__TAURI_INTERNALS__;const invoke=internal.invoke;internal.invoke=async(command,args)=>{if(command==='get_items'&&args.query==='new')await new Promise(resolve=>setTimeout(resolve,1500));return invoke(command,args);};});
 await page.goto('/');await navigate(page,'Repositories');
 await page.getByLabel('Search repository library').fill('old');await expect(page.getByRole('article')).toHaveCount(1);await expect(page.getByRole('article')).toContainText('old-snapshot');
 await page.getByLabel('Search repository library').fill('new');
 await expect(page.getByRole('article').filter({hasText:'old-snapshot'})).toHaveCount(0,{timeout:100});
 await expect(page.getByRole('article')).toContainText('new-snapshot');
});


test('snapshot suggestions hide old candidates immediately when a query changes',async({page})=>{
 await mockDesktop(page,true,true,false,false,'linux',[
 {name:'old-snapshot',size:1,sha256:'a'.repeat(64),kind:'git_snapshot',migrationId:null},
 {name:'new-snapshot',size:1,sha256:'b'.repeat(64),kind:'git_snapshot',migrationId:null}]);
 await page.addInitScript(()=>{const internal=(window as unknown as {__TAURI_INTERNALS__:{invoke:(command:string,args:{query?:string})=>Promise<unknown>}}).__TAURI_INTERNALS__;const invoke=internal.invoke;internal.invoke=async(command,args)=>{if(command==='get_items'&&args.query==='new')await new Promise(resolve=>setTimeout(resolve,1500));return invoke(command,args);};});
 await page.goto('/');await navigate(page,'New migrations');await page.getByLabel('New migration source',{exact:true}).fill('old');
 const suggestions=page.getByLabel('Saved snapshot suggestions',{exact:true});await expect(suggestions.getByRole('button',{name:'old-snapshot',exact:false})).toBeVisible();
 await page.getByLabel('New migration source',{exact:true}).fill('new');await expect(suggestions.getByRole('button',{name:'old-snapshot',exact:false})).toHaveCount(0,{timeout:100});await expect(suggestions.getByRole('button',{name:'new-snapshot',exact:false})).toBeVisible();
});

test('source SSH inspection preserves key-path edits made while discovery is pending',async({page})=>{
 await mockDesktop(page,true,true);
 await page.addInitScript(()=>{const internal=(window as unknown as {__TAURI_INTERNALS__:{invoke:(command:string,args:unknown)=>Promise<unknown>}}).__TAURI_INTERNALS__;const invoke=internal.invoke;internal.invoke=async(command,args)=>{if(command==='inspect_ssh_host')await new Promise(resolve=>setTimeout(resolve,1200));return invoke(command,args);};});
 await page.goto('/');await navigate(page,'New migrations');await page.getByLabel('Refresh from source before preparing migration').check();await page.getByLabel('Source connection',{exact:true}).selectOption('ssh');await page.getByLabel('Source clone URL',{exact:true}).fill('git@github.com:fixture/source.git');await page.getByRole('button',{name:'Private key file',exact:true}).click();await page.getByLabel('SSH private key',{exact:true}).fill('/synthetic/old-key');await page.getByRole('button',{name:'Inspect host key',exact:true}).click();await page.getByLabel('SSH private key',{exact:true}).fill('/synthetic/reselected-key');await expect(page.locator('.ssh-fingerprint')).toContainText('SHA256:synthetic');await expect(page.getByLabel('SSH private key',{exact:true})).toHaveValue('/synthetic/reselected-key');
});


async function seedConnection(page:Page){
 await page.addInitScript(()=>{const store=(window as unknown as {__desktopTestWorkflows:{profiles:Record<string,WorkflowView>}}).__desktopTestWorkflows;const id='f'.repeat(32);store.profiles[id]={reference:{id,revision:0,sha256:'1'.repeat(64)},record:{schema:1,id,revision:0,previousSha256:null,data:{recordType:'connection_profile',data:{label:'Synthetic GitLab connection',provider:'gitlab',instance:'https://git.example.invalid/platform/',cloud:false}}}};});
}

test('encrypted profile CRUD uses revisions and renders labels safely',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');await navigate(page,'Settings');const profiles=page.getByRole('region',{name:'Encrypted connection profiles'});
 await profiles.getByLabel('Connection label',{exact:true}).fill('<img src=x>');await profiles.getByLabel('Connection provider',{exact:true}).selectOption('gitlab');await profiles.getByLabel('Connection instance',{exact:true}).fill('https://git.example.invalid/platform');await profiles.getByRole('button',{name:'Save encrypted profile',exact:true}).click();await expect(profiles.locator('.batch-row')).toContainText('<img src=x>');await expect(profiles.locator('img')).toHaveCount(0);
 await profiles.getByRole('button',{name:'Edit',exact:true}).click();await profiles.getByLabel('Connection label',{exact:true}).fill('Renamed');await profiles.getByRole('button',{name:'Save profile revision',exact:true}).click();await expect(profiles.locator('.batch-row')).toContainText('Renamed');await profiles.getByRole('button',{name:'Remove',exact:true}).click();await expect(profiles.locator('.batch-row')).toHaveCount(0);
 const requests=(await actions(page)).map(a=>a.request as WorkflowRequest);expect(requests.map(r=>r.kind)).toEqual(['save_profile','save_profile','remove_profile']);expect((requests[1] as Extract<WorkflowRequest,{kind:'save_profile'}>).expectedRevision).toBe(0);expect((requests[2] as Extract<WorkflowRequest,{kind:'remove_profile'}>).expectedRevision).toBe(1);expect(await page.evaluate(()=>localStorage.length+sessionStorage.length)).toBe(0);
});

test('loading a saved connection clears credentials and supersedes an old migration review',async({page})=>{
 await mockDesktop(page,true,true,false,true);await seedConnection(page);await page.goto('/');await navigate(page,'New migrations');await expect(page.getByRole('region',{name:'New private migration review'})).toBeVisible();await page.getByLabel('Execute migration token',{exact:true}).fill('synthetic-old-token');await page.getByLabel('Saved connection',{exact:true}).selectOption('f'.repeat(32));await expect(page.getByLabel('New migration provider',{exact:true})).toHaveValue('gitlab');await expect(page.getByLabel('New migration instance',{exact:true})).toHaveValue('https://git.example.invalid/platform/');await expect(page.getByLabel('New migration token',{exact:true})).toHaveValue('');await expect(page.getByRole('region',{name:'New private migration review'})).toHaveCount(0);expect(await actions(page)).toHaveLength(0);expect(await page.content()).not.toContain('synthetic-old-token');
});

test('saved queues survive navigation but require a fresh explicit run review',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');await navigate(page,'Transfers');await addRefresh(page,'persisted');await saveQueue(page,'Durable session');await navigate(page,'Home');await navigate(page,'Transfers');await page.getByRole('button',{name:'Review queue',exact:true}).click();const region=page.getByRole('region',{name:'Durable queue review'});await expect(region.getByText('pending',{exact:true})).toBeVisible();await expect(region.getByRole('button',{name:'Run reviewed captures'})).toBeDisabled();expect((await actions(page)).filter(a=>(a.request as WorkflowRequest)?.kind==='run_queue')).toHaveLength(0);
});

test('recovered interrupted queues cannot run and requeue excludes captured attempts',async({page})=>{
 await mockDesktop(page,true,true);await page.addInitScript(()=>{const store=(window as unknown as {__desktopTestWorkflows:{queues:Record<string,WorkflowView>}}).__desktopTestWorkflows;const id='9'.repeat(32);const draft=(name:string)=>({name,source:{mode:'local' as const,location:'/opaque/source'},includeLfs:false,profile:null,previousAttempt:null});store.queues[id]={reference:{id,revision:4,sha256:'9'.repeat(64)},record:{schema:1,id,revision:4,previousSha256:'8'.repeat(64),data:{recordType:'refresh_queue',data:{label:'Recovered',state:'interrupted',retryOf:null,items:[{attemptId:'1'.repeat(32),draft:draft('already-captured'),state:'captured',snapshot:{id:'2'.repeat(32),name:'already-captured',sha256:'3'.repeat(64),size:1},failure:null},{attemptId:'4'.repeat(32),draft:draft('uncertain'),state:'needs_review',snapshot:null,failure:'capture_outcome_unknown'}]}}}};});
 await page.goto('/');await navigate(page,'Transfers');await page.getByRole('button',{name:'Review queue',exact:true}).click();const region=page.getByRole('region',{name:'Durable queue review'});await expect(region.getByRole('button',{name:'Run reviewed captures'})).toHaveCount(0);expect(await actions(page)).toHaveLength(0);await region.getByRole('button',{name:'Requeue unfinished with new names'}).click();await expect(page.locator('.durable-refresh>section.panel').first().locator('.batch-row')).toHaveCount(1);await expect(page.locator('.durable-refresh>section.panel').first().locator('.batch-row')).toContainText('uncertain-review-');
});

test('pause finishes the claimed item and stop-and-lock waits for queue drain',async({page})=>{
 await mockDesktop(page,true,true,false,false,'linux',undefined,0,true);await page.goto('/');await navigate(page,'Transfers');await addRefresh(page,'first');await addRefresh(page,'second');await saveQueue(page);let region=page.getByRole('region',{name:'Durable queue review'});await region.getByLabel('Confirm reviewed queue sources').check();await region.getByRole('button',{name:'Run reviewed captures'}).click();await region.getByRole('button',{name:'Pause after current'}).click();await expect(region.getByText('captured',{exact:true})).toHaveCount(1);await expect(region.getByText('pending',{exact:true})).toHaveCount(1);await expect(region.getByRole('button',{name:'Run reviewed captures'})).toBeDisabled();await region.getByLabel('Confirm reviewed queue sources').check();await region.getByRole('button',{name:'Run reviewed captures'}).click();await region.getByRole('button',{name:'Stop and lock'}).click();await expect(region).toHaveCount(0);await expect(page.getByRole('button',{name:'Vault locked',exact:true})).toBeVisible();const calls=await page.evaluate(()=>(window as unknown as {__desktopTestCalls:{command:string}[]}).__desktopTestCalls);expect(calls.findIndex(c=>c.command==='cancel_job')).toBeLessThan(calls.findIndex(c=>c.command==='lock_vault'));
});


test('a delayed pre-lock status response cannot restore decrypted workflow state',async({page})=>{
 await mockDesktop(page,true,true);await seedConnection(page);
 await page.addInitScript(()=>{const w=window as unknown as {__TAURI_INTERNALS__:{invoke:(c:string,a:unknown)=>Promise<unknown>};armStatusDelay?:boolean;statusDelayStarted?:boolean;statusDelayFinished?:boolean};const invoke=w.__TAURI_INTERNALS__.invoke;w.__TAURI_INTERNALS__.invoke=async(c,a)=>{const value=await invoke(c,a);if(c==='get_status'&&w.armStatusDelay){w.armStatusDelay=false;w.statusDelayStarted=true;await new Promise(resolve=>setTimeout(resolve,1700));w.statusDelayFinished=true;}return value;};});
 await page.goto('/');await navigate(page,'Settings');await expect(page.getByText('Synthetic GitLab connection',{exact:true})).toBeVisible();await page.evaluate(()=>{(window as unknown as {armStatusDelay:boolean}).armStatusDelay=true;});await expect.poll(()=>page.evaluate(()=>(window as unknown as {statusDelayStarted?:boolean}).statusDelayStarted)).toBe(true);
 await page.getByRole('button',{name:'Lock vault',exact:true}).click();await expect(page.getByRole('button',{name:'Vault locked',exact:true})).toBeVisible();await expect.poll(()=>page.evaluate(()=>(window as unknown as {statusDelayFinished?:boolean}).statusDelayFinished)).toBe(true);await expect(page.getByRole('button',{name:'Vault locked',exact:true})).toBeVisible();await expect(page.getByText('Synthetic GitLab connection',{exact:true})).toHaveCount(0);
});

test('discovery pages keep API secrets separate and selected rows enter only a reviewed draft',async({page})=>{
 await mockDesktop(page,true,true);await seedConnection(page);await page.goto('/');await navigate(page,'Transfers');await page.getByText('Find repositories on a saved connection',{exact:true}).click();
 const browser=page.getByRole('region',{name:'Provider repository discovery'});await browser.getByLabel('Discovery connection',{exact:true}).selectOption('f'.repeat(32));await browser.getByLabel('Discovery API token',{exact:true}).fill('synthetic-discovery-secret');await browser.getByRole('button',{name:'Read first page',exact:true}).click();await expect(browser.getByLabel('Discovery API token',{exact:true})).toHaveValue('');await browser.getByLabel('Select repository fixture/discovered-1',{exact:true}).check();await browser.getByLabel('Discovery API token',{exact:true}).fill('synthetic-discovery-secret');await browser.getByRole('button',{name:'Read next page',exact:true}).click();await browser.getByLabel('Select repository fixture/discovered-2',{exact:true}).check();await browser.getByLabel('Filter current repository page',{exact:true}).fill('missing');await expect(browser.getByLabel('Select repository fixture/discovered-2',{exact:true})).toHaveCount(0);await browser.getByLabel('Discovered snapshot prefix',{exact:true}).fill('reviewed');await browser.getByRole('button',{name:'Add selected to refresh draft',exact:true}).click();
 const composer=page.locator('.durable-refresh>section.panel').first();await expect(composer.locator('.batch-row')).toHaveCount(2);expect((await actions(page)).map(a=>(a.request as WorkflowRequest).kind)).toEqual(['discover','discover']);await page.getByLabel('Queue label',{exact:true}).fill('Discovered draft');await page.getByRole('button',{name:'Save encrypted queue',exact:true}).click();
 const saved=(await actions(page)).find(a=>(a.request as WorkflowRequest).kind==='create_queue')!.request as Extract<WorkflowRequest,{kind:'create_queue'}>;expect(saved.items).toHaveLength(2);expect(saved.items.every(row=>row.profile?.id==='f'.repeat(32))).toBe(true);expect(JSON.stringify(saved)).not.toContain('synthetic-discovery-secret');expect(JSON.stringify(saved)).not.toContain('ssh.example');expect(await page.evaluate(()=>localStorage.length+sessionStorage.length)).toBe(0);await page.getByRole('button',{name:'Lock vault',exact:true}).click();await expect(browser.getByText('fixture/discovered-2',{exact:true})).toHaveCount(0);
});

test('discovery SSH drafts require separate trust and clear instance credentials',async({page})=>{
 await mockDesktop(page,true,true);await seedConnection(page);await page.goto('/');await navigate(page,'Transfers');await page.getByText('Find repositories on a saved connection',{exact:true}).click();const browser=page.getByRole('region',{name:'Provider repository discovery'});await browser.getByLabel('Discovery connection',{exact:true}).selectOption('f'.repeat(32));await browser.getByLabel('Discovery API token',{exact:true}).fill('synthetic-api-secret');await browser.getByRole('button',{name:'Read first page',exact:true}).click();await browser.getByLabel('Select repository fixture/discovered-1',{exact:true}).check();await browser.getByLabel('Discovered snapshot prefix',{exact:true}).fill('ssh');await browser.getByLabel('Discovered capture method',{exact:true}).selectOption('ssh');await browser.getByRole('button',{name:'Add selected to refresh draft',exact:true}).click();await page.getByLabel('Queue label',{exact:true}).fill('SSH discovery');await page.getByRole('button',{name:'Save encrypted queue',exact:true}).click();const saved=(await actions(page)).find(a=>(a.request as WorkflowRequest).kind==='create_queue')!.request as Extract<WorkflowRequest,{kind:'create_queue'}>;expect(saved.items[0].source).toEqual({mode:'ssh',location:'git@ssh.example.invalid:fixture/discovered-1.git'});expect(saved.items[0].profile).toBeNull();expect(saved.items[0].includeLfs).toBe(false);expect((await actions(page)).some(a=>(a.request as WorkflowRequest).kind==='run_queue')).toBe(false);
});

test('discovery rate limits preserve selections and never auto retry',async({page})=>{
 await mockDesktop(page,true,true);await seedConnection(page);
 await page.addInitScript(()=>{const internal=(window as unknown as {__TAURI_INTERNALS__:{invoke:(c:string,a:unknown)=>Promise<unknown>}}).__TAURI_INTERNALS__,invoke=internal.invoke;internal.invoke=async(c,a)=>{const value=await invoke(c,a);if(c==='get_status'){const state=value as Status;if(state.discovery?.result.page===2){state.discovery.result={...state.discovery.result,repositories:[],hasMore:false,reachedEnd:false,issue:{code:'rate_limited',status:429,retryAfterSeconds:10}};state.jobs[0].state='failed';}}return value;};});
 await page.goto('/');await navigate(page,'Transfers');await page.getByText('Find repositories on a saved connection',{exact:true}).click();const browser=page.getByRole('region',{name:'Provider repository discovery'});await browser.getByLabel('Discovery connection',{exact:true}).selectOption('f'.repeat(32));await browser.getByLabel('Discovery API token',{exact:true}).fill('synthetic-api-secret');await browser.getByRole('button',{name:'Read first page',exact:true}).click();await browser.getByLabel('Select repository fixture/discovered-1',{exact:true}).check();await browser.getByLabel('Discovery API token',{exact:true}).fill('synthetic-api-secret');await browser.getByRole('button',{name:'Read next page',exact:true}).click();await expect(browser.getByRole('alert')).toContainText('rate limited');await expect(browser).toContainText('1/100 selected');expect((await actions(page)).filter(a=>(a.request as WorkflowRequest).kind==='discover')).toHaveLength(2);await expect(browser.getByRole('button',{name:'Read next page',exact:true})).toBeDisabled();
});

test('changed repository identity across discovery pages blocks draft import',async({page})=>{
 await mockDesktop(page,true,true);await seedConnection(page);await page.addInitScript(()=>{const internal=(window as unknown as {__TAURI_INTERNALS__:{invoke:(c:string,a:unknown)=>Promise<unknown>}}).__TAURI_INTERNALS__,invoke=internal.invoke;internal.invoke=async(c,a)=>{const value=await invoke(c,a);if(c==='get_status'){const state=value as Status;if(state.discovery?.result.page===2)state.discovery.result.repositories[0].id='1';}return value;};});
 await page.goto('/');await navigate(page,'Transfers');await page.getByText('Find repositories on a saved connection',{exact:true}).click();const browser=page.getByRole('region',{name:'Provider repository discovery'});await browser.getByLabel('Discovery connection',{exact:true}).selectOption('f'.repeat(32));await browser.getByLabel('Discovery API token',{exact:true}).fill('synthetic-api-secret');await browser.getByRole('button',{name:'Read first page',exact:true}).click();await browser.getByLabel('Select repository fixture/discovered-1',{exact:true}).check();await browser.getByLabel('Discovery API token',{exact:true}).fill('synthetic-api-secret');await browser.getByRole('button',{name:'Read next page',exact:true}).click();await expect(browser.getByRole('alert')).toContainText('identity changed');await expect(browser.getByRole('button',{name:'Add selected to refresh draft',exact:true})).toBeDisabled();
});


test('readiness is explicit, works while locked and clears on lock or another operation',async({page})=>{
 await mockDesktop(page,true,true);await page.goto('/');await navigate(page,'Settings');const panel=page.getByRole('region',{name:'Local readiness diagnostics'});await panel.getByRole('button',{name:'Check readiness',exact:true}).click();await expect(panel).toContainText('Local/HTTPS capture prerequisites passed');expect((await actions(page))[0]).toEqual({kind:'check_readiness'});await page.getByRole('button',{name:'Lock vault',exact:true}).click();await expect(panel).not.toContainText('prerequisites passed');await panel.getByRole('button',{name:'Check readiness',exact:true}).click();await expect(panel).toContainText('Local/HTTPS capture prerequisites passed');expect(await page.evaluate(()=>localStorage.length+sessionStorage.length)).toBe(0);
});


test('opt-in ancestry refreshes rows at the same observation time and never offers writes',async({page})=>{
 await mockDesktop(page,true,true,true);await page.goto('/');await navigate(page,'Migration plans');
 const result=page.getByRole('region',{name:'Migration plan result'});await expect(result).toContainText('create candidate');
 await page.getByLabel('Plan source snapshot',{exact:true}).fill('history');await page.getByLabel('Destination repository',{exact:true}).fill('group/sub/repo');await page.getByLabel('Destination access token',{exact:true}).fill('synthetic-ancestry-token');
 await page.getByLabel('Verify full Git ancestry',{exact:true}).check();await page.getByRole('button',{name:'Prepare read-only plan',exact:true}).click();
 await expect(result).toContainText('verified git object graph');await expect(result).toContainText('fast forward candidate');await expect(result).not.toContainText('create candidate');
 const sent=await actions(page);expect(sent).toHaveLength(1);expect(sent[0].kind).toBe('prepare_plan');expect(sent[0].verifyAncestry).toBe(true);
 await expect(page.getByLabel('Destination access token',{exact:true})).toHaveValue('');await expect(result).toContainText('Write authorization unproven');await expect(result.getByRole('button',{name:/apply|execute|sync/i})).toHaveCount(0);
 await page.getByRole('button',{name:'Lock vault',exact:true}).click();await expect(result).toHaveCount(0);await expect(page.getByLabel('Verify full Git ancestry',{exact:true})).not.toBeChecked();
 expect(await page.evaluate(()=>localStorage.length+sessionStorage.length)).toBe(0);
});
