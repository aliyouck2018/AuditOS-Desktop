//! M2.1: original candidate letter templates, local, immutable PDF and editable DOCX.
use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use encoding_rs::WINDOWS_1252;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, ZipWriter};

const TEMPLATE_VERSION: &str = "1.0.0-rc.1";
const TEMPLATES: &[(&str, &str, &str, &str)] = &[
    ("acceptance", "Lettre de confirmation d’acceptation", "accept", "Nous vous proposons de formaliser notre intervention pour l’exercice indiqué. La décision interne d’acceptation est enregistrée. Les conditions définitives, le calendrier et les responsabilités doivent être convenus par écrit avant la réalisation des travaux."),
    ("engagement_cac", "Lettre de mission — commissariat aux comptes", "accept", "Sous réserve de la vérification de la nomination et des textes applicables, notre intervention porte sur les comptes de l’exercice désigné. La direction demeure responsable de leur établissement, du contrôle interne et de la communication des informations. Le périmètre, les modalités de restitution, les honoraires et les conditions particulières doivent être arrêtés par les parties."),
    ("engagement_contractual", "Lettre de mission — audit contractuel", "accept", "Nous proposons une intervention contractuelle portant sur les comptes de l’exercice désigné. Les objectifs, la nature des travaux, le référentiel applicable, les limitations, les destinataires des livrables, le calendrier et les honoraires devront être explicitement convenus. Aucune assurance ni opinion n’est exprimée par ce projet."),
    ("decline", "Lettre de non-acceptation", "decline", "Après examen de la demande d’intervention, nous vous informons que le cabinet ne donne pas suite à ce stade. Ce projet ne préjuge pas des obligations éventuelles liées à une nomination existante ; leur examen professionnel reste nécessaire."),
    ("acceptance_memo", "Note interne de décision d’acceptation ou de refus", "any", "Cette note retrace la décision enregistrée dans AuditOS. Elle ne constitue pas un visa indépendant ni une preuve suffisante à elle seule. La revue du dossier et des éléments justificatifs reste à documenter."),
    ("independence", "Déclaration interne d’indépendance à compléter", "any", "Le signataire est invité à examiner ses intérêts, relations, prestations et autres circonstances susceptibles d’affecter son indépendance. Il doit décrire les menaces éventuelles, les mesures proposées et les points nécessitant une revue. Aucune déclaration personnelle n’est présumée signée."),
    ("information_request", "Demande initiale de documents", "accept", "Afin de préparer notre intervention, nous sollicitons les états financiers, la balance, le Grand Livre, les procès-verbaux pertinents, les descriptions de processus et les pièces nécessaires à la compréhension de l’entité. La liste, les périodes et les modalités de transmission sécurisée sont à adapter."),
    ("kickoff", "Lettre de lancement et calendrier", "accept", "Nous proposons d’organiser une réunion de lancement afin de confirmer les interlocuteurs, les échéances, les accès aux documents, les modalités de communication et la disponibilité des équipes. Le calendrier ci-dessous ou en annexe devra être confirmé par les parties."),
    ("governance", "Communication de planification aux organes de gouvernance", "accept", "Nous proposons un échange sur la stratégie générale de l’intervention, les modalités de communication et le calendrier prévisionnel. Les risques significatifs et autres sujets à communiquer devront être examinés et adaptés au dossier. Cette lettre ne contient aucune conclusion d’audit."),
    ("information_confirmation", "Demande de confirmation des interlocuteurs et accès", "accept", "Nous vous prions de confirmer les interlocuteurs habilités, les informations et documents mis à disposition ainsi que les modalités d’accès nécessaires aux travaux. Merci de signaler les restrictions et changements connus. Cette demande ne remplace aucune déclaration finale de la direction."),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LetterInput {
    pub template_id: String,
    pub letter_date: String,
    pub recipient: String,
    pub details: String,
}
#[derive(Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterDraft {
    template_id: String,
    template_version: String,
    title: String,
    decision_version: i64,
    pub(crate) paragraphs: Vec<String>,
}
fn hash(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
fn template(id: &str) -> Result<&'static (&'static str, &'static str, &'static str, &'static str)> {
    TEMPLATES
        .iter()
        .find(|t| t.0 == id)
        .ok_or_else(|| "LETTER_TEMPLATE_INVALID".into())
}
fn allowed(t: &(&str, &str, &str, &str), decision: &str, kind: &str) -> bool {
    (t.2 == "any" || t.2 == decision)
        && (t.0 != "engagement_cac" || kind == "cac")
        && (t.0 != "engagement_contractual" || kind == "contractual")
}
// The PDF font is WinAnsi. Reject unsupported characters explicitly rather than silently substituting.
fn validate_pdf_text(s: &str) -> Result<()> {
    if s.chars()
        .any(|c| c.is_control() && c != '\n' && c != '\r' && c != '\t')
        || WINDOWS_1252.encode(s).2
    {
        return Err("LETTER_UNSUPPORTED_CHARACTER".into());
    }
    Ok(())
}
fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn docx(paragraphs: &[String]) -> Result<Vec<u8>> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
    let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let mut main = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
    );
    for (i, p) in paragraphs.iter().enumerate() {
        for line in p.lines() {
            let size = if i == 0 {
                28
            } else if i == 1 {
                26
            } else {
                22
            };
            main.push_str(&format!(r#"<w:p><w:pPr><w:spacing w:after="120"/></w:pPr><w:r><w:rPr><w:sz w:val="{size}"/>{}</w:rPr><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#,if i<2{"<w:b/>"}else{""},xml(line)));
        }
    }
    main.push_str(r#"<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1134" w:right="1134" w:bottom="1134" w:left="1134" w:header="708" w:footer="708" w:gutter="0"/></w:sectPr></w:body></w:document>"#);
    for (name, data) in [
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", rels),
        ("word/document.xml", main.as_str()),
    ] {
        zip.start_file(name, opts)
            .map_err(|_| "LETTER_RENDER_FAILED")?;
        zip.write_all(data.as_bytes())
            .map_err(|_| "LETTER_RENDER_FAILED")?;
    }
    Ok(zip
        .finish()
        .map_err(|_| "LETTER_RENDER_FAILED")?
        .into_inner())
}
// Minimal offline PDF 1.4, base-14 Courier with WinAnsi. Fixed-width wrapping and page labels.
// No PDF JavaScript, embedded files, external resources, or paths from IPC.
fn pdf(paragraphs: &[String]) -> Result<Vec<u8>> {
    let mut lines = Vec::<String>::new();
    for p in paragraphs {
        validate_pdf_text(p)?;
        for l in p.lines() {
            let mut line = String::new();
            for word in l.split_whitespace() {
                if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > 77 {
                    lines.push(std::mem::take(&mut line));
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                for c in word.chars() {
                    if line.chars().count() == 77 {
                        lines.push(std::mem::take(&mut line));
                    }
                    line.push(c);
                }
            }
            lines.push(line);
        }
        lines.push(String::new());
    }
    let pages: Vec<_> = lines.chunks(47).collect();
    let kids = (0..pages.len())
        .map(|i| format!("{} 0 R", 4 + i * 2))
        .collect::<Vec<_>>()
        .join(" ");
    let mut objs = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Count {} /Kids [{}] >>", pages.len(), kids).into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>".to_vec(),
    ];
    for (i, page) in pages.iter().enumerate() {
        let content = 5 + i * 2;
        objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {content} 0 R >>").into_bytes());
        // Header uses the same WinAnsi encoding as the body.
        let mut stream = format!(
            "BT /F1 10 Tf 14 TL 50 790 Td <{}> Tj T* T*\n",
            hex::encode(
                WINDOWS_1252
                    .encode(&format!(
                        "PROJET NON SIGNÉ - Page {}/{}",
                        i + 1,
                        pages.len()
                    ))
                    .0
                    .as_ref()
            )
        );
        for line in *page {
            stream.push_str(&format!(
                "<{}> Tj T*\n",
                hex::encode(WINDOWS_1252.encode(line).0.as_ref())
            ));
        }
        stream.push_str("ET\n");
        objs.push(
            format!(
                "<< /Length {} >>\nstream\n{}endstream",
                stream.len(),
                stream
            )
            .into_bytes(),
        );
    }
    let mut out = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = vec![0];
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend(o);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len()).as_bytes());
    for offset in offsets.iter().skip(1) {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );
    Ok(out)
}
impl Repository {
    fn letter_context(&self, mission: &str) -> Result<(String, String)> {
        self.member(mission)?;
        let (state, kind): (String, String) = db(self.conn.query_row(
            "SELECT state,mission_type FROM mission WHERE firm_id=? AND id=?",
            params![self.firm_id, mission],
            |r| Ok((r.get(0)?, r.get(1)?)),
        ))?;
        match state.as_str() {
            "active" => Ok(("accept".into(), kind)),
            "declined" => Ok(("decline".into(), kind)),
            _ => Err("LETTER_DECISION_REQUIRED".into()),
        }
    }
    pub fn letter_templates(&self, mission: &str) -> Result<Value> {
        let (decision, kind) = self.letter_context(mission)?;
        Ok(json!(TEMPLATES
            .iter()
            .filter(|t| allowed(t, &decision, &kind))
            .map(|t| json!({"id":t.0,"title":t.1,"version":TEMPLATE_VERSION}))
            .collect::<Vec<_>>()))
    }
    pub(crate) fn draft_letter(&self, mission: &str, input: &LetterInput) -> Result<LetterDraft> {
        let (decision, kind) = self.letter_context(mission)?;
        let t = template(&input.template_id)?;
        if !allowed(t, &decision, &kind) {
            return Err("LETTER_TEMPLATE_STATE".into());
        }
        let dt = date(&input.letter_date)?;
        let recipient = text(&input.recipient, 200, true)?;
        let details = text(&input.details, 4000, false)?;
        let (firm,client,reference,mandate,start,end,lead):(String,String,String,String,String,String,String)=db(self.conn.query_row("SELECT f.legal_name,c.legal_name,m.mission_ref,m.mandate,m.period_start,m.period_end,a.display_name FROM mission m JOIN client c ON c.firm_id=m.firm_id AND c.id=m.client_id JOIN firm f ON f.id=m.firm_id JOIN actor a ON a.firm_id=m.firm_id AND a.id=m.lead_actor_id WHERE m.firm_id=? AND m.id=?",params![self.firm_id,mission],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?))))?;
        let (v,stored_decision,independence,conflict,rationale,decided_at):(i64,String,String,String,String,String)=db(self.conn.query_row("SELECT version,decision,independence,conflict,rationale,decided_at FROM acceptance_decision WHERE firm_id=? AND mission_id=? ORDER BY version DESC LIMIT 1",params![self.firm_id,mission],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?))))?;
        if stored_decision != decision {
            return Err("LETTER_DECISION_REQUIRED".into());
        }
        let fmt = |s: &str| format!("{} / {} / {}", &s[8..10], &s[5..7], &s[..4]);
        let mut paragraphs=vec!["PROJET NON SIGNÉ - À VALIDER AVANT DIFFUSION".into(),t.1.into(),format!("Cabinet : {firm}\nClient : {client}\nDestinataire : {recipient}\nDate : {}",fmt(&dt)),format!("Référence : {reference}\nMandat : {mandate}\nExercice : {} au {}\nResponsable : {lead}",fmt(&start),fmt(&end)),t.3.into()];
        // Never expose the internal rationale in external correspondence.
        if t.0 == "acceptance_memo" {
            paragraphs.push(format!("Décision v{v} : {}\nIndépendance : {}\nConflit d’intérêts : {}\nDate d’enregistrement UTC : {decided_at}\nMotif interne : {rationale}",if decision=="accept"{"acceptation"}else{"refus"},if independence=="clear"{"confirmée dans le dossier"}else{"problème signalé"},if conflict=="clear"{"aucun signalé"}else{"problème signalé"}));
        }
        if !details.is_empty() {
            paragraphs.push(format!("Conditions / précisions à revoir :\n{details}"));
        } else {
            paragraphs.push(
                "Conditions particulières, le cas échéant : à compléter avant signature.".into(),
            );
        }
        paragraphs
            .push("Nom, qualité et signatures : à compléter après validation humaine.".into());
        paragraphs.push(format!("Modèle AuditOS candidat {TEMPLATE_VERSION} - {reference}. Vérifier l’adéquation à la juridiction et à la mission ; aucune conformité réglementaire automatique."));
        Ok(LetterDraft {
            template_id: t.0.into(),
            template_version: TEMPLATE_VERSION.into(),
            title: t.1.into(),
            decision_version: v,
            paragraphs,
        })
    }
    pub fn preview_letter(&self, mission: &str, input: &LetterInput) -> Result<Value> {
        let draft = self.draft_letter(mission, input)?;
        for p in &draft.paragraphs { validate_pdf_text(p)?; }
        serde_json::to_value(draft).map_err(|_| "BUSINESS_SERIALIZATION_ERROR".into())
    }
    pub fn generate_letter(&mut self, mission: &str, input: &LetterInput) -> Result<Value> {
        self.write()?;
        let draft = self.draft_letter(mission, input)?;
        let pdf = pdf(&draft.paragraphs)?;
        let docx = docx(&draft.paragraphs)?;
        self.store_letter(mission, draft, pdf, docx, "rust-legacy")
    }
    pub(crate) fn store_letter(&mut self, mission: &str, draft: LetterDraft, pdf: Vec<u8>, docx: Vec<u8>, renderer: &str) -> Result<Value> {
        self.write()?;
        self.member(mission)?;
        let mut content_value = serde_json::to_value(&draft).map_err(|_| "BUSINESS_SERIALIZATION_ERROR")?;
        content_value["renderer"] = json!(renderer);
        let content = serde_json::to_string(&content_value).map_err(|_| "BUSINESS_SERIALIZATION_ERROR")?;
        let tx = db(self.conn.transaction())?;
        let count: i64 = db(tx.query_row(
            "SELECT COUNT(*) FROM mission_letter WHERE firm_id=? AND mission_id=?",
            params![self.firm_id, mission],
            |r| r.get(0),
        ))?;
        if count >= 100 {
            return Err("LETTER_LIMIT".into());
        }
        let version:i64=db(tx.query_row("SELECT COALESCE(MAX(version),0)+1 FROM mission_letter WHERE firm_id=? AND mission_id=? AND template_id=?",params![self.firm_id,mission,draft.template_id],|r|r.get(0)))?;
        let letter = id();
        db(tx.execute("INSERT INTO mission_letter(firm_id,mission_id,id,template_id,template_version,version,decision_version,content_json,pdf,pdf_sha256,docx,docx_sha256,created_by) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)",params![self.firm_id,mission,letter,draft.template_id,draft.template_version,version,draft.decision_version,content,pdf,hash(&pdf),docx,hash(&docx),self.actor_id]))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            Some(mission),
            "mission_letter_generated",
            &letter,
        )?;
        jobs::commit_barrier()?;
        db(tx.commit())?;
        Ok(json!({"id":letter,"version":version,"pdfSha256":hash(&pdf)}))
    }
    pub fn list_letters(&self, mission: &str) -> Result<Value> {
        self.member(mission)?;
        let mut q=db(self.conn.prepare("SELECT id,template_id,template_version,version,decision_version,created_at,pdf_sha256,docx_sha256,content_json FROM mission_letter WHERE firm_id=? AND mission_id=? ORDER BY created_at DESC,id"))?;
        let rows = db(q.query_map(params![self.firm_id, mission], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
            ))
        }))?;
        let mut out = Vec::new();
        for row in rows {
            let (id, tid, tv, v, d, at, pdf, docx, content) = db(row)?;
            let c: Value = serde_json::from_str(&content).map_err(|_| "LETTER_INTEGRITY")?;
            out.push(json!({"id":id,"templateId":tid,"templateVersion":tv,"version":v,"decisionVersion":d,"createdAt":at,"pdfSha256":pdf,"docxSha256":docx,"title":c["title"]}));
        }
        Ok(json!(out))
    }
    pub fn letter_content(
        &self,
        mission: &str,
        letter: &str,
        format: &str,
    ) -> Result<DocumentContent> {
        self.member(mission)?;
        let (column, sha, mime) = match format {
            "pdf" => ("pdf", "pdf_sha256", "application/pdf"),
            "docx" => (
                "docx",
                "docx_sha256",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            ),
            _ => return Err("LETTER_FORMAT_INVALID".into()),
        };
        let (tid,version,bytes,expected):(String,i64,Vec<u8>,String)=self.conn.query_row(&format!("SELECT template_id,version,{column},{sha} FROM mission_letter WHERE firm_id=? AND mission_id=? AND id=?"),params![self.firm_id,mission,letter],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(|_|"BUSINESS_ACCESS_DENIED")?;
        if hash(&bytes) != expected {
            return Err("LETTER_INTEGRITY".into());
        }
        template(&tid)?;
        Ok(DocumentContent {
            file_name: format!("AuditOS_PROJET_{tid}_{letter}_V{version}.{format}"),
            mime: mime.into(),
            sha256: expected,
            content_base64: STANDARD.encode(bytes),
        })
    }
}
