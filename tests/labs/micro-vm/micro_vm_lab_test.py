#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.15"
# dependencies = ["pytest==9.2.0"]
# ///
"""End-to-end test of Firecracker microVM lab nodes through the sherpa CLI (Python 3.15+, pytest).

Brings up two `ubuntu_linux` `micro_vm` 26.04 nodes (one default 2 GiB rootfs, one resized to
4 GiB via `boot_disk.size`) connected by a P2p link, and checks `micro_vm_023` through
`micro_vm_027` of `tests/specs/nodes.md`: cloud-init SSH access, offline rootfs resize, NAT
internet egress, bidirectional P2p traffic, `sherpa console` over WebSocket (and VNC refusal),
graceful `sherpa down` (`SendCtrlAltDel`), `sherpa resume` keeping disk and P2p link, `sherpa
redeploy` replacing the disk, optional `sherpad` restart survival (`--restart-sherpad`), and
clean `sherpa destroy` with zero host leftovers. Always destroys the lab. See README.md.

Run as a script, it runs pytest on itself; `--self-test` runs the runner's own unit tests instead.
"""

import argparse
import os
from pathlib import Path
import re
import shutil
import signal
import sys
import tempfile
import time
import tomllib
import unittest
from unittest import mock
import uuid

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from labkit import (
    COMMAND_TIMEOUT,
    Outcome,
    Terminal,
    TestFailure,
    require,
    require_device_password,
    run_logged,
    stop_on_sigterm,
    value_toml,
)


LAB = Path(__file__).resolve().parent
ROOT = LAB.parent.parent.parent
RUNS = ROOT / ".tmp" / "lab-tests"

UP_TIMEOUT = 300
READY_TIMEOUT = 180
CONSOLE_TIMEOUT = 60
POLL_INTERVAL = 2
DOWN_GRACE_MAX_SECS = 12.0

AGENT1 = "agent1"
AGENT2 = "agent2"
P2P_IP_A = "10.250.0.1/30"
P2P_IP_B = "10.250.0.2/30"
P2P_ADDR_A = "10.250.0.1"
P2P_ADDR_B = "10.250.0.2"
PERSIST_MARKER = "/var/tmp/sherpa-microvm-persist-marker"
PERSIST_VALUE = "kept-across-resume"
GIB = 1024 * 1024 * 1024
# Resized 4 GiB ext4 filesystem minus ext4 metadata overhead.
RESIZED_MIN_BYTES = int(3.5 * GIB)
DEFAULT_MAX_BYTES = int(2.5 * GIB)

LOGIN_PROMPT = re.compile(r"login: ")
SSH_OPTIONS = ("-F", ".sherpa/ssh/config", "-o", "BatchMode=yes", "-o", "LogLevel=ERROR")

# Host-level checks run on the Sherpa server after `sherpa destroy` to verify zero leftovers.
HOST_LISTINGS = (
    ("host interfaces", ["ip", "-brief", "link"]),
    ("firecracker processes", ["pgrep", "-fa", "firecracker"]),
)
HOST_LEFTOVER_DIRS = (
    ("microVM disks", Path("/opt/sherpa/firecracker/disks")),
    ("firecracker state", Path("/opt/sherpa/firecracker/state")),
    ("jailer chroots", Path("/opt/sherpa/jailer/firecracker")),
)


def render_manifest(manifest, name):
    """The lab manifest for one run, under a unique lab name."""
    lines = [f"name = {value_toml(name)}"]
    lines += [f"{key} = {value_toml(value)}" for key, value in manifest.items()
              if key not in ("name", "nodes", "links")]
    for section in ("nodes", "links"):
        lines.append("")
        lines.append(f"{section} = [")
        for entry in manifest.get(section, []):
            lines.append(f"  {value_toml(entry)},")
        lines.append("]")
    return "\n".join(lines) + "\n"


def parse_root_size_bytes(df_output):
    """Parse `df -B1 --output=size /` output into an integer byte count."""
    lines = [line.strip() for line in df_output.splitlines() if line.strip()]
    require(len(lines) >= 2 and lines[-1].isdigit(),
            f"unexpected `df -B1 --output=size /` output: {df_output!r}")
    return int(lines[-1])


