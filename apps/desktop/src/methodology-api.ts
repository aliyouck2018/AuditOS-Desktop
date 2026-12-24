// Native contract for M4.2/M4.3 (wireframes await approval). No simulated storage.
import {business} from './business-api';
type Evidence={id:string;fileName:string;version:number;sha256:string};
type Rating='not_assessed'|'low'|'medium'|'high';
type Entity={entityId:string|null;templateId:string|null};
export type MethodChange=
 {kind:'scope';cycleIds:string[];rationale:string}|
 (Entity&{kind:'risk';cycleId:string;scope:'assertion'|'financial_statements';title:string;description:string;assertionIds:string[];accounts:string[];datasetId:string|null;likelihood:Rating;impact:Rating;residual:Rating;significant:boolean|null;state:'draft'|'evaluated'|'not_applicable';rationale:string;evidenceIds:string[]})|
 (Entity&{kind:'control';title:string;riskIds:string[];owner:string;frequency:string;design:'not_assessed'|'adequate'|'inadequate';effectiveness:'not_tested'|'effective'|'ineffective';conclusion:string;evidenceIds:string[]})|
 {kind:'question';controlId:string;questionId:string;response:'Oui'|'Partiellement'|'Non'|'Non applicable'|'Non évalué';comment:string;evidenceIds:string[]}|
 (Entity&{kind:'procedure';title:string;riskIds:string[];assigneeId:string;objective:string;method:string;rationale:string;state:'draft'|'planned'|'withdrawn';datasetId:string|null;runId:string|null});
export type MethodologyRequest=
 {action:'methodology_catalogue'|'methodology_detail'|'comparison_candidates'|'comparison_list';missionId:string}|
 {action:'bind_methodology';missionId:string;expectedHash:string;rationale:string;candidateAck:boolean}|
 {action:'methodology_change';missionId:string;expectedRevision:number;change:MethodChange}|
 {action:'methodology_history';missionId:string;kind:MethodChange['kind'];entityId:string;before:number}|
 {action:'compare_movements';missionId:string;datasetId:string;priorMissionId:string;priorDatasetId:string;rationale:string}|
 {action:'comparison_page';missionId:string;runId:string;after:string;limit:number};
export type MethodRecord={id:string;kind:MethodChange['kind'];revision:number;content:MethodChange&{evidence?:Evidence[]};authorId:string;createdAt:string;stale?:boolean};
export type MethodologyDetail={binding:null|{packId:string;version:string;sha256:string;rationale:string;status:'candidate_unreviewed'};revision:number;assessmentVersion:number;materialityVersion:number;records:MethodRecord[];uncoveredRiskIds:string[];pendingRiskIds:string[];coverageNotice:string};
export type ComparisonRow={account:string;currentDebit:string|null;currentCredit:string|null;currentNet:string|null;priorDebit:string|null;priorCredit:string|null;priorNet:string|null;netDelta:string|null;relativePct:string|null;presence:'both'|'current_only'|'prior_only'};
export const methodology=<T>(request:MethodologyRequest)=>business<T>(request);
