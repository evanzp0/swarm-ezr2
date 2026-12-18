use std::time::Instant;

use super::App;
use crate::engine::Cmd;
use crate::model::sidecar::Sidecar;
use crate::model::{checksum, FailKind, TaskState};

impl App {
    pub fn toggle_pause(&mut self) {
        let Some(idx) = self.sel_idx() else { return };
        let name = self.tasks[idx].name.clone();
        match self.tasks[idx].state {
            TaskState::Downloading => {
                self.tasks[idx].state = TaskState::Paused;
                self.tasks[idx].speed = 0.0;
                self.tasks[idx].has_slot = false;
                let id = self.tasks[idx].id;
                let is_bt = self.tasks[idx].protocol.is_bt();
                if is_bt {
                    // 引擎异步消费 Pause；恢复必须等 BtStopped 确认旧引擎退出，
                    // 否则两个引擎同写文件与 sidecar，进度互相回退。
                    self.bt_stopping.insert(id, Instant::now());
                }
                let engine = self.engine.clone();
                tokio::spawn(async move {
                    if is_bt {
                        engine.send(Cmd::PauseBt { id }).await;
                    } else {
                        engine.send(Cmd::Pause { id }).await;
                    }
                });
                let toast = if self.tasks[idx].resumable {
                    format!("⏸ 已暂停，释放下载槽位（断点已保存）: {name}")
                } else {
                    format!("⏸ 已暂停（服务器不支持断点续传，继续时将从头下载）: {name}")
                };
                self.set_toast(toast);
            }
            TaskState::Paused => {
                self.resume_paused(idx);
            }
            TaskState::Queued => {
                let held = self.tasks[idx].has_slot;
                let id = self.tasks[idx].id;
                let is_bt = self.tasks[idx].protocol.is_bt();
                self.tasks[idx].state = TaskState::Paused;
                self.tasks[idx].has_slot = false;
                if held {
                    self.request_engine_cancel(id, is_bt);
                }
                let toast = if held {
                    format!("⏸ 已暂停（退出等待队列，释放下载槽位）: {name}")
                } else {
                    format!("⏸ 已暂停（退出等待队列）: {name}")
                };
                self.set_toast(toast);
            }
            TaskState::Failed => {
                let id = self.tasks[idx].id;
                let is_bt = self.tasks[idx].protocol.is_bt();
                self.tasks[idx].state = TaskState::Paused;
                self.tasks[idx].error = None;
                self.tasks[idx].retries = 1;
                self.tasks[idx].retry_in = None;
                self.tasks[idx].has_slot = false;
                self.request_engine_cancel(id, is_bt);
                let name = self.tasks[idx].name.clone();
                self.set_toast(format!(
                    "⏸ 已暂停（失败），不再自动重试；按空格恢复: {name}"
                ));
            }
            TaskState::Completed => {
                if self.tasks[idx].protocol.is_bt() {
                    // 十轮 BugH：已完成 BT 任务按做种流程重启——先逐块校验数据
                    // 完整性（「校验中」），校验通过转做种态，校验不全由引擎降级
                    // 补差（qBt force-start/recheck 同源）。HTTP 任务维持原语义。
                    let id = self.tasks[idx].id;
                    self.tasks[idx].state = TaskState::Verifying;
                    self.pending_seed_resume.push(id);
                    self.seed_verify_done_group.insert(id);
                    self.set_toast(format!("⟳ 校验数据完整性后重新做种: {name}"));
                } else {
                    self.set_toast("该任务已完成，无需操作");
                }
            }
            TaskState::Seeding => {
                let toast = format!("⏸ 已停止做种（进入已完成）: {name}");
                self.finish_seeding(idx, toast);
            }
            _ => self.set_toast("当前状态下不可暂停/继续"),
        }
    }

    /// 做种停止共用落点（空格提前停止 09-bt-engine-13 停止臂 / 做种倒计时归零臂）：
    /// 转「已完成」+ 上传速度归零 + 释放槽位 + 引擎停止做种（tracker 收 stopped、
    /// 上传连接随引擎退出清空）+ 即时持久化。入口差异仅 toast 文案。
    pub(super) fn finish_seeding(&mut self, idx: usize, toast: String) {
        let id = self.tasks[idx].id;
        self.tasks[idx].state = TaskState::Completed;
        self.tasks[idx].upload_speed = 0.0;
        self.tasks[idx].has_slot = false;
        self.tasks[idx].seed_left = 0.0;
        let engine = self.engine.clone();
        tokio::spawn(async move {
            engine.send(Cmd::StopSeed { id }).await;
        });
        self.set_toast(toast);
        self.save_registry();
    }

