// Reference aggregation over the exact same synthetic canonical CSV as Polars.
// Not the full import engine: no SQLCipher, validation or staging.
use std::{collections::BTreeMap, env, fs::File, io::{BufRead, BufReader}};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("fixture path required")?;
    let mut lines = BufReader::new(File::open(path)?).lines();
    if lines.next().transpose()?.as_deref() != Some("account,debit,credit") { return Err("header".into()); }
    let mut sums: BTreeMap<String,(u64,i128,i128)> = BTreeMap::new();
    for line in lines {
        let line = line?;
        let mut fields = line.split(',');
        let a = fields.next().ok_or("account")?;
        let d: i64 = fields.next().ok_or("debit")?.parse()?;
        let c: i64 = fields.next().ok_or("credit")?.parse()?;
        if fields.next().is_some() || d < 0 || c < 0 { return Err("row".into()); }
        let v = sums.entry(a.into()).or_default();
        v.0 += 1; v.1 += i128::from(d); v.2 += i128::from(c);
    }
    for (a,(n,d,c)) in sums { println!("{a},{n},{d},{c}"); }
    Ok(())
}
