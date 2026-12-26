//! Explicitly saved families only. The project owns a full copy after import.
use super::*;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};

pub struct Store(Connection);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Save {
    name: String,
    #[serde(default)]
    tags: String,
    definition: builder::Definition,
}
fn db_error(_: rusqlite::Error) -> String {
    "Local model library unavailable or busy".into()
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub fn default_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_DATA_HOME"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".local/share")))?;
    Some(base.join("WebJS-Speedrun/models.sqlite3"))
}
impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let mut c = Connection::open(path).map_err(db_error)?;
        c.busy_timeout(std::time::Duration::from_millis(1500))
            .map_err(db_error)?;
        c.execute_batch(
            "PRAGMA foreign_keys=ON; PRAGMA trusted_schema=OFF; PRAGMA cache_size=-2048;",
        )
        .map_err(db_error)?;
        let tx = c
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db_error)?;
        let (app,v,n):(u32,u32,u32)=tx.query_row("SELECT application_id,user_version,(SELECT count(*) FROM sqlite_schema) FROM pragma_application_id,pragma_user_version",[],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(db_error)?;
        match (app, v, n) {
            (0, 0, 0) => tx
                .execute_batch(
                    "
 CREATE TABLE family(key TEXT PRIMARY KEY, digest TEXT NOT NULL, payload BLOB NOT NULL,
 parts INTEGER NOT NULL, x REAL NOT NULL, y REAL NOT NULL,z REAL NOT NULL) STRICT;
 CREATE TABLE label(id INTEGER PRIMARY KEY, name TEXT NOT NULL, tags TEXT NOT NULL,
 key TEXT NOT NULL REFERENCES family(key),UNIQUE(name,key)) STRICT;
 CREATE VIRTUAL TABLE words USING fts5(name,tags,prefix='2 3');
 PRAGMA application_id=1464488787; PRAGMA user_version=1;",
                )
                .map_err(db_error)?,
            (1464488787, 1, _) => (),
            _ => return Err("Unrecognized model library or newer schema".into()),
        }
        tx.commit().map_err(db_error)?;
        Ok(Self(c))
    }
    pub fn save(&mut self, s: Save) -> Result<Value> {
        if !valid_id(&s.name)
            || s.tags.chars().count() > 120
            || s.tags.chars().any(char::is_control)
        {
            return Err("Use a family ID and up to 120 characters of tags".into());
        }
        let mut o = Object::new("preview", "preview", [0.; 3]);
        let parts = builder::resolve(&s.definition, &Default::default(), 4)?;
        let count = parts.len();
        o.resolved = Some(std::sync::Arc::new(parts));
        let (lo, hi) = bounds(&o)?;
        let size: V = std::array::from_fn(|i| ((hi[i] - lo[i]) * 100.).round() / 100.);
        let payload = serde_json::to_vec(&s.definition).map_err(|e| e.to_string())?;
        if payload.len() > 262144 {
            return Err("Family exceeds 256 KiB".into());
        }
        let hash = digest(&payload);
        let key = &hash[..24];
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db_error)?;
        let created = tx
            .execute(
                "INSERT INTO family VALUES(?,?,?,?,?,?,?) ON CONFLICT(key) DO NOTHING",
                params![key, hash, payload, count, size[0], size[1], size[2]],
            )
            .map_err(db_error)?
            == 1;
        if !created
            && !tx
                .query_row(
                    "SELECT digest=? AND payload=? FROM family WHERE key=?",
                    params![hash, payload, key],
                    |r| r.get::<_, bool>(0),
                )
                .map_err(db_error)?
        {
            return Err("Conflicting family content".into());
        }
        let id:i64=tx.query_row("INSERT INTO label(name,tags,key) VALUES(?,?,?) ON CONFLICT(name,key) DO UPDATE SET tags=excluded.tags RETURNING id",params![s.name,s.tags.trim(),key],|r|r.get(0)).map_err(db_error)?;
        tx.execute(
            "INSERT OR REPLACE INTO words(rowid,name,tags) VALUES(?,?,?)",
            params![id, s.name, s.tags.trim()],
        )
        .map_err(db_error)?;
        tx.commit().map_err(db_error)?;
        Ok(json!({"created":created,"key":key}))
    }
    pub fn stock(&self, q: &str, limit: usize, offset: usize, info: bool) -> Result<Value> {
        if !self
            .0
            .table_exists(Some("temp"), "stock")
            .map_err(db_error)?
        {
            let tx = self.0.unchecked_transaction().map_err(db_error)?;
            stock::index(&tx)?;
            tx.commit().map_err(db_error)?;
        }
        stock::search(&self.0, q, limit, offset, info)
    }
    pub fn load(&self, key: &str) -> Result<builder::Definition> {
        if let Some(name) = key.strip_prefix("stock:") {
            return stock::load(name, 4, &Default::default(), 1.);
        }
        if key.len() != 24 || !key.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err("Invalid library key".into());
        }
        let (hash, bytes): (String, Vec<u8>) = self
            .0
            .query_row(
                "SELECT digest,payload FROM family WHERE key=? AND length(payload)<=262144",
                [key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(db_error)?
            .ok_or("Unknown family key")?;
        if !hash.starts_with(key) || digest(&bytes) != hash {
            return Err("Family digest mismatch".into());
        }
        let def = serde_json::from_slice(&bytes).map_err(|_| "Invalid family data")?;
        builder::resolve(&def, &Default::default(), 4)?;
        Ok(def)
    }
    pub fn search(&self, q: &str, limit: usize) -> Result<Value> {
        if q.len() > 960 {
            return Err("Shorten library query".into());
        }
        let terms = q
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| !t.is_empty())
            .take(8)
            .map(|t| format!("\"{t}\"*"))
            .collect::<Vec<_>>()
            .join(" AND ");
        let sql = if terms.is_empty() {
            "SELECT l.key,l.name,l.tags,f.parts,f.x,f.y,f.z FROM label l JOIN family f USING(key) ORDER BY l.id DESC LIMIT ?2"
        } else {
            "SELECT l.key,l.name,l.tags,f.parts,f.x,f.y,f.z FROM words JOIN label l ON words.rowid=l.id JOIN family f ON f.key=l.key WHERE words MATCH ?1 ORDER BY rank,l.id DESC LIMIT ?2"
        };
        let mut stmt = self.0.prepare_cached(sql).map_err(db_error)?;
        let hits=stmt.query_map(params![terms,limit.clamp(1,24)],|r|Ok(json!({"key":r.get::<_,String>(0)?,"name":r.get::<_,String>(1)?,"tags":r.get::<_,String>(2)?,"count":r.get::<_,usize>(3)?,"size_m":[r.get::<_,f32>(4)?,r.get::<_,f32>(5)?,r.get::<_,f32>(6)?]}))).map_err(db_error)?.collect::<rusqlite::Result<Vec<_>>>().map_err(db_error)?;
        Ok(json!({"enabled":true,"matches":hits}))
    }
}
impl State {
    pub fn assets(&self) -> Result<&Store> {
        self.assets
            .as_ref()
            .ok_or_else(|| "Model library disabled".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(name: &str, tag: &str, width: u8) -> Save {
        serde_json::from_value(json!({"name":name,"tags":tag,"definition":{"version":1,
        "nodes":[{"id":"wall","shape":"box","size":[width,3,1],"color":"#998877"}]}}))
        .unwrap()
    }
    #[test]
    fn immutable_revisions_and_search() {
        let mut db = Store::open(Path::new(":memory:")).unwrap();
        let first = db.save(draft("corner", "alley", 2)).unwrap();
        let second = db.save(draft("corner", "brick", 3)).unwrap();
        assert_ne!(first["key"], second["key"]);
        assert_eq!(
            db.save(draft("shop", "brick", 3)).unwrap()["created"],
            false
        );
        assert_eq!(
            db.save(draft("corner", "steel", 2)).unwrap()["created"],
            false
        );
        assert_eq!(db.search("all", 5).unwrap()["matches"], json!([]));
        let row = &db.search("STE cor", 5).unwrap()["matches"][0];
        assert_eq!(row["size_m"], json!([2., 3., 1.]));
        assert_eq!(row["key"], first["key"]);
        assert_eq!(
            db.search("", 1).unwrap()["matches"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert!(db.save(draft("bad", "tag", 0)).is_err());
        assert_eq!(
            db.0.query_row("SELECT COUNT(*) FROM family", [], |r| r.get::<_, usize>(0))
                .unwrap(),
            2
        );
        let key = first["key"].as_str().unwrap();
        db.0.execute("UPDATE family SET payload=x'7B7D' WHERE key=?", [key])
            .unwrap();
        assert!(db.load(key).is_err());
    }
    #[test]
    fn refuse_other_database() {
        let file =
            std::env::temp_dir().join(format!("speedrun-other-{}.sqlite3", std::process::id()));
        let c = Connection::open(&file).unwrap();
        c.execute_batch("CREATE TABLE unrelated(x INTEGER);")
            .unwrap();
        assert!(Store::open(&file).is_err());
        assert_eq!(
            c.query_row("PRAGMA user_version", [], |r| r.get::<_, usize>(0))
                .unwrap(),
            0
        );
        drop(c);
        fs::remove_file(file).unwrap();
    }
}
