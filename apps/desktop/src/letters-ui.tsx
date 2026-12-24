import {useEffect,useRef,useState,type FormEvent} from 'react';
import {business,businessError,exportLetter,type Mission,type LetterInput,type LetterTemplate,type LetterDraft,type LetterRecord} from './business-api';

export function LettersArea({mission,onDirty,onBusy}:{mission:Mission;onDirty:(v:boolean)=>void;onBusy:(v:boolean)=>void}){
 const [templates,T]=useState<LetterTemplate[]>([]),[records,R]=useState<LetterRecord[]>([]),[input,I]=useState<LetterInput>({templateId:'',letterDate:new Date().toLocaleDateString('sv-SE'),recipient:'',details:''}),[draft,D]=useState<LetterDraft|null>(null),[busy,B]=useState(false),[error,E]=useState(''),[notice,N]=useState(''),[dirty,Dirty]=useState(false),[retry,Retry]=useState(0);
 const [page,P]=useState(0),[zoom,Z]=useState(100);
 const lock=useRef(false), mid=mission.id;
 function mark(v:boolean){Dirty(v);onDirty(v)}
 useEffect(()=>()=>{onDirty(false);onBusy(false)},[onDirty,onBusy]);
 useEffect(()=>{if(!dirty&&!busy)return;const guard=(e:BeforeUnloadEvent)=>{e.preventDefault();e.returnValue=''};window.addEventListener('beforeunload',guard);return()=>window.removeEventListener('beforeunload',guard)},[dirty,busy]);
 useEffect(()=>{let live=true;if(mission.state==='draft')return;Promise.all([business<LetterTemplate[]>({action:'letter_templates',missionId:mid}),business<LetterRecord[]>({action:'list_letters',missionId:mid})]).then(([t,r])=>{if(live){T(t);R(r);I(v=>({...v,templateId:v.templateId||t[0]?.id||''}));E('')}}).catch(e=>{if(live)E(businessError(e))});return()=>{live=false}},[mid,mission.state,retry]);
 function change<K extends keyof LetterInput>(k:K,v:LetterInput[K]){if(lock.current)return;I(x=>({...x,[k]:v}));D(null);N('');mark(true)}
 async function action(f:()=>Promise<void>){if(lock.current)return;lock.current=true;onBusy(true);B(true);E('');N('');try{await f()}catch(e){E(businessError(e))}finally{lock.current=false;onBusy(false);B(false)}}
 function preview(e:FormEvent){e.preventDefault();void action(async()=>{D(null);P(0);Z(100);const d=await business<LetterDraft>({action:'preview_letter',missionId:mid,input});if(!d.pages?.length||!d.pdfSha256)throw 'ENGINE_RESPONSE_INVALID';D(d);mark(true)})}
 function generate(){if(!draft)return;void action(async()=>{
  const hash=draft.pdfSha256;D(null);const result=await business<{id:string;version:number;pdfSha256:string}>({action:'generate_letter',missionId:mid,input,expectedPdfSha256:hash});
  N('Projet V'+result.version+' enregistré dans le dossier. PDF et DOCX disponibles.');mark(false);D(null);
  try{R(await business<LetterRecord[]>({action:'list_letters',missionId:mid}))}catch(e){E('Projet enregistré ; actualisez la liste. '+businessError(e))}
 })}
 function download(id:string,format:'pdf'|'docx'){void action(async()=>{const saved=await exportLetter(mid,id,format);N(saved?'Fichier exporté. La copie locale n’est pas chiffrée par AuditOS.':'Export annulé.')})}
 return <section className="panel"><div className="panel-title"><div><h2>Lettres types de mission</h2><p>Modèles candidats · projets non signés · PDF et Word modifiable</p></div>{mission.state!=='draft'&&<button type="button" className="btn secondary" disabled={busy} onClick={()=>Retry(x=>x+1)}>Actualiser</button>}</div>
 {mission.state==='draft'?<div className="notice">Enregistrez la décision d’acceptation ou de refus pour accéder aux modèles correspondants.</div>:<>
 <div className="notice">Ces modèles originaux sont à adapter à la mission et à la juridiction. Aucune lettre n’est envoyée ni signée automatiquement. Les versions enregistrées restent chiffrées dans le dossier ; les copies téléchargées sont hors du coffre.</div>
 {error&&<p role="alert" className="notice error">{error}</p>}{notice&&<p role="status" className="notice">{notice}</p>}
 <div className="business-split"><form className="planning-form" onSubmit={preview}><fieldset className="import-fieldset" disabled={busy||!templates.length}>
 <label className="field">Modèle<select value={input.templateId} onChange={e=>change('templateId',e.target.value)} required>{templates.map(t=><option key={t.id} value={t.id}>{t.title} · {t.version}</option>)}</select></label>
 <label className="field">Date de la lettre<input type="date" required value={input.letterDate} onChange={e=>change('letterDate',e.target.value)}/></label>
 <label className="field">Destinataire<input required maxLength={200} value={input.recipient} onChange={e=>change('recipient',e.target.value)} placeholder="Direction générale, Président…"/></label>
 <label className="field">Conditions / précisions à revoir<textarea rows={5} maxLength={4000} value={input.details} onChange={e=>change('details',e.target.value)} placeholder="Calendrier, honoraires, modalités et clauses à adapter…"/></label>
 <button className="btn secondary" type="submit">Prévisualiser le projet</button></fieldset></form>
 <div className="letter-preview"><h3>Aperçu PDF</h3>{draft?.pages?.length?<><div className="row-actions letter-toolbar"><button type="button" className="btn secondary" disabled={page===0} onClick={()=>P(p=>p-1)} aria-label="Page précédente">‹</button><span>Page {page+1} / {draft.pages.length}</span><button type="button" className="btn secondary" disabled={page===draft.pages.length-1} onClick={()=>P(p=>p+1)} aria-label="Page suivante">›</button><label>Zoom <select value={zoom} onChange={e=>Z(Number(e.target.value))}>{[75,100,125,150].map(v=><option key={v} value={v}>{v}%</option>)}</select></label></div><div className="letter-canvas" tabIndex={0} aria-label="Prévisualisation PDF"><img src={'data:image/png;base64,'+draft.pages[page]} alt={'Page '+(page+1)+' du projet de lettre'} style={{width:zoom+'%',maxWidth:'none'}}/></div><p className="muted">Le PDF enregistré correspond exactement à cet aperçu.</p><button className="btn primary" disabled={busy} onClick={generate}>Enregistrer le projet PDF + DOCX</button></>:<p className="muted">Complétez les champs et prévisualisez avant de générer.</p>}</div></div>
 <h3>Historique des projets</h3>{!records.length&&<p>Aucun projet enregistré.</p>}{records.map(r=><div className="history-line" key={r.id}><div><strong>{r.title} · V{r.version}</strong><small>{r.createdAt} · décision V{r.decisionVersion} · modèle {r.templateVersion}</small><small>PDF {r.pdfSha256.slice(0,16)}… · DOCX {r.docxSha256.slice(0,16)}…</small></div><div className="row-actions"><button className="btn secondary" disabled={busy} onClick={()=>download(r.id,'pdf')}>PDF</button><button className="btn secondary" disabled={busy} onClick={()=>download(r.id,'docx')}>Word</button></div></div>)}
 </>}
 </section>
}
