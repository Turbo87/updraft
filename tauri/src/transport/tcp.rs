use super::reconnect::ReconnectBackoff;
use crate::debug_recording::RecordingSource;
use crate::driver::{DriverHandle, StopFn};
use socket2::{SockRef, TcpKeepalive};
use std::io;
use std::time::Duration;
use tokio::io::AsyncReadExt as _;
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::time::timeout;
use updraft_core::{Bytes, ConnectionChanged, ConnectionState, ExternalDeviceId};

const READ_BUFFER_BYTES: usize = 4_096;

/// Limits an attempt to connect, so that the next attempt starts soon.
///
/// The operating system can take more than two minutes to report a failure
/// when packets get lost. It also waits longer after each packet, so that it
/// would find a device that is back again up to a minute late.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Finds a device that disappeared without closing the connection, for
/// example after a power loss. The connection then fails after 30 seconds.
///
/// A device that restarted rejects the next probe, so that the connection
/// fails earlier. The 30 seconds keep the connection during a short `WiFi`
/// failure. Some devices accept only one client, and could reject a new
/// connection while they still hold the old one.
const KEEPALIVE: TcpKeepalive = TcpKeepalive::new()
    .with_time(Duration::from_secs(5))
    .with_interval(Duration::from_secs(5))
    .with_retries(5);

/// Maintains a TCP link until the returned stop function is invoked.
///
/// The core asked for this link to exist, so reconnection and backoff are
/// this task's business, not the core's. The core only learns the current
/// state through [`ConnectionChanged`]. Each read also goes to `recording`.
///
/// A stopped task sends no state, because the device can already have a new
/// connection.
pub fn run(
    device_id: ExternalDeviceId,
    host: String,
    port: u16,
    handle: DriverHandle,
    recording: RecordingSource,
) -> StopFn {
    let (stop_sender, mut stop_receiver) = oneshot::channel();

    tokio::spawn(async move {
        let mut backoff = ReconnectBackoff::default();

        loop {
            let input = ConnectionChanged::new(device_id, ConnectionState::Connecting);
            if handle.send(input).await.is_err() {
                return;
            }

            let stream = tokio::select! {
                biased;
                _ = &mut stop_receiver => return,
                result = connect(device_id, &host, port) => result,
            };

            let delivered_bytes = match stream {
                Ok(stream) => {
                    let input = ConnectionChanged::new(device_id, ConnectionState::Connected);
                    if handle.send(input).await.is_err() {
                        return;
                    }
                    let pumped = pump(
                        device_id,
                        &host,
                        port,
                        stream,
                        &handle,
                        &recording,
                        &mut stop_receiver,
                    );
                    match pumped.await {
                        PumpResult::Disconnected { delivered_bytes } => delivered_bytes,
                        PumpResult::Stopped | PumpResult::DriverStopped => return,
                    }
                }
                Err(error) => {
                    tracing::warn!(?device_id, %host, port, %error, "TCP connect failed");
                    false
                }
            };

            let input = ConnectionChanged::new(device_id, ConnectionState::Disconnected);
            if handle.send(input).await.is_err() {
                return;
            }

            tokio::select! {
                biased;
                _ = &mut stop_receiver => return,
                _ = tokio::time::sleep(backoff.after_attempt(delivered_bytes)) => {}
            }
        }
    });

    Box::new(move || {
        let _ = stop_sender.send(());
    })
}

/// Opens a connection that uses [`KEEPALIVE`].
///
/// Without keepalive, the connection still delivers data. A failure to enable
/// it is thus only a warning.
///
/// # Errors
///
/// Returns an error when the host name has no address, when no address accepts
/// the connection, or when the attempt takes longer than [`CONNECT_TIMEOUT`].
async fn connect(device_id: ExternalDeviceId, host: &str, port: u16) -> io::Result<TcpStream> {
    let stream = timeout(CONNECT_TIMEOUT, TcpStream::connect((host, port))).await??;
    if let Err(error) = SockRef::from(&stream).set_tcp_keepalive(&KEEPALIVE) {
        tracing::warn!(?device_id, %host, port, %error, "TCP keepalive setup failed");
    }
    Ok(stream)
}

enum PumpResult {
    Disconnected { delivered_bytes: bool },
    Stopped,
    DriverStopped,
}

