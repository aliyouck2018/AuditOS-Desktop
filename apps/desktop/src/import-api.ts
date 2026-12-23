export interface ImportSource { fileName:string; contentBase64:string }
export interface ImportFormat {headerRow:number;delimiter:string;encoding:string;sheet:string|null}
export interface ImportSpec {format:ImportFormat; account:number;date:number;label:number|null;journal?:number|null;sequenceRef?:number|null;mode:string;debit:number|null;credit:number|null;amount:number|null;direction:number|null;decimalSeparator:string;groupSeparator:string;dateFormat:string;scale:number}
export interface Inspection{fileName:string;sha256:string;bytes:number;kind:string;headers:string[];headerCandidates:{row:number;columns:number;score:number}[];sheets:string[];records:number;preview:{sourceRow:number;sourceRecord?:number|null;cells:string[]}[]}
export interface Entry{sourceRow:number;sourceRecord?:number|null;account:string;date:string;label:string;debitMinor:string;creditMinor:string;journal?:string;sequenceRef?:string}
export interface ImportReport{sha256:string;records:number;validRecords:number;invalidRecords:number;issueCounts:Record<string,number>;issues:{sourceRow:number;sourceRecord?:number|null;code:string}[];issuesTruncated:boolean;debitMinor:string;creditMinor:string;differenceMinor:string;scale:number;currency:string;status:string;preview:Entry[];transformationJournal:{rule:string;description:string;scale?:number}[]}
export interface MappingProfile{id:string;name:string;kind:string;headers:string[];spec:ImportSpec}
export interface Dataset{id:string;version:number;fileName:string;sha256:string;records:number;debitMinor:string;creditMinor:string;scale:number;currency:string;reason:string;status:string;createdAt:string;sourceChunked?:boolean;sourceRowKind?:"physical"|"legacy_record"}
export interface ReferenceSpec {format:ImportFormat; kind:'balance'|'bank';account:number|null;date:number|null;debit:number|null;credit:number|null;amount:number|null;opening:number|null;closing:number|null;label:number|null;decimalSeparator:string;groupSeparator:string;dateFormat:string;currency:string;periodStart:string;periodEnd:string;comparableScope:string;bankAccount:string;bankSign:string;days:number}
export interface AnalyticsSpec {cutoffDays:number;nearDays:number;account:string}
type Scope={missionId:string;datasetId:string};
type RunScope=Scope&{runId:string};
export type ImportRequest=
 {action:'export_import_page';missionId:string;datasetId:string;account:string;after:number}|
 {action:'preview_stage_balance';missionId:string;stageId:string;spec:ImportSpec;reference:ImportSource;referenceSpec:ReferenceSpec;expectedHash:string}|
 {action:'commit_stage_reconciled';missionId:string;stageId:string;spec:ImportSpec;expectedHash:string;reason:string;reference:ImportSource;referenceSpec:ReferenceSpec;expectedReferenceHash:string}|
 {action:'begin_stage';missionId:string;fileName:string;size:number}|
 {action:'stage_chunk';missionId:string;stageId:string;seq:number;contentBase64:string}|
 {action:'pending_stage';missionId:string}|
 {action:'discard_stage';missionId:string;stageId:string}|
 {action:'inspect_stage';missionId:string;stageId:string;format:ImportFormat}|
 {action:'analyze_stage';missionId:string;stageId:string;spec:ImportSpec}|
 {action:'save_stage_profile';missionId:string;stageId:string;name:string;spec:ImportSpec}|
 {action:'commit_stage';missionId:string;stageId:string;spec:ImportSpec;expectedHash:string;reason:string}|
 {action:'source_chunk_info';missionId:string;datasetId:string}|
 {action:'read_source_chunk';missionId:string;datasetId:string;seq:number}|
 {action:'preview_import_balance';missionId:string;input:ImportSource;spec:ImportSpec;reference:ImportSource;referenceSpec:ReferenceSpec}|
 {action:'commit_import_reconciled';missionId:string;input:ImportSource;spec:ImportSpec;expectedHash:string;reason:string;reference:ImportSource;referenceSpec:ReferenceSpec;expectedReferenceHash:string}|
 ({action:'reconcile';input:ImportSource;spec:ReferenceSpec}&Scope)|
 ({action:'run_analytics';spec:AnalyticsSpec}&Scope)|
 ({action:'data_runs'}&Scope)|
 ({action:'data_run_detail'|'replay_run'|'data_run_original'}&RunScope)|
 ({action:'confirm_bank';glRows:number[];bankRows:number[];rationale:string}&RunScope)|
 ({action:'annotate_run';subject:string;decision:string;rationale:string}&RunScope)|
 {action:'inspect_import';missionId:string;input:ImportSource;format:ImportFormat}|
 {action:'analyze_import';missionId:string;input:ImportSource;spec:ImportSpec}|
 {action:'save_import_profile';missionId:string;name:string;input:ImportSource;spec:ImportSpec}|
 {action:'import_profiles';missionId:string}|
 {action:'commit_import';missionId:string;input:ImportSource;spec:ImportSpec;expectedHash:string;reason:string}|
 {action:'import_datasets';missionId:string}|
 {action:'import_page';missionId:string;datasetId:string;account:string;offset:number;limit:number}|
 {action:'import_original';missionId:string;datasetId:string};
