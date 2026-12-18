//! Plenty Connect (design handover §7.15, §9.2): one round of push and pull for the `refuel` collection through
//! Plenty Core's engine, a sync soon after each change and every 15 minutes in the background. The caches, the state
//! keys and phone-only settings never go (§9.3): only records are in the collection.

use std::io::Read;

use plenty_model::record::{Change, Record as SyncRecord};
use plenty_model::source::{FileHash, Pending, SourceError, SyncSource};
use plenty_store::Store;
use plenty_sync::{Client, Engine};

use crate::keep::{cache, Kept};
use crate::phone::Phone;

/// The store, always syncing Refuel's collection (even before anything is kept, so a new phone pulls).
pub struct Source<'a>(pub &'a Store);

impl SyncSource for Source<'_> {
    fn collections(&self) -> Vec<String> {
        vec![refuel::model::COLLECTION.to_string()]
    }
    fn pending(&self, collection: &str) -> Result<Vec<Pending>, SourceError> {
        self.0.pending(collection)
    }
    fn sent(&self, collection: &str, id: &str, rev: i64, mark: u64) -> Result<(), SourceError> {
        self.0.sent(collection, id, rev, mark)
    }
    fn apply(&self, record: &SyncRecord) -> Result<(), SourceError> {
        self.0.apply(record)
    }
    fn open_file(&self, hash: &FileHash) -> Result<Box<dyn Read + Send>, SourceError> {
        self.0.open_file(hash)
    }
    fn save_file(&self, hash: &FileHash, data: &mut dyn Read) -> Result<(), SourceError> {
        self.0.save_file(hash, data)
    }
    fn stays_here(&self, change: &Change) -> bool {
        self.0.stays_here(change)
    }
}

/// A record's id once the phone has joined, for one made before (`plenty_store::rekey`): a car, place, discount, alert or
/// fill-up (hex, `crate::act::next_id` with no prefix) takes the phone's prefix.
pub fn joined_id(id: &str, prefix: &str) -> Option<String> {
    (id.len() >= 17
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    .then(|| format!("{prefix}{id}"))
}

/// Records made before joining take this phone's ids (`plenty_store::rekey`); the main car (Settings) and the car chosen on
/// Nearby follow theirs.
pub fn own_ids(k: &mut Kept, prefix: &str) -> Result<plenty_store::rekey::Moves, String> {
    let moves =
        plenty_store::rekey::on_join(&k.store, refuel::model::COLLECTION, prefix, |id, _| {
            joined_id(id, prefix)
        })?;
    follow(k, &moves);
    Ok(moves)
}

/// The main car (Settings) and the car chosen on Nearby follow their records' new ids.
fn follow(k: &mut Kept, moves: &plenty_store::rekey::Moves) {
    let mut changed = false;
    if let Some(to) = moves.get(&k.settings.text("cars.main")) {
        k.settings.set("cars.main", serde_json::json!(to));
        changed = true;
    }
    if let Some(to) = moves.get(&k.state.car) {
        k.state.car = to.clone();
        changed = true;
    }
    if changed {
        let _ = k.save();
    }
}

/// One round with the server: before the first push what's there comes down first and the records made before
/// joining take this phone's ids (Plenty Core's `Engine::ready_to_push`); then your own things come back after a
/// reinstall or on a new phone (`Engine::sync_restoring`), and what's waiting is sent and what's new fetched. What was
/// sent and fetched, or the problem in plain words. When it worked or not is kept for Settings › Plenty Connect's
/// status card.
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    let prefix = client.prefix().unwrap_or_default();
    let due = plenty_store::rekey::due(&k.store, refuel::model::COLLECTION, &prefix);
    let mut moved = None;
    let ready = Engine::new(client, &Source(&k.store)).ready_to_push(due, || {
        moved = Some(plenty_store::rekey::on_join(
            &k.store,
            refuel::model::COLLECTION,
            &prefix,
            |id, _| joined_id(id, &prefix),
        )?);
        Ok(())
    });
    if let Some(m) = moved {
        follow(k, &m);
    }
    let result = ready.and_then(|()| {
        let restore =
            plenty_store::StoreRestore::new(&k.store, &prefix, &[refuel::model::COLLECTION]);
        Engine::new(client, &Source(&k.store))
            .sync_restoring(&restore)
            .map(|(r, _)| r)
    });
    let mut asked = k.asked();
    let out = match result {
        Ok(r) => {
            asked.synced = phone.now();
            asked.sync_problem.clear();
            phone.log(&format!("sync: sent {} got {}", r.sent, r.received));
            Ok((r.sent, r.received))
        }
        Err(e) => {
            asked.sync_problem = e.message.clone();
            Err(e.message)
        }
    };
    let _ = k.cache(cache::ASKED, &asked);
    phone.widgets_changed();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use refuel::model::{Car, Fillup, Record};

    #[test]
    fn records_made_before_joining_sync_under_the_phones_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open(dir.path()).unwrap();
        let car = "19a2b3c4d5e6f7081";
        let fill = "19a2b3c4d5e6f7082";
        let c = Car {
            name: "Family hybrid".into(),
            ..Car::default()
        };
        k.put(car, &Record::Car(c), 1).unwrap();
        let f = Fillup {
            car: car.into(),
            ..Fillup::default()
        };
        k.put(fill, &Record::Fillup(f), 1).unwrap();
        k.settings.set("cars.main", serde_json::json!(car));
        k.state.car = car.into();
        let p = "dev_abcdefgh.";
        own_ids(&mut k, p).unwrap();
        let mut sent: Vec<String> = k
            .store
            .pending(refuel::model::COLLECTION)
            .unwrap()
            .into_iter()
            .map(|x| x.change.id)
            .collect();
        sent.sort();
        assert_eq!(sent, vec![format!("{p}{car}"), format!("{p}{fill}")]);
        // the fill-up is still the car's; it's still the main car and the one chosen
        let new_car = format!("{p}{car}");
        assert_eq!(k.fillups()[0].car, new_car);
        assert_eq!(k.main_car().unwrap().id, new_car);
        assert_eq!(k.current_car().unwrap().id, new_car);
        assert_eq!(k.settings.text("cars.main"), new_car);
        assert_eq!(joined_id("c1", p), None);
    }
}