def leftovers(listing, lab_id):
    """Lines of a host command listing that contain `lab_id`."""
    return [line.split()[0] for line in listing.splitlines() if lab_id in line]


def dir_leftovers(directory, lab_id):
    """Entry names under `directory` containing `lab_id`, or `[]` when `directory` is absent."""
    if not directory.is_dir():
        return []
    try:
        return sorted(entry.name for entry in directory.iterdir() if lab_id in entry.name)
    except PermissionError:
        return []


# -- the lab -------------------------------------------------------------------------------------


class Lab:
    """The microVM lab driven through the sherpa CLI and always destroyed at teardown."""

    def __init__(self, run_root):
        self.manifest = tomllib.loads((LAB / "manifest.toml").read_text())
        self.name = f"{self.manifest['name']}-{run_root.name[-6:]}"
        self.directory = run_root / "lab"
        self.nodes = [node["name"] for node in self.manifest["nodes"]]
        self.started = False
        self.lab_id = None
        self.log = None

    def command(self, label, arguments, timeout=COMMAND_TIMEOUT, check=True, env=None):
        outcome = run_logged(self.log, label, arguments, self.directory, timeout, env=env)
        if check and outcome.code != 0:
            raise TestFailure(f"{label} failed (exit {outcome.code}); see {self.log.name}")
        return outcome

    def sherpa(self, label, arguments, timeout=COMMAND_TIMEOUT, check=True):
        return self.command(label, ["sherpa", *arguments], timeout, check)

    def node(self, label, node, remote_command, timeout=COMMAND_TIMEOUT, check=True):
        return self.command(label, ["ssh", *SSH_OPTIONS, f"{node}.{self.lab_id}", remote_command],
                            timeout, check)

    def prepare(self):
        self.directory.mkdir(parents=True)
        self.log = (self.directory / "commands.log").open("w")
        (self.directory / "manifest.toml").write_text(render_manifest(self.manifest, self.name))

    def up(self):
        self.started = True
        outcome = self.sherpa("sherpa up", ["up"], UP_TIMEOUT, check=False)
        info_path = self.directory / ".sherpa" / "lab-info.toml"
        if info_path.exists():
            info = tomllib.loads(info_path.read_text())
            require(info["name"] == self.name,
                    f".sherpa/lab-info.toml names {info['name']}, not {self.name}")
            self.lab_id = info["id"]
        require(outcome.code == 0, f"sherpa up failed (exit {outcome.code}); see {self.log.name}")
        require(self.lab_id is not None, "sherpa up wrote no .sherpa/lab-info.toml")

    def destroy(self):
        """Destroy the lab and verify `sherpa inspect` and host checks find no leftovers."""
        if not self.started:
            return
        self.started = False
        if self.lab_id is None:
            self.sherpa("sherpa destroy (after failed up)", ["destroy", "--yes"], UP_TIMEOUT, check=False)
            return
        self.sherpa("sherpa destroy", ["destroy", "--yes"], UP_TIMEOUT)
        inspect = self.sherpa("lab gone", ["inspect"], check=False)
        require(inspect.code != 0, f"lab {self.lab_id} still exists after destroy")
        found = {}
        for kind, arguments in HOST_LISTINGS:
            if not shutil.which(arguments[0]):
                self.log.write(f"=== {kind} leftover check skipped: {arguments[0]} not found\n")
                continue
            listing = self.command(f"no leftover {kind}", arguments, check=False)
            # `pgrep` exits 1 when no process matches; treat exit 0 and 1 as valid listings.
            if listing.code not in (0, 1):
                self.log.write(f"=== {kind} leftover check skipped: exit {listing.code}\n")
                continue
            left = leftovers(listing.stdout, self.lab_id)
            if left:
                found[kind] = left
        for kind, directory in HOST_LEFTOVER_DIRS:
            left = dir_leftovers(directory, self.lab_id)
            if left:
                found[kind] = left
        require(not found, "left after destroy: " + "; ".join(f"{kind} {names}" for kind, names in found.items()))

    def wait_for_node(self, node, timeout=READY_TIMEOUT):
        deadline = time.monotonic() + timeout
        while self.node(f"{node} reachable", node, "true", check=False).code != 0:
            require(time.monotonic() < deadline, f"{node} not reachable over SSH after {timeout}s")
            time.sleep(POLL_INTERVAL)

    def configure_p2p(self):
        self.node("configure agent1 eth1", AGENT1,
                  f"sudo -n ip addr replace {P2P_IP_A} dev eth1 && sudo -n ip link set eth1 up")
        self.node("configure agent2 eth1", AGENT2,
                  f"sudo -n ip addr replace {P2P_IP_B} dev eth1 && sudo -n ip link set eth1 up")

    def verify_p2p_ping(self, context):
        a_to_b = self.node(f"ping {AGENT1}->{AGENT2} ({context})", AGENT1, f"ping -c 3 -W 2 {P2P_ADDR_B}")
        b_to_a = self.node(f"ping {AGENT2}->{AGENT1} ({context})", AGENT2, f"ping -c 3 -W 2 {P2P_ADDR_A}")
        require("0% packet loss" in a_to_b.stdout, f"{context}: {AGENT1}->{AGENT2} ping lost packets")
        require("0% packet loss" in b_to_a.stdout, f"{context}: {AGENT2}->{AGENT1} ping lost packets")