    pub fn retry(&mut self) {
        let Some(idx) = self.sel_idx() else { return };
        if matches!(self.tasks[idx].state, TaskState::Failed) {
            self.requeue_failed(idx);
        } else {
            self.set_toast("仅「已失败」的任务可以重试");
        }
    }

    /// qBt 5.3.1 语义的超级做种运行开关（S 键）：种子端不广播位图、逐片独占分配；
    /// 勾选态落注册表，BT 任务运行中同步热切换引擎，非运行任务下次启动生效。
    pub fn toggle_super_seeding(&mut self) {
        let Some(idx) = self.sel_idx() else { return };
        if self.tasks[idx].bt.is_none() {
            self.set_toast("仅 BT 任务支持超级做种开关");
            return;
        }
        let Some(bt) = self.tasks[idx].bt.as_mut() else {
            return;
        };
        bt.super_seeding = !bt.super_seeding;
        let on = bt.super_seeding;
        let id = self.tasks[idx].id;
        let name = self.tasks[idx].name.clone();
        let running = matches!(
            self.tasks[idx].state,
            TaskState::Downloading | TaskState::Seeding
        );
        if running {
            let engine = self.engine.clone();
            tokio::spawn(async move {
                engine.send(Cmd::BtSetSuperSeeding { id, on }).await;
            });
        }
        self.set_toast(if on {
            format!("已开启超级做种（不广播位图、逐片分配）: {name}")
        } else {
            format!("已关闭超级做种: {name}")
        });
        self.save_registry();
    }

    fn requeue_reset(&mut self, idx: usize) {
        let t = &mut self.tasks[idx];
        t.state = TaskState::Queued;
        t.error = None;
        t.retry_in = None;
        t.fail_kind = None;
        t.retries = 1;
        t.made_progress = false;
        t.has_slot = false;
    }

    fn resume_paused(&mut self, idx: usize) {
        let resumable = self.tasks[idx].resumable;
        let verify_fail = self.tasks[idx].fail_kind == Some(FailKind::Verify);
        let id = self.tasks[idx].id;
        self.requeue_reset(idx);
        if verify_fail {
            self.requeue_verify_failed(idx, "重新排队", id);
            return;
        }
        let name = self.tasks[idx].name.clone();
        let toast = if resumable {
            format!("▶ 继续下载（从断点恢复，已进入等待队列）: {name}")
        } else {
            format!("⚠ 服务器不支持断点续传，将从头下载（已进入等待队列）: {name}")
        };
        self.set_toast(toast);
    }

    fn requeue_failed(&mut self, idx: usize) {
        let verify_fail = self.tasks[idx].fail_kind == Some(FailKind::Verify);
        let id = self.tasks[idx].id;
        self.requeue_reset(idx);
        if verify_fail {
            self.requeue_verify_failed(idx, "手动重试", id);
            return;
        }
        self.conn_rebase.insert(id);
        self.clear_conn_stats(id);
        self.tasks[idx].invalidation_streak = 0;
        let name = self.tasks[idx].name.clone();
        self.set_toast(format!("↻ 手动重试（等待中）: {name}"));
    }

    fn requeue_verify_failed(&mut self, idx: usize, label: &str, id: u32) {
        let (save_dir, name) = (
            self.tasks[idx].save_dir.clone(),
            self.tasks[idx].name.clone(),
        );
        self.tasks[idx].checksum = if checksum::find_companion(&save_dir, &name).is_some() {
            Self::resolve_checksum(&save_dir, &name, None)
        } else {
            Self::resolve_checksum(&save_dir, &name, self.tasks[idx].checksum.clone())
        };
        if self.tasks[idx].checksum.is_some() {
            self.start_reverify(idx, id);
            return;
        }
        self.direct_finalize_or_discard(idx, label, id);
    }

    fn start_reverify(&mut self, idx: usize, id: u32) {
        self.tasks[idx].state = TaskState::Verifying;
        self.tasks[idx].has_slot = true;
        let spec = crate::engine::VerifySpec {
            id,
            path: self.tasks[idx].downloading_path(),
            final_path: self.tasks[idx].target_path(),
            sidecar_path: self.tasks[idx].sidecar_path(),
            algo: self.tasks[idx]
                .checksum
                .as_ref()
                .map_or("SHA-256", |c| c.algo),
            expected: self.tasks[idx]
                .checksum
                .as_ref()
                .map_or(String::new(), |c| c.value.clone()),
        };
        let engine = self.engine.clone();
        tokio::spawn(async move {
            engine.send(Cmd::Verify { spec }).await;
        });
        let name = self.tasks[idx].name.clone();
        self.set_toast(format!("↻ 重新校验（无块重传）: {name}"));
    }