export async function readSource(file:File):Promise<ImportSource>{
 if(!file.size||file.size>16*1024*1024)throw 'IMPORT_SIZE';
 const data=new Uint8Array(await file.arrayBuffer());const chunks:string[]=[];
 for(let i=0;i<data.length;i+=8192)chunks.push(String.fromCharCode(...data.subarray(i,i+8192)));
 return {fileName:file.name,contentBase64:btoa(chunks.join(''))}
}
export function amount(value:string,scale:number){
 const neg=value.startsWith('-');const digits=(neg?value.slice(1):value).padStart(scale+1,'0');
 const whole=scale?digits.slice(0,-scale):digits;const frac=scale?','+digits.slice(-scale):'';
 return (neg?'-':'')+whole.replace(/\B(?=(\d{3})+(?!\d))/g,'\u202f')+frac;
}
export const importErrors:Record<string,string>={
 JOB_CANCELLED:'Traitement annulé par le moteur. Aucune confirmation partielle.',
 JOB_TIMEOUT:'Temps maximal du traitement dépassé.',
 JOB_BUSY:'Un traitement est déjà en cours.',
 RECON_CIRCULAR_SOURCE:'Le fichier et la feuille sont identiques à la source du Grand Livre. Choisissez une référence indépendante.',
 ANALYSIS_EMPTY_POPULATION:'Aucune donnée à analyser pour ce compte.',
 RECON_SCOPE:'Devise, exercice et justification de périmètre requis.',
 RECON_GROUP:'Sélection invalide : 1:1, 1:N ou N:1, lignes distinctes.',
 RECON_SUM:'Les montants nets ou leurs sens ne concordent pas.',
 RECON_WINDOW:'Dates hors fenêtre choisie.',
 RECON_ALREADY_ALLOCATED:'Une ligne est déjà affectée dans ce traitement.',
 RECON_BANK_LIMIT:'Compte ou relevé vide, ou plus de 5 000 lignes par côté.',
 RECON_DUPLICATE_ACCOUNT:'Compte répété dans la balance indépendante.',
 RECON_OPEN_CLOSE:'Mapper ensemble les soldes d’ouverture et de clôture.',
 ANALYSIS_RULES:'Fenêtre de 0 à 31 jours requise.',
 IMPORT_PROFILE_INVALID:'Profil invalide ou incompatible avec les colonnes de ce fichier.',
 IMPORT_STAGE_BUSY:'Un import CSV est déjà en attente. Revenez à l’assistant concerné ou annulez le staging en attente.',
 IMPORT_STREAM_CSV_INVALID:'CSV invalide, ligne trop longue, guillemets incorrects ou lecture interrompue.',
 IMPORT_STAGE_INCOMPLETE:'Source incomplète ou en-tête introuvable.',
 ANALYSIS_GROUP_LIMIT:'Trop de groupes analytiques distincts en mémoire. Restreignez le compte à analyser ; aucun résultat partiel enregistré.',
 RECON_ACCOUNT_LIMIT:'Trop de comptes distincts pour le rapprochement.',
 ANALYSIS_LARGE_LIMIT:'Population trop volumineuse pour ces contrôles en mémoire. Utilisez une population plus restreinte.',
 IMPORT_SIZE:'Fichier vide ou supérieur à 16 Mio (limite de cette version).',
 IMPORT_HEADER:'La ligne d’en-tête n’est pas présente ou est invalide.',
 IMPORT_MAPPING:'Vérifiez les champs requis et évitez les colonnes réutilisées.',
 IMPORT_SOURCE_CHANGED:'Le fichier ne correspond plus à celui qui a été analysé.',
 IMPORT_BLOCKED:'Le traitement contient des anomalies bloquantes ou un déséquilibre.',
 IMPORT_CURRENCY_SCALE:'Le nombre de décimales doit correspondre à la devise de la mission.',
 IMPORT_ACCOUNT_TEXT_REQUIRED:'Compte XLSX numérique : convertir le compte en texte à la source sans perdre ses zéros.',
 IMPORT_FORMULA_OR_CELL_TYPE:'Formule ou type de cellule non pris en charge : exporter les valeurs vérifiées.',
 IMPORT_AMOUNT_PRECISION:'Montant ou précision non conforme aux règles.',
 IMPORT_DATE:'Date invalide ou format différent.',
 IMPORT_PERIOD:'Écriture hors exercice de la mission.',
 IMPORT_MOVEMENT:'Débit et crédit simultanés ou mouvement nul.',
 IMPORT_ROW_WIDTH:'Nombre de colonnes différent de l’en-tête.',
 IMPORT_DIRECTION:'Sens non reconnu (D/C, débit/crédit).',
 IMPORT_ENCODING:'Encodage invalide. Vérifiez UTF-8 ou Windows-1252.',
 IMPORT_XLSX_LIMIT:'Classeur trop volumineux après décompression ou expansion des cellules.',
 IMPORT_XLSX_STRUCTURE:'Structure XLSX non prise en charge.',
 IMPORT_SHEET:'Feuille introuvable.',
 IMPORT_ROW_LIMIT:'Limite de 250 000 lignes dépassée.',
 IMPORT_COLUMN_LIMIT:'Limite de colonnes ou de cellule dépassée.',
 IMPORT_FILE_TYPE:'Sélectionnez un CSV ou XLSX.',
 IMPORT_RULES:'Règles de transformation invalides.',
 IMPORT_PROFILE_LIMIT:'Limite des profils atteinte.',
 IMPORT_INTEGRITY:'Empreinte de l’original incorrecte.',
};