/// Reads until the link closes, errors, or is stopped. A disconnection
/// reports whether any bytes arrived so reconnect backoff can be reset.
async fn pump(
    device_id: ExternalDeviceId,
    host: &str,
    port: u16,
    mut stream: TcpStream,
    handle: &DriverHandle,
    recording: &RecordingSource,
    stop_receiver: &mut oneshot::Receiver<()>,
) -> PumpResult {
    let mut buffer = vec![0_u8; READ_BUFFER_BYTES];
    let mut received = false;

    loop {
        let read = tokio::select! {
            biased;
            _ = &mut *stop_receiver => return PumpResult::Stopped,
            result = stream.read(&mut buffer) => result,
        };
        match read {
            Ok(0) => {
                return PumpResult::Disconnected {
                    delivered_bytes: received,
                };
            }
            Ok(read) => {
                received = true;
                recording.record(&buffer[..read]);
                let input = Bytes::new(device_id, &buffer[..read]);
                if handle.send(input).await.is_err() {
                    return PumpResult::DriverStopped;
                }
            }
            Err(error) => {
                tracing::warn!(?device_id, %host, port, %error, "TCP read failed");
                return PumpResult::Disconnected {
                    delivered_bytes: received,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::debug_recording::DebugRecorder;
    use crate::test_support::spawn_driver;
    use claims::{assert_none, assert_ok_eq, assert_some};
    use std::io::Read as _;
    use tokio::io::AsyncWriteExt as _;
    use tokio::net::{TcpListener, TcpSocket};
    use tokio::sync::mpsc;
    use tokio::time::{Instant, pause, sleep};
    use tracing_test::traced_test;
    use updraft_core::{
        AirspaceState, ConnectionSpec, ExternalDeviceConfig, SettingsSnapshot, Topic,
    };

    const PATIENCE: Duration = Duration::from_secs(5);

    fn driver() -> DriverHandle {
        spawn_driver(
            SettingsSnapshot::default(),
            AirspaceState::none_at_startup(),
        )
    }

    fn assert_warning_context(
        line: &str,
        device_id: ExternalDeviceId,
        port: u16,
    ) -> Result<(), String> {
        let missing: Vec<_> = [
            format!(" device_id={device_id:?}"),
            " host=127.0.0.1".to_owned(),
            format!(" port={port}"),
            " error=".to_owned(),
        ]
        .into_iter()
        .filter(|field| !line.contains(field))
        .collect();

        if missing.is_empty() {
            Ok(())
        } else {
            Err(format!("warning lacks {missing:?}: {line:?}"))
        }
    }

    /// A listener with a full queue does not answer, like an address whose
    /// packets get lost. Windows rejects the connection instead.
    #[cfg(not(windows))]
    #[tokio::test(start_paused = true)]
    async fn connecting_to_a_silent_address_times_out() {
        let socket = TcpSocket::new_v4().expect("creates a socket");
        let address = "127.0.0.1:0".parse().expect("parses the address");
        socket.bind(address).expect("binds");
        let listener = socket.listen(1).expect("listens");
        let port = listener.local_addr().expect("has an address").port();

        let mut queued = Vec::new();
        let (error, duration) = loop {
            let started = Instant::now();
            let attempt = connect(ExternalDeviceId(1), "127.0.0.1", port);
            match timeout(Duration::from_secs(60), attempt).await {
                Ok(Ok(stream)) => queued.push(stream),
                Ok(Err(error)) => break (error, started.elapsed()),
                Err(_) => panic!("the attempt does not end"),
            }
        };

        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert_eq!(duration.as_secs(), 5);
    }

    /// `socket2` cannot read the time and the interval on Windows.
    #[cfg(not(windows))]
    #[tokio::test]
    async fn connections_use_keepalive() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let port = listener.local_addr().expect("has an address").port();

        let stream = connect(ExternalDeviceId(1), "127.0.0.1", port)
            .await
            .expect("connects");

        let socket = SockRef::from(&stream);
        assert!(socket.keepalive().expect("reads the option"));
        assert_ok_eq!(socket.tcp_keepalive_time(), Duration::from_secs(5));
        assert_ok_eq!(socket.tcp_keepalive_interval(), Duration::from_secs(5));
        assert_ok_eq!(socket.tcp_keepalive_retries(), 5);
    }

    #[tokio::test]
    #[traced_test]
    async fn failed_connect_logs_connection_endpoint_and_error() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let port = listener.local_addr().expect("has an address").port();
        drop(listener);
        let device_id = ExternalDeviceId(1);

        let _stop = run(
            device_id,
            "127.0.0.1".to_owned(),
            port,
            driver(),
            RecordingSource::detached(),
        );

        timeout(PATIENCE, async {
            while !logs_contain("TCP connect failed") {
                sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("a connection failure warning within the timeout");

        logs_assert(|lines| {
            let Some(line) = lines
                .iter()
                .find(|line| line.contains("TCP connect failed"))
            else {
                return Err("missing connection failure warning".to_owned());
            };
            assert_warning_context(line, device_id, port)
        });
    }

    #[tokio::test]
    #[traced_test]
    async fn failed_read_logs_connection_endpoint_and_error() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let port = listener.local_addr().expect("has an address").port();
        let device_id = ExternalDeviceId(1);

        let (client, accepted) =
            tokio::join!(TcpStream::connect(("127.0.0.1", port)), listener.accept());
        let client = client.expect("connects");
        let stream = accepted.expect("accepts").0;

        stream.set_zero_linger().expect("sets zero linger");
        drop(stream);

        let handle = driver();
        let (_stop_sender, mut stop_receiver) = oneshot::channel();
        timeout(
            PATIENCE,
            pump(
                device_id,
                "127.0.0.1",
                port,
                client,
                &handle,
                &RecordingSource::detached(),
                &mut stop_receiver,
            ),
        )
        .await
        .expect("a read failure within the timeout");

        logs_assert(|lines| {
            let Some(line) = lines.iter().find(|line| line.contains("TCP read failed")) else {
                return Err("missing read failure warning".to_owned());
            };
            assert_warning_context(line, device_id, port)
        });
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn bytes_from_a_peer_reach_the_debug_recording() {
        let directory = tempfile::tempdir().expect("creates a directory");
        let recorder = DebugRecorder::spawn(directory.path().into(), "Updraft".to_owned())
            .expect("spawns the recorder");
        let spec = ConnectionSpec::tcp("127.0.0.1", 4353);
        let source = recorder.external_device(&spec, 0);
        recorder.start();

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let port = listener.local_addr().expect("has an address").port();
        let (client, accepted) =
            tokio::join!(TcpStream::connect(("127.0.0.1", port)), listener.accept());
        let mut peer = accepted.expect("accepts").0;
        peer.write_all(b"$PFLAU,0,1,1,1").await.expect("writes");
        drop(peer);

        let driver = driver();
        let (_stop_sender, mut stop_receiver) = oneshot::channel();
        let pumped = pump(
            ExternalDeviceId(1),
            "127.0.0.1",
            port,
            client.expect("connects"),
            &driver,
            &source,
            &mut stop_receiver,
        );
        timeout(PATIENCE, pumped)
            .await
            .expect("a disconnect within the timeout");
        recorder.stop().await.expect("the recorder closes the file");

        let file = std::fs::read_dir(directory.path())
            .expect("lists the directory")
            .next()
            .expect("a debug recording")
            .expect("reads the entry");
        let mut pcapng = Vec::new();
        let compressed = std::fs::read(file.path()).expect("reads the file");
        flate2::read::GzDecoder::new(compressed.as_slice())
            .read_to_end(&mut pcapng)
            .expect("decompresses the file");
        let data: &[u8] = b"$PFLAU,0,1,1,1";
        assert!(pcapng.windows(data.len()).any(|window| window == data));
    }

    #[tokio::test]
    async fn bytes_from_a_listening_peer_reach_the_core() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let port = listener.local_addr().expect("has an address").port();
        let handle = spawn_driver(
            SettingsSnapshot {
                settings: Default::default(),
                external_devices: vec![ExternalDeviceConfig {
                    enabled: true,
                    spec: ConnectionSpec::tcp("127.0.0.1", port),
                }],
            },
            AirspaceState::none_at_startup(),
        );

        let (sender, mut topics) = mpsc::unbounded_channel();
        handle.subscribe(Box::new(move |topic: &Topic| {
            sender.send(topic.clone()).is_ok()
        }));

        let device_id = loop {
            let received = timeout(PATIENCE, topics.recv())
                .await
                .expect("a topic within the timeout");
            let Topic::ExternalDevices(devices) = assert_some!(received) else {
                continue;
            };
            break devices[0].device_id;
        };
        let _stop = run(
            device_id,
            "127.0.0.1".to_owned(),
            port,
            handle.clone(),
            RecordingSource::detached(),
        );

        let (mut stream, _) = listener.accept().await.expect("accepts");
        stream
            .write_all(b"$GPRMC,120000.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n")
            .await
            .expect("writes");

        loop {
            let received = timeout(PATIENCE, topics.recv())
                .await
                .expect("a topic within the timeout");
            let Topic::Instruments(instruments) = assert_some!(received) else {
                continue;
            };
            if instruments.gps.is_some() {
                return;
            }
        }
    }

    #[tokio::test]
    async fn stopping_tcp_drops_the_active_socket_and_prevents_reconnect() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let port = listener.local_addr().expect("has an address").port();
        let stop = run(
            ExternalDeviceId(1),
            "127.0.0.1".to_owned(),
            port,
            driver(),
            RecordingSource::detached(),
        );
        let (mut peer, _) = timeout(PATIENCE, listener.accept())
            .await
            .expect("a connection within the timeout")
            .expect("accepts");
        // A clock that is paused earlier can skip the connect timeout.
        pause();

        stop();

        let mut byte = [0];
        assert_eq!(
            timeout(PATIENCE, peer.read(&mut byte))
                .await
                .expect("the peer closes within the timeout")
                .expect("reads EOF"),
            0
        );

        tokio::time::advance(Duration::from_secs(11)).await;
        assert!(
            timeout(Duration::from_millis(1), listener.accept())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn two_tcp_workers_connect_independently() {
        let first = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let second = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let first_port = first.local_addr().expect("has an address").port();
        let second_port = second.local_addr().expect("has an address").port();
        let handle = driver();

        let stop_first = run(
            ExternalDeviceId(1),
            "127.0.0.1".to_owned(),
            first_port,
            handle.clone(),
            RecordingSource::detached(),
        );
        let stop_second = run(
            ExternalDeviceId(2),
            "127.0.0.1".to_owned(),
            second_port,
            handle,
            RecordingSource::detached(),
        );

        let (first_result, second_result) = timeout(PATIENCE, async {
            tokio::join!(first.accept(), second.accept())
        })
        .await
        .expect("both connections within the timeout");
        first_result.expect("first listener accepts");
        second_result.expect("second listener accepts");

        stop_first();
        stop_second();
    }

    #[tokio::test]
    async fn stopping_at_the_reconnect_boundary_prevents_another_tcp_attempt() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let port = listener.local_addr().expect("has an address").port();
        let stop = run(
            ExternalDeviceId(1),
            "127.0.0.1".to_owned(),
            port,
            driver(),
            RecordingSource::detached(),
        );
        let (peer, _) = listener.accept().await.expect("accepts");
        // A clock that is paused earlier can skip the connect timeout.
        pause();
        drop(peer);
        tokio::task::yield_now().await;

        stop();
        tokio::time::advance(Duration::from_millis(250)).await;
        tokio::task::yield_now().await;

        assert!(
            timeout(Duration::from_millis(1), listener.accept())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn stopping_before_tcp_connect_prevents_an_attempt() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let port = listener.local_addr().expect("has an address").port();
        let stop = run(
            ExternalDeviceId(1),
            "127.0.0.1".to_owned(),
            port,
            driver(),
            RecordingSource::detached(),
        );

        stop();
        tokio::task::yield_now().await;

        assert!(
            timeout(Duration::from_millis(1), listener.accept())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn stopping_with_bytes_ready_does_not_deliver_them() {
        const RMC: &[u8] = b"$GPRMC,120000.00,A,5049.38,N,00611.16,E,45.0,270.0,010126,,,A\r\n";

        let listener = TcpListener::bind("127.0.0.1:0").await.expect("binds");
        let port = listener.local_addr().expect("has an address").port();
        let handle = spawn_driver(
            SettingsSnapshot {
                settings: Default::default(),
                external_devices: vec![ExternalDeviceConfig {
                    enabled: true,
                    spec: ConnectionSpec::tcp("127.0.0.1", port),
                }],
            },
            AirspaceState::none_at_startup(),
        );
        let (sender, mut topics) = mpsc::unbounded_channel();
        handle.subscribe(Box::new(move |topic: &Topic| {
            sender.send(topic.clone()).is_ok()
        }));
        let device_id = loop {
            let received = timeout(PATIENCE, topics.recv())
                .await
                .expect("a topic within the timeout");
            let Topic::ExternalDevices(devices) = assert_some!(received) else {
                continue;
            };
            break devices[0].device_id;
        };
        let stop = run(
            device_id,
            "127.0.0.1".to_owned(),
            port,
            handle.clone(),
            RecordingSource::detached(),
        );
        let (peer, _) = listener.accept().await.expect("accepts");

        peer.writable().await.expect("peer becomes writable");
        assert_eq!(
            peer.try_write(RMC).expect("writes without yielding"),
            RMC.len()
        );
        stop();
        tokio::task::yield_now().await;

        let (sender, mut current) = mpsc::unbounded_channel();
        handle.subscribe(Box::new(move |topic: &Topic| {
            sender.send(topic.clone()).is_ok()
        }));
        loop {
            let received = timeout(PATIENCE, current.recv())
                .await
                .expect("current topics within the timeout");
            let Topic::Instruments(instruments) = assert_some!(received) else {
                continue;
            };
            assert_none!(instruments.gps);
            break;
        }
    }
}