    fn direct_finalize_or_discard(&mut self, idx: usize, label: &str, id: u32) {
        let total = self.tasks[idx].total;
        let dl_path = self.tasks[idx].downloading_path();
        let fin_path = self.tasks[idx].target_path();
        let sc_path = self.tasks[idx].sidecar_path();
        let name = self.tasks[idx].name.clone();
        let intact = |p: &str| {
            total > 0 && std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() == total)
        };
        let dl_intact = intact(&dl_path);
        let fin_intact = intact(&fin_path);
        if dl_intact || fin_intact {
            if dl_intact {
                let _ = std::fs::rename(&dl_path, &fin_path);
            }
            let _ = Sidecar::remove(&sc_path);
            {
                let t = &mut self.tasks[idx];
                t.state = TaskState::Completed;
                t.verify_ok = None;
                t.speed = 0.0;
                t.connections.clear();
            }
            self.clear_conn_stats(id);
            self.set_toast(format!("✓ 文件已完整，直接完成（无校验）: {name}"));
            self.save_registry();
            return;
        }
        let _ = Sidecar::remove(&sc_path);
        {
            let t = &mut self.tasks[idx];
            t.downloaded = 0;
            t.connections.clear();
            t.speed = 0.0;
        }
        self.session_seen.insert(id, 0);
        self.clear_conn_stats(id);
        self.set_toast(format!(
            "↻ {label}（本地文件不完整，断点已作废，将从头下载）: {name}"
        ));
    }

    pub fn clear_completed(&mut self) {
        let before = self.tasks.len();
        let removed: Vec<u32> = self
            .tasks
            .iter()
            .filter(|t| t.state == TaskState::Completed)
            .map(|t| t.id)
            .collect();
        self.tasks.retain(|t| t.state != TaskState::Completed);
        for id in removed {
            self.clear_conn_stats(id);
            self.clear_bt_conn_stats(id);
        }
        let n = before - self.tasks.len();
        if n > 0 {
            self.set_toast(format!("已清理 {n} 个已完成任务"));
        } else {
            self.set_toast("没有可清理的已完成任务");
        }
        self.save_registry();
    }

    fn request_engine_cancel(&mut self, id: u32, is_bt: bool) {
        if is_bt {
            self.bt_stopping.insert(id, Instant::now());
        }
        let engine = self.engine.clone();
        tokio::spawn(async move {
            if is_bt {
                engine.send(Cmd::CancelBt { id }).await;
            } else {
                engine.send(Cmd::Cancel { id }).await;
            }
        });
    }
}

#[cfg(test)]
mod requeue_conn_stats_tests {

    use super::*;
    use crate::model::config::Config;
    use crate::model::{unix_now, Protocol};

    #[tokio::test]
    async fn retry_clears_conn_cum_resume_keeps() {
        let reg = std::env::temp_dir().join(format!(
            "ezr-qa-retry-cum-{}-{}.json",
            std::process::id(),
            unix_now()
        ));
        let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
        a.tasks.push(crate::model::Task::new_queued(
            1,
            "t.bin".to_string(),
            Protocol::Http,
            "http://example.com/t.bin".to_string(),
            "/tmp".to_string(),
            4,
            3,
            None,
            crate::model::ProxyChoice::Direct,
            unix_now(),
        ));
        a.conn_cum.insert((1, 1), 123_456);
        a.conn_prev.insert((1, 1), (0, 1 << 20));
        a.selected = 0;
        a.tasks[0].state = TaskState::Failed;
        a.tasks[0].fail_kind = Some(FailKind::Fatal);
        a.retry();
        assert!(
            !a.conn_cum.contains_key(&(1, 1)),
            "R 后连接级累计应清零（重试 = 新的一次下载）"
        );
        assert!(
            !a.conn_prev.contains_key(&(1, 1)),
            "R 后连接级观测位应随账本一并清除"
        );
        assert!(
            a.conn_rebase.contains(&1),
            "R 后应置重锚标记（首个 Progress 观测以当前 done 重锚，不计检查点偏移）"
        );
        assert_eq!(
            a.tasks[0].invalidation_streak, 0,
            "R 重置失效连击（RS-09：手动重试 = 已知悉内容变化）"
        );
        a.tasks[0].invalidation_streak = 2;
        a.tasks[0].state = TaskState::Paused;
        a.resume_paused(0);
        assert_eq!(
            a.tasks[0].invalidation_streak, 2,
            "空格恢复不清失效连击（连击跨暂停→恢复累积，RS-08 口径）"
        );
        a.conn_cum.insert((1, 1), 123_456);
        a.conn_prev.insert((1, 1), (0, 1 << 20));
        a.tasks[0].state = TaskState::Paused;
        a.tasks[0].fail_kind = None;
        a.resume_paused(0);
        assert_eq!(
            a.conn_cum.get(&(1, 1)),
            Some(&123_456),
            "空格恢复连接级累计应延续（不清零臂）"
        );
        let _ = std::fs::remove_file(&reg);
    }
}

