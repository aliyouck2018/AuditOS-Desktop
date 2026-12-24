import {useState,useRef,useEffect} from 'react';
import {business as direct,type BusinessRequest} from './business-api';
type Status={processed:number;state:'running'|'cancel_requested'|'committing'};
const long=new Set(['preview_stage_balance','commit_stage_reconciled','inspect_stage','analyze_stage','save_stage_profile','commit_stage','inspect_import','analyze_import','save_import_profile','preview_import_balance','commit_import','commit_import_reconciled','reconcile','run_analytics','replay_run','compare_movements','polars_check']);
export function useImportJob(){
 const [status,setStatus]=useState<Status|null>(null),[active,setActive]=useState(false),[cancelMessage,setCancelMessage]=useState('');
 const current=useRef<string|null>(null);
 useEffect(()=>{if(!active)return;let alive=true;const poll=async()=>{const id=current.current;const invoke=window.__TAURI__?.core?.invoke;if(!id||!invoke)return;try{const s=await invoke<Status>('business_job_status',{jobId:id});if(alive&&current.current===id)setStatus(s)}catch{/* test adapter or operation already completed; never report fabricated progress */}};const timer=setInterval(()=>void poll(),500);void poll();return()=>{alive=false;clearInterval(timer)}},[active]);
 async function execute<T>(request:BusinessRequest):Promise<T>{
  if(!long.has(request.action))return direct<T>(request);
  const invoke=window.__TAURI__?.core?.invoke;if(!invoke)throw 'BUSINESS_NATIVE_REQUIRED';
  if(current.current)throw 'JOB_BUSY';
  const id=crypto.randomUUID();current.current=id;setActive(true);setStatus(null);setCancelMessage('');
  try{return await invoke<T>('business_dispatch',{request,jobId:id})}finally{current.current=null;setActive(false);setStatus(null);setCancelMessage('')}
 }
 async function cancel(){const id=current.current;if(!id)return;try{const ok=await window.__TAURI__?.core?.invoke<boolean>('business_job_cancel',{jobId:id});if(current.current===id)setCancelMessage(ok?'Annulation demandée ; attente de confirmation du moteur.':'Confirmation en cours : annulation trop tardive.')}catch{if(current.current===id)setCancelMessage('Annulation indisponible pour ce traitement. Réessayez.')} }
 return {execute,active,status,cancel,cancelMessage};
}
