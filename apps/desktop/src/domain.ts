export type Mode='local'|'cloud'|'private_server';
export type Edition='standard'|'enterprise';
export type Pack='syscohada'|'banking'|'insurance';
export type Theme='light'|'dark'|'system';
export interface Cabinet {name:string;country:string;currency:string;address:string;registration:string;actor:string;mode:Mode}
export interface Profile {schemaVersion:number;cabinet:Cabinet;edition:Edition;role:string}
export const countries=[['CM','Cameroun','XAF'],['CG','Congo','XAF'],['GA','Gabon','XAF'],['TD','Tchad','XAF'],['CF','Rép. centrafricaine','XAF'],['GQ','Guinée équatoriale','XAF'],['CI',"Côte d’Ivoire",'XOF'],['SN','Sénégal','XOF'],['BJ','Bénin','XOF'],['TG','Togo','XOF'],['BF','Burkina Faso','XOF'],['ML','Mali','XOF'],['NE','Niger','XOF'],['GN','Guinée','GNF'],['GW','Guinée-Bissau','XOF'],['CD','R. D. Congo','CDF'],['KM','Comores','KMF']] as const;
export const packDetails=[
 {id:'syscohada',name:'Audit financier SYSCOHADA',description:'Dossier de mission, risques, procédures, données comptables et rapport.',edition:'standard'},
 {id:'banking',name:'Banking',description:'Portefeuilles de crédits, dépôts, opérations et contrôles sectoriels.',edition:'enterprise'},
 {id:'insurance',name:'Insurance',description:'Contrats, primes, sinistres, réassurance et provisions.',edition:'enterprise'}
] as const;
export const canPack=(edition:Edition,pack:Pack)=>edition==='enterprise'||pack==='syscohada';
export const defaultCabinet:Cabinet={name:'',country:'CM',currency:'XAF',address:'',registration:'',actor:'',mode:'local'};
export function validateCabinet(c:Cabinet,step:number):string|null{
 if(step===0&&(!c.name.trim()||!c.actor.trim()))return 'Renseignez le nom du cabinet et le nom de l’acteur local.';
 if(c.name.trim().length>140||c.actor.trim().length>120||c.registration.trim().length>100||c.address.trim().length>250)return 'Un champ dépasse la longueur autorisée.';
 if(!countries.some(x=>x[0]===c.country&&x[2]===c.currency))return 'Vérifiez la juridiction et la devise.';
 return null
}
export function themeValue(t:Theme,prefersDark:boolean){return t==='system'?(prefersDark?'dark':'light'):t}
export const errorMessage=(e:unknown)=>({BUSINESS_DATABASE_MISSING:'La base métier attendue est introuvable. Aucune base ne sera recréée. Fermez AuditOS et restaurez la base correspondante depuis une sauvegarde vérifiée.',BUSINESS_BINDING_MISMATCH:'La base ne correspond pas à ce profil. Aucune réinitialisation. Contactez le support.',BUSINESS_INITIALIZATION_INTERRUPTED:'Initialisation interrompue. Les fichiers sont conservés ; contactez le support.',PROFILE_EXISTS:'Ce cabinet a déjà été configuré.',PROFILE_AUTHENTICATION_FAILED:'La configuration ne peut pas être déchiffrée. Elle a été conservée.',PROFILE_POLICY_MISMATCH:'La politique de licence ne correspond pas à la configuration. Contactez le support.',CREDENTIAL_STORE_UNAVAILABLE:'Le coffre Windows n’est pas accessible.',MISSING_PROFILE_KEY:'La clé du profil est absente. Aucune donnée ne sera réinitialisée.',NATIVE_PROFILE_REQUIRES_WINDOWS:'Le stockage natif M1 exige Windows.',PACK_NOT_ENTITLED:'Ce pack n’est pas inclus dans votre édition.',CLOUD_NOT_IMPLEMENTED:'Le mode Cloud n’est pas encore disponible.',INVALID_CABINET_FIELDS:'Vérifiez les informations du cabinet.'}[String(e)]??String(e));
