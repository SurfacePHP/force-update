mod abi;

use serde_json::{json, Value};
use std::{
    sync::{
        mpsc::{self, Receiver, TryRecvError},
        Mutex,
    },
    time::Instant,
};
type Reply = Result<Value, String>;
struct Job {
    id: String,
    start: Instant,
    rx: Receiver<Reply>,
}
static JOB: Mutex<Option<Job>> = Mutex::new(None);
fn dispatch(op: &str, p: &Value) -> Reply {
    let mut slot = JOB.lock().map_err(|_| "worker unavailable")?;
    if op == "poll" {
        let job = slot
            .as_ref()
            .filter(|j| p["request"] == j.id)
            .ok_or("unknown request")?;
        let result = match job.rx.try_recv() {
            Ok(v) => v.map(|v| json!({"done":true,"value":v})),
            Err(TryRecvError::Empty) if job.start.elapsed().as_secs() < 600 => {
                return Ok(json!({"done":false}))
            }
            _ => Err("worker interrupted or timed out".into()),
        };
        *slot = None;
        return result;
    }
    if slot
        .as_ref()
        .is_some_and(|j| j.start.elapsed().as_secs() < 600)
    {
        return Err("busy".into());
    }
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        .to_string();
    let (tx, rx) = mpsc::channel();
    let op = op.to_owned();
    let p = p.clone();
    std::thread::Builder::new()
        .spawn(move || {
            let _ = tx.send(perform(&op, &p).map_err(|e| e.to_string()));
        })
        .map_err(|_| "cannot spawn worker")?;
    *slot = Some(Job {
        id: id.clone(),
        rx,
        start: Instant::now(),
    });
    Ok(json!({"request":id}))
}
type Outcome<T = Value> = Result<T, Box<dyn std::error::Error>>;

fn check(build: &str, p: &Value) -> Outcome {
    let installed = build.parse::<u64>()?;
    let minimum = p["minimum"]
        .as_u64()
        .filter(|n| *n > 0)
        .ok_or("invalid minimum")?;
    if installed == 0 {
        return Err("invalid build number".into());
    }
    Ok(json!({"installed":installed,"minimum":minimum,"required":installed<minimum}))
}
fn perform(op: &str, p: &Value) -> Outcome {
    match op {
        "check" => check(
            option_env!("SURFACE_APP_BUILD").ok_or("build plugin with SURFACE_APP_BUILD")?,
            p,
        ),
        "openStore" => {
            let url = url::Url::parse(
                option_env!("SURFACE_UPDATE_URL").ok_or("build plugin with SURFACE_UPDATE_URL")?,
            )?;
            if url.scheme() != "https"
                || url.host().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
            {
                return Err("expected HTTPS update page".into());
            }
            open::that(url.as_str())?;
            Ok(json!(true))
        }
        _ => Err("unknown operation".into()),
    }
}
#[test]
fn compare() {
    assert_eq!(check("3", &json!({"minimum":4})).unwrap()["required"], true);
    assert_eq!(
        check("4", &json!({"minimum":4})).unwrap()["required"],
        false
    );
    assert!(check("0", &json!({"minimum":1})).is_err());
}
