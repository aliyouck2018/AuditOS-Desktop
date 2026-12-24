// M4.1 native planning contract.
// The native repository validates all inputs and calculates thresholds.
import {business} from './business-api';
export interface PlanningEvidence {id:string;fileName:string;sha256:string;version:number}
export interface AssessmentInput {
 activity:string;governance:string;processSummary:string;informationSystems:string;
 legalContext:string;keyChanges:string;evidenceIds:string[];state:'draft'|'documented';rationale:string;
}
export interface MaterialityInput {
 baseType:'revenue'|'assets'|'profit_before_tax'|'equity'|'expenses'|'other';
 baseMinor:string;globalRate:string;performanceRate:string;trivialRate:string;
 rationale:string;evidenceIds:string[];assessmentVersion:number;
}
export interface MaterialityContent extends MaterialityInput {
 currency:string;globalMinor:string;performanceMinor:string;trivialMinor:string;
 ruleVersion:string;evidence:PlanningEvidence[];status:'documented_not_independently_reviewed';
}
type Version<T>={version:number;content:T;authorId:string;createdAt:string};
export interface PlanningDetail {
 currency:string;clientId:string;assessments:Version<AssessmentInput&{evidence:PlanningEvidence[]}>[];
 materiality:Version<MaterialityContent>[];materialityStale:boolean;
 ruleVersion:string;status:'human_decision_required';
}
export type PlanningRequest=
 {action:'planning_detail';missionId:string}|
 {action:'save_assessment';missionId:string;expectedVersion:number;input:AssessmentInput}|
 {action:'preview_materiality';missionId:string;input:MaterialityInput}|
 {action:'save_materiality';missionId:string;expectedVersion:number;input:MaterialityInput};
export const planning=(request:PlanningRequest)=>business<PlanningDetail>(request);
