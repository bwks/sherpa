# Firecracker MicroVMs

This document describes how Sherpa runs `micro_vm` nodes using Firecracker, why a separate
root host daemon (`sherpa-firecrackerd`) manages Firecracker's `jailer`, how disks, kernels, networking,
consoles, and admission work, and the known limitations.

## Architecture and privilege boundary

`sherpad` runs unprivileged as `sherpa:sherpa` with only network/eBPF capabilities
(`CAP_NET_ADMIN`, `CAP_NET_RAW`, `CAP_BPF`, `CAP_PERFMON`). Firecracker's official `jailer`
requires `CAP_SYS_ADMIN` (for `pivot_root`, mount namespaces, and cgroups) and `CAP_SETUID` /
`CAP_SETGID` (to drop into a unique unprivileged UID/GID per microVM).

Rather than elevating `sherpad`, Firecracker execution is isolated in a dedicated root daemon,
`sherpa-firecrackerd` (`crates/firecracker/src/bin/sherpa_firecrackerd.rs`), running under `sherpa-firecrackerd.service`:

- **Control socket:** `/run/sherpa-firecrackerd/firecrackerd.sock`, owned `root:sherpa` mode `0660`. `sherpad`
  speaks a newline-delimited JSON protocol (`crates/firecracker/src/protocol.rs`) via
  `firecracker::FirecrackerClient` (`crates/firecracker/src/client.rs`).
- **Per-VM jail:** `sherpa-firecrackerd` allocates a distinct UID/GID from `200_000..260_000`
  (`crates/firecracker/src/jailer.rs`), stages the kernel, rootfs, and optional NoCloud seed
  ISO inside `/opt/sherpa/jailer/firecracker/<encoded-id>/root/`, and launches `jailer` with
  `--new-pid-ns`, `--cgroup-version 2`, and Firecracker `--enable-pci`.
- **Restart survival:** microVMs and their console relays run under `sherpa-firecrackerd`, so a
  `sherpad` restart does not stop running microVMs or break open serial consoles. `sherpa-firecrackerd`
  persists per-VM metadata under `/opt/sherpa/firecracker/state/` and reconciles live PIDs on
  startup (`crates/firecracker/src/daemon.rs`).
- **Optional daemon:** `sherpad` connects to `sherpa-firecrackerd` lazily. Hosts without `sherpa-firecrackerd`
  continue to run VM, container, and unikernel labs normally; `up` and `redeploy` verify
  `sherpa-firecrackerd` via `ping` during planning when a lab includes a `micro_vm` node.

## Models, images, and storage

- **Node kind:** `NodeKind::MicroVm` (`micro_vm`, manifest group `[nodes.micro_vm]`).
  `NodeModel::UbuntuLinux` and `NodeModel::Generic` take `micro_vm` alongside their other kinds.
- **Base kernel model:** `NodeModel::FirecrackerKernel` (`firecracker_kernel`, kind `micro_vm`)
  stores uncompressed guest kernels at
  `IMAGES/firecracker_kernel/micro_vm/<version>/vmlinux` (`crates/shared/src/util/file_system.rs`).
  Like `flatcar_sandbox`, `firecracker_kernel` is refused as a node model in lab manifests
  (`crates/topology/src/validate/node_kind.rs`).
- **Rootfs images:** microVM guest images store raw ext4 filesystems at
  `IMAGES/<model>/micro_vm/<version>/rootfs.ext4`.
- **Kernel resolution:** `crates/server/src/services/micro_vm.rs` resolves a node's kernel in
  order: manifest `[nodes.micro_vm] kernel`, image `micro_vm.kernel`, then the default
  `firecracker_kernel` image. Boot arguments resolve in the same order, falling back to
  `MICRO_VM_DEFAULT_BOOT_ARGS` (`crates/shared/src/konst.rs`).
- **Per-node disks:** during `up` and `redeploy`, `firecracker::disk::provision_rootfs` copies
  the base `rootfs.ext4` exclusively with `cp --reflink=auto --sparse=always` (falling back to a
  sparse Rust copy) into `/opt/sherpa/firecracker/disks/<node>-<lab_id>-rootfs.ext4` with mode
  `0600`. When `boot_disk.size` is set, the file is sparsely extended and grown with
  `e2fsck -f -p` and `resize2fs` (shrinking is refused in phase 2 and in `resize_rootfs`).
  Overlay provisioning (`boot_disk.clone_method = "overlay"`) is refused for `micro_vm` nodes.
- **Persisted spec:** `crates/server/src/services/micro_vm.rs` saves each node's `MicroVmSpec`
  at `<lab_dir>/microvm.d/<node>.json` (mode `0600`) so `resume` can cold-boot stopped microVMs.

## Provisioning and ZTP

