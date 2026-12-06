//! Linux spike for the Traffic view (`docs/design/traffic.md`, section 1.1): does `sock_diag`
//! give byte counters for this user's TCP connections without root, and how fresh are they?
//!
//! Run in the Linux VM (never in CI): `cargo run -p vestige-connections --example sock_diag_probe`
//!
//! Prints **counts only**: no address, port, program name or byte figure, so the output can be
//! pasted into a report. Takes two readings five seconds apart.

#![allow(clippy::print_stdout, clippy::expect_used)]

#[cfg(target_os = "linux")]
fn main() {
    use std::os::unix::fs::MetadataExt;

    let me = std::fs::metadata("/proc/self").map(|m| m.uid()).ok();
    let read = || vestige_connections::sockdiag::dump();
    let Some(first) = read() else {
        println!("sock_diag: the kernel refused the request");
        return;
    };
    std::thread::sleep(std::time::Duration::from_secs(5));
    let second = read().unwrap_or_default();
    let mine = |c: &&vestige_connections::sockdiag::TcpCounters| Some(c.uid) == me;
    let with_bytes = second.iter().filter(|c| c.bytes.is_some()).count();
    let mine_with_bytes = second
        .iter()
        .filter(mine)
        .filter(|c| c.bytes.is_some())
        .count();
    let others = second.iter().filter(|c| Some(c.uid) != me).count();
    let others_with_bytes = second
        .iter()
        .filter(|c| Some(c.uid) != me && c.bytes.is_some())
        .count();
    let changed = second
        .iter()
        .filter(|c| {
            first.iter().any(|f| {
                f.inode == c.inode && f.inode != 0 && f.bytes.is_some() && f.bytes != c.bytes
            })
        })
        .count();
    println!("TCP connections: {} then {}", first.len(), second.len());
    println!("with byte counters: {with_bytes} (this user's: {mine_with_bytes})");
    println!("other users' connections: {others} (with byte counters: {others_with_bytes})");
    println!("counters that moved in 5 seconds: {changed}");
    let mut s = vestige_connections::traffic::Sampler::new().expect("sampler");
    let sample = s.sample(0).expect("reading");
    let matched = sample
        .snapshot
        .connections
        .iter()
        .filter(|c| {
            sample
                .bytes
                .as_ref()
                .is_some_and(|b| b.iter().any(|x| x.socket == c.socket))
        })
        .count();
    println!(
        "connections in the table: {}, matched to byte counters: {matched}, adapters: {}",
        sample.snapshot.connections.len(),
        sample.adapters.len()
    );
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("This spike runs on Linux only.");
}
