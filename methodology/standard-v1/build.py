"""Build candidate catalogues from original curated seed scenarios. Python standard library only."""
from pathlib import Path
import csv, json, sys, hashlib, collections
HERE=Path(__file__).resolve().parent
VERSION="1.0.0-rc.1"
TABLES=["cycles","assertions","risks","controls","questions","procedures","tests","workpapers"]
def read(name,n):
    for i,line in enumerate((HERE/name).read_text().splitlines(),1):
        if not line.strip() or line.startswith("#"): continue
        cells=[s.strip() for s in line.split("|")]
        assert len(cells)==n and all(cells),(name,i,cells)
        yield cells
def id_(kind,c,i,s=""):
    return f"STD-{kind}-{c}-{i:03d}"+(f"-{s}" if s else "")
def nums(c,ns):
    return [id_("R",c,int(n)) for n in ns.split(";")]
def dump(p,value):
    p.write_text(json.dumps(value,ensure_ascii=False,indent=2)+"\n",encoding="utf8")
def build():
    d={t:[] for t in TABLES}
    def add(t,**row):
        d[t].append(row)
        return row
    for c,name,scope,isa in read("cycles.psv",4):
        add("cycles",id=c,title=name,scope=scope,isa_topics=["ISA "+i for i in isa.split(";")],source_ids=["SRC-IAASB-2026","SRC-OHADA-AUDCIF","SRC-OHADA-AUDIT"])
    for code,title,definition in [
        ("T_OCC","Réalité","Les transactions et événements enregistrés ont eu lieu et concernent l'entité."),
        ("T_COM","Exhaustivité","Les transactions et informations qui devaient être enregistrées l'ont été."),
        ("T_ACC","Exactitude","Les montants et données liés aux transactions sont enregistrés de manière appropriée."),
        ("T_CUT","Séparation des exercices","Les transactions sont enregistrées dans la période appropriée."),
        ("T_CLA","Classement","Les transactions sont enregistrées dans les comptes appropriés."),
        ("T_PRE","Présentation","Transactions et informations associées sont regroupées ou ventilées de façon appropriée et décrites clairement."),
        ("B_EXI","Existence","Actifs, passifs et capitaux propres existent."),
        ("B_RIG","Droits et obligations","L'entité détient les droits sur actifs et les passifs représentent ses obligations."),
        ("B_COM","Exhaustivité","Les soldes et informations qui devaient figurer dans les états y figurent."),
        ("B_VAL","Exactitude, évaluation et imputation","Les soldes sont enregistrés aux montants appropriés, ajustements compris."),
        ("B_CLA","Classement","Les soldes sont affectés aux rubriques appropriées."),
        ("B_PRE","Présentation","Soldes et informations associées sont regroupés ou ventilés et décrits clairement.")]:
        add("assertions",id=code,title=title,scope="Transactions et informations" if code.startswith("T") else "Soldes et informations",definition=definition,source_ids=["SRC-ISA315"])
    cycles={r["id"]:r for r in d["cycles"]}
    c=None; i=0
    scenarios={}
    for line in (HERE/"scenarios.psv").read_text().splitlines():
        if not line.strip() or line.startswith("#"): continue
        if line.startswith("@"):
            c=line[1:]; i=0; assert c in cycles; continue
        i+=1
        title,ass,prefix,control,ce,response,evidence=line.split("|")
        rid=id_("R",c,i); cid=id_("C",c,i,"A")
        fs=ass=="FS"
        scenarios[(c,i)]=rid
        add("risks",id=rid,cycle_id=c,title=title,scope="financial_statements" if fs else "assertion",assertion_ids=[] if fs else ass.split(","),account_prefixes=[] if prefix=="-" else prefix.split(";"),isa_topics=cycles[c]["isa_topics"],source_ids=["SRC-IAASB-2026","SRC-ISA315","SRC-OHADA-AUDCIF"],assessment="à évaluer en mission; aucun score ni risque significatif prédéfini")
        add("controls",id=cid,cycle_id=c,title=control,risk_ids=[rid],expected_evidence=ce,kind="contrôle attendu, existence à confirmer")
        add("questions",id=id_("Q",c,i,"A1"),cycle_id=c,title=f"Qui assure ce contrôle, selon quelle fréquence et quelles exceptions ? Contrôle attendu : {control}.",control_ids=[cid],response_options=["Oui","Partiellement","Non","Non applicable","Non évalué"],evidence=ce,requires_comment=True)
        add("questions",id=id_("Q",c,i,"A2"),cycle_id=c,title=f"Pouvez-vous présenter un exemple récent ({ce}) et expliquer le traitement des exceptions ?",control_ids=[cid],response_options=["Oui","Partiellement","Non","Non applicable","Non évalué"],evidence=ce,requires_comment=True)
        # The control test is distinct from the direct audit response; not a mandate to rely.
        add("procedures",id=id_("P",c,i,"CT"),cycle_id=c,title=f"{'Évaluer la conception et la mise en œuvre de' if fs else 'Tester, si recours prévu, le fonctionnement de'} ce contrôle : {control}.",risk_ids=[rid],control_ids=[cid],kind="risk_assessment" if fs else "test_of_controls",expected_evidence=ce,method=("Entretien et inspection d'un exemple de mise en œuvre; compléter si nécessaire par d'autres éléments probants." if fs else "Définir population et fréquence; sélectionner les occurrences selon stratégie documentée; inspecter preuve, auteur, date, dérogation et suivi. Documenter écarts et incidence sur la confiance."),condition="Adapter au risque et à la mission; pas de confiance automatique.")
        add("procedures",id=id_("P",c,i,"AR"),cycle_id=c,title=response,risk_ids=[rid],control_ids=[],kind="risk_assessment" if fs else "substantive_or_other_response",expected_evidence=evidence,method=response,condition="Déterminer nature, calendrier, étendue et pertinence; corroborer résultats; conclusion par auditeur.")
    for c,n,control,evidence in read("additional_controls.psv",4):
        i=int(n); rid=scenarios[c,i]; cid=id_("C",c,i,"B")
        add("controls",id=cid,cycle_id=c,title=control,risk_ids=[rid],expected_evidence=evidence,kind="contrôle complémentaire, existence à confirmer")
        add("questions",id=id_("Q",c,i,"B1"),cycle_id=c,title=f"Ce contrôle complémentaire est-il mis en œuvre ? {control}. Présenter {evidence} et préciser le suivi des exceptions.",control_ids=[cid],response_options=["Oui","Partiellement","Non","Non applicable","Non évalué"],evidence=evidence,requires_comment=True)
    # Explicit shared responses, not a generated cartesian product.
    rel=[("CLT",6,"VEN",2),("CLT",6,"ACH",1),("TRE",3,"CLT",8),("PAY",11,"CLT",8),("PRE",9,"IMO",7),("PAR",14,"PRE",10),("CON",9,"VEN",7)]
    for c,i,other,j in rel:
        # CLT 8 is generic integrity prerequisite for treasury/payroll; not a substitute for specific reconciliations.
        proc=next(p for p in d["procedures"] if p["id"]==id_("P",other,j,"AR"))
        proc["risk_ids"].append(scenarios[c,i])
    # Correct relation PAR14 -> PRE10 is not sufficiently specific; use related-party guarantee instead.
    proc=next(p for p in d["procedures"] if p["id"]==id_("P","PRE",10,"AR"))
    proc["risk_ids"].remove(scenarios["PAR",14]); proc["risk_ids"].append(scenarios["PAR",9])
    for i,(c,ns,title,status,action,inputs,logic,limits) in enumerate(read("tests.psv",8),1):
        add("tests",id=id_("T",c,i),cycle_id=c,title=title,risk_ids=nums(c,ns),status="m3_capability" if status=="M3" else "design_only",engine_action=None if action=="-" else action,inputs=inputs,logic=logic,limitation=limits,engine_rule=("gl-native-v2" if action.startswith("analyze_import") else "m3-analysis-v3") if status=="M3" else None,source_ids=["SRC-M3"] if status=="M3" else [],interpretation="Indicateur ou contrôle de qualité; aucune conclusion automatique.")
    wi=collections.Counter()
    for c,title,ns,fields in read("workpapers.psv",4):
        wi[c]+=1
        risks=nums(c,ns)
        procedures=[p["id"] for p in d["procedures"] if set(p["risk_ids"]) & set(risks)]
        add("workpapers",id=id_("W",c,wi[c]),cycle_id=c,title=title,risk_ids=risks,procedure_ids=procedures,specific_fields=fields.split(";"),common_fields=["Objectif et périmètre","Population et provenance (dataset, version, empreinte, traitement)","Stratégie et sélection","Résultats et références des pièces","Exceptions et incidences","Conclusion motivée (sans conclusion automatique)","Préparateur et date","Réviseur distinct et date","Statut / version"],status="template_only")
    return d
