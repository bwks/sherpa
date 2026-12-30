# Nodes

What a node does and reports inside the lab operations: how a virtual machine, a container and a unikernel boot, when each counts as ready, the state each reports, how each is stopped and started, and how a node failure shows. The lab-level outcome of up, down, resume, destroy and redeploy, and the status a lab reports, are in [lab lifecycle](lab-lifecycle.md); manifests (which kinds a model takes, which settings a kind takes), links, images, owner logins, consoles, ZTP, provisioning and Talos have their own specs.

Each behaviour lists its cases. A case is one test, whose name is its ID: `<behaviour>_<NNN>_<description>`, such as `node_state_003_a_container_removed_outside_sherpa_is_recorded_missing_and_its_lab_failed`. The level is the highest that can show the case: e2e through the `sherpa` CLI, integration against real libvirt, Docker and the database, unit only for logic with too many branches to cover above.

## `vm_start`: a virtual machine boots from its own disk

**Statement:** a virtual machine node boots from its own disk, with the resources its manifest sets.
**Relied on by:** the user, every other node booted from the same image. **Priority:** P0.

| Case | What it shows | Level |
|---|---|---|
| 001 | What a VM writes to its overlay disk changes neither the base image nor another node's disk on the same image | integration |
| 002 | `boot_disk.size` gives the node a disk of that size and leaves the base image's size as it was | integration |
| 003 | A `boot_disk.size` smaller than the base image is refused; one equal to it or larger is taken | unit |
| 004 | `boot_disk.clone_method = "copy"` gives the node a full copy with the base image's contents | integration |
| 005 | A boot disk is never created over a disk that exists, by overlay or by copy, and the existing disk keeps its contents | integration |
| 006 | A copy that fails leaves no new volume behind | integration |
| 007 | A base image that cannot back an overlay (encrypted, an external data file, itself an overlay, or a damaged header) is refused, not booted | unit |
| 008 | A VM runs with the manifest's `memory` and `cpu.count`, else its image's (no test at this level yet) | integration |
| 009 | A lab whose VM image cannot back an overlay is refused by up before anything is created, and comes up with `clone_method = "copy"` (no test yet) | integration |
| 010 | A node's disks in the storage pool, an overlay or a copy, and its config media there are private, mode 0600, whatever the mode of their source | integration |
| 011 | The manifest's `boot_disk.clone_method` reaches each VM node through up, with copy, overlay and the default kept apart | unit |

## `unikernel_start`: a unikernel boots its own copy of its image

**Statement:** a unikernel node boots its own copy of its image.
**Relied on by:** the user. **Priority:** P2.

| Case | What it shows | Level |
|---|---|---|
| 001 | A direct-kernel unikernel comes up and is `running` once its domain runs, with the image file unchanged (no test yet) | integration |
| 002 | `unikernel.cmdline` is the command line the kernel boots with (no test yet) | integration |
| 003 | A disk-boot unikernel boots from a copy of its disk, at `boot_disk.size` when set (no test yet) | integration |
| 004 | A redeploy of a unikernel is refused, and the node is left running (no test yet) | integration |

## `container_run`: a container runs as its manifest and model say

**Statement:** a container node runs as its manifest and its model say.
**Relied on by:** the user, the host's capacity. **Priority:** P0.

| Case | What it shows | Level |
|---|---|---|
| 001 | A container of a model with no start settings of its own (`generic`, `mysql_db`, `postgresql_db`) starts with the manifest's image, command and environment, and nothing added (no test at this level yet) | integration |
| 002 | The manifest's `environment_variables` are set in the container | integration |
| 003 | A variable the user sets replaces the one Sherpa sets under the same key | unit |
| 004 | `container.privileged` runs the container privileged | integration |
| 005 | A container with its ZTP off keeps the manifest's `container.volumes` and the image's own command, at up and after a redeploy | integration |
| 006 | `container.user` and `container.shm_size` apply to the container (no test yet) | integration |
| 007 | A container's hostname is its node name, and it keeps it across down, resume and redeploy (no test yet) | e2e |
| 008 | `memory` and `cpu.count` are a hard memory limit with no swap beyond it and a CPU quota | integration |
| 009 | A container that sets neither runs without limits, whatever its image's values (no test at this level yet) | integration |
| 010 | A `juniper_evolved` container's limit is its router's memory plus 2048 MB, with no CPU quota | unit |
| 011 | A `cisco_iol` or `cisco_ioll2` container's limit is its router's memory plus 128 MB, with the manifest's CPU quota | unit |
| 012 | A container that cannot be attached to one of its networks is removed, and the error is reported | integration |
| 013 | A `cisco_iol` container runs unprivileged, holds its management address and relays its interfaces | integration |

