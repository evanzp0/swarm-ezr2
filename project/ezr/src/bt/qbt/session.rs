use std::sync::Arc;

use libtorrent::alert::Alert;
use libtorrent::session::{add_torrent, start_session, SessionConfig, SessionHandle};
use libtorrent::torrent::{
    TorrentHandle as LtTorrentHandle, TorrentParams, TorrentState, TorrentStatus,
};
use libtorrent::torrent_info::TorrentMeta;
use libtorrent::tracker::PeerAddr;
use tokio::sync::mpsc;

use crate::bt::qbt::resume_data_storage::BencodeResumeDataStorage;

#[derive(Clone, Debug)]
pub struct SessionSettings {
    pub resume_root: String,
    pub tunables: libtorrent::torrent::Tunables,
    pub listener: Option<std::sync::Arc<std::net::TcpListener>>,
    pub ip_filter: Option<std::sync::Arc<libtorrent::ip_filter::IpFilter>>,
}

impl Default for SessionSettings {
    fn default() -> Self {
        SessionSettings {
            resume_root: ".".into(),
            tunables: libtorrent::torrent::Tunables::default(),
            listener: None,
            ip_filter: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct LoadTorrentParams {
    pub meta: Option<TorrentMeta>,
    pub infohash: Option<[u8; 20]>,
    pub name: Option<String>,
    pub save_path: String,
    pub trackers: Vec<String>,
    pub file_priorities: Vec<bool>,
    pub sequential: bool,
    pub super_seeding: bool,
    pub recheck_all: bool,
    pub trusted_pieces: Vec<u32>,
    pub upload_paused: bool,
    pub max_download_speed: u64,
    pub max_upload_speed: u64,
}

impl LoadTorrentParams {
    pub fn from_magnet(
        link: &libtorrent::magnet_uri::MagnetLink,
        save_path: String,
    ) -> LoadTorrentParams {
        LoadTorrentParams {
            meta: None,
            infohash: Some(link.btih),
            name: link.dn.clone(),
            save_path,
            trackers: link.tr.clone(),
            file_priorities: Vec::new(),
            sequential: false,
            super_seeding: false,
            recheck_all: false,
            trusted_pieces: Vec::new(),
            upload_paused: false,
            max_download_speed: 0,
            max_upload_speed: 0,
        }
    }

    pub fn from_meta(meta: TorrentMeta, save_path: String) -> LoadTorrentParams {
        let infohash = meta.infohash;
        LoadTorrentParams {
            meta: Some(meta),
            infohash: Some(infohash),
            name: None,
            save_path,
            trackers: Vec::new(),
            file_priorities: Vec::new(),
            sequential: false,
            super_seeding: false,
            recheck_all: false,
            trusted_pieces: Vec::new(),
            upload_paused: false,
            max_download_speed: 0,
            max_upload_speed: 0,
        }
    }
}

pub struct Session {
    inner: SessionHandle,
    storage: Arc<BencodeResumeDataStorage>,
    alert_tx: mpsc::Sender<Alert>,
    tunables: libtorrent::torrent::Tunables,
}

impl Session {
    pub async fn start(
        settings: SessionSettings,
        alert_tx: mpsc::Sender<Alert>,
    ) -> Result<Session, String> {
        let config = SessionConfig {
            listen_addr: "0.0.0.0:0".into(),
            tunables: settings.tunables.clone(),
            listener: settings.listener,
            ip_filter: settings.ip_filter,
        };
        let inner = start_session(config, alert_tx.clone()).await?;
        let storage = Arc::new(BencodeResumeDataStorage::new(&settings.resume_root));
        Ok(Session {
            inner,
            storage,
            alert_tx,
            tunables: settings.tunables.clone(),
        })
    }

    pub fn handle(&self) -> &SessionHandle {
        &self.inner
    }

    pub fn listen_port(&self) -> u16 {
        self.inner.listen_port
    }

    pub fn storage(&self) -> &BencodeResumeDataStorage {
        &self.storage
    }

    pub async fn add_torrent(&self, params: LoadTorrentParams) -> Result<TorrentHandle, String> {
        let infohash = params
            .infohash
            .or_else(|| params.meta.as_ref().map(|m| m.infohash))
            .ok_or("缺少 infohash 与元数据")?;
        let num_files = params.meta.as_ref().map(|m| m.files.len()).unwrap_or(0);
        let lt_params = TorrentParams {
            infohash,
            meta: params.meta.clone(),
            save_path: params.save_path.clone(),
            name: params.name.clone(),
            trackers: params.trackers.clone(),
            file_priorities: if params.file_priorities.is_empty() {
                vec![true; num_files]
            } else {
                params.file_priorities.clone()
            },
            sequential: params.sequential,
            super_seeding: params.super_seeding,
            max_download_speed: params.max_download_speed,
            max_upload_speed: params.max_upload_speed,
            upload_paused: params.upload_paused,
            recheck_all: params.recheck_all,
            trusted_pieces: params.trusted_pieces.clone(),
            listen_port: self.inner.listen_port,
            tunables: self.tunables_of(),
        };
        let handle = add_torrent(&self.inner, lt_params, self.alert_tx.clone());
        if let Some(meta) = &params.meta {
            let _ = self.storage.store_torrent(meta);
        }
        if let Some(resume) = self.storage.load(&infohash) {
            let _ = resume;
        }
        Ok(TorrentHandle { inner: handle })
    }

    fn tunables_of(&self) -> libtorrent::torrent::Tunables {
        self.tunables.clone()
    }

    pub async fn remove_torrent(&self, infohash: [u8; 20], keep_files: bool) -> bool {
        let removed = libtorrent::session::remove_torrent(&self.inner, infohash).await;
        if removed && !keep_files {
            self.storage.remove(&infohash);
        }
        removed
    }

    pub async fn persist_resume(&self, handle: &TorrentHandle) -> Option<std::path::PathBuf> {
        let resume = handle.inner.save_resume().await?;
        match self.storage.store(&resume) {
            Ok(path) => {
                let _ = path.clone();
                Some(path)
            }
            Err(_) => None,
        }
    }

    pub fn restore_resume(
        &self,
        infohash: &[u8; 20],
    ) -> Option<libtorrent::resume_data::ResumeData> {
        self.storage.load(infohash)
    }
}

#[derive(Clone)]
pub struct TorrentHandle {
    inner: LtTorrentHandle,
}

impl TorrentHandle {
    pub fn infohash(&self) -> [u8; 20] {
        self.inner.infohash
    }

    pub async fn status(&self) -> Option<TorrentStatus> {
        self.inner.status().await
    }

    pub async fn pause(&self) {
        self.inner.cmd(libtorrent::torrent::TorrentCmd::Pause).await;
    }

    pub async fn resume(&self) {
        self.inner
            .cmd(libtorrent::torrent::TorrentCmd::Resume)
            .await;
    }

    pub async fn stop_seed(&self) {
        self.inner
            .cmd(libtorrent::torrent::TorrentCmd::StopSeed)
            .await;
    }

    pub async fn cancel(&self) {
        self.inner
            .cmd(libtorrent::torrent::TorrentCmd::Cancel)
            .await;
    }

    pub async fn disconnect_peer(&self, id: usize) {
        self.inner
            .cmd(libtorrent::torrent::TorrentCmd::Disconnect(id))
            .await;
    }

    pub async fn update_trackers(&self, trackers: Vec<String>) {
        self.inner
            .cmd(libtorrent::torrent::TorrentCmd::UpdateTrackers(trackers))
            .await;
    }

    pub async fn inject_seed_peers(&self, peers: Vec<PeerAddr>) {
        self.inner
            .cmd(libtorrent::torrent::TorrentCmd::SeedPeers(peers))
            .await;
    }

    pub async fn reconfigure(
        &self,
        concurrency: usize,
        files: Vec<bool>,
        max_download_speed: u64,
        max_upload_speed: u64,
        sequential: bool,
    ) {
        self.inner
            .cmd(libtorrent::torrent::TorrentCmd::Reconfigure {
                concurrency,
                files,
                max_download_speed,
                max_upload_speed,
                sequential,
            })
            .await;
    }

    pub async fn set_super_seeding(&self, on: bool) {
        self.inner
            .cmd(libtorrent::torrent::TorrentCmd::SetSuperSeeding(on))
            .await;
    }

    pub fn state_of(status: &TorrentStatus) -> TorrentState {
        status.state.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn session_adds_magnet_and_persists_resume_layout() {
        let dir = tempfile::tempdir().unwrap();
        let (alert_tx, _alert_rx) = mpsc::channel::<Alert>(256);
        let settings = SessionSettings {
            resume_root: dir.path().to_string_lossy().into_owned(),
            ..Default::default()
        };
        let session = Session::start(settings, alert_tx).await.unwrap();
        assert!(session.listen_port() > 0);
        let hash = libtorrent::info_hash::InfoHash::from_info_dict(b"qbt-session-test");
        let link = libtorrent::magnet_uri::MagnetLink {
            btih: hash.0,
            btih_hex: hash.to_hex(),
            raw: format!("magnet:?xt=urn:btih:{}", hash.to_hex()),
            dn: Some("sess.bin".into()),
            tr: vec!["http://t.example/announce".into()],
        };
        let handle = session
            .add_torrent(LoadTorrentParams::from_magnet(
                &link,
                dir.path().to_string_lossy().into_owned(),
            ))
            .await
            .unwrap();
        assert_eq!(handle.infohash(), hash.0);
        let path = session.persist_resume(&handle).await.unwrap();
        assert!(path.to_string_lossy().ends_with(".fastresume"));
        let restored = session.restore_resume(&hash.0).unwrap();
        assert_eq!(restored.infohash, hash.0);
        assert_eq!(restored.trackers, link.tr);
        let status = handle.status().await.unwrap();
        assert_eq!(status.state, TorrentState::FetchingMetadata);
        assert!(session.storage.backup_dir().ends_with("BT_backup"));
        assert!(session.remove_torrent(hash.0, false).await);
        assert_eq!(session.storage.list().len(), 0);
    }
}