MicroVMs reuse Sherpa's cloud-init and NoCloud seed ISO pipeline (`node_ops::generate_micro_vm_ztp`
in `crates/server/src/services/node_ops.rs`). When ZTP is `cloud_init` or `no_cloud`:

1. `sherpad` writes `user-data`, `meta-data`, and `network-config` (owner account, SSH keys,
   device password hash, lab CA certificate, text files, environment variables, startup scripts)
   and builds an ISO 9660 `cidata` image via `crates/iso`.
2. The ISO is copied to `/opt/sherpa/firecracker/disks/<node>-<lab_id>-seed.iso` (mode `0600`)
   and attached by `sherpa-firecrackerd` as a read-only virtio block device (`config_iso`, `/dev/vdb`).
3. `sherpa-router` receives the node's static DHCPv4/DHCPv6 MAC reservation and DNS record, so
   readiness polling and SSH host key capture work identically to QEMU VMs.
4. Client-side `[nodes.provisioners]` (`ssh`) are enabled for `micro_vm` models
   (`crates/topology/src/validate/provisioner.rs`).

## Networking

`sherpa-firecrackerd` creates persistent host TAP devices via `network::create_tap`
(`crates/network/src/tap.rs`, using `ip tuntap add ... mode tap user <uid> group <gid> vnet_hdr`
plus `rtnetlink` for MTU, alias, and state) owned by the microVM's jail UID/GID:

- **Management NIC (`eth0`):** `mvm<node_idx>-<lab_id>`, enslaved to the lab's management NAT
  bridge `brm-<lab_id>`.
- **Point-to-point links:** `tpa<link_idx>-<lab_id>` or `tpb<link_idx>-<lab_id>` (MTU 9216),
  wired with Sherpa's standard eBPF TC redirect (`crates/server/src/services/up/links.rs` and
  `crates/server/src/services/p2p_links/`).
- **Shared bridges:** `mvb<node_idx>i<iface_idx>-<lab_id>`, enslaved to `brs<bridge_idx>-<lab_id>`.

### Carrier propagation limitation

Firecracker does not expose a runtime API to toggle virtio-net `VIRTIO_NET_F_STATUS` carrier on
an attached network interface. `EndDevice::MicroVmTap` in
`crates/server/src/services/p2p_links/host.rs` therefore treats carrier reads as `Ok(None)` and
carrier writes as a no-op. Point-to-point eBPF redirection, netem impairments, and re-attachment
on cold boot/redeploy still operate normally; only host-driven carrier drop on a Firecracker
microVM end when its peer stops is unsupported.

## Serial console

`sherpa-firecrackerd` allocates a PTY pair (`crates/firecracker/src/console.rs`) whose slave is wired to
the Firecracker process's stdin/stdout (`console=ttyS0`), and relays the PTY master to a UNIX
socket at `/opt/sherpa/run/console/<lab_id>/<node_index>.serial` (group `kvm`, mode `0660`).
`sherpad` connects to this socket via `crates/server/src/services/console.rs`, giving `micro_vm`
nodes the same `sherpa console <node>` experience and single-session locking as QEMU VMs.
VNC console requests for `micro_vm` nodes are refused, pointing to `sherpa console`.

## Admission, lifecycle, and scanner

- **Admission:** `crates/server/src/services/admission.rs` includes microVM memory from
  `FirecrackerClient::list_vm_memory()` alongside libvirt domains and memory-limited containers.
  CPU pinning and NUMA tuning are VM-only and refused on `micro_vm` nodes by
  `crates/topology/src/validate/node_kind.rs`.
- **Down:** `crates/server/src/services/down.rs` calls `stop_vm` with a 15-second graceful
  `SendCtrlAltDel` timeout before forcing termination.
- **Resume:** `crates/server/src/services/resume.rs` cold-boots stopped microVMs from
  `<lab_dir>/microvm.d/<node>.json`, re-attaches P2p links, and polls readiness.
- **Redeploy:** `crates/server/src/services/redeploy/micro_vm.rs` destroys the microVM and its
  disks, regenerates ZTP and seed ISO, provisions a fresh rootfs, starts it, re-attaches links,
  and polls readiness.
- **Scanner:** `crates/server/src/services/node_lifecycle.rs` queries `sherpa-firecrackerd` alongside
  libvirt and Docker and maps `Running`, `Stopped`, and `Crashed` into `Runtime`.
- **Destroy:** `crates/server/src/services/micro_vm.rs` destroys all lab microVMs via
  `sherpa-firecrackerd` and removes all matching `-rootfs.ext4` and `-seed.iso` files under
  `/opt/sherpa/firecracker/disks`, while `crates/server/src/services/destroy.rs` cleans any
  remaining `mvm*` / `mvb*` / `tp*` TAP interfaces.
