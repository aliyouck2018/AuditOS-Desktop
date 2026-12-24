import type {Pack} from './domain';
import type {PlanningRequest} from './planning-api';
import type {MethodologyRequest} from './methodology-api';
import {importErrors,type ImportRequest} from './import-api';
export interface Client{ id:string;code:string;name:string;identifier:string;jurisdiction:string;sector:string;permanentVersion:number;notes:string }
export interface Actor{id:string;name:string;role:'local_admin'|'associate'|'manager'|'auditor'|'read_only';active:boolean}
export interface Mission{id:string;clientId:string;clientName:string;reference:string;missionType:'cac'|'contractual';mandate:string;periodStart:string;periodEnd:string;currency:string;pack:Pack;state:'draft'|'active'|'declined';dueDate:string;leadActorId:string;packVersion:string;methodologyVersion:string}
export interface Decision{independence:'clear'|'issue';conflict:'clear'|'issue';decision:'accept'|'decline';rationale:string;reviewerActorId:string;decidedAt:string}
export interface Task{id:string;title:string;dueDate:string;assigneeId:string;estimatedMinutes:number;status:'todo'|'done'}
export interface Snapshot{clients:Client[];missions:Mission[];actors:Actor[];localActorId:string;cipherVersion:string}
export interface MissionDetail{members:Actor[];decision:Decision|null;tasks:Task[]}
export interface PermanentVersion{version:number;notes:string;createdAt:string}
export interface PermanentDocument{id:string;seriesId:string;version:number;fileName:string;mime:string;sha256:string;byteSize:number;createdAt:string}
export interface DocumentContent{fileName:string;mime:string;sha256:string;contentBase64:string}
export interface JournalEvent{seq:number;action:string;targetId:string;missionId:string|null;actorId:string;occurredAt:string}
type ClientInput=Pick<Client,'code'|'name'|'identifier'|'jurisdiction'|'sector'|'notes'>;
type MissionInput=Pick<Mission,'clientId'|'reference'|'missionType'|'mandate'|'periodStart'|'periodEnd'|'currency'|'pack'|'dueDate'|'leadActorId'>&{memberIds:string[]};
type DecisionInput=Pick<Decision,'independence'|'conflict'|'decision'|'rationale'>;
type TaskInput=Pick<Task,'title'|'dueDate'|'assigneeId'|'estimatedMinutes'>;
export interface LetterInput{templateId:string;letterDate:string;recipient:string;details:string}
export interface LetterTemplate{id:string;title:string;version:string}
export interface LetterDraft{templateId:string;templateVersion:string;title:string;decisionVersion:number;paragraphs:string[];pages?:string[];pdfSha256?:string}
export interface LetterRecord{id:string;templateId:string;templateVersion:string;title:string;version:number;decisionVersion:number;createdAt:string;pdfSha256:string;docxSha256:string}
export type BusinessRequest=ImportRequest|PlanningRequest|MethodologyRequest|
 {action:'snapshot'}|{action:'add_client';input:ClientInput}|{action:'permanent_history';clientId:string}|
 {action:'add_permanent_version';clientId:string;notes:string}|{action:'reuse_permanent_version';clientId:string;version:number}|
 {action:'documents';clientId:string}|{action:'add_document';clientId:string;input:{fileName:string;contentBase64:string;seriesId:string|null}}|
 {action:'document_content';clientId:string;documentId:string}|{action:'add_actor';name:string;role:string}|{action:'set_actor_active';actorId:string;active:boolean}|
 {action:'create_mission';input:MissionInput}|{action:'mission_detail';missionId:string}|{action:'decide';missionId:string;input:DecisionInput}|
 {action:'letter_templates';missionId:string}|{action:'list_letters';missionId:string}|
 {action:'preview_letter';missionId:string;input:LetterInput}|{action:'generate_letter';missionId:string;input:LetterInput;expectedPdfSha256?:string}|
 {action:'polars_check';missionId:string;datasetId:string;offset:number}|
 {action:'letter_content';missionId:string;letterId:string;format:'pdf'|'docx'}|
 {action:'add_task';missionId:string;input:TaskInput}|{action:'complete_task';missionId:string;taskId:string}|{action:'events'};
