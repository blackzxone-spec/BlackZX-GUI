use ninewall::*;
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read},
    os::unix::{
        fs::MetadataExt,
        io::AsRawFd,
        net::{UnixDatagram, UnixStream},
    },
    path::PathBuf,
    process::{Child, Command},
};
type Key = (PathBuf, u64, i64);
struct Running(Child);
impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn rows(bytes: &[u8]) -> Option<Vec<(String, u64)>> {
    let json: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    Some(
        json.as_array()?
            .iter()
            .filter_map(|m| {
                let n = m["activeWorkspace"]["id"].as_u64()?;
                (1..=9)
                    .contains(&n)
                    .then_some((m["name"].as_str()?.to_owned(), n))
            })
            .collect(),
    )
}
fn sync(active: &mut BTreeMap<String, (Key, Running)>) -> bool {
    let Ok(out) = Command::new("hyprctl").args(["-j", "monitors"]).output() else {
        return false;
    };
    let Some(monitors) = rows(&out.stdout) else {
        return false;
    };
    let mut want = BTreeMap::new();
    for (name, i) in monitors {
        let p = if video(i).is_file() && player() {
            video(i)
        } else {
            photo(i)
        };
        if let Ok(m) = p.metadata() {
            want.insert(name, (p, m.ino(), m.mtime_nsec()));
        }
    }
    active.retain(|n, (k, r)| want.get(n) == Some(k) && matches!(r.0.try_wait(), Ok(None)));
    for (n, k) in want {
        if !active.contains_key(&n) {
            let child = if k.0.extension().is_some_and(|e| e == "video") {
                Command::new("mpvpaper")
                    .args(["-o", "audio=no loop-file=inf hwdec=auto-safe panscan=1", &n])
                    .arg(&k.0)
                    .spawn()
            } else {
                Command::new("swaybg")
                    .args(["-o", &n, "-i"])
                    .arg(&k.0)
                    .args(["-m", "fill"])
                    .spawn()
            };
            if let Ok(c) = child {
                active.insert(n, (k, Running(c)));
            }
        }
    }
    true
}
fn main() -> io::Result<()> {
    let Some(d) = runtime() else { return Ok(()) };
    let lock = fs::File::create(d.join("ninewall.lock"))?;
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Ok(());
    }
    let mut events = UnixStream::connect(d.join(".socket2.sock"))?;
    let path = d.join("ninewall-rs.sock");
    let _ = fs::remove_file(&path);
    let control = UnixDatagram::bind(&path)?;
    let mut poll = [events.as_raw_fd(), control.as_raw_fd()].map(|fd| libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    });
    let mut active = BTreeMap::new();
    let mut pending = Vec::new();
    let mut dirty = true;
    let mut buf = [0u8; 8192];
    loop {
        if dirty {
            dirty = !sync(&mut active)
        }
        if unsafe { libc::poll(poll.as_mut_ptr(), 2, if dirty { 1000 } else { -1 }) } < 0 {
            if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                continue;
            }
            break;
        }
        if poll[0].revents != 0 {
            let n = events.read(&mut buf)?;
            if n == 0 {
                break;
            }
            for &b in &buf[..n] {
                if b == 10 {
                    dirty |= [
                        "workspace",
                        "moveworkspace",
                        "monitor",
                        "focusedmon",
                        "configreloaded",
                        "renameworkspace",
                        "activespecial",
                    ]
                    .iter()
                    .any(|s| pending.starts_with(s.as_bytes()));
                    pending.clear()
                } else if pending.len() < 32 {
                    pending.push(b)
                }
            }
        }
        if poll[1].revents != 0 {
            control.recv(&mut buf)?;
            dirty = true;
        }
    }
    let _ = fs::remove_file(path);
    Ok(())
}
#[test]
fn outputs() {
    assert_eq!(rows(br#"[{"name":"DP-1","activeWorkspace":{"id":9}},{"name":"HDMI","activeWorkspace":{"id":1}},{"name":"other","activeWorkspace":{"id":10}}]"#).unwrap(),vec![("DP-1".into(),9),("HDMI".into(),1)]);
    assert!(rows(b"error").is_none());
}

#[test]
#[ignore = "Requires a disposable copy of the test executable and mock commands"]
fn mock_switch() {
    assert_eq!(std::env::var("NINEWALL_MOCK").unwrap(), "1");
    let mut active = BTreeMap::new();
    assert!(sync(&mut active));
    assert_eq!(active.len(), 2);
    assert!(active["DP-1"].0 .0.ends_with("1.video"));
    assert!(active["HDMI"].0 .0.ends_with("2.img"));
    let pid = active["HDMI"].1 .0.id();
    std::thread::sleep(std::time::Duration::from_millis(150));
    std::env::set_var("NW_NEXT", "3");
    assert!(sync(&mut active));
    assert_eq!(active.len(), 1);
    assert_eq!(active["HDMI"].1 .0.id(), pid);
}
