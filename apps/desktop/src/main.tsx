import React,{useState} from 'react';
import {createRoot} from 'react-dom/client';
import {Database, FlaskConical, FileText, Moon, Sun, Menu, ShieldCheck, RefreshCw} from 'lucide-react';
import './styles.css';
type State='idle'|'loading'|'ok'|'error';
declare global {interface Window {__TAURI__?:{core?:{invoke:(name:string)=>Promise<string>}}}}
function App(){
 const [dark,setDark]=useState(()=>localStorage.getItem('auditos.theme')==='dark');
 const [collapsed,setCollapsed]=useState(()=>localStorage.getItem('auditos.sidebar')==='true');
 const [result,setResult]=useState('');
 const [state,setState]=useState<State>('idle');
 React.useEffect(()=>{document.documentElement.dataset.theme=dark?'dark':'light';localStorage.setItem('auditos.theme',dark?'dark':'light')},[dark]);
 React.useEffect(()=>{localStorage.setItem('auditos.sidebar',String(collapsed))},[collapsed]);
 async function probe(){
   setState('loading');setResult('');
   try {const invoke=window.__TAURI__?.core?.invoke;if(!invoke)throw new Error('Interface web uniquement : le runtime Tauri n’est pas chargé. Lancez l’application native pour tester IPC.');
     const output=await invoke('probe_sidecar');setResult(JSON.stringify(JSON.parse(output),null,2));setState('ok')
   }catch(e){setResult(String(e));setState('error')}
 }
 return <div className="shell">{!collapsed&&<aside><h2>AuditOS</h2><small>Technical Preview</small><div className="nav"><FlaskConical size={18}/> Milestone 0</div><div className="local">Données fictives · Local</div></aside>}
 <main><header><button aria-label="Afficher ou masquer le menu" onClick={()=>setCollapsed(!collapsed)}><Menu size={19}/></button><span>Développement / Milestone 0</span><button aria-label="Changer de thème" onClick={()=>setDark(!dark)}>{dark?<Sun size={19}/>:<Moon size={19}/>}</button></header>
 <section className="content"><h1>Technical Preview</h1><p>AuditOS v0.1.0 — vérification du socle technique, sans données clients.</p>
 <div className="cards"><article><Database/><h3>Stockage protégé</h3><p>POC SQLCipher / objets chiffrés. Voir rapport des tests Linux.</p></article><article><FlaskConical/><h3>Traitement Polars</h3><p>Analyses sur populations synthétiques. Résultats dans le rapport de benchmark.</p></article><article><FileText/><h3>Documents</h3><p>Génération de projet PDF fictif, aucun rapport d’audit officiel.</p></article><article><ShieldCheck/><h3>Synchronisation</h3><p>POC boucle locale, replay et conflits ; pas de serveur Cloud de production.</p></article></div>
 <article className="probe"><div className="line"><div><h2>Diagnostic du sidecar Python</h2><p>Commande IPC fixe, sans lecture de données utilisateur.</p></div><button className="primary" disabled={state==='loading'} onClick={probe}><RefreshCw size={16}/> {state==='loading'?'Diagnostic…':'Tester le sidecar'}</button></div>
 <p role="status">{state==='ok'?'Diagnostic réussi':state==='error'?'Diagnostic indisponible':state==='loading'?'En cours':'Diagnostic non exécuté'}</p>{result&&<pre>{result}</pre>}</article>
 </section></main></div>
}
createRoot(document.getElementById('root')!).render(<App/>);
