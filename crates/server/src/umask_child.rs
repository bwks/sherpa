//! Running a test again in a child process under another umask, for tests that check the modes
//! Sherpa gives what it makes; the umask is per process, so setting it in the test process would
//! change the modes of what other tests make meanwhile.

use std::env;
use std::process::Command;

use nix::sys::stat::{Mode, umask};

/// Marks a test process started by `under_umask`, and holds the umask it runs under, in octal.
const UMASK_ENV: &str = "SHERPA_TEST_UMASK";

/// Run the test `test` of module `module` again in a child process with umask `mask`, returning
/// true in the child, which has set the umask and does the checks, and false in the parent once
/// the child has passed.
pub(crate) fn under_umask(module: &str, test: &str, mask: u32) -> bool {
    if let Ok(mask) = env::var(UMASK_ENV) {
        umask(Mode::from_bits_truncate(
            u32::from_str_radix(&mask, 8).unwrap(),
        ));
        return true;
    }
    let module = module.split_once("::").map_or(module, |(_, rest)| rest);
    let test = format!("{module}::{test}");
    let output = Command::new(env::current_exe().unwrap())
        .args(["--exact", &test, "--test-threads=1"])
        .env(UMASK_ENV, format!("{mask:o}"))
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{test}: {stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    false
}