#[cfg(test)]
mod seeding_stop_tests {

    use super::*;
    use crate::model::config::Config;
    use crate::model::{unix_now, Protocol};

    fn seeding_bt(id: u32) -> crate::model::Task {
        let mut t = crate::model::Task::new_queued(
            id,
            "seed.bin".to_string(),
            Protocol::Bt,
            "/tmp/a.torrent".to_string(),
            "/tmp".to_string(),
            4,
            3,
            None,
            crate::model::ProxyChoice::Direct,
            unix_now(),
        );
        t.state = TaskState::Seeding;
        t.upload_speed = 4096.0;
        t.uploaded = 123_456;
        t.seed_left = 1800.0;
        t
    }

    #[tokio::test]
    async fn space_on_seeding_stops_seed_to_completed() {
        let reg = std::env::temp_dir().join(format!(
            "ezr-qa-seed-{}-{}.json",
            std::process::id(),
            unix_now()
        ));
        let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
        a.tasks.push(seeding_bt(1));
        a.filter = 1;
        a.selected = 0;
        a.toggle_pause();
        assert_eq!(
            a.tasks[0].state,
            TaskState::Completed,
            "做种中空格 → 已完成"
        );
        assert_eq!(a.tasks[0].upload_speed, 0.0, "上传速度即时归零");
        assert!(
            a.toast
                .as_deref()
                .is_some_and(|m| m.contains("⏸ 已停止做种（进入已完成）: seed.bin")),
            "停止做种 toast: {:?}",
            a.toast
        );
        let _ = std::fs::remove_file(&reg);
        a.shutdown().await;
    }

    #[tokio::test]
    async fn space_on_completed_bt_enters_verify_then_seeding_flow() {
        // 十轮 BugH：已完成 BT 任务空格 → 做种流程（先「校验中」校验数据完整性）。
        let reg = std::env::temp_dir().join(format!(
            "ezr-qa-seed2-{}-{}.json",
            std::process::id(),
            unix_now()
        ));
        let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
        let mut t = seeding_bt(1);
        t.state = TaskState::Completed;
        a.tasks.push(t);
        a.filter = 1;
        a.selected = 0;
        a.toggle_pause();
        assert_eq!(
            a.tasks[0].state,
            TaskState::Verifying,
            "已完成 BT 空格 → 校验中（先校验数据完整性）"
        );
        assert_eq!(a.pending_seed_resume, vec![1], "登记做种重启队列");
        assert!(
            a.toast
                .as_deref()
                .is_some_and(|m| m.contains("校验数据完整性后重新做种")),
            "做种重启 toast: {:?}",
            a.toast
        );
        let _ = std::fs::remove_file(&reg);
        a.shutdown().await;
    }

    #[tokio::test]
    async fn space_on_completed_bt_keeps_done_tab_membership_while_verifying() {
        let reg = std::env::temp_dir().join(format!(
            "ezr-qa-seed4-{}-{}.json",
            std::process::id(),
            unix_now()
        ));
        let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
        let mut t = seeding_bt(1);
        t.state = TaskState::Completed;
        a.tasks.push(t);
        a.filter = 1;
        a.selected = 0;
        a.toggle_pause();
        assert_eq!(a.tasks[0].state, TaskState::Verifying);
        assert_eq!(a.pending_seed_resume, vec![1]);
        assert_eq!(
            a.tab_counts(),
            [0, 1],
            "做种重启校验窗期间任务仍计入已完成页签（十二轮缺陷2：不得先消失）"
        );
        assert_eq!(
            a.filtered(),
            vec![0],
            "做种重启校验窗期间任务不离开已完成列表"
        );
        a.tasks[0].state = TaskState::Seeding;
        a.prune_done_group_seed_verify();
        assert!(
            a.seed_verify_done_group.is_empty(),
            "离开校验态后分组标记清理"
        );
        let _ = std::fs::remove_file(&reg);
        a.shutdown().await;
    }

