use super::*;
use claims::{assert_err, assert_ok, assert_some};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const OLD: &[u8] = br#"[{"flarm_id":"ABC123","call_sign":"OLD"}]"#;
const NEW: &[u8] = br#"[{"flarm_id":"ABC123","call_sign":"NEW"}]"#;

fn callsign(database: &FlarmnetDatabase) -> &str {
    &assert_some!(database.lookup(0xABC123)).call_sign
}

async fn server(body: Vec<u8>, status: u16) -> (String, tokio::task::JoinHandle<()>) {
    let listener = assert_ok!(TcpListener::bind("127.0.0.1:0").await);
    let url = format!("http://{}/united.json", assert_ok!(listener.local_addr()));
    let task = tokio::spawn(async move {
        let (mut stream, _) = assert_ok!(listener.accept().await);
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            request.push(assert_ok!(stream.read_u8().await));
        }
        assert!(request.starts_with(b"GET /united.json HTTP/1.1\r\n"));
        let header = format!(
            "HTTP/1.1 {status} Response\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        assert_ok!(stream.write_all(header.as_bytes()).await);
        assert_ok!(stream.write_all(&body).await);
    });
    (url, task)
}

#[test]
#[tracing_test::traced_test]
fn loads_saved_database_and_recovers_from_missing_or_invalid_cache() {
    let directory = assert_ok!(tempfile::tempdir());
    let service = FlarmnetService::new(directory.path().join("united.json"));
    assert_eq!(service.load(), FlarmnetDatabase::default());
    assert_ok!(fs::write(&service.path, OLD));
    assert_eq!(callsign(&service.load()), "OLD");
    assert_ok!(fs::write(&service.path, b"invalid"));
    assert_eq!(service.load(), FlarmnetDatabase::default());
    assert!(logs_contain("Could not read FlarmNet cache"));
}

#[tokio::test]
async fn failed_downloads_retain_saved_bytes_and_success_replaces_them() {
    let directory = assert_ok!(tempfile::tempdir());
    let mut service = FlarmnetService::new(directory.path().join("united.json"));
    assert_ok!(fs::write(&service.path, OLD));
    for (body, status) in [("unavailable", 503), ("invalid", 200), ("[]", 200)] {
        let (url, server) = server(body.as_bytes().to_vec(), status).await;
        service.url = url;
        assert_err!(service.refresh().await);
        assert_ok!(server.await);
        assert_eq!(assert_ok!(fs::read(&service.path)), OLD);
    }
    let (url, server) = server(NEW.to_vec(), 200).await;
    service.url = url;
    let database = assert_ok!(service.refresh().await);
    assert_eq!(callsign(&database), "NEW");
    assert_ok!(server.await);
    assert_eq!(assert_ok!(fs::read(&service.path)), NEW);
    assert_eq!(callsign(&service.load()), "NEW");
}

#[tokio::test]
async fn failed_install_retains_the_previous_cache() {
    let directory = assert_ok!(tempfile::tempdir());
    let mut service = FlarmnetService::new(directory.path().join("united.json"));
    assert_ok!(fs::create_dir(&service.path));
    assert_ok!(fs::write(service.path.join("old"), OLD));
    let (url, server) = server(NEW.to_vec(), 200).await;
    service.url = url;
    assert_err!(service.refresh().await);
    assert_ok!(server.await);
    assert_eq!(assert_ok!(fs::read(service.path.join("old"))), OLD);
    assert_eq!(assert_ok!(fs::read_dir(directory.path())).count(), 1);
}

#[test]
#[tracing_test::traced_test]
fn rejects_oversized_cache_without_loading_it() {
    let directory = assert_ok!(tempfile::tempdir());
    let service = FlarmnetService::new(directory.path().join("united.json"));
    let file = assert_ok!(File::create(&service.path));
    assert_ok!(file.set_len(MAX_DATABASE_BYTES as u64 + 1));
    assert_eq!(service.load(), FlarmnetDatabase::default());
    assert!(logs_contain("FlarmNet cache exceeds size limit"));
}

#[test]
fn schedules_retries_and_resets_the_refresh_deadline_after_success() {
    let start = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000);
    let mut schedule = RefreshSchedule::new(start, NetworkState::Unknown);
    assert_eq!(schedule.remaining(start), Duration::ZERO);
    let mut now = start;
    for minutes in [1, 5, 15, 30, 60, 60] {
        schedule.complete(false, now);
        let delay = Duration::from_secs(minutes * 60);
        assert_eq!(schedule.remaining(now), delay);
        now += delay;
    }
    schedule.complete(true, now);
    assert_eq!(schedule.remaining(now), Duration::from_secs(3 * 60 * 60));
    assert_eq!(
        schedule.remaining(now + Duration::from_secs(4 * 60 * 60)),
        Duration::ZERO
    );
    let next_refresh = now + Duration::from_secs(3 * 60 * 60);
    schedule.complete(false, next_refresh);
    assert_eq!(schedule.remaining(next_refresh), Duration::from_secs(60));
}