def validate(d):
    refs={t:{r["id"] for r in d[t]} for t in TABLES}; allids=[r["id"] for t in TABLES for r in d[t]]
    assert len(allids)==len(set(allids))
    assert len(d["cycles"])==17 and len(d["assertions"])==12
    assert len(d["risks"])==255 and len(d["controls"])==306 and len(d["questions"])==561 and len(d["procedures"])==510 and len(d["tests"])==48 and len(d["workpapers"])==68
    fields={"cycle_id":"cycles","assertion_ids":"assertions","risk_ids":"risks","control_ids":"controls","procedure_ids":"procedures"}
    sources=json.loads((HERE/"sources.json").read_text())
    for t in TABLES:
        assert len({r["title"] for r in d[t]})==len(d[t]) or t in ["assertions","questions","procedures"],t
        for r in d[t]:
            for field,target in fields.items():
                if field in r:
                    values=r[field] if isinstance(r[field],list) else [r[field]]
                    assert len(values)==len(set(values)) and set(values)<=refs[target],(t,r["id"],field)
            assert set(r.get("source_ids",[]))<={s["id"] for s in sources}
    for r in d["risks"]:
        assert bool(r["assertion_ids"])==(r["scope"]=="assertion")
        assert any(r["id"] in c["risk_ids"] for c in d["controls"])
        assert sum(r["id"] in p["risk_ids"] for p in d["procedures"])>=2
        assert any(r["id"] in w["risk_ids"] for w in d["workpapers"])
        assert all(p.isdigit() and len(p) in (1,2) and p[0] in "123456789" for p in r["account_prefixes"])
    for c in d["controls"]:
        assert any(c["id"] in q["control_ids"] for q in d["questions"])
    assert all(t["engine_action"] and t["engine_rule"] for t in d["tests"] if t["status"]=="m3_capability")
    assert all(t["engine_rule"] is None for t in d["tests"] if t["status"]=="design_only")
    assert all(sum(r["cycle_id"]==c["id"] for r in d["risks"])==15 for c in d["cycles"])
    assert all(sum(w["cycle_id"]==c["id"] for w in d["workpapers"])==4 for c in d["cycles"])
    return {"status":"PASS","scope":"structure, keys, relations, coverage, counts and status; not a professional review","counts":{t:len(d[t]) for t in TABLES},"m3_capabilities":sum(t["status"]=="m3_capability" for t in d["tests"]),"design_only_tests":sum(t["status"]=="design_only" for t in d["tests"]),"risk_coverage":{"control":255,"procedure_min_2":255,"workpaper":255},"cross_cycle_procedure_relations":sum(sum(not rid.startswith("STD-R-"+p["cycle_id"]+"-") for rid in p["risk_ids"]) for p in d["procedures"])}