# -- fixtures ------------------------------------------------------------------------------------


def preflight(run_root):
    for tool in ("sherpa", "ssh"):
        require(shutil.which(tool), f"{tool} is not on PATH")
    manifest = tomllib.loads((LAB / "manifest.toml").read_text())
    with (run_root / "preflight.log").open("w") as log:
        whoami = run_logged(log, "sherpa whoami", ["sherpa", "whoami"], run_root)
        require(whoami.code == 0, "the sherpa CLI is not logged in (run `sherpa login`)")
        require_device_password(log, run_root)
        images = sorted({(node["model"], node["kind"], node["version"]) for node in manifest["nodes"]})
        for model, kind, version in images:
            image = run_logged(log, f"{model} ({kind}) {version} image present",
                               ["sherpa", "image", "show", model, "--kind", kind, "--version", version],
                               run_root)
            require(image.code == 0, f"the server has no {model} ({kind}) {version} image "
                    "(build it from bwks/firecracker-image and import it)")
        kernel = run_logged(log, "firecracker_kernel image present",
                            ["sherpa", "image", "show", "firecracker_kernel", "--kind", "micro_vm"],
                            run_root)
        require(kernel.code == 0, "the server has no default firecracker_kernel micro_vm image "
                "(build it from bwks/firecracker-image and import it)")


@pytest.fixture(scope="module")
def prepared():
    signal.signal(signal.SIGTERM, stop_on_sigterm)
    run_root = RUNS / f"micro-vm-{uuid.uuid4().hex[:12]}"
    run_root.mkdir(parents=True)
    print(f"Logs: {run_root}", flush=True)
    preflight(run_root)
    lab = Lab(run_root)
    lab.prepare()
    try:
        yield lab
    finally:
        lab.log.close()


@pytest.fixture(scope="module")
def lab(request, prepared):
    keep_failed = request.config.getoption("keep_failed")
    keep = False
    try:
        try:
            prepared.up()
        except Exception:
            keep = keep_failed
            raise
        yield prepared
        keep = keep_failed and request.session.testsfailed > 0
    finally:
        if keep:
            print(f"keeping failed lab {prepared.name} ({prepared.lab_id}) in {prepared.directory}", flush=True)
        else:
            prepared.destroy()


@pytest.fixture(scope="module")
def ready(lab):
    for node in lab.nodes:
        lab.wait_for_node(node)
    return lab


# -- cases ---------------------------------------------------------------------------------------


