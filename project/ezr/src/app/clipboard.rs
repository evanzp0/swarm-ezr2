use super::App;

impl App {
    pub(crate) fn copy_to_clipboard(&mut self, text: &str) {
        self.last_copied = Some(text.to_string());
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        if let Some(cb) = self.clipboard.as_mut() {
            if cb.set_text(text.to_string()).is_ok() {
                return;
            }
            self.clipboard = None;
        }
        copy_osc52(text);
    }
}

fn copy_osc52(text: &str) {
    use std::io::Write;
    let seq = osc52_sequence(text);
    let mut out = std::io::stdout();
    let _ = out.write_all(seq.as_bytes());
    let _ = out.flush();
}

pub(crate) fn osc52_sequence(text: &str) -> String {
    use base64::Engine as _;
    format!(
        "\x1b]52;c;{}\x07",
        base64::engine::general_purpose::STANDARD.encode(text.as_bytes())
    )
}

#[cfg(test)]
mod clipboard_tests {
    use super::*;

    #[test]
    fn osc52_sequence_encodes_base64_payload() {
        assert_eq!(
            osc52_sequence("hello"),
            "\x1b]52;c;aGVsbG8=\x07",
            "RFC4648 已知向量（hello）"
        );
        assert_eq!(osc52_sequence(""), "\x1b]52;c;\x07", "空载荷");
        assert_eq!(
            osc52_sequence("abc"),
            "\x1b]52;c;YWJj\x07",
            "3 字节整除无填充"
        );
        assert_eq!(osc52_sequence("ab"), "\x1b]52;c;YWI=\x07", "2 字节单填充");
        assert_eq!(osc52_sequence("已"), "\x1b]52;c;5bey\x07", "UTF-8 多字节");
    }

    #[test]
    fn osc52_b64_single_byte_tail_pads() {
        assert_eq!(
            osc52_sequence("a"),
            "\x1b]52;c;YQ==\x07",
            "1 字节载荷：两处 '=' 填充（mutant 输出 YQAA）"
        );
    }

    #[tokio::test]
    async fn mut_clip_copy_to_clipboard_records_last_copied() {
        let dir = crate::model::testenv::uniq_tmp_dir("ezr-clip-mut");
        let reg = dir.join("registry.json").to_string_lossy().to_string();
        let mut app = App::new(crate::model::config::Config::default(), reg);
        app.copy_to_clipboard("hello");
        assert_eq!(
            app.last_copied.as_deref(),
            Some("hello"),
            "复制后 last_copied 必须登记（copy_to_clipboard 体替换 mutant 必杀）"
        );
        app.shutdown().await;
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn mut_clip_osc52_write_reaches_stdout() {
        let exe = std::env::current_exe().unwrap();
        let out = std::process::Command::new(exe)
            .args(["mut_clip_osc52_child", "--nocapture"])
            .output()
            .expect("子进程探针必须可运行");
        let payload = b"\x1b]52;c;aGVsbG8=\x07";
        assert!(
            out.stdout.windows(payload.len()).any(|w| w == payload),
            "OSC52 序列必须真实写入 stdout（copy_osc52 体替换 mutant 输出为空必杀）: {:?}",
            String::from_utf8_lossy(&out.stdout)
        );
    }

    #[test]
    fn mut_clip_osc52_child() {
        copy_osc52("hello");
    }
}
