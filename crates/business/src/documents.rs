use super::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::Digest;

const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_ENCODED: usize = ((MAX_BYTES + 2) / 3) * 4;
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DocumentInput {
    pub file_name: String,
    pub content_base64: String,
    pub series_id: Option<String>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: String,
    pub series_id: String,
    pub version: i64,
    pub file_name: String,
    pub mime: String,
    pub sha256: String,
    pub byte_size: i64,
    pub created_at: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentContent {
    pub file_name: String,
    pub mime: String,
    pub sha256: String,
    pub content_base64: String,
}
impl std::fmt::Debug for DocumentContent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DocumentContent [redacted]")
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermanentVersion {
    pub version: i64,
    pub notes: String,
    pub created_at: String,
}

fn name(s: &str) -> Result<String> {
    let n = text(s, 180, true)?;
    if n == "."
        || n == ".."
        || n.chars()
            .any(|c| c.is_control() || "/\\:*?<>|\"".contains(c))
    {
        return Err("BUSINESS_DOCUMENT_NAME".into());
    }
    Ok(n)
}
fn mime(n: &str, b: &[u8]) -> Result<&'static str> {
    let low = n.to_ascii_lowercase();
    // Signature and extension check, not a malware scanner or a full parser.
    if low.ends_with(".pdf") && b.starts_with(b"%PDF-") {
        Ok("application/pdf")
    } else if low.ends_with(".png") && b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Ok("image/png")
    } else if (low.ends_with(".jpg") || low.ends_with(".jpeg")) && b.starts_with(b"\xff\xd8\xff") {
        Ok("image/jpeg")
    } else {
        Err("BUSINESS_DOCUMENT_TYPE".into())
    }
}

impl Repository {
    fn client_scope(&self, client: &str) -> Result<()> {
        self.write()?;
        let ok: bool = db(self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM client WHERE firm_id=? AND id=?)",
            params![self.firm_id, client],
            |r| r.get(0),
        ))?;
        if ok {
            Ok(())
        } else {
            Err("BUSINESS_ACCESS_DENIED".into())
        }
    }
    pub fn permanent_history(&self, client: &str) -> Result<Vec<PermanentVersion>> {
        self.client_scope(client)?;
        let mut s=db(self.conn.prepare("SELECT version,notes,created_at FROM permanent_file WHERE firm_id=? AND client_id=? ORDER BY version DESC"))?;
        let rows = db(s.query_map(params![self.firm_id, client], |r| {
            Ok(PermanentVersion {
                version: r.get(0)?,
                notes: r.get(1)?,
                created_at: r.get(2)?,
            })
        }))?;
        db(rows.collect())
    }
    pub fn reuse_permanent_version(&mut self, client: &str, version: i64) -> Result<i64> {
        self.client_scope(client)?;
        let notes: String = self
            .conn
            .query_row(
                "SELECT notes FROM permanent_file WHERE firm_id=? AND client_id=? AND version=?",
                params![self.firm_id, client, version],
                |r| r.get(0),
            )
            .map_err(|_| "BUSINESS_ACCESS_DENIED")?;
        // An earlier empty initial note is not a meaningful copy.
        self.add_permanent_version(client, &notes)
    }
    pub fn add_document(&mut self, client: &str, input: DocumentInput) -> Result<String> {
        self.client_scope(client)?;
        let file_name = name(&input.file_name)?;
        if input.content_base64.is_empty() || input.content_base64.len() > MAX_ENCODED {
            return Err("BUSINESS_DOCUMENT_SIZE".into());
        }
        let encoded = Zeroizing::new(input.content_base64);
        let bytes = Zeroizing::new(
            STANDARD
                .decode(encoded.as_bytes())
                .map_err(|_| "BUSINESS_DOCUMENT_ENCODING")?,
        );
        if bytes.is_empty() || bytes.len() > MAX_BYTES {
            return Err("BUSINESS_DOCUMENT_SIZE".into());
        }
        let mime = mime(&file_name, &bytes)?;
        let hash = hex::encode(sha2::Sha256::digest(&bytes));
        let tx = db(self.conn.transaction())?;
        let count: i64 = db(tx.query_row(
            "SELECT count(*) FROM permanent_document WHERE firm_id=? AND client_id=?",
            params![self.firm_id, client],
            |r| r.get(0),
        ))?;
        if count >= 1000 {
            return Err("BUSINESS_DOCUMENT_LIMIT".into());
        }
        let (series, ver) = if let Some(series) = input.series_id {
            let last:Option<(i64,String)>=db(tx.query_row("SELECT version,sha256 FROM permanent_document WHERE firm_id=? AND client_id=? AND series_id=? ORDER BY version DESC LIMIT 1",params![self.firm_id,client,series],|r|Ok((r.get(0)?,r.get(1)?))).optional())?;
            let (v, previous) = last.ok_or("BUSINESS_ACCESS_DENIED")?;
            if previous == hash {
                return Err("BUSINESS_DOCUMENT_DUPLICATE".into());
            }
            (series, v + 1)
        } else {
            (id(), 1)
        };
        let document = id();
        db(tx.execute("INSERT INTO permanent_document(id,firm_id,client_id,series_id,version,file_name,mime,sha256,content,created_by) VALUES(?,?,?,?,?,?,?,?,?,?)",params![document,self.firm_id,client,series,ver,file_name,mime,hash,bytes.as_slice(),self.actor_id]))?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            None,
            "permanent_document_added",
            &document,
        )?;
        db(tx.commit())?;
        Ok(document)
    }
    pub fn documents(&self, client: &str) -> Result<Vec<Document>> {
        self.client_scope(client)?;
        let mut s=db(self.conn.prepare("SELECT id,series_id,version,file_name,mime,sha256,length(content),created_at FROM permanent_document WHERE firm_id=? AND client_id=? ORDER BY created_at DESC,series_id,version DESC"))?;
        let rows = db(s.query_map(params![self.firm_id, client], |r| {
            Ok(Document {
                id: r.get(0)?,
                series_id: r.get(1)?,
                version: r.get(2)?,
                file_name: r.get(3)?,
                mime: r.get(4)?,
                sha256: r.get(5)?,
                byte_size: r.get(6)?,
                created_at: r.get(7)?,
            })
        }))?;
        db(rows.collect())
    }
    pub fn document_content(&mut self, client: &str, document: &str) -> Result<DocumentContent> {
        self.client_scope(client)?;
        let (file_name,mime,sha256,bytes):(String,String,String,Vec<u8>)=self.conn.query_row("SELECT file_name,mime,sha256,content FROM permanent_document WHERE firm_id=? AND client_id=? AND id=?",params![self.firm_id,client,document],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).map_err(|_|"BUSINESS_ACCESS_DENIED")?;
        let bytes = Zeroizing::new(bytes);
        if hex::encode(sha2::Sha256::digest(&bytes)) != sha256 {
            return Err("BUSINESS_DOCUMENT_INTEGRITY".into());
        }
        let tx = db(self.conn.transaction())?;
        Self::event(
            &tx,
            &self.firm_id,
            &self.actor_id,
            None,
            "permanent_document_read",
            document,
        )?;
        db(tx.commit())?;
        Ok(DocumentContent {
            file_name,
            mime,
            sha256,
            content_base64: STANDARD.encode(&bytes),
        })
    }
}