def test_micro_vm_023_a_lab_of_ubuntu_micro_vms_comes_up_with_cloud_init_ssh_access_resized_disk_and_internet_egress(ready):
    for node in ready.nodes:
        ci = ready.node(f"{node} cloud-init status", node, "cloud-init status --wait --long",
                        timeout=READY_TIMEOUT, check=False)
        require(ci.code == 0, f"{node}: cloud-init did not finish cleanly (exit {ci.code}): {ci.output.strip()}")

        check = ready.node(f"{node} sudo, interfaces, CA", node,
                           "sudo -n true && echo sudo-ok; "
                           "test -e /sys/class/net/eth0 -a -e /sys/class/net/eth1 && echo ifaces-ok; "
                           "ls /usr/local/share/ca-certificates/*.crt >/dev/null 2>&1 && echo ca-ok")
        lines = set(check.stdout.splitlines())
        require({"sudo-ok", "ifaces-ok", "ca-ok"}.issubset(lines),
                f"{node}: missing expected guest setup: {check.stdout!r}")

    size_a1 = parse_root_size_bytes(ready.node("agent1 rootfs size", AGENT1, "df -B1 --output=size /").stdout)
    size_a2 = parse_root_size_bytes(ready.node("agent2 rootfs size", AGENT2, "df -B1 --output=size /").stdout)
    require(size_a1 < DEFAULT_MAX_BYTES, f"{AGENT1} default rootfs unexpectedly large: {size_a1} bytes")
    require(size_a2 >= RESIZED_MIN_BYTES,
            f"{AGENT2} boot_disk.size = 4 did not grow ext4 rootfs: got {size_a2} bytes (< {RESIZED_MIN_BYTES})")

    egress = ready.node("agent1 internet egress", AGENT1,
                        "curl -fsS --max-time 15 -o /dev/null -w '%{http_code}' https://deb.debian.org")
    require(egress.stdout.strip().startswith(("2", "3")),
            f"{AGENT1} internet egress returned HTTP {egress.stdout.strip()!r}")


def test_micro_vm_024_a_p2p_link_between_two_micro_vms_passes_traffic_both_ways(ready):
    ready.configure_p2p()
    ready.verify_p2p_ping("after up")


def test_micro_vm_025_sherpa_console_reaches_a_micro_vms_serial_login_prompt_over_websocket(ready):
    terminal = Terminal(ready.log, "sherpa console agent1", ["sherpa", "console", AGENT1],
                        ready.directory, os.environ.copy())
    try:
        terminal.wait_for(lambda text: f"Connected to the console of {AGENT1} in lab " in text,
                          CONSOLE_TIMEOUT, "console connection banner")
        terminal.send(b"\r")
        terminal.wait_for(lambda text: LOGIN_PROMPT.search(text) is not None,
                          CONSOLE_TIMEOUT, "serial login prompt")
        terminal.send(b"\r~.")
        code = terminal.finish(CONSOLE_TIMEOUT)
    except BaseException:
        terminal.kill()
        terminal.finish(CONSOLE_TIMEOUT)
        raise
    require(code == 0, f"sherpa console exited with {code}")

    vnc = ready.sherpa("sherpa vnc refused on micro_vm", ["vnc", AGENT1], check=False)
    require(vnc.code != 0, "sherpa vnc unexpectedly succeeded on a micro_vm node")


def test_micro_vm_026_down_shuts_down_cleanly_resume_keeps_disk_and_link_and_redeploy_replaces_disk(ready):
    ready.node("write persist marker", AGENT1, f"printf '%s\\n' {PERSIST_VALUE} > {PERSIST_MARKER}")

    t0 = time.monotonic()
    down = ready.sherpa("sherpa down", ["down"], UP_TIMEOUT)
    elapsed = time.monotonic() - t0
    require(f"{AGENT1}: Shut down" in down.output and f"{AGENT2}: Shut down" in down.output,
            f"sherpa down did not report clean shutdown: {down.output!r}")
    require(elapsed < DOWN_GRACE_MAX_SECS,
            f"sherpa down took {elapsed:.1f}s (expected clean SendCtrlAltDel under {DOWN_GRACE_MAX_SECS}s)")

    ready.sherpa("sherpa resume", ["resume"], UP_TIMEOUT)
    for node in ready.nodes:
        ready.wait_for_node(node)

    kept = ready.node("verify persist marker after resume", AGENT1, f"cat {PERSIST_MARKER}")
    require(kept.stdout.strip() == PERSIST_VALUE,
            f"{AGENT1} did not keep its rootfs disk across resume: {kept.stdout!r}")

    ready.configure_p2p()
    ready.verify_p2p_ping("after resume")

    ready.sherpa("sherpa redeploy agent1", ["redeploy", "--node", AGENT1], UP_TIMEOUT)
    ready.wait_for_node(AGENT1)
    ci = ready.node("agent1 cloud-init after redeploy", AGENT1, "cloud-init status --wait --long",
                    timeout=READY_TIMEOUT, check=False)
    require(ci.code == 0, f"{AGENT1} cloud-init failed after redeploy (exit {ci.code}): {ci.output.strip()}")

    gone = ready.node("persist marker gone after redeploy", AGENT1, f"test ! -e {PERSIST_MARKER}", check=False)
    require(gone.code == 0, f"{AGENT1} still had {PERSIST_MARKER} after redeploy")


