import { cancelJob, getStatus, startJob, type Action } from './api';
// Orchestrate existing single-writer jobs. No retry, replay, stored credentials,
// existing-destination writes or invented completion after a lost connection.
export async function runAndWait(action:Action,vaultPath:string,signal:AbortSignal) {
 const check=async()=>{
  if(signal.aborted)throw new Error('Workflow stopped. Completed captures remain in the archive.');
  const status=await getStatus();
  if(status.vault?.path!==vaultPath)throw new Error('Vault changed. Review the workflow again.');
  if(signal.aborted)throw new Error('Workflow stopped.');
  return status;
 };
 await check();
 const id=await startJob(action,vaultPath);
 const cancel=()=>{void getStatus().then(status=>{
  if(status.busy&&status.jobs[0]?.id===id)return cancelJob();
 }).catch(()=>{});};
 signal.addEventListener('abort',cancel,{once:true});
 if(signal.aborted)cancel();
 try {
  for(;;){
   const status=await check();
   const job=status.jobs.find(job=>job.id===id);
   if(!job)throw new Error('Job result unavailable. Inspect Activity before continuing.');
   if(job.state==='completed')return status;
   if(job.state!=='running')throw new Error(job.error||`Operation ${job.state}. Review Activity before continuing.`);
   await new Promise(resolve=>setTimeout(resolve,200));
  }
 }finally{signal.removeEventListener('abort',cancel);}
}
