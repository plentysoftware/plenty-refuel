//! Sync with another device (Settings › Other ways to sync): Refuel's records go between paired phones on the same
//! Wi-Fi through Plenty Core's runner (`plenty_sync::phone::runner`), each under the same id on every phone. A phone
//! joined to Plenty Connect leaves this to Plenty Connect, so nothing goes twice. Caches and keys never go.

use plenty_store::Store;
use plenty_sync::phone::core::{FileRef, Records, Store as SyncStore};
use serde_json::{Map, Value};

/// The app's key for pairing.
pub const APP: &str = refuel::APP_KEY;
/// The background job.
pub const JOB: &str = "other_sync";

/// Refuel's records as the runner sees them.
pub struct Phones<'a> {
    /// The store.
    pub store: &'a Store,
    /// This phone is joined to Plenty Connect (which keeps the records in step instead).
    pub joined: bool,
}

impl SyncStore for Phones<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        Ok(self
            .store
            .list(collection)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|s| !s.deleted)
            .filter_map(|s| s.data.as_object().cloned().map(|m| (s.id, m)))
            .collect())
    }
    fn include(&self, _collection: &str, _local: &str, _data: &Map<String, Value>) -> bool {
        !self.joined
    }
    fn changed_of(&self, _collection: &str, data: &Map<String, Value>) -> Option<i64> {
        plenty_sync::phone::core::changed_field(data)
    }
    fn shared_id_of(
        &self,
        _collection: &str,
        local: &str,
        _data: &Map<String, Value>,
    ) -> Option<String> {
        Some(local.to_string())
    }
    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let Some(id) = local
            .map(str::to_string)
            .or_else(|| data.get("id").and_then(Value::as_str).map(str::to_string))
        else {
            return Ok(None);
        };
        if refuel::model::Record::from_value(Value::Object(data.clone())).is_err() {
            return Ok(None);
        }
        self.store
            .put(collection, &id, Value::Object(data.clone()), 0)
            .map_err(|e| e.to_string())?;
        Ok(Some(id))
    }
    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        self.store
            .delete(collection, local, 0)
            .map_err(|e| e.to_string())
    }
    fn files(&self, _collection: &str, _data: &Map<String, Value>) -> Vec<FileRef> {
        Vec::new()
    }
    fn open_file(&self, _collection: &str, _file: &FileRef) -> Option<Box<dyn std::io::Read>> {
        None
    }
    fn save_file(&self, _collection: &str, _file: &FileRef, _path: &std::path::Path) -> bool {
        false
    }
}

/// When the next background sync with the other device runs (in seconds), from how often it's set to run.
pub fn next_in(now: i64, minutes: i64) -> i64 {
    plenty_sync::phone::runner::delay_to_slot(now, minutes.max(15)) / 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_go_out_and_come_in_under_the_same_id() {
        let d = tempfile::tempdir().unwrap();
        let store = Store::open(d.path()).unwrap();
        let p = Phones {
            store: &store,
            joined: false,
        };
        let c = refuel::model::COLLECTION;
        let mut car = Map::new();
        car.insert("kind".into(), Value::String("car".into()));
        car.insert("name".into(), Value::String("Ute".into()));
        assert_eq!(
            p.write(c, Some("dev.c1"), &car).unwrap().as_deref(),
            Some("dev.c1")
        );
        let mut bad = Map::new();
        bad.insert("kind".into(), Value::String("car".into()));
        bad.insert("tank_l".into(), Value::String("lots".into()));
        assert_eq!(
            p.write(c, Some("x"), &bad).unwrap(),
            None,
            "rubbish isn't kept"
        );
        let all = p.records(c).unwrap();
        assert_eq!(all.len(), 1);
        assert!(p.include(c, "dev.c1", &all[0].1));
        let joined = Phones {
            store: &store,
            joined: true,
        };
        assert!(
            !joined.include(c, "dev.c1", &all[0].1),
            "Plenty Connect keeps it in step"
        );
        assert!(p.files(c, &all[0].1).is_empty());
        p.delete(c, "dev.c1").unwrap();
        assert!(p.records(c).unwrap().is_empty());
        assert!(next_in(0, 15) >= 0);
    }
}