## `sandbox`: a privileged network OS container runs in a VM of its own

**Statement:** an `arista_eos`, `nokia_srlinux` or `sonic_linux` container node runs privileged on the Docker of a Flatcar VM of its own, which a unit in the VM starts from what sherpad put on the VM's config drive, boots on an overlay of the base image and on an overlay of its image version's Docker store in the images folder instead of copying the image, reports a failure with its reason, has its links, management addresses, console, saved config and lifecycle as a node's, and gives the lab owner an SSH login of its own on the sandbox's own address, which the network OS does not see.
**Relied on by:** the server's owner (a node's privileges reach its VM, not the server), the user. **Priority:** P0.

| Case | What it shows | Level |
|---|---|---|
| 001 | The sandbox boots its overlay disk on the base image through the image's own bootloader, with its Docker store overlay and its config drive read-only | unit |
| 002 | Each data interface on a link or bridge is a tap named like its link end, and the management NIC is on the lab's management network | unit |
| 005 | Values in the domain XML are escaped | unit |
| 008 | Retired: the sandbox has an SSH login of its own; see 085, 086 and 087 | — |
| 010 | Before Docker starts, the guest names each NIC, the management NIC `eth0`, by its lowercase MAC, and the VM runs no network manager | unit |
| 011 | The serial console runs the network OS CLI | unit |
| 012 | The container's volumes go on the config drive: a read-only one is mounted from the drive, a writable one is copied into the container when it is created | unit |
| 013 | The console runs each model's CLI | unit |
| 016 | A sandbox gets its container's memory, the manifest's or the image's, with 1024 MB on top, and its vCPUs | unit |
| 017 | The containers of the three models run in sandboxes and are handled as VMs; other containers stay Docker's | unit |
| 018 | A lab with a sandbox is refused before anything is created when the server has no default `flatcar_sandbox` image, saying how to import one, or when its disk is missing; a sandbox boots the default image's disk | unit |
| 019 | A sandbox boots on its image's Docker store, which a store VM makes from the image's archive, its unit starts the container and reports it started, and removing it leaves no domain or volume | integration |
| 020 | The three models come up in sandboxes and answer SSH with the owner's keys (no test yet) | e2e |
| 021 | A P2p link between two sandboxes, and between a sandbox and a VM, passes traffic both ways (no test yet) | e2e |
| 022 | An impairment set on a sandbox's link applies, and clearing it removes it (no test yet) | e2e |
| 023 | `sherpa console` reaches each model's CLI (no test yet) | e2e |
| 024 | A config saved on the node survives down and resume, and its links are re-attached (no test yet) | e2e |
| 025 | A redeploy gives the sandbox a new disk and config drive, and its P2p link is attached again | integration |
| 026 | Destroy leaves no domain, volume, network, tap, console folder, lab folder or record of a lab of sandboxes, and keeps the image's Docker store | integration |
| 027 | An up that fails while creating sandboxes, one with a volume whose source is missing, is rolled back with nothing of the lab left | integration |
| 028 | A restart of sherpad leaves the sandboxes running (no test yet) | e2e |
| 029 | SR Linux's management address answers after up, after down and resume, and after a redeploy (no test yet) | e2e |
| 030 | Retired: a Docker store is keyed by its model and version; see 105 | — |
| 031 | The VM that makes a Docker store has no NICs and no console, and its image archive is a read-only disk | unit |
| 035 | Each data interface on no link is listed with its fixed MAC, for the guest to make a veth whose peer is down in a namespace of its own | unit |
| 036 | Docker keeps its data on the Docker store disk, which the store's VM formats and a sandbox mounts | unit |
| 037 | Destroy takes a sandbox's Docker disk and never a Docker store | unit |
| 038 | A second lab with the same image boots on the store the first made, which it neither makes again nor changes | integration |
| 039 | A sandbox's first boot does not rebuild the library cache or the hardware database | unit |
| 040 | Docker in a sandbox listens on its local socket only and sets up no iptables rules | unit |
| 041 | containerd in a sandbox runs without the CRI plugins, on its usual socket | unit |
| 044 | A sandbox's container is created from the Engine API body a container on the server's Docker gets for the same spec, with only these changed: no memory, swap or CPU limits, the VM's network namespace, no Docker network endpoints, the lab's name servers and domain, its hostname resolving to loopback and Docker's `unless-stopped` restart policy | unit |
| 045 | A sandbox's management NIC is given the node's IPv4 address, and its IPv6 address when the node and the lab's network have one, each with the network's prefix length and its gateway, as Docker gives a container on the network | unit |
| 046 | Before Docker starts, the guest is given the management addresses and a default route through each gateway on `eth0` | unit |
| 047 | A node in a sandbox answers SSH on its management IPv4 and IPv6 addresses with ZTP on, with ZTP off, and with a config of its own that sets no management address, after up, resume and redeploy (no test yet) | e2e |
| 048 | The sandbox has its serial console on the node's console socket and its status channel on its status socket | unit |
| 049 | A unit starts the container after Docker and the interface naming, from the body sherpad wrote on the config drive | unit |
| 050 | The sandbox mounts its config drive, and lists its writable volumes to copy off it into the container | unit |
| 051 | Both VMs report their status, and the store VM loads its image archive | unit |
| 052 | The config drive holds the Ignition config, the container's body and each volume's file or folder, and a missing volume source fails it | unit |
| 053 | A failure the VM reports fails it with the reason, and a status other than the one awaited fails it | unit |
| 055 | A sandbox whose container cannot be started is failed by `up` with the reason the VM reports, well before the readiness wait ends | integration |
| 056 | A data interface on a private bridge is a bridge interface of the domain, so libvirt puts its tap on the bridge at every start | unit |
| 057 | A first boot whose copy of the writable volumes into the container fails removes the container, starts nothing and reports why | unit |
| 058 | A container that a first boot left without its writable volumes is removed and created again with them at the next boot | unit |
| 059 | A boot after the container was made with its volumes only starts it | unit |
| 060 | A status line longer than 4 KiB fails the VM once that much has arrived, without reading the rest | unit |
| 061 | More than 64 KiB of lines that are no status fails the VM | unit |
| 062 | A failure's reason has its control characters dropped and is cut to 512 characters | unit |
| 064 | Up reads a sandbox's status as it polls, with no task of its own: a status sent is seen at a later poll, none yet is no status, and a closed channel fails the node | unit |
| 065 | A store build's VM, its disk and config drive, the image archive and the partial store are the build's, a node's domain and volumes are not, and the build's status socket is in no lab's folder and fits a socket path for a version of any length | unit |
| 066 | At its start sherpad removes what an unfinished store build left (the store VM, its volumes, staging folder and status socket) | integration |
| 067 | A sandbox on a private bridge has its taps on the bridge again after down and resume | integration |
| 068 | Retired: the update installs no packages; the installer installs `bzip2` | — |
| 069 | A `vm_sandbox` row, the sandbox's own address and MAC, is recorded once per sandbox node, read back by node and by lab in node index order, and deleted with the node's lab | unit |
| 070 | The sandbox has a NIC of its own on the lab's management network | unit |
| 071 | Before its other NICs are named, the guest moves the sandbox's own NIC, found by its MAC, into a network namespace of its own and gives it the sandbox's addresses and default routes | unit |
| 072 | A sandbox's own address answers ping from the server and from another node of the lab, keeps its address and MAC across down, resume and redeploy, and the network OS lists no interface of it (no test yet) | e2e |
| 073 | Retired: sandboxes boot on the base image itself; see 001 | — |
| 074 | At its start sherpad keeps a node's domain and volumes whose names start like a Docker store build's | integration |
| 075 | Retired: sandboxes boot on the base image itself; see 001 | — |
| 076 | Retired: sandboxes boot on the base image itself; see 001 and 104 | — |
| 077 | Retired: sandboxes boot on the base image itself; see 001 | — |
| 078 | A sandbox boots once, with no reboot, and once its root file system is up the network OS CLI on its serial console shows only kernel errors, after down and resume and after a redeploy too; on a base image with the `quiet` edit, from the kernel's start on (no test yet) | e2e |
| 079 | The guest turns off router advertisements and SLAAC on the sandbox's own NIC, in its namespace, before the NIC is up, and leaves the network OS's interfaces as the kernel has them | unit |
| 080 | After up, after down and resume and after a redeploy, the sandbox's own NIC has only the sandbox's recorded addresses and its link-local address, and `<node>-sbx` answers ping on IPv4 and IPv6 (no test yet) | e2e |
| 081 | A first boot whose create Docker refuses reports Docker's message, and copies nothing into a container and starts none | unit |
| 082 | A boot whose container Docker's restart policy has already started reports it started | unit |
| 083 | The guest calls Docker's Engine API at the version sherpad's Docker client uses, on the VM's Docker socket | unit |
| 084 | A redeploy whose sandbox fails is answered with the reason its VM reported, Docker's message, and the node is failed | integration |
| 085 | Updates, update reboots, Flatcar's SSH sockets and the serial getty are off in the sandbox and the Docker store VM, and the store VM has no SSH server and no login | unit |
| 086 | The sandbox's own sshd runs in the sandbox's own network namespace once `sherpa-links` has set it up, listens on port 22 of the sandbox's own addresses only, and takes `core` by key only, never root | unit |
| 087 | The sandbox's `core` login has the lab owner's keys and no password | unit |
| 088 | `ssh core@<node>-sbx`, and `core@` each of the sandbox's own addresses, reaches the sandbox with the owner's key and runs `docker ps` and `journalctl` after up, down and resume, and redeploy, a password and root are refused, `ssh` to the node reaches the network OS, and the network OS sees no sshd or NIC of the sandbox (no test yet) | e2e |
| 089 | A Docker store build whose operation stops waiting for it holds the store's lock until it ends, so the next build of the store waits for it | unit |
| 090 | Up and redeploy refuse a sandbox node's volume whose source is or holds a symlink, naming it, before any VM is made | unit |
| 091 | Up and redeploy refuse a sandbox node's volume whose source holds a special file, naming it, before any VM is made | unit |
| 092 | Up and redeploy refuse a sandbox node's volume whose source has a folder more than four levels below it, naming it, before any VM is made | unit |
| 093 | Up and redeploy refuse a sandbox node's volume whose source holds a file of 4 GiB or more, naming it, before any VM is made | unit |
| 094 | Up and redeploy refuse a sandbox node's volume whose source holds a name longer than 31 characters, naming it, before any VM is made | unit |
| 095 | A writable volume's empty folders are made in the container with its files | unit |
| 096 | Down and resume refuse a node whose model runs in a sandbox but which was made before it ran in one, saying to destroy the lab and bring it up again | integration |
| 097 | The sandboxes' host keys are read all at once, so sandboxes whose sshd does not answer add one probe's wait to up and to a scan, not one each, and a key that cannot be recorded leaves the others recorded | unit |
| 098 | Up reads no host key from the sandbox of a node that failed, and reads the others' | unit |
| 099 | A blank disk, which a Docker store is made in, is a QCOW2 volume of its size with no backing store, owned by sherpad with an imported image's mode, `0640`, so it is moved to the images folder as it is | unit |
| 100 | A sandbox's domain carries the CPU pins, NUMA node, disk cache and I/O and interface queues of its node's tuning, as a VM's does, with no queues on the sandbox's own NIC, and no tuning when the node has none | unit |
| 101 | The sandbox and the Docker store VM have no VNC, guest agent channel, USB controller, `ds=nocloud` sysinfo, video or memory balloon | unit |
| 102 | The sandbox and the Docker store VM boot their disk only, so the firmware never tries the config drive | unit |
| 103 | Each data interface on a link is a domain NIC on its tap, each on a bridge a bridge NIC of the domain on its tap, each with the MAC the guest names it by, and one on no link is no NIC of the domain | unit |
| 104 | The sandbox's guest sets the kernel's console log level to 4, the one `quiet` gives, once its root file system is up, so the kernel prints only errors on the network OS's serial console; the Docker store VM does not | unit |
| 105 | A Docker store is keyed by its model and version: `virtiob.qcow2` in the version's folder of the model's `sandbox` folder in the images folder, such as `arista_eos/sandbox/4.35.0F/virtiob.qcow2` | unit |
| 106 | A finished store is moved from the storage pool to its folder, whose missing model, `sandbox` and version folders are made `775`, and has an imported image's group and mode, `kvm` and `640` | unit |
| 107 | A store that cannot be renamed to its folder is copied beside its path and renamed onto it, so it is never seen half written, and a failed copy leaves nothing | unit |
| 108 | Up refuses a sandbox node whose manifest `image` is another repo than its image record's while it plans, before creating anything, naming the node, both repos and the model and version; the recorded repo, or no `image`, is taken (redeploy refuses it with the same check) | unit |

