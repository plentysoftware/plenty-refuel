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

/// One round with the server: what was sent and fetched, or the problem in plain words. When it worked or not is
/// kept for Settings › Plenty Connect's status card.
pub fn round(client: &Client, k: &mut Kept, phone: &dyn Phone) -> Result<(usize, usize), String> {
    let _ = client.hello();
    let result = Engine::new(client, &Source(&k.store)).sync();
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
