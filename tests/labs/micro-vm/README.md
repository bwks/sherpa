# MicroVM lab test

End-to-end test of Firecracker `micro_vm` nodes through the `sherpa` CLI (`micro_vm_023` to
`micro_vm_027` of [`tests/specs/nodes.md`](../../specs/nodes.md)).

## What it checks

- `micro_vm_023`: two `ubuntu_linux` `micro_vm` 26.04 nodes boot with cloud-init finishing cleanly
  (`status: done`), passwordless `sudo`, `eth0`/`eth1`, lab CA installed, `agent2`'s `boot_disk.size = 4`
  grown to 4 GiB, and NAT internet egress.
- `micro_vm_024`: a P2p link (`eth1` ↔ `eth1`) passes ping traffic in both directions.
- `micro_vm_025`: `sherpa console` reaches the serial login prompt over WebSocket and exits cleanly
  on `~.`; `sherpa vnc` is refused.
- `micro_vm_026`: `sherpa down` shuts down cleanly via `SendCtrlAltDel`, `sherpa resume` preserves
  the rootfs disk and re-attaches the P2p link, and `sherpa redeploy` replaces the disk and reruns
  cloud-init cleanly.
- `micro_vm_027`: with `--restart-sherpad`, restarting `sherpad` leaves both microVMs running with
  unchanged kernel `boot_id`; `sherpa destroy` leaves no Firecracker processes, host TAPs, disks,
  state files, or jailer chroots.

## Prerequisites

- Logged-in `sherpa` CLI with a device password set (`sherpa server user device-password`) and an
  SSH key registered.
- Running `sherpa-firecrackerd.service` with `firecracker` and `jailer` installed on the server.
- Imported `ubuntu_linux` (`micro_vm`, `26.04`) and default `firecracker_kernel` (`micro_vm`) images
  built from [bwks/firecracker-image](https://github.com/bwks/firecracker-image).
- Route to the lab management network (typically run on the Sherpa server itself).
- For `--restart-sherpad`: passwordless `sudo systemctl restart sherpad`.

## Running

```sh
uv run tests/labs/micro-vm/micro_vm_lab_test.py
uv run tests/labs/micro-vm/micro_vm_lab_test.py --restart-sherpad
uv run tests/labs/micro-vm/micro_vm_lab_test.py --self-test
```