## `node_ready`: a node is running only once its ready check passes

**Statement:** a node is reported `running` only once its ready check passes.
**Relied on by:** the user, provisioners and scripts that run once up returns. **Priority:** P0.

| Case | What it shows | Level |
|---|---|---|
| 001 | On port 22 a port that answers but is not an SSH server is not ready | unit |
| 002 | On any other port an accepted TCP connection is ready | unit |
| 003 | A closed port is not ready | unit |
| 004 | An SSH server that sends lines before its identification line is still read as an SSH server | unit |
| 005 | A virtual machine is checked on its model's port, SSH or the Talos API for `talos_linux`, unless `ready_check.port` sets another; a container or unikernel has no port unless it sets one | unit |
| 006 | A `sonic_linux` container is checked on SSH unless the manifest sets another port or skips the check | unit |
| 007 | A Windows node with cloud-init is not ready on the image's own SSH server, only once its SSH server shows Sherpa's ready marker | integration |
| 008 | The ready marker counts only as a comment of the SSH identification line, whole, not as part of another word or of the version | unit |
| 009 | A Windows node needs the marker only when it is checked on SSH and built with cloud-init | unit |
| 010 | A container running for less than 5 seconds is not ready yet; at 5 seconds, with no port, it is | unit |
| 011 | A container whose `ready_check.port` already answers is still waited on for its 5 seconds | unit |
| 012 | A container that has kept running but whose `ready_check.port` does not answer is waited for, not ready | unit |
| 013 | A container that has kept running and whose `ready_check.port` answers is ready | unit |
| 014 | A container Docker reports paused, restarting or being removed is waited for, neither ready nor failed | unit |
| 015 | A container with `ready_check.port` is `starting`, with `Waiting for port <port>` shown, until the port answers, then `running` (no test yet) | integration |
| 016 | With `ready_check.skip` a VM is `running` when up returns, before its port answers (no test at this level yet) | integration |
| 017 | With `ready_check.skip` a container is still started, and is `running` at once (no test at this level yet) | integration |
| 018 | With `ready_check.skip` a container's `ready_check.port` is not waited for | unit |
| 019 | A node not ready within `ready_timeout` is reported as not ready, stays `starting`, and up still succeeds (no test yet) | integration |
| 020 | A unikernel with `ready_check.port` is ready only once its domain runs and the port answers (no test yet) | integration |
| 021 | Resume waits for a node it boots on the port recorded for it at up, and for a unikernel on its domain and its port | unit |
| 022 | Resume does not wait for a node it unpauses, one with a skipped check, or a container with no recorded port | unit |
| 023 | Resume waits for a Windows node's ready marker, as up does | unit |
| 024 | Resume's wait is the `ready_timeout` of the manifest the lab was created with, or the default when none is stored | integration |
| 025 | Resume's result for a node says it started and is ready, or that it was not ready within the timeout | unit |
| 026 | A node resume boots is `starting` until its recorded check passes, then `running`; one not ready in time stays `starting` and resume still succeeds (no test with its ID yet; `lab_down_resume_002` waits on a VM) | e2e |
| 027 | A redeployed node waits on its recorded port, at once on a skipped check, and otherwise until it runs | unit |
| 028 | A redeploy records the ready check of the manifest it is given before it waits, so a changed port or skip is the one waited on from then on | integration |
| 029 | The scanner records a running VM `running` only once its recorded port answers; until then it is `starting` | unit |
| 030 | The scanner probes a node on its recorded port when that is not SSH | unit |
| 031 | A container whose recorded port does not answer stays `starting` scan after scan | unit |
| 032 | A node with no recorded port is `running` as soon as the scanner sees it run | unit |
| 033 | A node with a skipped check is `running` as soon as the scanner sees it run, whatever its port | unit |
| 034 | The scanner does not probe a node that is not running, or one already recorded `running` | unit |
| 035 | The scanner waits for a Windows node's ready marker, as up does | integration |
| 036 | A cEOS container is checked on SSH only with the config Sherpa generates, and an SR Linux container unless it has a config of its own; otherwise, with no `ready_check.port`, it is ready once its container runs, as under runc, since its management address may not answer | unit |
| 037 | Port checks of several nodes that do not answer run at the same time: together they take about one check's 100 ms timeout, not one timeout per node | unit |
| 038 | Readiness polling starts fast (500 ms for the first 15 s, then 2 s up to 45 s) and backs off to the steady-state 10 s interval for slow appliances | unit |

