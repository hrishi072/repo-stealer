import {useEffect,useState} from 'react';
import {startJob,type Status} from './api';
import {useWorkflows,type WorkflowView} from './Workflows';
export function ConnectionProfiles({status,onRefresh}:{status:Status;onRefresh:()=>Promise<void>}){
 const {overview,error,reload}=useWorkflows();
 const [editing,setEditing]=useState<WorkflowView|null>(null),[label,setLabel]=useState(''),[provider,setProvider]=useState<'github'|'gitlab'>('github'),[instance,setInstance]=useState(''),[loading,setLoading]=useState(false),[issue,setIssue]=useState('');
 const ready=!!status.vault&&!status.busy&&!loading;
 const clear=()=>{setEditing(null);setLabel('');setInstance('');setIssue('');};
 useEffect(()=>{clear();},[status.vault?.path]);
 async function save(){if(!ready)return;setLoading(true);setIssue('');try{await startJob({kind:'workflow',request:{kind:'save_profile',id:editing?.reference.id??null,expectedRevision:editing?.reference.revision??null,label,provider,instance:instance||null}},status.vault?.path);clear();await onRefresh();}catch(e){setIssue(String(e));}finally{setLoading(false);}}
 return <section className="panel connections-panel" aria-label="Encrypted connection profiles"><div className="panel-heading"><div><h2>Connection profiles</h2><p>Encrypted provider and instance details. Tokens, keys, key paths and trust are never saved in profiles.</p></div></div>
 {!status.vault?<p className="panel-footnote">Unlock your vault to manage connection profiles.</p>:<>
 <form className="plan-form" onSubmit={e=>{e.preventDefault();void save();}}>
 <label className="field"><span>Connection label</span><input aria-label="Connection label" required maxLength={120} value={label} onChange={e=>setLabel(e.target.value)} autoComplete="off"/></label>
 <label className="field"><span>Connection provider</span><select aria-label="Connection provider" value={provider} onChange={e=>{setProvider(e.target.value as 'github'|'gitlab');setInstance('');}}><option value="github">GitHub</option><option value="gitlab">GitLab</option></select></label>
 <label className="field"><span>Connection instance (optional)</span><input aria-label="Connection instance" type="url" value={instance} onChange={e=>setInstance(e.target.value)} placeholder="Leave empty for cloud"/><small>Self-hosted HTTPS root, including any URL prefix. No credentials, query, fragment or API path.</small></label>
 <div className="home-actions"><button className="button primary" disabled={!ready}>{editing?'Save profile revision':'Save encrypted profile'}</button>{editing&&<button type="button" className="button secondary" disabled={loading} onClick={clear}>Cancel edit</button>}</div>
 </form>
 <div className="batch-rows">{overview.profiles.map(view=>view.record.data.recordType==='connection_profile'&&view.record.data.data&&<div className="batch-row" key={view.reference.id}><div><strong>{view.record.data.data.label}</strong><span className="path">{view.record.data.data.provider} · {view.record.data.data.instance}</span></div><button className="button secondary small-button" disabled={!ready} onClick={()=>{if(view.record.data.recordType==='connection_profile'&&view.record.data.data){setEditing(view);setLabel(view.record.data.data.label);setProvider(view.record.data.data.provider);setInstance(view.record.data.data.cloud?'':view.record.data.data.instance);}}}>Edit</button><button className="button secondary small-button" disabled={!ready} onClick={()=>{setIssue('');void startJob({kind:'workflow',request:{kind:'remove_profile',id:view.reference.id,expectedRevision:view.reference.revision}},status.vault?.path).then(onRefresh).catch(e=>setIssue(String(e)));}}>Remove</button></div>)}</div>
 <p className="panel-footnote">Profile edits/removals are encrypted revisions. Captured repositories and historical evidence remain available in same-key backups. Saved queues require review if their connection changes.</p>
 </>}{(error||issue)&&<div className="notice error" role="alert">{issue||error}<button className="text-button" onClick={reload}>Retry loading</button></div>}</section>;
}
