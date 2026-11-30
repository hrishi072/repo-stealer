import {useEffect,useRef,useState,type SetStateAction} from 'react';
import {Plus,RefreshCw,X} from 'lucide-react';
import {startJob,cancelJob,getStatus,lockVault,type Status} from './api';
import {DiscoveryBrowser} from './DiscoveryBrowser';
import {SourceFields,emptySource,captureAction,type SourceInput} from './SourceFields';
import {ConnectionPicker,getRefreshQueue,pauseQueue,useWorkflows,type QueueDraft,type QueueData,type WorkflowRef,type WorkflowView,type QueueInput} from './Workflows';
const sourceInput=(draft:QueueDraft):SourceInput=>({...emptySource(),mode:draft.source.mode,source:draft.source.location,name:draft.name,lfs:draft.includeLfs});
export function DurableRefresh({status,onRefresh}:{status:Status;onRefresh:()=>Promise<void>}){
 const {overview,error,offset,setOffset,reload}=useWorkflows();
 const [label,setLabel]=useState(''),[draft,setDraft]=useState(emptySource),[profile,setProfile]=useState<WorkflowRef|null>(null),[previousAttempt,setPreviousAttempt]=useState<string|null>(null),[retryOf,setRetryOf]=useState<WorkflowRef|null>(null),[rows,setRows]=useState<QueueDraft[]>([]);
 const [selection,setSelection]=useState<{path:string;view:WorkflowView}|null>(null),[auth,setAuth]=useState<{key:string;values:Record<string,SourceInput>}|null>(null),[reviewed,setReviewed]=useState(''),[loading,setLoading]=useState(false),[issue,setIssue]=useState('');
 const generation=useRef(0),created=useRef(false);
 const path=status.vault?.path,current=selection&&selection.path===path?selection.view:null;
 const queue:QueueData|null=current?.record.data.recordType==='refresh_queue'?current.record.data.data:null;
 const pending=queue?.items.filter(item=>item.state==='pending')??[];
 const running=!!status.busy&&status.jobs[0]?.label==='Run durable refresh queue'&&status.workflow?.reference.id===current?.reference.id;
 const ready=!!status.vault&&!status.busy&&!loading;
 const runReady=ready&&!!status.workspace&&!!queue&&queue.state!=='running'&&queue.state!=='interrupted'&&queue.state!=='completed'&&pending.length>0;
 useEffect(()=>{generation.current++;created.current=false;setRows([]);setSelection(null);setAuth(null);setReviewed('');setDraft(emptySource());setProfile(null);setLabel('');setRetryOf(null);setPreviousAttempt(null);setIssue('');},[path]);
 useEffect(()=>{if(draft.mode!=='https')setProfile(null);},[draft.mode]);
 useEffect(()=>{
  const view=status.workflow;
  if(path&&view?.record.data.recordType==='refresh_queue'&&(created.current||selection?.view.reference.id===view.reference.id)){
   setSelection({path,view});if(!status.busy)created.current=false;
  }
 },[path,status.workflow?.reference.id,status.workflow?.reference.revision,status.busy]);
 useEffect(()=>()=>{generation.current++;},[]);
 async function select(id:string){const request=++generation.current;setIssue('');setAuth(null);setReviewed('');try{const view=await getRefreshQueue(id);if(generation.current===request&&path)setSelection({path,view});}catch(e){if(generation.current===request)setIssue(String(e));}}
 function add(){setIssue('');try{
  if(!draft.name.trim()||!draft.source.trim())throw new Error('Enter a source and a new snapshot name.');
  if(draft.mode!=='ssh')captureAction(draft);
  if(rows.length>=100||rows.some(row=>row.name===draft.name))throw new Error('Use unique snapshot names, with at most 100 entries.');
  setRows(old=>[...old,{name:draft.name,source:{mode:draft.mode,location:draft.source},includeLfs:draft.lfs,profile:draft.mode==='https'?profile:null,previousAttempt}]);setDraft(emptySource());setProfile(null);setPreviousAttempt(null);
 }catch(e){setIssue(String(e));}}
 async function save(){if(!ready||!rows.length)return;setLoading(true);setIssue('');try{created.current=true;await startJob({kind:'workflow',request:{kind:'create_queue',label,items:rows,retryOf}},path);setRows([]);setRetryOf(null);setLabel('');await onRefresh();}catch(e){created.current=false;setIssue(String(e));}finally{setLoading(false);}}
 function setInput(attemptId:string,fallback:QueueDraft,next:SetStateAction<SourceInput>){const key=current!.reference.sha256;setAuth(old=>{const values=old?.key===key?old.values:{};const value=values[attemptId]??sourceInput(fallback);return{key,values:{...values,[attemptId]:typeof next==='function'?next(value):next}};});}
 async function run(){if(!runReady||!current||reviewed!==current.reference.sha256)return;setLoading(true);setIssue('');try{
  const inputs:QueueInput[]=pending.map(item=>{const source=auth?.key===current.reference.sha256?auth.values[item.attemptId]??sourceInput(item.draft):sourceInput(item.draft);captureAction(source);return{attemptId:item.attemptId,reviewed:item.draft,username:source.mode==='https'&&source.token?source.username:null,token:source.mode==='https'?source.token||null:null,caFile:source.mode==='https'?source.ca||null:null,privateKey:source.mode==='ssh'?source.ssh.privateKey:null,hostKey:source.mode==='ssh'?source.ssh.hostKey:null,hostConfirmed:source.mode==='ssh'&&source.ssh.confirmed};});
  await startJob({kind:'workflow',request:{kind:'run_queue',reference:current.reference,inputs}},path);setAuth(null);setReviewed('');await onRefresh();
 }catch(e){setAuth(null);setReviewed('');setIssue(String(e));}finally{setLoading(false);}}
 function requeue(){if(!current||!queue)return;if(rows.length){setIssue('Save or clear the current draft list before drafting a requeue.');return;}setRows(queue.items.filter(item=>item.state!=='captured').map((item,index)=>({...item.draft,name:`${item.draft.name.slice(0,75)}-review-${Date.now().toString(36)}-${index+1}`,previousAttempt:item.attemptId})));setRetryOf(current.reference);setLabel(`${queue.label.slice(0,90)} reviewed retry`);setIssue('Review/edit each source and new snapshot name, then save a new queue. Completed attempts are excluded.');}
 async function stop(andLock=false){const job=status.jobs[0];if(!job||!path)return;setLoading(true);setIssue('');try{
  try{await cancelJob(job.id);}catch(e){const state=await getStatus();if(state.busy)throw e;}
  if(andLock){for(;;){const state=await getStatus();if(state.vault?.path!==path)throw new Error('Vault changed; lock was not performed.');if(!state.busy)break;if(state.jobs[0]?.id!==job.id)throw new Error('Another operation started; lock was not performed.');await new Promise(resolve=>setTimeout(resolve,200));}await lockVault();}
  await onRefresh();
 }catch(e){setIssue(String(e));}finally{setLoading(false);}}
 return <div className="durable-refresh">
 <DiscoveryBrowser status={status} onRefresh={onRefresh} onAdd={incoming=>{
  if(retryOf)throw new Error('Save the current reviewed requeue before importing different sources.');
  const names=new Set(rows.map(row=>row.name));
  if(rows.length+incoming.length>100||incoming.some(row=>{if(names.has(row.name))return true;names.add(row.name);return false;}))throw new Error('Use unique new snapshot names and at most 100 draft rows.');
  setRows(old=>[...old,...incoming]);
 }}/>

 <section className="panel"><div className="panel-heading"><div><h2>Build an encrypted refresh queue</h2><p>Save reviewed sources and snapshot names. Credentials and SSH trust are supplied only when running.</p></div></div>
 <form className="plan-form" onSubmit={e=>{e.preventDefault();add();}}><ConnectionPicker disabled={!ready} onChoose={(connection,reference)=>{setProfile(reference);setDraft({...emptySource(),source:connection.instance});}}/>{profile&&<p className="form-hint">Bound to connection revision {profile.revision}. <button type="button" className="text-button" onClick={()=>setProfile(null)}>Clear binding</button></p>}<SourceFields value={draft} onChange={setDraft} metadataOnly disabled={!ready}/><button className="button secondary" disabled={!ready}><Plus size={16}/>Add to refresh list</button></form>
 <div className="batch-rows">{rows.map((row,index)=><div className="batch-row" key={index}><div><strong>{row.name}</strong><span className="path">{row.source.location}</span></div><button className="button secondary small-button" disabled={!ready} onClick={()=>{setDraft(sourceInput(row));setProfile(row.profile);setPreviousAttempt(row.previousAttempt);setRows(old=>old.filter((_,i)=>i!==index));}}>Edit</button><button aria-label={`Remove ${row.name}`} disabled={!ready} onClick={()=>setRows(old=>old.filter((_,i)=>i!==index))}><X size={16}/></button></div>)}</div>
 <form className="plan-form" onSubmit={e=>{e.preventDefault();void save();}}><label className="field"><span>Queue label</span><input aria-label="Queue label" required maxLength={120} value={label} onChange={e=>setLabel(e.target.value)}/></label><button className="button primary" disabled={!ready||!rows.length}>Save encrypted queue</button></form></section>
 <section className="panel" aria-label="Saved refresh queues"><div className="panel-heading"><div><h2>Saved queues</h2><p>Included in same-key backups. Reopening or recovery never starts a capture automatically.</p></div><button className="text-button" disabled={status.busy} onClick={reload}>Reload</button></div>
 {!overview.queues.length?<div className="activity-empty">No saved queues on this page.</div>:<div className="batch-rows">{overview.queues.map(row=><div className="batch-row" key={row.reference.id}><div><strong>{row.label}</strong><span>{row.captured}/{row.total} captured · {row.state.replaceAll('_',' ')}</span></div><button className="button secondary small-button" disabled={!ready} onClick={()=>void select(row.reference.id)}>Review queue</button></div>)}</div>}
 {overview.totalQueues>20&&<div className="pagination"><span>{offset+1}–{Math.min(offset+20,overview.totalQueues)} of {overview.totalQueues}</span><button disabled={!ready||offset===0} onClick={()=>setOffset(Math.max(0,offset-20))}>Previous queues</button><button disabled={!ready||offset+20>=overview.totalQueues} onClick={()=>setOffset(offset+20)}>More queues</button></div>}
 {overview.unreadable.map(row=><p className="panel-footnote" key={row.id}>Unreadable {row.recordType.replaceAll('_',' ')} · {row.id}. No older revision is substituted.</p>)}
 </section>
 {current&&queue&&<section className="panel" aria-label="Durable queue review"><div className="panel-heading"><div><h2>{queue.label}</h2><p>{queue.state==='running'&&!status.busy?'interrupted / needs review':queue.state.replaceAll('_',' ')} · revision {current.reference.revision} · {queue.items.filter(i=>i.state==='captured').length}/{queue.items.length} captured</p></div>{running&&<div className="home-actions"><button className="button secondary" disabled={loading} onClick={()=>{setIssue('');void pauseQueue(status.jobs[0].id).catch(e=>setIssue(String(e)));}}>Pause after current</button><button className="button secondary" disabled={loading} onClick={()=>void stop()}>Stop batch</button><button className="button secondary" disabled={loading} onClick={()=>void stop(true)}>Stop and lock</button></div>}</div>
 <div className="batch-rows">{queue.items.map(item=><div className="batch-row" key={item.attemptId}><div><strong>{item.draft.name}</strong><span className="path">{item.draft.source.location}</span>{item.snapshot&&<span className="mono">Captured object {item.snapshot.id} · SHA-256 {item.snapshot.sha256}</span>}{item.failure&&<span>{item.failure.replaceAll('_',' ')}</span>}</div><span className="badge">{item.state.replaceAll('_',' ')}</span></div>)}</div>
 {runReady&&<form className="plan-form" onSubmit={e=>{e.preventDefault();void run();}}>{pending.map(item=><details className="queue-auth" key={`${current.reference.sha256}:${item.attemptId}`}><summary>Review source access: {item.draft.name}</summary><SourceFields fixed value={auth?.key===current.reference.sha256?auth.values[item.attemptId]??sourceInput(item.draft):sourceInput(item.draft)} onChange={next=>setInput(item.attemptId,item.draft,next)}/></details>)}<label className="checkbox-field"><input type="checkbox" aria-label="Confirm reviewed queue sources" checked={reviewed===current.reference.sha256} onChange={e=>setReviewed(e.target.checked?current.reference.sha256:'')}/>I reviewed these exact sources, new snapshot names, LFS policy and connection bindings for this run.</label><button className="button primary" disabled={reviewed!==current.reference.sha256}><RefreshCw size={16}/>Run reviewed captures</button></form>}
 <div className="plan-details">{!status.workspace&&<p>Verify encrypted working storage before running captures.</p>}<p>Interrupted/failed attempts need new reviewed attempts. Existing snapshots are never adopted by name. To change a source, connection or machine-specific path, create a reviewed requeue.</p><button className="button secondary" disabled={!ready||queue.items.every(item=>item.state==='captured')} onClick={requeue}>Requeue unfinished with new names</button></div>
 </section>}
 {(error||issue)&&<div className="notice" role="alert">{issue||error}</div>}
 </div>;
}
