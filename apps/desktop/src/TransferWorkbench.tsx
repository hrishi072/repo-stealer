import {useEffect,useRef,useState} from 'react';
import {Plus,RefreshCw,X,ArrowRight} from 'lucide-react';
import {startJob,type Status} from './api';
import {SourceFields,emptySource,captureAction,type SourceInput} from './SourceFields';
import {runAndWait} from './workflow';
import {SnapshotPicker} from './SnapshotPicker';
import {NewMigrations} from './NewMigrations';
type CaptureRow={id:number;input:SourceInput;state:string};
type MigrationRow={id:number;name:string;repository:string;provider:'github'|'gitlab';instance:string;state:string;operationId?:string};
export function TransferWorkbench({status,onRefresh,active=true}:{status:Status;onRefresh:()=>Promise<void>;active?:boolean}) {
 const [tool,setTool]=useState<'refresh'|'bulk'>('refresh');
 const [rows,setRows]=useState<CaptureRow[]>([]),[migrations,setMigrations]=useState<MigrationRow[]>([]);
 const [draft,setDraft]=useState(emptySource),[name,setName]=useState(''),[repository,setRepository]=useState(''),[provider,setProvider]=useState<'github'|'gitlab'>('github'),[instance,setInstance]=useState('');
 const [selected,setSelected]=useState<number|null>(null),[error,setError]=useState(''),[running,setRunning]=useState(false);
 const serial=useRef(0),controller=useRef<AbortController|null>(null);
 const ready=!!status.vault&&!!status.workspace&&!status.busy&&!running;
 useEffect(()=>{controller.current?.abort();setRows([]);setMigrations([]);setDraft(emptySource());setName('');setRepository('');setInstance('');setSelected(null);setError('');},[status.vault?.path]);
 useEffect(()=>()=>controller.current?.abort(),[]);
 useEffect(()=>{const result=status.migrationResult;if(result)setMigrations(old=>old.map(row=>row.operationId===result.id?{...row,state:result.state==='verified'?'Verified':'Needs attention'}:row));},[status.migrationResult?.id,status.migrationResult?.state]);
 const selectedMigration=migrations.find(row=>row.id===selected);
 async function run(){
  if(!status.vault||running||controller.current)return;
  const pending=rows.filter(row=>row.state==='Ready');
  const task=new AbortController();controller.current=task;setRunning(true);setError('');
  let current:number|null=null;
  try{
   // Validate the entire reviewed list before any network or capture begins.
   pending.forEach(row=>captureAction(row.input));
   if(new Set(pending.map(row=>row.input.name)).size!==pending.length)throw new Error('Each capture needs a unique new snapshot name.');
   for(const row of pending){
    if(task.signal.aborted)break;
    current=row.id;setRows(old=>old.map(value=>value.id===row.id?{...value,state:'Capturing'}:value));
    await runAndWait(captureAction(row.input),status.vault.path,task.signal);
    setRows(old=>old.map(value=>value.id===row.id?{...value,state:'Captured',input:{...value.input,token:'',ssh:{...value.input.ssh,privateKey:null}}}:value));
    current=null;await onRefresh();
   }
  }catch(e){
   setError(e instanceof Error?e.message:String(e));
   if(current!==null)setRows(old=>old.map(value=>value.id===current?{...value,state:'Needs review'}:value));
  }finally{
   setRows(old=>old.map(row=>({...row,input:{...row.input,token:'',ssh:{...row.input.ssh,privateKey:null}},state:row.state==='Ready'?'Reenter credentials / review':row.state})));
   controller.current=null;setRunning(false);await onRefresh();
  }
 }
 if(!active)return null;
 return <div className="transfer-workbench"><div className="tool-switch" role="group" aria-label="Batch workflow"><button aria-pressed={tool==='refresh'} disabled={running} onClick={()=>setTool('refresh')}>Refresh archives</button><button aria-pressed={tool==='bulk'} disabled={running} onClick={()=>setTool('bulk')}>Bulk migration</button></div>
 {tool==='refresh'?<>
 <section className="panel"><div className="panel-heading"><div><h2>Capture the latest source</h2><p>Add one or several repositories. Each refresh keeps the earlier snapshots intact.</p></div></div><form className="plan-form" onSubmit={e=>{e.preventDefault();setError('');try{captureAction(draft);if(rows.length>=100)throw new Error('Limit this session to 100 captures.');if(rows.some(row=>row.input.name===draft.name))throw new Error('Snapshot name already exists in this list.');setRows(old=>[...old,{id:++serial.current,input:draft,state:'Ready'}]);setDraft(emptySource());}catch(e){setError(e instanceof Error?e.message:String(e));}}}><SourceFields value={draft} onChange={setDraft} disabled={running}/><button className="button secondary" disabled={!ready}><Plus size={16}/>Add to refresh list</button></form></section>
 <section className="panel" aria-label="Refresh list"><div className="panel-heading"><div><h2>Review refresh list <span className="count">{rows.length}</span></h2><p>One capture at a time. Stops on error. This session list is cleared on lock or restart.</p></div>{running?<button className="button secondary" onClick={()=>controller.current?.abort()}>Stop batch</button>:<button className="button primary" disabled={!ready||!rows.some(row=>row.state==='Ready')} onClick={()=>void run()}><RefreshCw size={16}/>Run reviewed captures</button>}</div>
 {!rows.length?<div className="activity-empty">Add a source above to begin.</div>:<div className="batch-rows">{rows.map(row=><div className="batch-row" key={row.id}><div><strong>{row.input.name}</strong><span className="path">{row.input.source}</span></div><span className="badge">{row.state}</span><button aria-label={`Remove ${row.input.name}`} disabled={running} onClick={()=>setRows(old=>old.filter(value=>value.id!==row.id))}><X size={16}/></button></div>)}</div>}
 <p className="panel-footnote">Tokens are scoped to each row and cleared when the batch ends. Remove and re-add unfinished entries with fresh credentials to run again. Successful captures are never replayed automatically.</p></section></>:<>
 <section className="panel"><div className="panel-heading"><div><h2>Move multiple archives</h2><p>Build a session list, then review each new private destination. Existing repositories remain protected.</p></div></div><form className="plan-form" onSubmit={e=>{e.preventDefault();setError('');if(migrations.length>=100){setError('Limit this session to 100 migrations.');return;}if(migrations.some(row=>row.repository===repository&&row.instance===instance&&row.provider===provider)){setError('That destination is already in the list.');return;}setMigrations(old=>[...old,{id:++serial.current,name,repository,provider,instance,state:'Awaiting review'}]);setName('');setRepository('');}}>
 <SnapshotPicker status={status} value={name} onChange={setName} label="Bulk migration snapshot"/>
 <label className="field"><span>Bulk destination provider</span><select value={provider} onChange={e=>setProvider(e.target.value as 'github'|'gitlab')}><option value="github">GitHub</option><option value="gitlab">GitLab</option></select></label><label className="field"><span>Bulk destination instance (optional)</span><input type="url" value={instance} onChange={e=>setInstance(e.target.value)} placeholder="Leave empty for cloud"/></label><label className="field"><span>Bulk destination repository</span><input required value={repository} onChange={e=>setRepository(e.target.value)} placeholder="your-user/new-private-repository"/></label><button className="button secondary" disabled={!ready||!name}><Plus size={16}/>Add migration</button></form>
 <div className="batch-rows">{migrations.map(row=><div className="batch-row" key={row.id}><div><strong>{row.name}</strong><span>{row.provider} → {row.repository}</span></div><span className="badge">{row.state}</span><button className="button secondary small-button" disabled={!ready||row.state!=='Awaiting review'} onClick={()=>setSelected(row.id)}>Review<ArrowRight size={14}/></button><button aria-label={`Remove migration ${row.repository}`} disabled={status.busy} onClick={()=>{setMigrations(old=>old.filter(value=>value.id!==row.id));if(selected===row.id)setSelected(null);}}><X size={16}/></button></div>)}</div><p className="panel-footnote">Each destination requires its own reviewed plan, token and exact confirmation. No background bulk creation, automatic retries or existing-destination updates.</p></section>
 {selectedMigration&&<NewMigrations key={`${status.vault?.path}:${selectedMigration.id}`} status={status} onSubmit={async action=>{await startJob(action,status.vault?.path);await onRefresh();}} initialSource={selectedMigration.name} initialDestination={selectedMigration} onOutcome={(state,operationId)=>setMigrations(old=>old.map(row=>row.id===selectedMigration.id?{...row,state,operationId}:row))}/>}
 </>}{error&&<div className="notice error" role="alert">{error}</div>}</div>;
}