def test_micro_vm_027_sherpad_restart_leaves_micro_vms_up_and_destroy_leaves_no_leftovers(lab, ready, request):
    if request.config.getoption("restart_sherpad"):
        boot_before = {
            node: ready.node(f"{node} boot_id before restart", node, "cat /proc/sys/kernel/random/boot_id").stdout.strip()
            for node in ready.nodes
        }
        ready.command("restart sherpad", ["sudo", "-n", "systemctl", "restart", "sherpad"])
        deadline = time.monotonic() + 30
        while ready.sherpa("sherpad healthy", ["server", "status"], check=False).code != 0:
            require(time.monotonic() < deadline, "sherpad did not answer after restart")
            time.sleep(1)
        for node in ready.nodes:
            boot_after = ready.node(f"{node} boot_id after restart", node,
                                    "cat /proc/sys/kernel/random/boot_id").stdout.strip()
            require(boot_after == boot_before[node],
                    f"{node} rebooted across sherpad restart ({boot_before[node]} -> {boot_after})")

    lab.destroy()


# -- running -------------------------------------------------------------------------------------


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter,
                                     epilog="Other arguments, such as --keep-failed, --restart-sherpad or -k, are passed to pytest.")
    parser.add_argument("--self-test", action="store_true", help="Run the runner's own unit tests")
    args, pytest_args = parser.parse_known_args()
    if args.self_test:
        sys.argv = sys.argv[:1]
        unittest.main()
        return 0
    return pytest.main(["-v", "-p", "no:cacheprovider", __file__, *pytest_args])


class SelfTest(unittest.TestCase):
    __test__ = False

    def test_parse_root_size_bytes(self):
        self.assertEqual(parse_root_size_bytes("    1B-blocks\n4160749568\n"), 4160749568)
        with self.assertRaises(TestFailure):
            parse_root_size_bytes("not-a-number\n")

    def test_leftovers_and_dir_leftovers(self):
        self.assertEqual(leftovers("mvm1-ab12cd34 UP\nlo UNKNOWN\n", "ab12cd34"), ["mvm1-ab12cd34"])
        self.assertEqual(leftovers("mvm1-other999 UP\n", "ab12cd34"), [])
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "agent1-ab12cd34-rootfs.ext4").write_text("")
            (root / "agent1-other999-rootfs.ext4").write_text("")
            self.assertEqual(dir_leftovers(root, "ab12cd34"), ["agent1-ab12cd34-rootfs.ext4"])
            self.assertEqual(dir_leftovers(root / "missing", "ab12cd34"), [])

    def test_a_partly_created_lab_keeps_its_id_for_cleanup(self):
        with tempfile.TemporaryDirectory() as temp:
            lab = Lab(Path(temp) / "micro-vm-000000abcdef")
            lab.prepare()
            self.addCleanup(lab.log.close)
            (lab.directory / ".sherpa").mkdir()
            (lab.directory / ".sherpa" / "lab-info.toml").write_text(
                f'id = "4ed6360e"\nname = "{lab.name}"\n')

            def failing_up(log, label, arguments, *rest, **options):
                return Outcome(1 if arguments[:2] == ["sherpa", "up"] else 0, "", "")

            with mock.patch(f"{__name__}.run_logged", failing_up), self.assertRaises(TestFailure):
                lab.up()
            self.assertEqual(lab.lab_id, "4ed6360e")

            def leftover(log, label, arguments, *rest, **options):
                return Outcome(1 if "inspect" in arguments else 0, "mvm1-4ed6360e UP\n", "")

            with (mock.patch(f"{__name__}.run_logged", leftover),
                  mock.patch("shutil.which", return_value="/usr/bin/true"),
                  self.assertRaises(TestFailure)):
                lab.destroy()


if __name__ == "__main__":
    sys.exit(main())
