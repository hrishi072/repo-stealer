import type { Dispatch, SetStateAction } from 'react';
import { SshCaptureFields, emptySshSelection } from './SshCaptureFields';
import type { Action } from './api';
export type SourceInput={mode:'https'|'local'|'ssh';source:string;name:string;username:string;token:string;ca:string;lfs:boolean;ssh:typeof emptySshSelection};
export const emptySource=():SourceInput=>({mode:'https',source:'',name:'',username:'',token:'',ca:'',lfs:false,ssh:emptySshSelection});
export function captureAction(value:SourceInput):Action {
 if(!value.name.trim()||!value.source.trim())throw new Error('Enter a source and a new snapshot name.');
 if(value.mode==='local')return {kind:'capture_local',source:value.source,name:value.name,includeLfs:value.lfs};
 if(value.mode==='ssh'){
  if(!value.ssh.hostKey||!value.ssh.confirmed)throw new Error('Inspect and independently verify the SSH host fingerprint first.');
  return {kind:'capture_ssh',url:value.source,name:value.name,privateKey:value.ssh.privateKey,hostKey:value.ssh.hostKey};
 }
 const url=new URL(value.source);
 if(url.protocol!=='https:'||url.username||url.password||url.search||url.hash)throw new Error('Use an HTTPS clone URL without credentials, query or fragment.');
 if(value.token&&!value.username)throw new Error('Enter the source Git username for token authentication.');
 return {kind:'capture_remote',url:value.source,name:value.name,username:value.token?value.username:null,token:value.token||null,caFile:value.ca||null,includeLfs:value.lfs};
}
export function SourceFields({value,onChange,disabled=false,fixed=false,metadataOnly=false}:{value:SourceInput;onChange:Dispatch<SetStateAction<SourceInput>>;disabled?:boolean;fixed?:boolean;metadataOnly?:boolean}) {
 const change=(patch:Partial<SourceInput>)=>onChange(previous=>({...previous,...patch}));
 return <fieldset className="source-fields" disabled={disabled}><label className="field"><span>Source connection</span><select aria-label="Source connection" disabled={fixed} value={value.mode} onChange={e=>change({...emptySource(),name:value.name,mode:e.target.value as SourceInput['mode']})}><option value="https">HTTPS repository</option><option value="ssh">SSH repository</option><option value="local">Local repository</option></select></label>
 <label className="field"><span>{value.mode==='local'?'Source folder':'Source clone URL'}</span><input aria-label={value.mode==='local'?'Source folder':'Source clone URL'} readOnly={fixed} required maxLength={8192} autoComplete="off" value={value.source} onChange={e=>change({source:e.target.value,ssh:emptySshSelection})} placeholder={value.mode==='local'?'/path/to/repository':value.mode==='ssh'?'git@github.com:owner/repo.git':'https://github.com/owner/repo.git'}/></label>
 <label className="field"><span>New snapshot name</span><input aria-label="New snapshot name" readOnly={fixed} required maxLength={120} autoComplete="off" value={value.name} onChange={e=>change({name:e.target.value})}/><small>Creates an immutable capture. Existing snapshots are never replaced.</small></label>
 {value.mode==='https'&&!metadataOnly&&<details><summary>Source credentials & private CA</summary><div className="source-auth"><label className="field"><span>Source Git username</span><input value={value.username} autoComplete="off" onChange={e=>change({username:e.target.value})}/></label><label className="field"><span>Source access token</span><input type="password" maxLength={4096} autoComplete="off" value={value.token} onChange={e=>change({token:e.target.value})}/></label><label className="field"><span>Source CA bundle</span><input value={value.ca} onChange={e=>change({ca:e.target.value})}/></label><p className="form-hint">Used only for this source. Destination credentials are entered separately.</p></div></details>}
 {value.mode==='ssh'?(metadataOnly?<p className="form-hint">SSH authentication and host trust must be reviewed when this queue runs.</p>:<SshCaptureFields url={value.source} selection={value.ssh} onChange={ssh=>onChange(previous=>({...previous,ssh:typeof ssh==='function'?ssh(previous.ssh):ssh}))}/>):<label className="checkbox-field"><input type="checkbox" disabled={fixed} checked={value.lfs} onChange={e=>change({lfs:e.target.checked})}/>Include all-history Git LFS payloads</label>}
 </fieldset>;
}