    #[tokio::test]
    async fn space_on_completed_http_still_rejected() {
        // HTTP 任务无做种语义：空格维持原拒绝口径。
        let reg = std::env::temp_dir().join(format!(
            "ezr-qa-seed3-{}-{}.json",
            std::process::id(),
            unix_now()
        ));
        let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
        let mut t = crate::model::sample_task();
        t.protocol = Protocol::Http;
        t.state = TaskState::Completed;
        a.tasks.push(t);
        a.filter = 1;
        a.selected = 0;
        a.toggle_pause();
        assert_eq!(a.tasks[0].state, TaskState::Completed, "已完成不变");
        assert!(
            a.toast.as_deref().is_some_and(|m| m.contains("已完成")),
            "已完成 toast 口径不变: {:?}",
            a.toast
        );
        let _ = std::fs::remove_file(&reg);
        a.shutdown().await;
    }

    #[tokio::test]
    async fn s_key_toggles_super_seeding_hot_and_persists() {
        let reg = std::env::temp_dir().join(format!(
            "ezr-qa-superseed-{}-{}.json",
            std::process::id(),
            unix_now()
        ));
        let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
        let mut t = seeding_bt(1);
        t.bt = Some(crate::model::bt::BtTaskData {
            source: "/tmp/a.torrent".to_string(),
            trackers: vec!["udp://t/ann".to_string()],
            piece_length: 4,
            files: vec![crate::model::BtFile {
                path: "seed.bin".to_string(),
                size: 200,
                selected: true,
            }],
            upload_paused: false,
            sequential: false,
            super_seeding: false,
            magnet: None,
            btih_hex: None,
            info_bytes_b64: None,
            private: false,
            seed_peers: Vec::new(),
        });
        a.tasks.push(t);
        a.filter = 1;
        a.selected = 0;
        let (spy_tx, mut spy_rx) = tokio::sync::mpsc::channel::<crate::engine::Cmd>(16);
        a.engine = crate::engine::EngineHandle::from_sender(spy_tx);

        a.toggle_super_seeding();
        assert!(
            a.tasks[0].bt.as_ref().unwrap().super_seeding,
            "S 键应打开超级做种"
        );
        assert!(
            a.toast
                .as_deref()
                .is_some_and(|m| m.contains("已开启超级做种")),
            "开启 toast: {:?}",
            a.toast
        );
        let cmd = tokio::time::timeout(std::time::Duration::from_millis(500), spy_rx.recv())
            .await
            .expect("运行中任务应热切换引擎")
            .expect("发送端存活");
        match cmd {
            crate::engine::Cmd::BtSetSuperSeeding { id, on } => {
                assert_eq!(id, 1);
                assert!(on, "引擎应收到开启指令");
            }
            other => panic!("应发 BtSetSuperSeeding，实际: {other:?}"),
        }
        let raw = std::fs::read_to_string(&reg).unwrap();
        assert!(
            raw.contains("\"super_seeding\": true"),
            "注册表应携带 super_seeding: {raw}"
        );

        a.tasks[0].state = TaskState::Completed;
        a.toggle_super_seeding();
        assert!(
            !a.tasks[0].bt.as_ref().unwrap().super_seeding,
            "再次 S 键关闭"
        );
        let quiet = tokio::time::timeout(std::time::Duration::from_millis(200), spy_rx.recv())
            .await
            .ok()
            .flatten();
        assert!(
            quiet.is_none(),
            "非运行态只落库不发引擎命令，实际: {quiet:?}"
        );
        let _ = std::fs::remove_file(&reg);
        a.shutdown().await;
    }

    #[tokio::test]
    async fn s_key_rejects_http_task() {
        let reg = std::env::temp_dir().join(format!(
            "ezr-qa-superseed-http-{}-{}.json",
            std::process::id(),
            unix_now()
        ));
        let mut a = App::new(Config::default(), reg.to_string_lossy().into_owned());
        a.tasks.push(crate::model::Task::new_queued(
            1,
            "t.bin".to_string(),
            Protocol::Http,
            "http://example.com/t.bin".to_string(),
            "/tmp".to_string(),
            4,
            3,
            None,
            crate::model::ProxyChoice::Direct,
            unix_now(),
        ));
        a.selected = 0;
        a.toggle_super_seeding();
        assert!(
            a.toast.as_deref().is_some_and(|m| m.contains("仅 BT 任务")),
            "HTTP 任务应被拒: {:?}",
            a.toast
        );
        let _ = std::fs::remove_file(&reg);
        a.shutdown().await;
    }
}