export async function business<T>(request:BusinessRequest):Promise<T>{
 const invoke=window.__TAURI__?.core?.invoke;
 if(!invoke)throw 'BUSINESS_NATIVE_REQUIRED';
 return invoke<T>('business_dispatch',{request});
}
export async function exportLetter(missionId:string,letterId:string,format:'pdf'|'docx'):Promise<boolean>{
 const invoke=window.__TAURI__?.core?.invoke;
 if(!invoke)throw 'BUSINESS_NATIVE_REQUIRED';
 return invoke<boolean>('export_letter',{missionId,letterId,format});
}
const errors:Record<string,string>={
 ENGINE_NOT_INSTALLED:'Moteur Python absent. Réinstallez AuditOS avec le setup M4.5.',
 ENGINE_TIMEOUT:'Le moteur a dépassé le délai autorisé. Réessayez.',
 ENGINE_SUPERVISION_FAILED:'Impossible de superviser le moteur Python. Aucun traitement effectué.',
 ENGINE_BUSY:'Le moteur traite déjà une demande.',
 ENGINE_REQUEST_INVALID:'Données non acceptées par le moteur (format, caractères ou limites).',
 ENGINE_RESPONSE_INVALID:'Réponse du moteur invalide. Aucun résultat confirmé.',
 ENGINE_OPERATION_FAILED:'Échec du moteur Python. Aucun résultat confirmé.',
 ENGINE_PARITY_MISMATCH:'Écart Rust / Polars. Le résultat candidat est rejeté.',
 LETTER_PREVIEW_REQUIRED:'Aperçu absent ou périmé. Prévisualisez à nouveau.',
 LETTER_EXPORT_FAILED:'Impossible d’enregistrer le fichier à cet emplacement.',
 LETTER_EXPORT_EXISTS:'Ce fichier existe déjà. Choisissez un nouveau nom.',
 LETTER_EXPORT_BUSY:'Un dialogue d’export est déjà ouvert.',
 LETTER_EXPORT_UNAVAILABLE:'Export natif indisponible sur cette plateforme.',

 LETTER_DECISION_REQUIRED:'Enregistrez d’abord la décision de mission.',
 LETTER_TEMPLATE_STATE:'Modèle incompatible avec la décision ou le type de mission.',
 LETTER_TEMPLATE_INVALID:'Modèle de lettre inconnu.',
 LETTER_UNSUPPORTED_CHARACTER:'Un caractère ne peut pas être représenté dans le PDF actuel. Corrigez-le explicitement avant de générer.',
 LETTER_LIMIT:'Limite de 100 projets par mission atteinte.',
 LETTER_INTEGRITY:'Empreinte ou contenu incorrect. Aucun téléchargement effectué.',
 LETTER_RENDER_FAILED:'Impossible de générer les deux formats. Aucun projet enregistré.',
 LETTER_FORMAT_INVALID:'Format inconnu.',
 BUSINESS_DATABASE_MISSING:'La base métier attendue est introuvable. Aucune recréation. Fermez AuditOS et restaurez la sauvegarde correspondante.',
 BUSINESS_BINDING_MISMATCH:'La base ne correspond pas au profil protégé. Aucune réinitialisation.',
 BUSINESS_INITIALIZATION_INTERRUPTED:'Initialisation interrompue. Fichiers conservés ; contactez le support.', 
 BUSINESS_NATIVE_REQUIRED:'Le moteur métier exige l’application native AuditOS. Cette page web ne stocke aucune donnée.',
 BUSINESS_CONSTRAINT:'Cette référence existe déjà, ou une relation requise n’est pas valide.',
 BUSINESS_INVALID_FIELD:'Vérifiez les champs obligatoires et leurs longueurs.',
 BUSINESS_INVALID_DATE:'Date non valide.',BUSINESS_PERIOD_INVALID:'Vérifiez les dates et l’échéance de la mission.',
 BUSINESS_CURRENCY_INVALID:'La devise doit correspondre à la juridiction du client.',
 BUSINESS_COUNTRY_INVALID:'Juridiction non prise en charge.',
 BUSINESS_ACCESS_DENIED:'Accès refusé à ce dossier ou à cette action.',
 BUSINESS_ACCEPTANCE_BLOCKED:'Acceptation bloquée : indépendance ou conflit d’intérêts à résoudre.',
 BUSINESS_MISSION_NOT_ACTIVE:'La mission doit être acceptée avant la planification.',
 BUSINESS_MISSION_NOT_DRAFT:'La décision a déjà été enregistrée.',
 BUSINESS_ACTOR_INVALID:'Collaborateur inactif ou introuvable.',
 BUSINESS_ACTOR_ASSIGNED:'Ce collaborateur reste affecté à une mission active ou en brouillon.',
 BUSINESS_LAST_ADMIN:'L’administrateur local ne peut pas être désactivé.',
 BUSINESS_ROLE_INVALID:'Rôle non autorisé pour cette action.',
 BUSINESS_DOCUMENT_SIZE:'Le fichier doit peser entre 1 octet et 5 Mio.',
 BUSINESS_DOCUMENT_NAME:'Nom de fichier non autorisé.',
 BUSINESS_DOCUMENT_TYPE:'Seuls les PDF, PNG et JPEG dont la signature correspond à l’extension sont acceptés.',
 BUSINESS_DOCUMENT_DUPLICATE:'Le contenu est identique à la dernière version.',
 BUSINESS_DOCUMENT_INTEGRITY:'Empreinte incorrecte. Aucun téléchargement effectué.',
 BUSINESS_DB_AUTHENTICATION_FAILED:'Base métier illisible. Aucune réinitialisation automatique.',
 BUSINESS_PROFILE_MISSING:'La base métier existe mais son profil est absent. Aucune réinitialisation.',
 BUSINESS_REGISTRY_LIMIT:'Limite du registre atteinte dans cette version de développement.',
 BUSINESS_DB_ERROR:'Opération impossible dans la base métier. Aucune confirmation d’enregistrement.',
 SQLCIPHER_REQUIRED:'Le moteur SQLCipher n’est pas disponible.',
 PACK_NOT_ENTITLED:'Ce pack nécessite une licence Enterprise.',
 M4_VERSION_CONFLICT:'Une nouvelle version a été enregistrée. Actualisez avant de poursuivre.',
 M4_VERSION_LIMIT:'Limite de versions atteinte pour cette mission.',
 M4_EVIDENCE_REQUIRED:'Sélectionnez des preuves distinctes (30 au maximum).',
 M4_EVIDENCE_SCOPE:'Une pièce ne relève pas du dossier permanent de ce client.',
 M4_ASSESSMENT_REQUIRED:'Documentez la version courante de la connaissance de l’entité.',
 M4_AMOUNT_INVALID:'Montant entier positif hors format ou limites.',
 M4_RATE_INVALID:'Taux décimal invalide ou incohérent.',
 M4_THRESHOLD_INVALID:'Seuils arrondis incohérents ou nuls.',
 M4_PACK_NOT_SUPPORTED:'Référentiel de planification sectoriel non disponible.',
 M4_CANDIDATE_ACK_REQUIRED:'Reconnaissez le statut candidat du référentiel.',
 M4_TEMPLATE_INVALID:'Le modèle est déjà utilisé ou incompatible avec les liens sélectionnés.',
 M4_SCOPE_REQUIRED:'Définissez d’abord le cycle dans le périmètre.',
 M4_SCOPE_HAS_RISKS:'Un risque existant empêche de retirer ce cycle.',
 M4_RELATION_INVALID:'Vérifiez les relations et les références sélectionnées.',
 M4_ACCOUNT_NOT_FOUND:'Un compte exact ne figure pas dans le Grand Livre sélectionné.',
 M4_EVALUATION_REQUIRED:'Une évaluation actuelle et complète des risques et seuils est requise.',
 M4_CONTROL_DESIGN_REQUIRED:'Une conception adéquate doit être documentée avant de conclure à l’efficacité.',
 M4_COMPARE_SCOPE:'Les missions ou jeux de données ne sont pas comparables (client, exercice, devise, échelle ou source identique).',
 M4_COMPARE_ACCOUNT_LIMIT:'La limite de comptes distincts du comparatif est atteinte.',
 M4_RECORD_LIMIT:'Limite de fiches, révisions ou comparatifs atteinte.',
 M4_DATA_INTEGRITY:'Données de planification illisibles.',
 BUSINESS_SCHEMA_UNSUPPORTED:'Version de base non prise en charge.',
 BUSINESS_PROFILE_MISMATCH:'Le profil ne correspond pas à la base métier.',
};
export const businessError=(e:unknown)=>errors[String(e)]??importErrors[String(e)]??String(e);
export const roleLabel=(r:string)=>({local_admin:'Administrateur local',associate:'Associé',manager:'Chef de mission',auditor:'Auditeur',read_only:'Lecture seule'}[r]??r);
export const stateLabel=(s:string)=>({draft:'Brouillon',active:'Active',declined:'Refusée'}[s]??s);
export function dateLabel(s:string){return /^\d{4}-\d{2}-\d{2}$/.test(s)?s.split('-').reverse().join('/'):s}
export async function fileBase64(f:File):Promise<string>{
 if(f.size===0||f.size>5*1024*1024)throw 'BUSINESS_DOCUMENT_SIZE';
 const a=new Uint8Array(await f.arrayBuffer());let str='';
 for(let i=0;i<a.length;i+=8192)str+=String.fromCharCode(...a.subarray(i,i+8192));
 return btoa(str);
}
export function downloadDocument(doc:DocumentContent){
 const bytes=Uint8Array.from(atob(doc.contentBase64),c=>c.charCodeAt(0));
 const url=URL.createObjectURL(new Blob([bytes],{type:'application/octet-stream'}));
 const a=document.createElement('a');a.href=url;a.download=doc.fileName;a.rel='noopener';document.body.append(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(url),1000);
}
