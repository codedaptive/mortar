//! Windows job termination reaches a formatter's child at the timeout.
use crate::support::Fixture;
use oplog::{KillPidProbe, PidProbe};
use snapshot::{run_in_group, GroupRunEnd};
use std::{fs, path::{Path, PathBuf}, process::Command, time::Duration};

struct ChildCleanup {
    child_pid: PathBuf,
    launched_pid: PathBuf,
    armed: bool,
}

impl Drop for ChildCleanup {
    fn drop(&mut self) {
        if !self.armed { return; }
        for path in [&self.child_pid, &self.launched_pid] {
            if let Ok(pid) = fs::read_to_string(path).and_then(|text| {
                text.trim().parse::<u32>().map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
            }) {
                if pid != std::process::id() && KillPidProbe.pid_alive(pid) {
                    let _ = Command::new("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).output();
                }
                break;
            }
        }
    }
}

#[test]
fn formatter_timeout_ends_its_child_in_the_job() {
    let f = Fixture::new(&[]);
    let child_pid = f.repo.path.join("formatter-child.pid");
    let mut cleanup = ChildCleanup {
        child_pid: child_pid.clone(),
        launched_pid: f.repo.path.join("formatter-launched.pid"),
        armed: true,
    };
    fs::write(f.repo.path.join("formatter-child.ps1"),
        "Set-Content -LiteralPath 'formatter-child.pid' -Value $PID\nStart-Sleep -Seconds 600\n").unwrap();
    let script = "$child = Start-Process -FilePath 'powershell.exe' -ArgumentList '-NoProfile -NonInteractive -ExecutionPolicy Bypass -File formatter-child.ps1' -NoNewWindow -PassThru; Set-Content -LiteralPath 'formatter-launched.pid' -Value $child.Id; Wait-Process -Id $child.Id";
    let args = ["-NoProfile".into(), "-NonInteractive".into(), "-Command".into(), script.into()];
    // Allow startup under load to reach the block; the child and leader wait independently of the limit.
    let limit = Duration::from_secs(20);
    let result = run_in_group(Path::new("powershell.exe"), &args, &f.repo.path, limit);
    let pid: u32 = fs::read_to_string(&child_pid).unwrap().trim().parse().unwrap();
    assert_ne!(pid, std::process::id());
    assert!(matches!(result, GroupRunEnd::TimedOut { limit: got, .. } if got == limit), "{result:?}");
    assert!(!KillPidProbe.pid_alive(pid), "formatter child {pid} is still alive");
    cleanup.armed = false;
}
