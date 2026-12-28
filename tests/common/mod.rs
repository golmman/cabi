#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new(name: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos();
        let counter = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "cabi-test-{name}-{}-{counter}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    pub fn with_docs(name: &str) -> Self {
        let dir = Self::new(name);
        fs::create_dir_all(dir.path.join("docs")).expect("create temp docs dir");
        dir
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn write_docs(&self, backlog: &str, archive: &str) {
        fs::write(self.path.join("docs/cabi_backlog.jsonl"), backlog).expect("write backlog");
        fs::write(self.path.join("docs/cabi_archive.jsonl"), archive).expect("write archive");
    }

    pub fn write_config(&self, config: &str) {
        fs::write(self.path.join("docs/cabi_config.json"), config).expect("write config");
    }

    pub fn write_details(&self, item_id: &str, content: &str) {
        let dir = self.path.join("docs/plans").join(item_id);
        fs::create_dir_all(&dir).expect("create item plan dir");
        fs::write(dir.join("details.md"), content).expect("write details");
    }

    pub fn write_details_at(&self, relative_item_dir: &str, content: &str) {
        let dir = self.path.join(relative_item_dir);
        fs::create_dir_all(&dir).expect("create item plan dir");
        fs::write(dir.join("details.md"), content).expect("write details");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