def main():
    out=Path(sys.argv[1]) if len(sys.argv)>1 else HERE/"generated"
    out.mkdir(parents=True,exist_ok=True)
    data=build(); result=validate(data); sources=json.loads((HERE/"sources.json").read_text())
    manifest={"pack":"Standard SYSCOHADA","pack_id":"STD","pack_version":VERSION,"schema_version":1,"review_status":"candidate_unreviewed","generated_date":"2026-12-23","locale":"fr","sources":sources,"counts":result["counts"],"notice":"Référentiel original candidat, non approuvé pour usage professionnel. Vérifier normes en vigueur, pays, période et mission; ne pas utiliser comme checklist obligatoire."}
    dump(out/"manifest.json",manifest); dump(out/"validation.json",result)
    for t in TABLES:
        dump(out/(t+".json"),data[t])
        keys=list(dict.fromkeys(k for row in data[t] for k in row))
        with (out/(t+".csv")).open("w",encoding="utf-8-sig",newline="") as f:
            writer=csv.DictWriter(f,keys,delimiter=";"); writer.writeheader()
            for row in data[t]:
                writer.writerow({k:json.dumps(v,ensure_ascii=False) if isinstance(v,(list,dict,bool)) else v for k,v in row.items()})
    # Normalized many-to-many relationship export (forward refs remain canonical).
    relations=[]
    for t in TABLES:
        for row in data[t]:
            for f,name in [("assertion_ids","assertion"),("risk_ids","risk"),("control_ids","control"),("procedure_ids","procedure"),("account_prefixes","account_prefix")]:
                relations.extend({"from_id":row["id"],"relation":name,"to_id":v} for v in row.get(f,[]))
    dump(out/"relations.json",relations)
    with (out/"relations.csv").open("w",encoding="utf-8-sig",newline="") as f:
        w=csv.DictWriter(f,["from_id","relation","to_id"],delimiter=";");w.writeheader();w.writerows(relations)
    payload={"manifest":manifest,"validation":result,"catalogues":data}
    template=(HERE/"explorer.html").read_text()
    html=template.replace("__AUDITOS_DATA__",json.dumps(payload,ensure_ascii=False,separators=(",",":")).replace("</","<\\/"))
    (out/"AuditOS_Methodology_Foundation_V1.html").write_text(html,encoding="utf8")
    print(json.dumps(result,ensure_ascii=False,indent=2))
if __name__=="__main__": main()
