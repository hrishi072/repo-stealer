import {useEffect,useState} from 'react';
import {startJob,type Status,type ApiIssue} from './api';
import {useWorkflows,type WorkflowRef,type QueueDraft} from './Workflows';
export type DiscoveredRepository={id:string;path:string;httpsUrl:string;sshUrl:string|null;archived:boolean;disabled:boolean};
export type Discovery={profile:WorkflowRef;result:{provider:'github'|'gitlab';instance:string;page:number;repositories:DiscoveredRepository[];hasMore:boolean;reachedEnd:boolean;issue:ApiIssue|null}};
const signature=(ref:WorkflowRef)=>JSON.stringify(ref);
export function DiscoveryBrowser({status,onRefresh,onAdd}:{status:Status;onRefresh:()=>Promise<void>;onAdd:(rows:QueueDraft[])=>void}){
 const {overview}=useWorkflows();
 const [profile,setProfile]=useState<WorkflowRef|null>(null),[token,setToken]=useState(''),[ca,setCa]=useState(''),[requested,setRequested]=useState<number|null>(null),[page,setPage]=useState<Discovery|null>(null),[selected,setSelected]=useState<DiscoveredRepository[]>([]),[filter,setFilter]=useState(''),[mode,setMode]=useState<'https'|'ssh'>('https'),[lfs,setLfs]=useState(false),[prefix,setPrefix]=useState(''),[loading,setLoading]=useState(false),[issue,setIssue]=useState('');
 const path=status.vault?.path;
 const current=profile&&overview.profiles.find(view=>signature(view.reference)===signature(profile));
 const ready=!!path&&!status.busy&&!loading;
 const reset=()=>{setToken('');setCa('');setPage(null);setSelected([]);setRequested(null);setFilter('');setIssue('');};
 useEffect(()=>{reset();setProfile(null);setPrefix('');setMode('https');setLfs(false);},[path]);
 useEffect(()=>{
  const value=status.discovery;
  if(!status.busy&&requested!==null&&status.jobs[0]?.id===requested){if(value&&profile&&signature(value.profile)===signature(profile))setPage(value);else if(status.jobs[0].error)setIssue(status.jobs[0].error);}
 },[status.busy,status.jobs[0]?.id,status.discovery,requested,profile]);
 useEffect(()=>{if(!status.busy&&profile&&!current){reset();setProfile(null);}},[status.busy,current,overview.profiles.length]);
 async function load(number:number,restart=false){if(!ready||!profile||!current||!token)return;setLoading(true);setIssue('');if(restart){setSelected([]);setPage(null);}try{const id=await startJob({kind:'workflow',request:{kind:'discover',profile,page:number,token,caFile:ca||null}},path);setRequested(id);setToken('');await onRefresh();}catch(e){setIssue(String(e));}finally{setLoading(false);}}
 function toggle(row:DiscoveredRepository,checked:boolean){setIssue('');if(checked){if(selected.length>=100){setIssue('Select at most 100 repositories.');return;}const old=selected.find(item=>item.id===row.id);if(old&&old.path!==row.path){setIssue('Repository identity changed between pages. Start a fresh discovery.');return;}setSelected(items=>old?items:[...items,row]);}else setSelected(items=>items.filter(item=>item.id!==row.id));}
 function add(){if(!ready||!profile||!current||!prefix.trim()||!selected.length)return;if(identityConflict){setIssue('Repository identity changed between pages. Start a fresh discovery.');return;}try{
  if(selected.some(row=>row.disabled||mode==='ssh'&&!row.sshUrl))throw new Error('A selected repository is unavailable for this capture method.');
  onAdd(selected.map(row=>({name:`${prefix}-${row.path.replaceAll('/','-').slice(0,50)}-${row.id}`,source:{mode,location:mode==='https'?row.httpsUrl:row.sshUrl!},includeLfs:mode==='https'&&lfs,profile:mode==='https'?profile:null,previousAttempt:null})));
  setSelected([]);setIssue('Added to the draft list. Review names, sources and connection bindings before saving. Clone credentials and SSH trust must be supplied again when running.');
 }catch(e){setIssue(String(e));}}
 const identityConflict=page?.result.repositories.some(row=>selected.some(old=>old.id===row.id&&(old.path!==row.path||old.httpsUrl!==row.httpsUrl||old.sshUrl!==row.sshUrl)))??false;
 const visible=page?.result.repositories.filter(row=>row.path.toLowerCase().includes(filter.toLowerCase()))??[];
 return <details className="panel discovery-browser"><summary>Find repositories on a saved connection</summary><section aria-label="Provider repository discovery"><p>Read-only membership listing. Select repositories for a capture draft; nothing is cloned or migrated here.</p>
 <form className="plan-form" onSubmit={e=>{e.preventDefault();void load(1,true);}}>
 <label className="field"><span>Discovery connection</span><select aria-label="Discovery connection" value={profile?.id??''} disabled={!ready} onChange={e=>{reset();setProfile(overview.profiles.find(view=>view.reference.id===e.target.value)?.reference??null);}}><option value="">Choose a saved connection…</option>{overview.profiles.map(view=><option key={view.reference.id} value={view.reference.id}>{view.record.data.recordType==='connection_profile'?view.record.data.data?.label:''}</option>)}</select></label>
 {!overview.profiles.length&&<p className="form-hint">Save a connection profile in Settings first.</p>}
 <label className="field"><span>Discovery API token</span><input aria-label="Discovery API token" type="password" autoComplete="off" required value={token} onChange={e=>setToken(e.target.value)} disabled={!ready}/><small>Used only for this read. Reenter for another page; never copied into queue or clone credentials.</small></label>
 <label className="field"><span>Discovery CA bundle (optional)</span><input aria-label="Discovery CA bundle" value={ca} onChange={e=>setCa(e.target.value)} disabled={!ready}/></label><button className="button secondary" disabled={!ready||!current}>Read first page</button></form>
 {identityConflict&&<div className="notice" role="alert">Repository identity changed between pages. Read the first page to start a fresh selection.</div>}
 {current&&page&&<><p>Page {page.result.page} · {page.result.repositories.length} returned · {selected.length}/100 selected. {page.result.reachedEnd?'End of this visible membership listing.':'Listing incomplete.'} Token permissions may restrict visible repositories.</p>
 {page.result.issue&&<div className="notice" role="alert">Discovery incomplete: {page.result.issue.code.replaceAll('_',' ')}{page.result.issue.retryAfterSeconds!==null?` · retry after ${page.result.issue.retryAfterSeconds}s`:''}. Retry explicitly; access failure is not an empty account.</div>}
 <label className="field"><span>Filter current repository page</span><input aria-label="Filter current repository page" value={filter} onChange={e=>setFilter(e.target.value)}/></label>
 <div className="batch-rows">{visible.map(row=><label className="batch-row" key={row.id}><input type="checkbox" aria-label={`Select repository ${row.path}`} checked={selected.some(item=>item.id===row.id)} disabled={!ready||row.disabled} onChange={e=>toggle(row,e.target.checked)}/><div><strong>{row.path}</strong><span className="path">{row.httpsUrl}</span><span>ID {row.id}{row.archived?' · archived':''}{row.disabled?' · unavailable':''}</span>{row.sshUrl&&<small className="path">SSH {row.sshUrl} · separate fingerprint review required</small>}</div></label>)}</div>
 <div className="home-actions"><button className="button secondary" disabled={!ready||!token} onClick={()=>void load(page.result.page)}>Retry this page</button><button className="button secondary" disabled={!ready||!token||!page.result.hasMore} onClick={()=>void load(page.result.page+1)}>Read next page</button></div>
 </>}
 {current&&selected.length>0&&<form className="plan-form" onSubmit={e=>{e.preventDefault();add();}}><p>{selected.length} selected across reviewed pages. Membership and IDs can change after discovery; capture validates the reviewed clone URL, not a live provider ID reservation.</p><label className="field"><span>Discovered snapshot prefix</span><input aria-label="Discovered snapshot prefix" required maxLength={40} pattern="[A-Za-z0-9][A-Za-z0-9._-]*" value={prefix} onChange={e=>setPrefix(e.target.value)}/></label><label className="field"><span>Discovered capture method</span><select aria-label="Discovered capture method" value={mode} onChange={e=>{setMode(e.target.value as 'https'|'ssh');setLfs(false);}}><option value="https">HTTPS</option><option value="ssh">SSH · fresh fingerprint review</option></select></label><label className="checkbox-field"><input type="checkbox" checked={lfs} disabled={mode==='ssh'} onChange={e=>setLfs(e.target.checked)}/>Include full-history LFS (HTTPS only)</label><button className="button secondary" disabled={!ready||identityConflict}>Add selected to refresh draft</button></form>}
 {issue&&<div className="notice" role="alert">{issue}</div>}</section></details>;
}
