import {createContext,useContext,useEffect,useState,type ReactNode} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {desktop,type Status} from './api';
export type WorkflowRef={id:string;revision:number;sha256:string};
export type Connection={label:string;provider:'github'|'gitlab';instance:string;cloud:boolean};
export type QueueDraft={name:string;source:{mode:'local'|'https'|'ssh';location:string};includeLfs:boolean;profile:WorkflowRef|null;previousAttempt:string|null};
export type QueueItem={attemptId:string;draft:QueueDraft;state:'pending'|'running'|'captured'|'failed'|'cancelled'|'needs_review';snapshot:{id:string;name:string;sha256:string;size:number}|null;failure:string|null};
export type QueueData={label:string;state:'paused'|'running'|'completed'|'failed'|'stopped'|'needs_review'|'interrupted';retryOf:WorkflowRef|null;items:QueueItem[]};
export type WorkflowView={reference:WorkflowRef;record:{schema:number;id:string;revision:number;previousSha256:string|null;data:{recordType:'connection_profile';data:Connection|null}|{recordType:'refresh_queue';data:QueueData}}};
export type Overview={profiles:WorkflowView[];queues:{reference:WorkflowRef;label:string;state:QueueData['state'];captured:number;total:number}[];totalQueues:number;unreadable:{id:string;recordType:string}[]};
export type WorkflowRequest=
 |{kind:'discover';profile:WorkflowRef;page:number;token:string;caFile:string|null}
 |{kind:'save_profile';id:string|null;expectedRevision:number|null;label:string;provider:'github'|'gitlab';instance:string|null}
 |{kind:'remove_profile';id:string;expectedRevision:number}
 |{kind:'create_queue';label:string;items:QueueDraft[];retryOf:WorkflowRef|null}
 |{kind:'run_queue';reference:WorkflowRef;inputs:QueueInput[]};
export type QueueInput={attemptId:string;reviewed:QueueDraft;username:string|null;token:string|null;caFile:string|null;privateKey:string|null;hostKey:import('./api').SshHostKey|null;hostConfirmed:boolean};
export async function getWorkflows(offset=0,limit=20):Promise<Overview>{if(!desktop)throw new Error('Open the desktop app.');return invoke('get_workflows',{offset,limit});}
export async function getRefreshQueue(id:string):Promise<WorkflowView>{return invoke('get_refresh_queue',{id});}
export async function pauseQueue(expectedJob:number){return invoke('pause_queue',{expectedJob});}
const empty:Overview={profiles:[],queues:[],totalQueues:0,unreadable:[]};
const Context=createContext({overview:empty,error:'',offset:0,setOffset:(_offset:number)=>{},reload:()=>{}});
export function useWorkflows(){return useContext(Context);}
export function WorkflowsProvider({status,children}:{status:Status;children:ReactNode}){
 const [result,setResult]=useState<{key:string;value:Overview}|null>(null),[issue,setIssue]=useState<{key:string;message:string}|null>(null),[offset,setOffset]=useState(0),[generation,setGeneration]=useState(0);
 const path=status.vault?.path,job=status.jobs[0];
 const key=JSON.stringify([path,offset,generation]);
 useEffect(()=>{setResult(null);setIssue(null);setOffset(0);},[path]);
 useEffect(()=>{
  if(!path||status.busy||!desktop)return;
  let active=true;
  void getWorkflows(offset).then(value=>{if(active){setResult({key,value});setIssue(null);}}).catch(()=>{if(active)setIssue({key,message:'Cannot read encrypted workflows. Inspect the vault or retry.'});});
  return()=>{active=false;};
 },[path,status.busy,job?.id,job?.state,offset,generation]);
 const overview=path&&result?.key===key?result.value:empty,error=path&&issue?.key===key?issue.message:'';
 return <Context.Provider value={{overview,error,offset,setOffset,reload:()=>setGeneration(value=>value+1)}}>{children}</Context.Provider>;
}
export function ConnectionPicker({disabled,onChoose}:{disabled?:boolean;onChoose:(connection:Connection,reference:WorkflowRef)=>void}){
 const {overview}=useWorkflows();
 if(!overview.profiles.length)return null;
 return <label className="field"><span>Saved connection</span><select aria-label="Saved connection" disabled={disabled} value="" onChange={e=>{const profile=overview.profiles.find(p=>p.reference.id===e.target.value);if(profile?.record.data.recordType==='connection_profile'&&profile.record.data.data)onChoose(profile.record.data.data,profile.reference);}}><option value="">Choose a connection…</option>{overview.profiles.map(view=>view.record.data.recordType==='connection_profile'&&view.record.data.data&&<option key={view.reference.id} value={view.reference.id}>{view.record.data.data.label}</option>)}</select><small>Loads provider/instance metadata only. Credentials and trust must be supplied again.</small></label>;
}