Cases 001 to 020 are up, 021 to 026 resume, 027 and 028 redeploy, 029 to 035 the server's scanner; 036 holds for every container check, and 037 for every port check, that up, resume, redeploy and the scanner make.

## `node_state`: a node's state follows its VM or container

**Statement:** a node's reported state follows what its virtual machine or container is doing.
**Relied on by:** the user, the web UI, scripts reading `sherpa inspect`. **Priority:** P0.

| Case | What it shows | Level |
|---|---|---|
| 001 | While up builds a lab, neither the lab nor any of its nodes is recorded stopped or missing | integration |
| 002 | A container stopped and started outside Sherpa is recorded `stopped`, then `running` | integration |
| 003 | A container removed outside Sherpa is recorded `missing`, and its lab `failed` | integration |
| 004 | Inspect reports a container that exited since it was recorded `running` as `stopped` at once, the lab's status with it, and records nothing | integration |
| 005 | Inspect reports a container that is gone as `missing` | unit |
| 006 | Inspect reports a container as the scanner would record it: a `failed` or `building` one as recorded, a dead one `failed`, a paused one `stopped` | unit |
| 007 | Inspect reports a running container still waiting for its recorded port as `starting` | unit |
| 008 | Inspect reports a container as recorded when Docker does not answer | unit |
| 009 | Inspect reports a virtual machine as recorded | unit |
| 010 | A node an operation starts is `starting`, and only its ready check makes it `running` | unit |
| 011 | Nothing libvirt or Docker shows moves a node that is `building` | unit |
| 012 | When libvirt or Docker cannot be asked, that runtime's nodes keep their recorded state | unit |
| 013 | A node an operation stopped while another waited on it is not recorded `running` by the waiting one | integration |
| 014 | What the scanner saw before an operation moved a node does not overwrite the operation's state | integration |
| 015 | A node state this version does not know reads as `unknown`, and the states it knows (`building`, `starting`, `running`, `stopped`, `failed`, `missing`) read back as written | unit |
| 016 | A VM shut down or started outside Sherpa is recorded `stopped`, then `running` once its ready port answers (no test yet) | integration |
| 017 | A node between states is left as recorded by what the scanner sees (no test yet) | integration |
| 018 | A paused node is recorded `stopped` (no test yet) | integration |
| 019 | A `missing` node found again is recorded `stopped` (no test yet) | integration |
| 020 | The web UI offers a node only the actions its state allows: stop when it runs, start when it is stopped or failed, only redeploy when missing, none while building | unit |

