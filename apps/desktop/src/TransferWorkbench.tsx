import {useEffect,useRef,useState} from 'react';
import {Plus,X,ArrowRight} from 'lucide-react';
import {startJob,type Status} from './api';
import {DurableRefresh} from './DurableRefresh';
import {SnapshotPicker} from './SnapshotPicker';
import {NewMigrations} from './NewMigrations';
type MigrationRow={id:number;name:string;repository:string;provider:'github'|'gitlab';instance:string;state:string;operationId?:string};
export function TransferWorkbench({status,onRefresh,active=true}:{status:Status;onRefresh:()=>Promise<void>;active?:boolean}) {
 const [tool,setTool]=useState<'refresh'|'bulk'>('refresh');
 const [migrations,setMigrations]=useState<MigrationRow[]>([]);
 const [name,setName]=useState(''),[repository,setRepository]=useState(''),[provider,setProvider]=useState<'github'|'gitlab'>('github'),[instance,setInstance]=useState('');
 const [selected,setSelected]=useState<number|null>(null),[error,setError]=useState('');
 const serial=useRef(0);
 const ready=!!status.vault&&!!status.workspace&&!status.busy;
 useEffect(()=>{setMigrations([]);setName('');setRepository('');setInstance('');setSelected(null);setError('');},[status.vault?.path]);
 useEffect(()=>{const result=status.migrationResult;if(result)setMigrations(old=>old.map(row=>row.operationId===result.id?{...row,state:result.state==='verified'?'Verified':'Needs attention'}:row));},[status.migrationResult?.id,status.migrationResult?.state]);
 const selectedMigration=migrations.find(row=>row.id===selected);
 if(!active)return null;
 return <div className="transfer-workbench"><div className="tool-switch" role="group" aria-label="Batch workflow"><button aria-pressed={tool==='refresh'} disabled={status.busy} onClick={()=>setTool('refresh')}>Refresh archives</button><button aria-pressed={tool==='bulk'} disabled={status.busy} onClick={()=>setTool('bulk')}>Bulk migration</button></div>
 {tool==='refresh'?<DurableRefresh status={status} onRefresh={onRefresh}/>:<>
 <section className="panel"><div className="panel-heading"><div><h2>Move multiple archives</h2><p>Build a session list, then review each new private destination. Existing repositories remain protected.</p></div></div><form className="plan-form" onSubmit={e=>{e.preventDefault();setError('');if(migrations.length>=100){setError('Limit this session to 100 migrations.');return;}if(migrations.some(row=>row.repository===repository&&row.instance===instance&&row.provider===provider)){setError('That destination is already in the list.');return;}setMigrations(old=>[...old,{id:++serial.current,name,repository,provider,instance,state:'Awaiting review'}]);setName('');setRepository('');}}>
 <SnapshotPicker status={status} value={name} onChange={setName} label="Bulk migration snapshot"/>
 <label className="field"><span>Bulk destination provider</span><select value={provider} onChange={e=>setProvider(e.target.value as 'github'|'gitlab')}><option value="github">GitHub</option><option value="gitlab">GitLab</option></select></label><label className="field"><span>Bulk destination instance (optional)</span><input type="url" value={instance} onChange={e=>setInstance(e.target.value)} placeholder="Leave empty for cloud"/></label><label className="field"><span>Bulk destination repository</span><input required value={repository} onChange={e=>setRepository(e.target.value)} placeholder="your-user/new-private-repository"/></label><button className="button secondary" disabled={!ready||!name}><Plus size={16}/>Add migration</button></form>
 <div className="batch-rows">{migrations.map(row=><div className="batch-row" key={row.id}><div><strong>{row.name}</strong><span>{row.provider} → {row.repository}</span></div><span className="badge">{row.state}</span><button className="button secondary small-button" disabled={!ready||row.state!=='Awaiting review'} onClick={()=>setSelected(row.id)}>Review<ArrowRight size={14}/></button><button aria-label={`Remove migration ${row.repository}`} disabled={status.busy} onClick={()=>{setMigrations(old=>old.filter(value=>value.id!==row.id));if(selected===row.id)setSelected(null);}}><X size={16}/></button></div>)}</div><p className="panel-footnote">Each destination requires its own reviewed plan, token and exact confirmation. No background bulk creation, automatic retries or existing-destination updates.</p></section>
 {selectedMigration&&<NewMigrations key={`${status.vault?.path}:${selectedMigration.id}`} status={status} onSubmit={async action=>{await startJob(action,status.vault?.path);await onRefresh();}} initialSource={selectedMigration.name} initialDestination={selectedMigration} onOutcome={(state,operationId)=>setMigrations(old=>old.map(row=>row.id===selectedMigration.id?{...row,state,operationId}:row))}/>}
 </>}{error&&<div className="notice error" role="alert">{error}</div>}</div>;
}