export function exportMapping(profile:MappingProfile){
 const payload={schema:"auditos.mapping.v1",name:profile.name,kind:profile.kind,headers:profile.headers,spec:profile.spec};
 const url=URL.createObjectURL(new Blob([JSON.stringify(payload,null,2)],{type:'application/json'}));
 const a=document.createElement('a');a.href=url;a.download='AuditOS_mapping.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
}
export async function readMapping(file:File,inspection:Inspection):Promise<MappingProfile>{
 if(file.size>65536)throw 'IMPORT_PROFILE_INVALID';
 const x:unknown=JSON.parse(await file.text());
 if(!x||typeof x!=='object')throw 'IMPORT_PROFILE_INVALID';
 const p=x as Record<string,unknown>;
 if(p.schema!=='auditos.mapping.v1'||typeof p.name!=='string'||p.name.length>100||p.kind!==inspection.kind||JSON.stringify(p.headers)!==JSON.stringify(inspection.headers)||!p.spec||typeof p.spec!=='object')throw 'IMPORT_PROFILE_INVALID';
 const s=p.spec as Record<string,unknown>;
 const cols=['account','date','label','journal','sequenceRef','debit','credit','amount','direction'];
 for(const key of cols){const val=s[key];if(val==null&&key!=='account'&&key!=='date')continue;if(typeof val!=='number'||!Number.isInteger(val)||val<0||val>=inspection.headers.length)throw 'IMPORT_PROFILE_INVALID'}
 for(const [key,allowed] of Object.entries({mode:['dc','signed','direction'],decimalSeparator:['.',','],groupSeparator:['',' ','.',','],dateFormat:['iso','dmy','excel']})){if(typeof s[key]!=='string'||!allowed.includes(s[key] as string))throw 'IMPORT_PROFILE_INVALID'}
 // Ignore the external format: the current file structure is authoritative. The backend revalidates every mapping and rule.
 return {id:'external',name:p.name,kind:inspection.kind,headers:inspection.headers,spec:s as unknown as ImportSpec};
}