## `node_down`: down stops each node as its kind and state allow

**Statement:** down stops each node as its kind and its state allow.
**Relied on by:** the user. **Priority:** P0.

| Case | What it shows | Level |
|---|---|---|
| 001 | Down asks a virtual machine to shut down, powers a unikernel off and pauses a container | unit |
| 002 | A VM's result says it shut down, or that it was forced off and why: still running after 60 seconds, or the request refused, with the reference of the logged error | unit |
| 003 | Down pauses only a running container; one already paused or not running is reported as such and is not an error | unit |
| 004 | A second down of a lab that is down succeeds, each node reported already stopped or paused (no test yet) | integration |
| 005 | Down leaves a node an operation is building alone, and the refusal carries its `building` state | unit |
| 006 | `--node` downs that node alone (no test with its ID yet; `tests/labs/talos-linux` uses it) | e2e |

## `node_resume`: resume brings each node back as its kind and state allow

**Statement:** resume brings each node back as its kind and its state allow.
**Relied on by:** the user. **Priority:** P0.

| Case | What it shows | Level |
|---|---|---|
| 001 | Resume boots a node that is shut off or exited, unpauses a paused one and leaves a running one alone | unit |
| 002 | Resume refuses a crashed VM and a dead container, saying to redeploy it, and a node between states, saying which | unit |
| 003 | Resume of a `missing` node is refused, saying to redeploy it | integration |
| 004 | A container stopped outside Sherpa is started by resume and reachable again | e2e |
| 005 | `--node` resumes that node alone (no test with its ID yet; `tests/labs/talos-linux` uses it) | e2e |
| 006 | A `cisco_iol` container keeps a config saved with `write memory` across a cold boot, and one with nothing saved comes back with its startup config | e2e |

