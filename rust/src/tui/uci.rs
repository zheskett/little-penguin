use std::{
    env,
    io::{BufRead, BufReader},
    process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio},
    sync::mpsc::Sender,
    thread,
};

use std::io::Write;

use color_eyre::eyre::OptionExt;

use crate::tui::app::AppEvent::{self};

#[derive(Debug, Default)]
pub struct UciHandler {
    engine_proc: Option<Child>,
    stdin: Option<ChildStdin>,
}

impl UciHandler {
    pub fn init(&mut self, sender: Sender<AppEvent>) -> color_eyre::Result<()> {
        let this = env::current_exe()?;
        let mut proc = Command::new(this)
            .arg("--debug")
            .env("CLICOLOR_FORCE", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let stdin = proc.stdin.take().ok_or_eyre("take stdin")?;
        let stdout = proc.stdout.take().ok_or_eyre("take stdout")?;
        let stderr = proc.stderr.take().ok_or_eyre("take stderr")?;
        let cloned_send = sender.clone();

        thread::spawn(move || {
            uci_com(&cloned_send, stdout);
        });
        thread::spawn(move || {
            log_com(&sender, stderr);
        });

        self.stdin = Some(stdin);
        self.engine_proc = Some(proc);
        Ok(())
    }

    pub fn send(&mut self, msg: &str) -> color_eyre::Result<()> {
        let Some(stdin) = &mut self.stdin else {
            return Ok(());
        };
        writeln!(stdin, "{msg}")?;
        Ok(())
    }
}

impl Drop for UciHandler {
    fn drop(&mut self) {
        let Some(proc) = &mut self.engine_proc else {
            return;
        };
        _ = proc.kill();
        _ = proc.wait();
    }
}

fn uci_com(sender: &Sender<AppEvent>, stdout: ChildStdout) {
    let reader = BufReader::new(stdout);

    for line in reader.lines() {
        let Ok(msg) = line else {
            break;
        };

        let tokens: Vec<&str> = msg.split_ascii_whitespace().collect();
        if tokens.len() != 2 {
            continue;
        }
        if tokens[0] != "bestmove" {
            continue;
        }

        let send = sender.send(AppEvent::Uci(tokens[1].into()));

        if send.is_err() {
            break;
        }
    }
}

fn log_com(sender: &Sender<AppEvent>, stderr: ChildStderr) {
    let reader = BufReader::new(stderr);

    for line in reader.lines() {
        let Ok(msg) = line else {
            break;
        };

        if sender.send(AppEvent::EngineLog(msg)).is_err() {
            break;
        }
    }
}
