export interface ImportSource { fileName:string; contentBase64:string }
export interface ImportFormat {headerRow:number;delimiter:string;encoding:string;sheet:string|null}
export interface ImportSpec {format:ImportFormat; account:number;date:number;label:number|null;journal?:number|null;sequenceRef?:number|null;mode:string;debit:number|null;credit:number|null;amount:number|null;direction:number|null;decimalSeparator:string;groupSeparator:string;dateFormat:string;scale:number}
export interface Inspection{fileName:string;sha256:string;bytes:number;kind:string;headers:string[];headerCandidates:{row:number;columns:number;score:number}[];sheets:string[];records:number;preview:{sourceRow:number;cells:string[]}[]}
export interface Entry{sourceRow:number;account:string;date:string;label:string;debitMinor:string;creditMinor:string;journal?:string;sequenceRef?:string}
export interface ImportReport{sha256:string;records:number;validRecords:number;invalidRecords:number;issueCounts:Record<string,number>;issues:{sourceRow:number;code:string}[];issuesTruncated:boolean;debitMinor:string;creditMinor:string;differenceMinor:string;scale:number;currency:string;status:string;preview:Entry[];transformationJournal:{rule:string;description:string;scale?:number}[]}
export interface MappingProfile{id:string;name:string;kind:string;headers:string[];spec:ImportSpec}
export interface Dataset{id:string;version:number;fileName:string;sha256:string;records:number;debitMinor:string;creditMinor:string;scale:number;currency:string;reason:string;status:string;createdAt:string}
export interface ReferenceSpec {format:ImportFormat; kind:'balance'|'bank';account:number|null;date:number|null;debit:number|null;credit:number|null;amount:number|null;opening:number|null;closing:number|null;label:number|null;decimalSeparator:string;groupSeparator:string;dateFormat:string;currency:string;periodStart:string;periodEnd:string;comparableScope:string;bankAccount:string;bankSign:string;days:number}
export interface AnalyticsSpec {cutoffDays:number;nearDays:number;account:string}
type Scope={missionId:string;datasetId:string};
type RunScope=Scope&{runId:string};
export type ImportRequest=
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
 RECON_SCOPE:'Devise, exercice et justification de périmètre requis.',
 RECON_GROUP:'Sélection invalide : 1:1, 1:N ou N:1, lignes distinctes.',
 RECON_SUM:'Les montants nets ou leurs sens ne concordent pas.',
 RECON_WINDOW:'Dates hors fenêtre choisie.',
 RECON_ALREADY_ALLOCATED:'Une ligne est déjà affectée dans ce traitement.',
 RECON_BANK_LIMIT:'Compte ou relevé vide, ou plus de 5 000 lignes par côté.',
 RECON_DUPLICATE_ACCOUNT:'Compte répété dans la balance indépendante.',
 RECON_OPEN_CLOSE:'Mapper ensemble les soldes d’ouverture et de clôture.',
 ANALYSIS_RULES:'Fenêtre de 0 à 31 jours requise.',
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
 IMPORT_XLSX_LIMIT:'Classeur trop volumineux après décompression.',
 IMPORT_XLSX_STRUCTURE:'Structure XLSX non prise en charge.',
 IMPORT_SHEET:'Feuille introuvable.',
 IMPORT_ROW_LIMIT:'Limite de 250 000 lignes dépassée.',
 IMPORT_COLUMN_LIMIT:'Limite de colonnes ou de cellule dépassée.',
 IMPORT_FILE_TYPE:'Sélectionnez un CSV ou XLSX.',
 IMPORT_RULES:'Règles de transformation invalides.',
 IMPORT_PROFILE_LIMIT:'Limite des profils atteinte.',
 IMPORT_INTEGRITY:'Empreinte de l’original incorrecte.',
};