#[tokio::test(start_paused = true)]
async fn resume_checks_the_deadline_without_forcing_an_early_download() {
    let now = SystemTime::now();
    let mut schedule = RefreshSchedule::new(now, NetworkState::Unknown);
    schedule.complete(true, now);
    let wake = Arc::new(tokio::sync::Notify::new());
    let notified = wake.clone();
    let (_sender, mut receiver) = watch::channel(NetworkState::Unknown);
    let waiting = tokio::spawn(async move { schedule.wait(&notified, &mut receiver).await });
    tokio::task::yield_now().await;
    wake.notify_one();
    tokio::task::yield_now().await;
    assert!(!waiting.is_finished());
    tokio::time::advance(Duration::from_secs(3 * 60 * 60)).await;
    assert_ok!(waiting.await);

    let (_network, mut network) = watch::channel(NetworkState::Unknown);
    let mut overdue = RefreshSchedule::new(now - Duration::from_secs(60), NetworkState::Unknown);
    assert_ok!(
        tokio::time::timeout(Duration::from_secs(1), overdue.wait(&wake, &mut network)).await
    );
}

const MINUTE: Duration = Duration::from_secs(60);

/// Returns a schedule whose last of five failed attempts was at `now`.
fn failed_schedule(now: SystemTime, network: NetworkState) -> RefreshSchedule {
    let mut schedule = RefreshSchedule::new(now, network);
    for _ in 0..5 {
        schedule.complete(false, now);
    }
    assert_eq!(schedule.remaining(now), 60 * MINUTE);
    schedule
}

#[test]
fn returned_network_retries_early_and_starts_the_delays_again() {
    use NetworkState::{Unavailable, Unknown, Unvalidated, Validated};

    let now = SystemTime::UNIX_EPOCH;
    let returns = [
        (Unavailable, Unvalidated),
        (Unavailable, Validated),
        (Unavailable, Unknown),
        (Unvalidated, Validated),
        // The network was lost and returned while a request was running.
        (Validated, Validated),
    ];
    for (from, to) in returns {
        let mut schedule = failed_schedule(now, from);
        schedule.change_network(to);
        assert_eq!(schedule.remaining(now), MINUTE, "{from:?} to {to:?}");
        schedule.complete(false, now);
        assert_eq!(schedule.remaining(now), MINUTE, "{from:?} to {to:?}");
    }

    for (from, to) in [(Validated, Unvalidated), (Validated, Unavailable)] {
        let mut schedule = failed_schedule(now, from);
        schedule.change_network(to);
        assert_eq!(schedule.remaining(now), 60 * MINUTE, "{from:?} to {to:?}");
    }
}

#[test]
fn returned_network_keeps_the_interval_after_success() {
    let now = SystemTime::UNIX_EPOCH;
    let mut schedule = RefreshSchedule::new(now, NetworkState::Unavailable);
    schedule.complete(true, now);
    schedule.change_network(NetworkState::Validated);
    assert_eq!(schedule.remaining(now), 180 * MINUTE);
}

#[tokio::test(start_paused = true)]
async fn due_refresh_waits_until_the_network_returns() {
    let wake = Arc::new(Notify::new());
    let notified = wake.clone();
    let (sender, mut receiver) = watch::channel(NetworkState::Validated);
    let mut schedule = RefreshSchedule::new(SystemTime::now(), NetworkState::Validated);
    // The network is lost before the wait starts, for example during a request.
    sender.send_replace(NetworkState::Unavailable);
    let waiting = tokio::spawn(async move { schedule.wait(&notified, &mut receiver).await });

    tokio::time::sleep(MINUTE).await;
    wake.notify_one();
    tokio::time::sleep(MINUTE).await;
    assert!(!waiting.is_finished());

    sender.send_replace(NetworkState::Unvalidated);
    assert_ok!(assert_ok!(tokio::time::timeout(MINUTE, waiting).await));
}

#[tokio::test]
async fn download_size_limit_accepts_exactly_the_limit_and_preserves_cache_on_overflow() {
    let directory = assert_ok!(tempfile::tempdir());
    let mut service = FlarmnetService::new(directory.path().join("united.json"));
    let mut bytes = NEW.to_vec();
    bytes.resize(MAX_DATABASE_BYTES, b' ');
    let (url, server_task) = server(bytes.clone(), 200).await;
    service.url = url;
    assert_ok!(service.refresh().await);
    assert_ok!(server_task.await);
    assert_eq!(assert_ok!(fs::read(&service.path)), bytes);
    bytes.push(b' ');
    let (url, server_task) = server(bytes.clone(), 200).await;
    service.url = url;
    let error = assert_err!(service.refresh().await);
    assert_eq!(error.to_string(), "FlarmNet download exceeds size limit");
    assert_ok!(server_task.await);
    bytes.pop();
    assert_eq!(assert_ok!(fs::read(&service.path)), bytes);
}
