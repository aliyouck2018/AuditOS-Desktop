//! M4.3 — reproducible exact movement comparison N/N-1, not closing balances.
use super::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
const RULE: &str = "m4-movement-comparison-v2";
const MAX_ACCOUNTS: usize = 100_000;
#[derive(Clone)]
struct Period {
    client: String,
    currency: String,
    start: String,
    end: String,
}
fn prior_date(current: &str, prior: &str) -> bool {
    if current.len() != 10 || prior.len() != 10 {
        return false;
    }
    let (a, b) = (current[..4].parse::<i32>(), prior[..4].parse::<i32>());
    matches!((a,b),(Ok(a),Ok(b)) if a==b+1) && current[4..] == prior[4..]
}
// Both boundaries must be shifted by one year and periods must be disjoint.
fn comparable_period(current: &Period, prior_start: &str, prior_end: &str) -> bool {
    prior_date(&current.start, prior_start)
        && prior_date(&current.end, prior_end)
        && prior_end < current.start.as_str()
}
fn flag_legacy_overlap(mut meta: Value) -> Value {
    if let (Some(start), Some(end)) = (
        meta["currentPeriod"][0].as_str(),
        meta["priorPeriod"][1].as_str(),
    ) {
        if end >= start {
            meta["invalidLegacyScope"] = json!(true);
            meta["notice"]=json!("Comparatif historique invalide : exercices chevauchants. Ne pas utiliser ; relancer sur deux exercices distincts.");
        }
    }
    meta
}
fn pct(delta: i128, prior: i128) -> Option<String> {
    if prior == 0 {
        return None;
    }
    let n = (delta.abs() * 10000 + prior.abs() / 2) / prior.abs();
    Some(format!(
        "{}{}.{:02}",
        if delta < 0 && n != 0 { "-" } else { "" },
        n / 100,
        n % 100
    ))
}
impl Repository {
    fn compare_period(&self, mission: &str) -> Result<Period> {
        self.planning_scope(mission, false)?;
        db(self.conn.query_row("SELECT client_id,currency,period_start,period_end FROM mission WHERE firm_id=? AND id=?",params![self.firm_id,mission],|r|Ok(Period{client:r.get(0)?,currency:r.get(1)?,start:r.get(2)?,end:r.get(3)?})))
    }
    fn compare_meta(&self, mission: &str, ds: &str) -> Result<Value> {
        let (sha,version,scale,currency,count,status):(String,i64,i64,String,i64,String)=self.conn.query_row("SELECT sha256,version,scale,currency,row_count,status FROM import_dataset WHERE firm_id=? AND mission_id=? AND id=?",params![self.firm_id,mission,ds],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))).map_err(|_|"BUSINESS_ACCESS_DENIED")?;
        Ok(
            json!({"missionId":mission,"datasetId":ds,"sha256":sha,"version":version,"scale":scale,"currency":currency,"rowCount":count,"status":status}),
        )
    }
    fn compare_totals(&self, mission: &str, ds: &str) -> Result<BTreeMap<String, (i128, i128)>> {
        let mut out = BTreeMap::new();
        let mut q=db(self.conn.prepare("SELECT account,debit_minor,credit_minor FROM import_entry WHERE firm_id=? AND mission_id=? AND dataset_id=? ORDER BY account,source_row"))?;
        let mut rows = db(q.query(params![self.firm_id, mission, ds]))?;
        let mut n = 0u64;
        while let Some(row) = db(rows.next())? {
            let code: String = db(row.get(0))?;
            let d: i64 = db(row.get(1))?;
            let c: i64 = db(row.get(2))?;
            let e = out.entry(code).or_insert((0i128, 0i128));
            e.0 += d as i128;
            e.1 += c as i128;
            if out.len() > MAX_ACCOUNTS {
                return Err("M4_COMPARE_ACCOUNT_LIMIT".into());
            }
            n += 1;
            if n % 4096 == 0 {
                crate::jobs::checkpoint(4096)?;
            }
        }
        crate::jobs::checkpoint(n % 4096)?;
        Ok(out)
    }
    pub fn comparison_candidates(&self, mission: &str) -> Result<Value> {
        let p = self.compare_period(mission)?;
        let mut q=db(self.conn.prepare("SELECT m.id,m.mission_ref,m.period_start,m.period_end FROM mission m JOIN mission_member mm ON m.firm_id=mm.firm_id AND m.id=mm.mission_id WHERE m.firm_id=? AND m.client_id=? AND m.currency=? AND m.pack='syscohada' AND m.state='active' AND mm.actor_id=? AND m.id<>? ORDER BY m.period_end DESC LIMIT 200"))?;
        let rows = db(q.query_map(
            params![self.firm_id, p.client, p.currency, self.actor_id, mission],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            },
        ))?;
        let mut out = vec![];
        for row in rows {
            let (id, reference, start, end) = db(row)?;
            if comparable_period(&p, &start, &end) {
                out.push(json!({"missionId":id,"reference":reference,"periodStart":start,"periodEnd":end,"datasets":self.import_datasets(&id)?}))
            }
        }
        Ok(json!(out))
    }
    pub fn compare_movements(
        &mut self,
        mission: &str,
        ds: &str,
        prior: &str,
        prior_ds: &str,
        rationale: &str,
    ) -> Result<Value> {
        self.planning_scope(mission, true)?;
        let p = self.compare_period(mission)?;
        let q = self.compare_period(prior)?;
        if mission == prior
            || p.client != q.client
            || p.currency != q.currency
            || !comparable_period(&p, &q.start, &q.end)
        {
            return Err("M4_COMPARE_SCOPE".into());
        }
        let current = self.compare_meta(mission, ds)?;
        let previous = self.compare_meta(prior, prior_ds)?;
        if current["currency"] != previous["currency"]
            || current["scale"] != previous["scale"]
            || current["currency"] != p.currency
            || current["sha256"] == previous["sha256"]
        {
            return Err("M4_COMPARE_SCOPE".into());
        }
        let reason = text(rationale, 4000, true)?;
        let count: i64 = db(self.conn.query_row(
            "SELECT COUNT(*) FROM m4_compare WHERE firm_id=? AND mission_id=?",
            params![self.firm_id, mission],
            |r| r.get(0),
        ))?;
        if count >= 30 {
            return Err("M4_RECORD_LIMIT".into());
        }
        let cur = self.compare_totals(mission, ds)?;
        let prev = self.compare_totals(prior, prior_ds)?;
        let mut keys = std::collections::BTreeSet::new();
        keys.extend(cur.keys());
        keys.extend(prev.keys());
        if keys.len() > MAX_ACCOUNTS {
            return Err("M4_COMPARE_ACCOUNT_LIMIT".into());
        }
        let run = id();
        let meta = json!({"id":run,"current":current,"prior":previous,"currentPeriod":[p.start,p.end],"priorPeriod":[q.start,q.end],"ruleVersion":RULE,
            "rationale":reason,"accountCount":keys.len(),"notice":"Mouvements GL, pas soldes de clôture. Comptes textuels exacts sans remapping. Absence de compte distincte d'un zéro. Pourcentage sur valeur absolue du net N-1 ; non calculé si absent ou zéro. Comparabilité à confirmer par l'auditeur."});
        let tx = db(self.conn.transaction())?;
        db(tx.execute("INSERT INTO m4_compare(firm_id,mission_id,id,dataset_id,prior_mission_id,prior_dataset_id,metadata_json,created_by) VALUES(?,?,?,?,?,?,?,?)",params![self.firm_id,mission,run,ds,prior,prior_ds,meta.to_string(),self.actor_id]))?;
        {
            let mut st = db(tx.prepare("INSERT INTO m4_compare_row VALUES(?,?,?,?,?)"))?;
            for (i, k) in keys.iter().enumerate() {
                let n = cur.get(*k);
                let o = prev.get(*k);
                let cn = n.map(|v| v.0 - v.1);
                let pn = o.map(|v| v.0 - v.1);
                let delta = cn.unwrap_or(0) - pn.unwrap_or(0);
                let result = json!({"account":k,"currentDebit":n.map(|v|v.0.to_string()),"currentCredit":n.map(|v|v.1.to_string()),"currentNet":cn.map(|v|v.to_string()),
                "priorDebit":o.map(|v|v.0.to_string()),"priorCredit":o.map(|v|v.1.to_string()),"priorNet":pn.map(|v|v.to_string()),
                "netDelta":if n.is_some()&&o.is_some(){Some(delta.to_string())}else{None},"relativePct":if n.is_some()&&o.is_some(){pct(delta,pn.unwrap_or(0))}else{None},
                "presence":if n.is_none(){"prior_only"}else if o.is_none(){"current_only"}else{"both"}});
                db(st.execute(params![self.firm_id, mission, run, k, result.to_string()]))?;
                if i % 4096 == 0 {
                    // Check cancellation; account output is not a source row.
                    crate::jobs::checkpoint(0)?;
                }
            }
        }
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "movement_comparison_saved",
            &run,
        )?;
        crate::jobs::commit_barrier()?;
        db(tx.commit())?;
        Ok(meta)
    }
    pub fn comparison_list(&self, mission: &str) -> Result<Value> {
        self.planning_scope(mission, false)?;
        let mut q=db(self.conn.prepare("SELECT metadata_json FROM m4_compare WHERE firm_id=? AND mission_id=? ORDER BY created_at DESC,id"))?;
        let rows = db(q.query_map(params![self.firm_id, mission], |r| r.get::<_, String>(0)))?;
        let mut out = vec![];
        for row in rows {
            let r: Value = serde_json::from_str(&db(row)?).map_err(|_| "M4_DATA_INTEGRITY")?;
            out.push(flag_legacy_overlap(r))
        }
        Ok(json!(out))
    }
    pub fn comparison_page(
        &self,
        mission: &str,
        run: &str,
        after: &str,
        limit: usize,
    ) -> Result<Value> {
        self.planning_scope(mission, false)?;
        if limit == 0 || limit > 200 || after.len() > 128 {
            return Err("BUSINESS_INVALID_FIELD".into());
        }
        let meta: String = self
            .conn
            .query_row(
                "SELECT metadata_json FROM m4_compare WHERE firm_id=? AND mission_id=? AND id=?",
                params![self.firm_id, mission, run],
                |r| r.get(0),
            )
            .map_err(|_| "BUSINESS_ACCESS_DENIED")?;
        let mut q=db(self.conn.prepare("SELECT content_json FROM m4_compare_row WHERE firm_id=? AND mission_id=? AND compare_id=? AND account>? ORDER BY account LIMIT ?"))?;
        let rows = db(q.query_map(
            params![self.firm_id, mission, run, after, limit as i64],
            |r| r.get::<_, String>(0),
        ))?;
        let mut out = vec![];
        for row in rows {
            let r: Value = serde_json::from_str(&db(row)?).map_err(|_| "M4_DATA_INTEGRITY")?;
            out.push(r)
        }
        let meta: Value = serde_json::from_str(&meta).map_err(|_| "M4_DATA_INTEGRITY")?;
        Ok(
            json!({"metadata":flag_legacy_overlap(meta),"rows":out,"nextAfter":out.last().and_then(|r|r["account"].as_str())}),
        )
    }
}