## `node_failure`: a failed node stays failed, with the reason

**Statement:** a node that fails is reported `failed` with the reason, and stays `failed` until the user acts on it.
**Relied on by:** the user. **Priority:** P0.

| Case | What it shows | Level |
|---|---|---|
| 001 | A container found exited, dead, never started or gone before it was ready has failed, however long it ran | unit |
| 002 | A container that exits while its `ready_check.port` is waited for has failed, and is not left `starting` | unit |
| 003 | A container not running right after its start is a failed node even with `ready_check.skip` (no test yet) | integration |
| 004 | A container that exits after it was ready but before up returns is reported and recorded `failed` (no test yet) | integration |
| 005 | The error for a container with no exit code or log still says how it ended and where to find its log | unit |
| 006 | A failed container's log lines are reported without terminal control characters | unit |
| 007 | A crashed VM or a dead container is recorded `failed`, not `stopped` | unit |
| 008 | A `failed` node stays `failed` scan after scan, whether its container or VM is then running, stopped or gone, and its lab is `failed` | integration |
| 009 | A `failed` node can be resumed and redeployed | unit |
| 010 | When the server starts, a node an up or a redeploy was building is recorded `failed` | integration |

`lab_up_004`, `lab_up_005` and `lab_redeploy_005` in [lab lifecycle](lab-lifecycle.md) show a failed node through up and redeploy: the exit code and log lines in the error, the rest of the lab kept, the non-zero exit. The cases here are the ways a node comes to be failed and stays so.

## `micro_vm`: a Firecracker microVM runs in a jailer sandbox

**Statement:** a Firecracker microVM node provisions its own raw ext4 rootfs, resolves its guest kernel, boots inside a per-VM jailer sandbox managed by `sherpa-firecrackerd`, and exposes serial console and TAP networking.
**Relied on by:** the user, the host's isolation boundary. **Priority:** P2.

| Case | What it shows | Level |
|---|---|---|
| 001 | A persistent TAP is created with alias, MTU and optional owner, and replaces a stale TAP | integration |
| 002 | The Firecracker API client configures machine config, boot source, drives, network interfaces and `InstanceStart` over a keep-alive UNIX socket without hanging on bodyless `204` responses, and queries instance info | unit |
| 003 | Rootfs provisioning copies exclusively with mode `0600` and refuses to overwrite an existing disk | unit |
| 004 | Rootfs resizing extends sparsely to the requested GiB and refuses to shrink below current size | unit |
| 005 | Lab disk matching selects only the exact lab ID and never prefixes of another lab ID | unit |
| 006 | Jailer ID encoding keeps plain IDs, reversibly encodes underscores, and rejects empty, illegal-character or overlong IDs | unit |
| 007 | The per-VM UID pool allocates distinct UIDs, rejects exhaustion, and reuses released UIDs | unit |
| 008 | The PTY-to-UNIX-socket console relay forwards bytes in both directions and removes its socket on stop | unit |
| 009 | `sherpa-firecrackerd` serves ping, start, inspect, list, memory accounting, graceful stop and destroy over its UNIX socket | unit |
| 010 | Kernel resolution prefers manifest `micro_vm.kernel`, then image `micro_vm.kernel`, then the default `firecracker_kernel` image, and boot args follow the same order | unit |
| 011 | A missing `firecracker_kernel` database record or missing `vmlinux` file on disk is refused | unit |
| 012 | Building a microVM spec assigns management, P2p and shared bridge TAPs and skips disabled interfaces | unit |
| 013 | Jailer chroot layout paths and CLI arguments include `--new-pid-ns`, `--cgroup-version 2`, `--enable-pci` and `/run/firecracker.socket` | unit |
| 014 | A non-2xx Firecracker API response returns `FirecrackerError::ApiError` carrying method, path, status and body | unit |
| 015 | `sherpa-firecrackerd` refuses a duplicate start for a running microVM with `AlreadyExists` | unit |
| 016 | `sherpa-firecrackerd` force-kills a microVM that does not exit within the graceful shutdown timeout and reports `ForcedAfterTimeout` | unit |
| 017 | `sherpa-firecrackerd` reports an unexpectedly exited microVM as `Crashed`, cleans it up and releases its UID | unit |
| 018 | Persisted microVM specs in `state_dir` reload as `Stopped` when `sherpa-firecrackerd` restarts | unit |
| 019 | A microVM's persisted lab spec saves, reloads and removes cleanly, and removing a missing spec succeeds | unit |
| 020 | Cloud-init ZTP for an `ubuntu_linux` microVM builds a `NoCloud` seed ISO without requiring VM-only settings | unit |
| 021 | `destroy_lab_micro_vms` skips cleanly when `sherpa-firecrackerd` is unreachable and no lab disks exist, and reports an error when lab disks are present | unit |
| 022 | MicroVM P2p link ends treat carrier state read and write as a no-op | unit |
| 023 | A lab of `ubuntu_linux` microVMs comes up with cloud-init SSH access and internet egress (no test yet) | e2e |
| 024 | A P2p link between two microVMs passes traffic both ways (no test yet) | e2e |
| 025 | `sherpa console` reaches a microVM's serial login prompt over WebSocket (no test yet) | e2e |
| 026 | `sherpa down` shuts a microVM down cleanly via `SendCtrlAltDel`, `sherpa resume` brings it back with its disk and P2p link, and `sherpa redeploy` replaces its disk and config (no test yet) | e2e |
| 027 | A restart of `sherpad` leaves running microVMs up and reachable, and `sherpa destroy` leaves no Firecracker process, TAP, chroot, disk or state file (no test yet) | e2e |
