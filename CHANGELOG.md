# Changelog

All notable changes to this project will be documented in this file.

## [0.9.11] - 2026-12-30

### Performance

- Adaptive readiness polling, parallel disk copy, and i8042 boot args by @bwks ([3147eb3](https://github.com/bwks/sherpa/commit/3147eb366b9911dfcbda9a25526b4ad36f01ae62))

## [0.9.10] - 2026-12-30

### Bug Fixes

- Fix keep-alive 204, jailer PID tracking, cloud-init and boot args by @bwks ([490339c](https://github.com/bwks/sherpa/commit/490339ca9fa79a1473ff6eb558f54c2948255aa1))

### CI

- Build and package sherpa-firecrackerd for Linux by @bwks ([cc4880a](https://github.com/bwks/sherpa/commit/cc4880ab49cba72c07496d000b316e2ca99db92d))

### Features

- Add Firecracker microVM node support by @bwks ([197838e](https://github.com/bwks/sherpa/commit/197838eb7ebf802dc5c4bbc7330e5136d0bad84d))

### Refactor

- Rename sherpa-fcmd to sherpa-firecrackerd by @bwks ([001dbfd](https://github.com/bwks/sherpa/commit/001dbfdd9c23265921a55ae2db27d68507e2c986))

### Testing

- Align specs, tests, file order, and update script conventions by @bwks ([a8189e5](https://github.com/bwks/sherpa/commit/a8189e54ec91e81ea5025f1f4a3b14b7871203e0))

## [0.9.9] - 2026-12-02

### Bug Fixes

- Refuse labs on update only across the kind-folder move (#1009) by @bwks ([de88a57](https://github.com/bwks/sherpa/commit/de88a57944890aff68406d0f14b09d3545e042c4))

### Miscellaneous

- Remove the agent bus (#1013) by @bwks ([c0da7ea](https://github.com/bwks/sherpa/commit/c0da7eab590b3e6aa195402639cd5bdda7425b2d))

### Testing

- Remove the host build cache by @bwks ([ea965fd](https://github.com/bwks/sherpa/commit/ea965fd442b2ef337ba78988c293d23ad5db1b83))

## [0.9.8] - 2026-12-01

### Upgrade notes

- **Run `sudo sherpad doctor --images` once after updating.** Every file under `/opt/sherpa/images` is now owned by `sherpa` with group `kvm`, mode `640`, and QEMU reads images through the `kvm` group: libvirt no longer changes the owner of an image while a VM uses it. The update script adds `libvirt-qemu` and `sherpa` to `kvm` when either is not in it. `doctor --images` gives every image file, including those libvirt left owned by `libvirt-qemu`, back to `sherpa:kvm` and sets the modes. Image files you copy onto the server by hand need the same owner and mode: `sudo install -o sherpa -g kvm -m 640 <file> <path>`, or run `doctor --images` after copying.

### Bug Fixes

- Add libvirt-qemu and sherpa to kvm when missing (#1005) by @bwks ([9355470](https://github.com/bwks/sherpa/commit/9355470a0f17bc71e14bd13d1299dc555466b2e1))
- Sherpa owns image files and libvirt never relabels them (#1005) by @bwks ([caccd04](https://github.com/bwks/sherpa/commit/caccd049de484a80535da7149758609a521e3d01))

### Documentation

- Image files are sherpa:kvm 640 and never relabelled (#1005) by @bwks ([da506a6](https://github.com/bwks/sherpa/commit/da506a6f3618738494deb00e3014b84743532e8d))

### Refactor

- Rust decides a disk file's relabel; disk_source.jinja renders it (#1005) by @bwks ([1470f2c](https://github.com/bwks/sherpa/commit/1470f2c36f39fd53d5b6f07cd1bd7cfe8af74fb7), [7c1ba94](https://github.com/bwks/sherpa/commit/7c1ba9452ba0de8773294308da7548a3346b8fb6), [7f4708d](https://github.com/bwks/sherpa/commit/7f4708d7e94abff0466cc25d44a1e41155756849))

### Testing

- Seed installs image files sherpa:kvm 640 (#1005) by @bwks ([deb436b](https://github.com/bwks/sherpa/commit/deb436b5340fff9c604b94a8cd2f5760433be16e))

## [0.9.7] - 2026-11-30

### Features

- Add the net_bsd node model (#1002) by @bwks ([2c9b14e](https://github.com/bwks/sherpa/commit/2c9b14e2f3ef8e72ddf53d0223c27e1a43ddf196))
- Trim the net_bsd doc comments to their purpose (#1002) by @bwks ([b11270f](https://github.com/bwks/sherpa/commit/b11270f4d153374c8ea0df2a3c9774d7d14f6c57))
- Put the dev net_bsd image source in the kind folder layout (#1002) by @bwks ([423f468](https://github.com/bwks/sherpa/commit/423f468e69c80d43b5961fe2f722b780af66dbf8))

### Documentation

- Run doctor --images after updating to 0.9.6 by @bwks ([51bee4f](https://github.com/bwks/sherpa/commit/51bee4feab049e764c2975900f2ffe9854d9b2f1))

### Testing

- Seed creates extra file folders with doctor's mode by @bwks ([9705a33](https://github.com/bwks/sherpa/commit/9705a333482d62425aca339d561507c77629ccd6))
- Seed the sandbox base image by @bwks ([b35b34a](https://github.com/bwks/sherpa/commit/b35b34afeb83be7864f08a79f4fc2fca1bea49ff))
- Seed extra image files with doctor's mode by @bwks ([77f4d03](https://github.com/bwks/sherpa/commit/77f4d0305eb6ec6173c3ac8787a82cc7226665d6))
- Provisioning enables the dev servers' pre-commit hook by @bwks ([a5bde5b](https://github.com/bwks/sherpa/commit/a5bde5b0c00eccaf3ab9d04b51ecbd48fb06d727))
- Host image paths in the kind folder layout by @bwks ([191867a](https://github.com/bwks/sherpa/commit/191867a3bec3543517ec59a0a616fe5896b966ad))

## [0.9.6] - 2026-11-29

### Upgrade notes

- **Destroy every lab before updating.** `sherpa_update.sh` refuses a server with a lab, running or down, before it downloads anything or stops sherpad, and names each lab. Destroy each with `sherpa destroy` in its lab folder, or as an admin with `sherpa server clean <lab ID>`, then run the update again. This holds for every update from now on.
- **Images move into a folder per kind.** At its first start, sherpad moves each image from `/opt/sherpa/images/<model>/<version>/` to `/opt/sherpa/images/<model>/<kind>/<version>/`, where the kind is `virtual_machine` or `unikernel`, and the Aboot ISO to `/opt/sherpa/images/arista_eos/virtual_machine/aboot_iso/`. `blank_disk` and the `sandbox` folders stay where they are. A version folder with no image record is left where it is and named in the log: move it into its kind folder yourself and run `sherpa server image scan`. Images you copy onto the server by hand go into the kind folder too. The move sets each folder it moves to `775` and each image file in it to `660`, and import and download write image files `660`, the modes `sherpad doctor --images` sets. libvirt makes an image a lab has used owned by `libvirt-qemu`, so sherpad cannot set its mode during the move and logs a warning for it. Run `sudo sherpad doctor --images` after the update to set every image folder to `775` and every image file to `660`.

### Bug Fixes

- The move and import give image folders 775 and files 660 (#994) by @bwks ([e991b6e](https://github.com/bwks/sherpa/commit/e991b6e1117ec27610ee1d07ca50157ee6604840))
- Make every image folder 775, whatever the umask (#994) by @bwks ([c74a5ef](https://github.com/bwks/sherpa/commit/c74a5ef73d1dd46d475f1216e7377aeab815edd2))

### Documentation

- One-sentence doc comments on the kind folder code (#994) by @bwks ([9d919dc](https://github.com/bwks/sherpa/commit/9d919dcf7e8e53d28d26d085c4ccabbea4d70ccb))

### Features

- A folder per node kind, IMAGES/<model>/<kind>/<version>/ (#994) by @bwks ([a932751](https://github.com/bwks/sherpa/commit/a9327519ae36a44ba0384c6bf73cbd3ba645e9d0))

### Testing

- Check folder modes in process, drop the umask child helper (#994) by @bwks ([30758df](https://github.com/bwks/sherpa/commit/30758df03826532ee72fbcba2b412856db138ddf))
- Retire upgraded_labs_001 and 003, no lab survives an update (#994) by @bwks ([e88acac](https://github.com/bwks/sherpa/commit/e88acac178271e1a39efa21b2dfab8e2738a5841))

## [0.9.5] - 2026-11-28

### Upgrade notes

Database migrations 43 and 44 add the sandbox tables.

- **Sandboxes:** the `arista_eos` container, `nokia_srlinux` and the `sonic_linux` container now each run in a Flatcar sandbox VM, not as a privileged container on the server.
  - Import a `flatcar_sandbox` image before bringing up a lab with one of these nodes. Without it, `sherpa up` and `sherpa redeploy` refuse the lab and say how to import it. See the Flatcar Sandbox page in the docs.
  - A lab with one of these nodes that an earlier release brought up can't be downed or resumed: `sherpa down` and `sherpa resume` refuse it. Destroy it and bring it up again.
- **Environment variables and env files:** `environment_variables` and an ssh provisioner's `env_files` now follow one rule. `${NAME}` anywhere in a value is replaced with `NAME` from the environment `sherpa` runs in, and `\$` is a literal `$`. Any other `$` is refused: `sherpa validate`, `up` and `redeploy` refuse it in `environment_variables`, and provisioning refuses it in an env file before anything on the node changes.
  - Change `KEY=$NAME` to `KEY=${NAME}`.
  - Change a literal `$`, as in `PASS=$ecret`, to `\$`: `PASS=\$ecret` in an env file, and `'PASS=\$ecret'` or `"PASS=\\$ecret"` in `manifest.toml`.
  - Env files no longer pass shell expressions to the node. Each value is sent quoted, so `PATH=$HOME/bin:$PATH` is refused rather than expanded by the node's shell, and a line that is not `KEY=value`, a comment or blank is refused. Put shell expressions in a provisioner script instead.
- **Update script:** `sherpa_update.sh` no longer installs packages. On a server missing `qemu-img`, `mkfs.fat`, `mkfs.vfat` or `mkfs.ext4`, it stops before sherpad stops, with nothing changed, and names the packages to install. Run `sudo apt-get install qemu-utils dosfstools e2fsprogs`, then run the update again.

### Bug Fixes

- Stop release-bump dying of SIGPIPE on long changelog sections by @bwks ([b411acf](https://github.com/bwks/sherpa/commit/b411acf336df0d1d04fff6d5d1219c8a4ab57540))
- Install no packages, stop when a blank disk tool is missing by @bwks ([653331e](https://github.com/bwks/sherpa/commit/653331e4ee7038c33e1270e3555b8940775b8a26))
- Tidy sweep docs, end the printk sysctl file with a newline, space XML attributes in tests (#683) by @bwks ([afc8431](https://github.com/bwks/sherpa/commit/afc843179d56f76cc1b25b7c935c68699d4ff2fc))
- Install no packages for the sandbox image (#683) by @bwks ([3002c1f](https://github.com/bwks/sherpa/commit/3002c1f1f1edaa69a215c022fb4041ee5be10c23))
- Refuse a whole-lab resume of a lab whose Tailscale gateway is gone by @bwks ([bd7562b](https://github.com/bwks/sherpa/commit/bd7562bcd7d4b31cdc2a0bbe19fabfd9b7f6653b))
- Bring the lab's router back before any node starts by @bwks ([e1a8f52](https://github.com/bwks/sherpa/commit/e1a8f52c4ebdb53b6dfdcb9d8dc64c319cfec718))
- Check a node's ready port without blocking a runtime worker (#987) by @bwks ([4fad49b](https://github.com/bwks/sherpa/commit/4fad49b22cab443473eea7f40d96ef38a9c50476))
- Boot server answers names without a domain itself by @bwks ([532ee92](https://github.com/bwks/sherpa/commit/532ee9257f74a3b567beff6446644ce2ce3eff94))
- Pre-commit fails without rusty-lints by @bwks ([38160f0](https://github.com/bwks/sherpa/commit/38160f0caa503a5d348d1a85b0fedf4e42e69a9e))
- One ${NAME} rule for environment_variables and env files by @bwks ([3b8e111](https://github.com/bwks/sherpa/commit/3b8e1119d0145556ccc44f2c231dc77ea194bfd1))
- Bound the cloud-init wait by the ready timeout by @bwks ([52a57f7](https://github.com/bwks/sherpa/commit/52a57f77e9872067d38d9a070dd2f456bf052be2))
- Read every provisioner of a node before running any by @bwks ([7a5c771](https://github.com/bwks/sherpa/commit/7a5c771c0066ad27fbd90cf22a1120be87682075))
- Refuse an ssh provisioner on models it cannot log in to by @bwks ([a5b0174](https://github.com/bwks/sherpa/commit/a5b01746d423a54fdb110aecd0b67192465ed4fb))
- Refuse volumes a config drive cannot carry, and down or resume of a pre-sandbox node (#683) by @bwks in [#977](https://github.com/bwks/sherpa/pull/977) ([167015c](https://github.com/bwks/sherpa/commit/167015cf7f6b5d8841a989421f9598a71f3c4005))
- The sandbox's container body has no memory or CPU limits (#683) by @bwks ([f4c3ea3](https://github.com/bwks/sherpa/commit/f4c3ea3463cc848bae32f6cf4729ad137da5a42c))
- A disk build holds its lock until it ends, off the async runtime (#683) by @bwks ([1d6ab73](https://github.com/bwks/sherpa/commit/1d6ab73b350518ad8b6b32ea159653857e06cb41))
- The boot server reserves each sandbox's own IPv4 address (#683) by @bwks ([2def1b0](https://github.com/bwks/sherpa/commit/2def1b086124735bc5595e550a440d0e23299b17))
- Restore the program as on main (#683) by @bwks ([bd0d76e](https://github.com/bwks/sherpa/commit/bd0d76eef5b42b59a73ae152d5fce785edd5d972))
- A redeploy whose sandbox fails answers with the VM's reason (#683) by @bwks ([34bb6b3](https://github.com/bwks/sherpa/commit/34bb6b33ed6d052b54a4de9ddedeeed39dd69cca))
- The sandbox's own NIC takes no address from a router advertisement (#683) by @bwks ([d366260](https://github.com/bwks/sherpa/commit/d3662601abd73382ec6d33321a74d0998fe7d5c3))
- The install and update scripts download no Flatcar image (#683) by @bwks ([94a4319](https://github.com/bwks/sherpa/commit/94a4319ce6317786c684b45910731ecbd72bce51))
- Make a Docker store readable by its group only (#683) by @bwks ([b0fedfd](https://github.com/bwks/sherpa/commit/b0fedfd64b087e0d51d51d2908fc1a15227cad00))
- Sweep unfinished Docker store builds at start (#683) by @bwks ([ef91149](https://github.com/bwks/sherpa/commit/ef911494345d84d991d859eed6eb9af2f91e5002))
- Redefine the domain at start and read its status without a task (#683) by @bwks ([7845a6d](https://github.com/bwks/sherpa/commit/7845a6dbe1515986d773a3689ad00252de1b23e7))
- Read the status channel as untrusted input (#683) by @bwks ([1691207](https://github.com/bwks/sherpa/commit/16912073f4a5ca96ed9bc99d51b444377295462c))
- Never start a container without its copied volumes (#683) by @bwks ([1cf4eb5](https://github.com/bwks/sherpa/commit/1cf4eb5512112ed590f6b84ff837e4b8d449dd07))
- Put private bridge members on their bridge at every start (#683) by @bwks ([7ecca27](https://github.com/bwks/sherpa/commit/7ecca27a2860b2641170e5cce033eb56ded7d850))
- Boot server answers names without a domain itself (#683) by @bwks ([722aec5](https://github.com/bwks/sherpa/commit/722aec588c54249158c1b0fb068b7bb9b7f63b90))
- Fetch the node VM image without vhost_vsock, install bzip2 on update (#683) by @bwks ([cfe3b6d](https://github.com/bwks/sherpa/commit/cfe3b6dcec5016b626a3cd989ccfdc404416d23f))
- Wait for SSH only on a management address a node is given (#683) by @bwks ([7a6a5e8](https://github.com/bwks/sherpa/commit/7a6a5e819eb812349ec4062f0385cd742f7fa03a))
- SR Linux takes its management addresses by its DHCP client (#683) by @bwks ([997a59a](https://github.com/bwks/sherpa/commit/997a59a42fca699ee5d09685642f62410933d639))
- Give a node VM's management NIC the node's addresses (#683) by @bwks ([611a714](https://github.com/bwks/sherpa/commit/611a714978ded045b6e248f78879ed2bd014d721))
- Mask sshd's vsock socket in node VMs (#683) by @bwks ([8ef317a](https://github.com/bwks/sherpa/commit/8ef317a898f99cc575f18f7910ad4060c8fab33c))
- Carry the broken node name rule in a refused bridge name by @bwks ([b34f8ce](https://github.com/bwks/sherpa/commit/b34f8ce6d78b373a238a9d40dc3972bcf33bf9ad))
- Refuse self links, short or misnamed bridges and node names differing in case by @bwks ([3c6b0a0](https://github.com/bwks/sherpa/commit/3c6b0a04bcf392fad1e429714bbc9db387adee90))
- Count password characters, show token time left, retire admin demotion by @bwks ([c8217af](https://github.com/bwks/sherpa/commit/c8217af24f0b314b3daeef3470afe1afc29f8d1b))
- Configure IPv6 management on FTDv and the SONiC VM by @bwks ([c0e59c2](https://github.com/bwks/sherpa/commit/c0e59c27c1a6a75b03be6708131be06656f13cc7))
- Answer another user's lab as a lab that does not exist by @bwks ([d4f64c5](https://github.com/bwks/sherpa/commit/d4f64c5075e5eb38a3f37eb814e66195eb1546da))
- Change box modes in sherpad doctor without following symlinks by @bwks ([9df6e79](https://github.com/bwks/sherpa/commit/9df6e7926cc8b81eb912fa9d57a85f2e07ddf79d))

### CI

- Retire the awk checks rusty-lints scan covers by @bwks ([b9ac535](https://github.com/bwks/sherpa/commit/b9ac5350cc2c471ce7f4dd92aedb5f8c192d8d6c))
- Run rusty-lints scan by @bwks ([2ecfc77](https://github.com/bwks/sherpa/commit/2ecfc77e9464b9aa6f2fca08adb7e17d09e29236))

### Documentation

- No boot disk, Docker stores in the images folder (#683) by @bwks ([7485357](https://github.com/bwks/sherpa/commit/748535724c1f38d231916e738a2eecfb2ad1249e))
- Sequence diagrams of the boot disk, stores, lifecycle and status (#683) by @bwks ([8834892](https://github.com/bwks/sherpa/commit/88348924e3b7948107c3099754908c95e91dc906))
- The console shows kernel errors only, after boot too (#683) by @bwks ([bbe4d54](https://github.com/bwks/sherpa/commit/bbe4d549f003d84d9d11b1ebdd0c6cbeb861b766))
- Drop the shared bridge limit, which does not hold (#683) by @bwks ([15354ba](https://github.com/bwks/sherpa/commit/15354bab2acc8ad545b2fea97d2cc197fa8940d4))
- Describe the current design only (#683) by @bwks ([f444eaf](https://github.com/bwks/sherpa/commit/f444eaf9ae26f6a3d9e4b394694bde39f713f3b1))
- Node VMs configured by units and a config drive (#683) by @bwks ([0983506](https://github.com/bwks/sherpa/commit/0983506ac97a7cd3439c9dda228acce6b9c79c41))
- Node VM management addresses (#683) by @bwks ([b6fe871](https://github.com/bwks/sherpa/commit/b6fe8711c895cfcbbb56375bc323b6b2b9ecf457))
- Node VM host networking (#683) by @bwks ([f9249ac](https://github.com/bwks/sherpa/commit/f9249acdf2dbe5645a86aa646f37d35b4fff69d0))
- Node VM boot time and the baked single disk (#683) by @bwks ([d1a701e](https://github.com/bwks/sherpa/commit/d1a701e02063503a1dcf2c12bfb363eca1d6d5e1))
- Remove docs/README.md, a signpost AGENTS.md already covers by @bwks ([74011bd](https://github.com/bwks/sherpa/commit/74011bd8c912865f6f065cee308f0856fefe51d1))

### Features

- Record the sandbox's SSH host key and check it (#683) by @bwks ([7d69e58](https://github.com/bwks/sherpa/commit/7d69e5866a4343b4400d8e1201e121fdff5be15d))
- A <node>-sbx host for each sandbox (#683) by @bwks ([96fb627](https://github.com/bwks/sherpa/commit/96fb627013d2b5628a3524f8f0efec7cb8f4983b))
- Debug SSH into the sandbox as core (#683) by @bwks ([6d0cee8](https://github.com/bwks/sherpa/commit/6d0cee8376ea5a098988a873d87001e552536c15))
- Refuse a sandbox node whose manifest image is another repo (#683) by @bwks ([0902830](https://github.com/bwks/sherpa/commit/0902830a29ea271d8322f3102b95532d4c84e796))
- Keep each Docker store in the images folder, keyed by version (#683) by @bwks ([7eeffa4](https://github.com/bwks/sherpa/commit/7eeffa4a4fe8065d13f7e0e33ade5df73c894206))
- Show the state of the lab's router by @bwks ([686f0ef](https://github.com/bwks/sherpa/commit/686f0ef1dca90572a4a6674f503ca77ac4b5db63))
- Create the sandbox's container from run_container's Engine API body (#683) by @bwks ([191f6f8](https://github.com/bwks/sherpa/commit/191f6f870c8659063b8f09f06f7c21cf04c0d967))
- Boot sandboxes on a boot disk with Flatcar's kernel argument quiet (#683) by @bwks ([6349699](https://github.com/bwks/sherpa/commit/6349699a6090ea757098956ff0b1a0a4f69da8e9))
- A management address and DNS name of the sandbox's own (#683) by @bwks ([dd00fb5](https://github.com/bwks/sherpa/commit/dd00fb53a1ecfa92c3a34e03813933d5814c006b))
- The install and update scripts install bzip2 (#683) by @bwks ([e135f2b](https://github.com/bwks/sherpa/commit/e135f2bf7b94256fe97d5dc35ba65f996ccec2b2))
- Boot the imported flatcar_sandbox image through its bootloader (#683) by @bwks ([abb21cb](https://github.com/bwks/sherpa/commit/abb21cb741ad308a8dddf0b408ceaa9fac046197))
- Flatcar_sandbox model for the sandbox base image (#683) by @bwks ([68eda1f](https://github.com/bwks/sherpa/commit/68eda1fc6d7401f47e314ac4c441babf4759a3dd))
- Start the container from a unit and the config drive, drop the vsock Docker API (#683) by @bwks ([b150717](https://github.com/bwks/sherpa/commit/b150717eb85982b21f378bbae3eb51e73e489539))
- Run a node VM's container in the VM's network namespace (#683) by @bwks ([6d00fa9](https://github.com/bwks/sherpa/commit/6d00fa97185c54d744dd0b88896c6f1e5666e10e))
- A SONiC container sets its own management addresses (#683) by @bwks ([65acc90](https://github.com/bwks/sherpa/commit/65acc90b643f0f7cdfc4f703712581ae4afaf9c5))
- Run privileged models in a Flatcar VM per node (option 4, #683) by @bwks ([1b53d9e](https://github.com/bwks/sherpa/commit/1b53d9eb57f039d6f282546ef38d3d6c3ed5c9cb))

### Miscellaneous

- One-line vm_sandbox host key migration comment by @bwks ([2ac4f70](https://github.com/bwks/sherpa/commit/2ac4f70aaf5ac62cd212caf760b9756850ab9fe8))
- One-line vm_sandbox migration comment by @bwks ([7f0c977](https://github.com/bwks/sherpa/commit/7f0c9770ef23be0929dd96d6ac75f7811a3bed61))
- Drop the domain-needed comment by @bwks ([160c7aa](https://github.com/bwks/sherpa/commit/160c7aac5ac1eb55f081492111f62b887f1f1386))
- Import Qemu and LabDetails in the sandbox integration tests (#683) by @bwks ([8b81082](https://github.com/bwks/sherpa/commit/8b8108264a6428dedee86a00739444ec48785909))
- Drop the aws-lc-rs provider comment by @bwks ([2223df8](https://github.com/bwks/sherpa/commit/2223df8297f6435580802cfba020c700aac77b2f))
- Drop the rcgen time comment by @bwks ([48322ea](https://github.com/bwks/sherpa/commit/48322ea24ae25da90eec227792ec60f999e69977))
- Drop the dead oci-client comment by @bwks ([9659548](https://github.com/bwks/sherpa/commit/9659548a052eb4ae41df578f31e7ec81652fc351))
- Drop the unused rustls-native-certs dependency by @bwks ([8fc86a6](https://github.com/bwks/sherpa/commit/8fc86a69c5e680f2656164c9a1e83537a9d00557))
- Flag absolute paths of three segments or more by @bwks ([16a450e](https://github.com/bwks/sherpa/commit/16a450e2429a51380afed54116431663df2eed33))
- Stop ignoring HANDOVER.md, which is gone by @bwks ([85fd346](https://github.com/bwks/sherpa/commit/85fd346c9c57426f8de5452b9ebf6bc9e9f2c085))
- Strip superfluous comments from the root config files by @bwks ([2315ec5](https://github.com/bwks/sherpa/commit/2315ec5a019b31b39890ac0d07cf01509912a6e8))

### Performance

- Read the sandboxes' host keys at once (#683) by @bwks ([a200153](https://github.com/bwks/sherpa/commit/a2001537bf5a68440b921bea94d8317b826ffe55))
- Mount a node VM's root without zeroing its inode tables (#683) by @bwks ([6ea304b](https://github.com/bwks/sherpa/commit/6ea304b929cf85a74cfd18685a04c0dcdaa794f5))
- Run containerd without the CRI plugins in node VMs (#683) by @bwks ([90ab6e8](https://github.com/bwks/sherpa/commit/90ab6e82ad6e34bb2d227e452beec6c2f8d899e2))
- Run Docker without iptables rules in node VMs (#683) by @bwks ([526bbdd](https://github.com/bwks/sherpa/commit/526bbddf1d02f6f909fad23ef77ee1f0c3cd1282))
- Skip the first boot's library cache and hwdb rebuilds in node VMs (#683) by @bwks ([f46ca58](https://github.com/bwks/sherpa/commit/f46ca58d4540dc57087e1a09e6e1039b3c9a309e))
- Boot node VMs on a Docker store per image, from the kernel (#683) by @bwks ([b612d95](https://github.com/bwks/sherpa/commit/b612d9536b964543f2c733c3f705c397d1ea0e53))

### Refactor

- Rename Status::expect to Status::require (#683) by @bwks ([f077d2b](https://github.com/bwks/sherpa/commit/f077d2b2482fa94d99739355823c76b602aec7ed))
- Drop the JSON-RPC conflict/failure code comment in dispatch (#683) by @bwks ([0353273](https://github.com/bwks/sherpa/commit/0353273103ff288b11e520047735ae2b4a21ca06))
- Rename the sandbox module, templates and tests to flatcar_sandbox (#683) by @bwks ([0ded6df](https://github.com/bwks/sherpa/commit/0ded6df50585ee30fc41b6488bd355a860f09c8d))
- Lay out the domain template one tag per line (#683) by @bwks ([bcfd001](https://github.com/bwks/sherpa/commit/bcfd001df2e5820549ae701766ce719284a8b181))
- Boot sandboxes on the imported image, with no boot disk (#683) by @bwks ([1295fec](https://github.com/bwks/sherpa/commit/1295fec6fb8a442cf8becb08237e38c849251633))
- One address format, plain guest files and fail in report.sh (#683) by @bwks ([9355793](https://github.com/bwks/sherpa/commit/9355793d8b9c10391243c38a81828aab7beb80d2))
- Render every sandbox domain through DomainTemplate (#683) by @bwks ([f18e9ea](https://github.com/bwks/sherpa/commit/f18e9ea8c05b635a1298182a809568157ed81c0f))
- One QCOW2 volume template (#683) by @bwks ([8fe2d7c](https://github.com/bwks/sherpa/commit/8fe2d7c0bdcac4ecd2d2fc3c3b7296e892820a37))
- The lab's management network from its lab info lives with lab info by @bwks ([9d9af8e](https://github.com/bwks/sherpa/commit/9d9af8ea302f12719939643a3c79a22ea505d241))
- Import TcpStream, one-line port check doc by @bwks ([a938e53](https://github.com/bwks/sherpa/commit/a938e53a8a46110e91db76837d5839151771ee63))
- Plain control flow for ${NAME} parsing by @bwks ([6ee30c5](https://github.com/bwks/sherpa/commit/6ee30c569ea9184f930e732a6cc90c9ac2435407))
- The sandbox_node table is vm_sandbox (#683) by @bwks ([e0385a0](https://github.com/bwks/sherpa/commit/e0385a00e83b84bdb54850cceb10b319ef21c3c6))
- The sandbox_address table is sandbox_node (#683) by @bwks ([13dd95b](https://github.com/bwks/sherpa/commit/13dd95b9e85915807e42819c7d93be7215bc4d2f))
- IgnitionUnit's constructors in ignition.rs, one-sentence docs (#683) by @bwks ([52522f5](https://github.com/bwks/sherpa/commit/52522f51fb1e717807bf1e0d1dea19eeb6a79bd1))
- One QCOW2 volume template, and no unread volume path (#683) by @bwks ([211cadc](https://github.com/bwks/sherpa/commit/211cadc5e0844aa11d0d36ce15d73f4b2dc063ec))
- Name the [nodes.vm] settings NodeVm again (#683) by @bwks ([eeec015](https://github.com/bwks/sherpa/commit/eeec0152f34d7fd13a669bc910f5435d48145e1d))
- Rename node VM to sandbox (#683) by @bwks ([9195d6a](https://github.com/bwks/sherpa/commit/9195d6a09e5686c6178ec6f8d98ce1859e0b65ab))
- One-sentence docs, and delete_disk as on main (#683) by @bwks ([6c2c3dd](https://github.com/bwks/sherpa/commit/6c2c3dd5323f70c597bd3f3d9848dbbf5c2d920d))
- Decide console refusals in one function with no empty arm (#683) by @bwks ([aac102a](https://github.com/bwks/sherpa/commit/aac102af15773f4b2adf4817168a46835032ee29))
- Render units, drop-ins, scripts and guest files from templates (#683) by @bwks ([ea6ef80](https://github.com/bwks/sherpa/commit/ea6ef80fecf2772a3c6b4b0e220a4cd8d86cddee))
- Drop the SONiC container's own management addresses (#683) by @bwks ([7f700b0](https://github.com/bwks/sherpa/commit/7f700b024b86f97d7e36e575ea283721a9131256))
- Drop the NIC mover and SR Linux's start step (#683) by @bwks ([58f946c](https://github.com/bwks/sherpa/commit/58f946c39d013087a64bbc58130fedf427fd3600))
- Import paths clippy flags at two segments by @bwks ([7f326ec](https://github.com/bwks/sherpa/commit/7f326ec9b4524d4ecf7a630a10f3a6f2baf691fd))
- Import paths clippy flags at two segments by @bwks ([82983a2](https://github.com/bwks/sherpa/commit/82983a2cd183f1849551f09d58adae7ddbc6456a))
- Import paths clippy flags at two segments by @bwks ([852d520](https://github.com/bwks/sherpa/commit/852d520b25a58b4687a7250effd62e23001093ca))
- Import paths clippy flags at two segments by @bwks ([0a7492a](https://github.com/bwks/sherpa/commit/0a7492a5c6aa6392929f4967543b514575e79e96))
- Import paths clippy flags at two segments by @bwks ([f41f6a1](https://github.com/bwks/sherpa/commit/f41f6a1b8be24e1b9b04d06407fd1d3c2cfd6218))
- Import paths clippy flags at two segments by @bwks ([af1a6a9](https://github.com/bwks/sherpa/commit/af1a6a9bf6002690eb4231169e4019082a3d963f))
- Import paths clippy flags at two segments by @bwks ([4ba828a](https://github.com/bwks/sherpa/commit/4ba828ad1c37c05cf7055fda45bc0c2086a6d784))
- Import paths clippy flags at two segments by @bwks ([16a2c1f](https://github.com/bwks/sherpa/commit/16a2c1f4e36b11708bbb19d814649efa2872315e))
- Import inline crate paths by @bwks ([683491c](https://github.com/bwks/sherpa/commit/683491c132aa0cce67fde4b45ba81833c98e003f))
- Import inline crate paths by @bwks ([86d1fb9](https://github.com/bwks/sherpa/commit/86d1fb958fc3f755affe0a3c94e8a8b19dba8cdc))
- Import inline crate paths by @bwks ([ad2ce04](https://github.com/bwks/sherpa/commit/ad2ce042b4380e7dcc308ae9450fc44a485af854))
- Import inline crate paths by @bwks ([1fe52ca](https://github.com/bwks/sherpa/commit/1fe52ca94d6808a03d64344a5482e3f2a3702c50))
- Import inline crate paths by @bwks ([5915b98](https://github.com/bwks/sherpa/commit/5915b98b1b83a362d995b6259902be0eb3f140ec))
- Import inline crate paths by @bwks ([ff74778](https://github.com/bwks/sherpa/commit/ff7477895bd002605fe8eb60057d4d4a99de6640))
- Import inline crate paths by @bwks ([503d1ab](https://github.com/bwks/sherpa/commit/503d1ab98c154d1ab8d10dd2e9facdf09c7e0668))
- Import inline crate paths by @bwks ([68d64e8](https://github.com/bwks/sherpa/commit/68d64e8c4bee698f5443ebe5d770e10e6950237d))
- Import inline crate paths by @bwks ([4245e97](https://github.com/bwks/sherpa/commit/4245e97b3da786eab0c5b83c8b8e315fe365eea9))
- Import inline crate paths by @bwks ([4a227db](https://github.com/bwks/sherpa/commit/4a227db2d1416afa3722e56c2a0d74437c6e2db1))
- Build FTDv day-0 JSON from the standard network inputs by @bwks ([45fca6a](https://github.com/bwks/sherpa/commit/45fca6ab3080d26843cce87900ae69c7bde9a323))
- Rename sherpad doctor --boxes to --images by @bwks ([f760943](https://github.com/bwks/sherpa/commit/f76094382e72d5b07705916956deef56229f3af0))

### Testing

- The scanned alpine lab gives its containers the default data interfaces by @bwks ([c25107a](https://github.com/bwks/sherpa/commit/c25107a12c13d52c7405e7e32f2f08d6a6ba8c62))
- Import toml's Value in the template tests (#683) by @bwks ([7f0985a](https://github.com/bwks/sherpa/commit/7f0985a56223d2abb701e335c0c414e84f711e66))
- Leave no root-owned store status folder after a test (#683) by @bwks ([a01eeba](https://github.com/bwks/sherpa/commit/a01eeba0425a5c018427a67e29336f08bb41c978))
- Lifecycle integration tests for node VMs (#683) by @bwks ([4d495b7](https://github.com/bwks/sherpa/commit/4d495b71dbca52fe4367f5f5097ef683d64a1735))

## [0.9.4] - 2026-11-25

### Upgrade notes

No database migration. Error messages are unchanged word for word. Every crate now raises typed errors, and the tests check those types rather than the text.

- **Node secrets:** a duplicate file name or a value that isn't valid base64 in `write_node_secrets` is now refused, and the caller sees the refusal. Before, it was logged and the write went on.
- **CPU pins:** a CPU another node holds is now detected by a query before the insert, not from the database trigger's message. The refusal is the same.
- **Web UI labs list:** a failure loading the labs grid shows the error the server classified, such as an unknown user. Before, every failure showed a generic "Failed to load labs".
- **Logs:** a redeploy refused by a manifest check prints its cause once, not twice.

### Bug Fixes

- Refuse a held CPU pin from a query, not the trigger's text by @bwks ([542c9ce](https://github.com/bwks/sherpa/commit/542c9ceb0c59c64ac3a125907f4a35c7ecd6ca0c))
- Classify a labs grid failure by its type by @bwks ([4eeaa29](https://github.com/bwks/sherpa/commit/4eeaa297037a1fb1eb3a08c8712249885fc3f475))

### Refactor

- Inline six single-use closures by @bwks ([9c98a1f](https://github.com/bwks/sherpa/commit/9c98a1fc72887a437935a70c03a0452229e8bcc3))

### Testing

- Check serde and toml errors by type, not wording by @bwks ([193c618](https://github.com/bwks/sherpa/commit/193c618a6864906e7f86a9638308652fbfa22c05))
- Check placeholder refusals by type, not wording by @bwks ([ef0165e](https://github.com/bwks/sherpa/commit/ef0165efd2eccddc2ca0af1935a5adad06485c01))
- Import ClientError only for the unix tests that use it by @bwks ([4ad8eb0](https://github.com/bwks/sherpa/commit/4ad8eb08cabceecb4829f26bb50d2106c9401328))
- Check topology errors and the migration warning by type by @bwks ([f44eda3](https://github.com/bwks/sherpa/commit/f44eda3c93c637ab4785a5c64cbfa78e59763ac8))
- Check errors by type, not wording by @bwks ([3313fbf](https://github.com/bwks/sherpa/commit/3313fbfcca7bc0d1d9472538e07d797105c4284c))
- Carry impairment and manifest check refusals by type by @bwks ([1a5f283](https://github.com/bwks/sherpa/commit/1a5f2834c039395c8da2513b57480f274a92dc22))
- Check request parse refusals by type, not wording by @bwks ([8a104aa](https://github.com/bwks/sherpa/commit/8a104aa10934f26d96607e3f48a851c88bbb7062))
- Check service errors by type, not wording by @bwks ([27d5344](https://github.com/bwks/sherpa/commit/27d5344fba1d4a26151b28cd2c2271a816193418))
- Check validator and daemon errors by type, not wording by @bwks ([3511ac3](https://github.com/bwks/sherpa/commit/3511ac396779a2530ed8f117e53749361c1882f3))
- Check errors by type, not wording by @bwks ([e81c8b8](https://github.com/bwks/sherpa/commit/e81c8b81f721e22bd26fa49c75dd0fe146cb1ed1))
- Leave migration 0008 as it was by @bwks ([071ce39](https://github.com/bwks/sherpa/commit/071ce390cf2d71d9bae2ac5a9cc0f2273d99ed9d))
- Check the shared validators' refusals by type by @bwks ([48098eb](https://github.com/bwks/sherpa/commit/48098ebc86489024bae78fb282093ec7bbbd7164))
- Check errors by type, not wording by @bwks ([8190670](https://github.com/bwks/sherpa/commit/8190670859547a3d0b89dc63d1dff0c548ddd3cf))
- Check errors by type, not wording by @bwks ([7be57b4](https://github.com/bwks/sherpa/commit/7be57b4b204ce2d9f2b98d6003f09a0855eef0ff))
- Check errors by type, not wording by @bwks ([2feb0e4](https://github.com/bwks/sherpa/commit/2feb0e4d9f3dcb20e7f5972e54754054f8ae93f2))
- Check errors by type, not wording by @bwks ([0f74f47](https://github.com/bwks/sherpa/commit/0f74f479116406aac894cc6b6ca9e15c71e34cd9))
- Check errors by type, not wording by @bwks ([e6f4d5c](https://github.com/bwks/sherpa/commit/e6f4d5cff9358075714e76ff4948a1be68fa602c))
- Check errors by type, not wording by @bwks ([d4757e9](https://github.com/bwks/sherpa/commit/d4757e91bb6a0e5206570c065ebdd38914593bef))
- Check failed-rollback and network errors by their fields by @bwks ([5ac357b](https://github.com/bwks/sherpa/commit/5ac357bb19dc5cbb459d8f4aaff0ea16122d5831))
- Check errors by type, not wording by @bwks ([816f09a](https://github.com/bwks/sherpa/commit/816f09a494707053a04efabaaaccf8ea9914ba5b))

## [0.9.3] - 2026-11-24

### Upgrade notes

No database migration. **Update the CLI and the server together:** the up and redeploy requests carry a manifest's file contents in a separate `file_contents` field, so an older CLI's request is refused by this server, and the other way round.

- **Manifests:** the CLI-filled `*_data` keys (`startup_scripts_data` and the like) are refused in `manifest.toml` as unknown keys. They were never meant to be written by hand.
- **Retired model names are unknown models.** The names replaced by the current models (`arista_veos`, `arista_ceos`, `cisco_asav`, `cisco_ftdv`, `cisco_iosxrv9000`, `cisco_iosv`, `cisco_iosvl2`, `cisco_csr1000v`, `cisco_cat8000v`, `cisco_cat9000v`, `cisco_nexus9300v`, `juniper_vrouter`, `juniper_vswitch`, `juniper_vevolved`, `juniper_cevolved`, `juniper_vsrxv3`, `generic_vm`, `generic_container`, `generic_unikernel`) get `Unknown node model: <name>`. Use the current model name, with `kind` where the model takes several.
- **Image folders under a retired model name are not moved.** List the images folder (`/opt/sherpa/images` by default) for an entry with one of the names above:
  - **A real folder:** move each version folder into the current model's folder (for example `arista_veos/4.33` to `arista_eos/4.33`), or re-import the image. If a lab disk is still built on an image there, leave a link at the old path (`ln -s arista_eos arista_veos`) until that lab is destroyed.
  - **A link:** delete it once no lab disk uses it.
- **`[ztp_server]` in `sherpa.toml`** is ignored without a warning. It does nothing and can be deleted.
- **Blank disk templates** under `/opt/sherpa/images` are mode `0400`. `sherpad doctor --boxes` sets them to that.
- **A leftover Docker management network** named for a lab (`sherpa-management-<lab_id>`) is reused only when its subnets, gateway and bridge match the lab's. Otherwise `sherpa up` is refused before anything is created, naming each difference. The network is never deleted for you.
- **sherpad's PID file is locked** while the server runs, so a second `sherpad start` fails. `stop`, `status`, `restart` and `user unlock` act only on a process that is `sherpad`.
- **Install and update:** a repeat install keeps `sherpa.env` and adds only missing keys. The update pulls the pinned router image before it stops sherpad.
- **Messages say "node"** where they said "device", including the first column of `sherpa inspect`. Link errors name the link, the node and its model. `sherpa new` on an existing manifest exits non-zero.
- **Talos:** `up` reports a ready cluster's workers as `running`.
- **The published API spec (`/api/v1/spec`)** no longer carries field and variant descriptions.

### Bug Fixes

- Reuse a Docker management network only when it is the lab's by @bwks ([07e7835](https://github.com/bwks/sherpa/commit/07e7835434fe8957aa4cbe3dd15d46f8d8e3ffa0))
- Lock the PID file and signal only a sherpad process by @bwks ([672fa09](https://github.com/bwks/sherpa/commit/672fa091ef9a82ce39207c1aced2d22abb11fa14))
- Keep sherpa.env, refresh the router image on update, 0400 blank disks by @bwks ([f1e11b8](https://github.com/bwks/sherpa/commit/f1e11b895ca3fc94a3a604b90397c84485d04b45))
- Report a ready cluster's workers running, and say ztp.config by @bwks ([e500f33](https://github.com/bwks/sherpa/commit/e500f33ed15fb38eeef2d96e9421fd2e2e2a351a))
- Name what link errors refer to and keep file contents out of manifests by @bwks ([00625e4](https://github.com/bwks/sherpa/commit/00625e4b67ae7984f2c25d42481ac5a73981c8bd))
- Check startup script names the server writes under by @bwks ([8815e21](https://github.com/bwks/sherpa/commit/8815e21e421ecda04100ee2bc4a869a908117f17))

### Documentation

- State the field drop order on lock-holding types by @bwks ([f7ef514](https://github.com/bwks/sherpa/commit/f7ef514ab914ef8fe58b1e4799fc422d8fc5d523))
- Keep historical narrative out of everything but the changelog by @bwks ([f090b85](https://github.com/bwks/sherpa/commit/f090b85cf79b62943b97af51614a726de27e30b9))

### Miscellaneous

- Remove the startup warning about a [ztp_server] table by @bwks ([79c09be](https://github.com/bwks/sherpa/commit/79c09be6756243ae36095b2a6c5b8c1c7c67fce4))
- Remove the retired model names and their image folder moves by @bwks ([621a6db](https://github.com/bwks/sherpa/commit/621a6db104dda1e0b1780df43cff42bdffd68fab))
- Refuse comments on struct fields and enum variants by @bwks ([08f469a](https://github.com/bwks/sherpa/commit/08f469afb9f30c6866c4449c56a233ce2b13d7c0))
- Remove comments on struct fields and enum variants by @bwks ([42f2cfd](https://github.com/bwks/sherpa/commit/42f2cfd3ac151e6757e776634a1031feb8b0d105))
- Describe current behaviour instead of version history by @bwks ([de449dd](https://github.com/bwks/sherpa/commit/de449dd4237c5467a51da75b375f359e7dff8778))
- Drop dead DHCP branches, unset FTDv fields and meta-data public-keys by @bwks ([d9f5741](https://github.com/bwks/sherpa/commit/d9f574184c8f54639d87d5827c57c4eade8519ac))

## [0.9.2] - 2026-11-24

### Upgrade notes

- **Back up first.** The update runs database migration 42, which drops the unused `p2p` column from stored manifest links. Back up with `sherpa server backup`.
- **Security fix in the image upload.** The upload no longer names its temp file after the caller's version. A version holding `/` or `..` is now answered with 400, and nothing is written outside the temp folder.
- **The image upload answers client errors with 4xx:** 400 for invalid input, 409 for an image in use. Only server faults are 500.
- **`supervisor` is reserved in node names.** A node whose name contains it, in any case, is refused at `sherpa validate` and `sherpa up`, for every model. Rename any such node before its next up; a redeploy of an existing one is not refused.
- **Earlier refusals:**
  - An oversized `ready_timeout` is now refused at validation, up and redeploy, before anything is built or torn down.
  - A `ztp.config` on a node whose ZTP method takes none is now refused by `sherpa validate` too.
- **The published API spec (`/api/v1/spec`):**
  - It now lists every RPC method, with `labs.list` and `download` as `lab.list` and `lab.download`.
  - An operation may have no `rest` key (RPC only) or no `rpc` key (REST only). Clients that read the spec should allow for both.
  - The `download` RPC reads a `DownloadLabRequest { lab_id }`, with the same fields as before.
- **The manifest key `p2p` on a link** is still refused, now as an unknown field.

### Bug Fixes

- Reserve the word supervisor in node names by @bwks ([98d79a7](https://github.com/bwks/sherpa/commit/98d79a7caf7a1acbafc2c1b00c0653c5b730aa14))
- Refuse a ztp.config its node takes none of at sherpa validate by @bwks ([22942e1](https://github.com/bwks/sherpa/commit/22942e19d6c02cd16899347366e6b811dd8cfb8f))
- Refuse a ready_timeout too large to store at validation by @bwks ([7d55263](https://github.com/bwks/sherpa/commit/7d552636e34cefa262116db79c74f4b4746afbf3))
- Answer upload client errors with 400 and 409, never a path from the version by @bwks ([327af82](https://github.com/bwks/sherpa/commit/327af82e8cf2f45a2f12ab526c7142fc05a1cd21))
- Publish every RPC method in the API spec by @bwks ([5f9f2d2](https://github.com/bwks/sherpa/commit/5f9f2d2a74652e09d65092afb2887c9859758444))

### Miscellaneous

- Keep issue numbers out of migration 0042's comment by @bwks ([741d737](https://github.com/bwks/sherpa/commit/741d73711895851c42d392890f29de68a453ed7c))

### Refactor

- Remove Link2.p2p and its refusal by @bwks ([8c034b2](https://github.com/bwks/sherpa/commit/8c034b213d3bc3b340682131ce933407b9511dfc))
- Remove create_tap and update_netem by @bwks ([79516ce](https://github.com/bwks/sherpa/commit/79516ce3a805c0c552c5f472ef3cff47ac2d81b6))
- Remove the unreachable last-admin delete rule by @bwks ([e83b439](https://github.com/bwks/sherpa/commit/e83b4390f7360b8302a0368d9a4bb54a1b07c2a3))

### Testing

- Drop the inline comment from upgraded_records_024 by @bwks ([a0eb7e8](https://github.com/bwks/sherpa/commit/a0eb7e8fe4c7b850cafc6f29addb5abe5097f286))

## [0.9.1] - 2026-11-24

### Upgrade notes

No database migration. Update the CLI and the server together: these changes need both.

- **Tailscale gateways:**
  - `sherpa down` and `sherpa destroy` now fail, and exit non-zero, when the gateway can't be logged out of the tailnet. The gateway is still stopped or removed. After a destroy, the lab record is kept; run `sherpa destroy` again to finish.
  - A whole-lab `sherpa resume` leaves a running, connected gateway alone and needs no key. When the key variable is unset, the CLI sends none and the server says if one is needed.
  - Otherwise, resume logs the gateway out of any identity it kept, then enrolls it as a new device. If enrollment fails, the gateway is stopped and no node starts.
- **Server settings:** sherpad refuses to start when `[tailscale] exec_timeout_secs` is not longer than `enrollment_timeout_secs`. Check those two if you set them.
- **Node names:** a container node named `sherpa-tailnet` is refused in a lab with `[tailscale]` enabled.
- **Web UI:** a lab with a Tailscale gateway shows Start greyed out, with the instruction to run `sherpa resume` in the lab folder. The API's lab list has a new `tailnet_gateway` field.
- **Uninstall script:**
  - It refuses to run while any lab VM, container or Tailscale gateway is running, in every mode, `--force` included.
  - It lists what it keeps.
  - `--remove-all` now also removes the `sherpa` account and `/var/backups/sherpa`.

### Bug Fixes

- Default the installer suite to the latest release and a smaller guest by @bwks ([0b62497](https://github.com/bwks/sherpa/commit/0b6249753a61d723a6e0b1cf22963ef8531e71e5))
- Remove the update backups with --remove-all by @bwks ([162f58c](https://github.com/bwks/sherpa/commit/162f58c698eb4cafb3f2566cf5bc3e9cce0b8970))
- Refuse uninstall while labs run and say what is kept by @bwks ([6039194](https://github.com/bwks/sherpa/commit/603919457585ee8383ae09f9d848602776c8d1e5))
- Leave a connected tailnet gateway alone on resume and roll back a failed enrollment by @bwks ([46f6a6e](https://github.com/bwks/sherpa/commit/46f6a6e64b6df57f362a343447e22bbb25a18583))
- Refuse a tailscale command timeout not longer than the enrollment timeout by @bwks ([482db74](https://github.com/bwks/sherpa/commit/482db748bb9fd6ba0fc3ba60a8d22f97439f3353))
- Show the Tailscale table on down and sherpa resume in the web UI by @bwks ([b18e185](https://github.com/bwks/sherpa/commit/b18e18502bb4061d971f10bf4936f5c102b7a20f))
- Refuse a container node with the tailnet gateway's name by @bwks ([ff8c770](https://github.com/bwks/sherpa/commit/ff8c77012151f8142fb421affe82f6f16d3ccbea))
- Report failed tailnet logouts and log out kept identities on resume by @bwks ([7bf4e42](https://github.com/bwks/sherpa/commit/7bf4e42fc987da7cf5d5f99e705796f0d5e2fdc5))
- Dev lab provisioning on 0.9.0, and the Tailscale key in the guests by @bwks ([513b0a0](https://github.com/bwks/sherpa/commit/513b0a0cdad4396bb67e11a025bb4963645e801a))

### Miscellaneous

- Give each dev VM its own lab management ranges by @bwks ([07ba048](https://github.com/bwks/sherpa/commit/07ba048cb02d06b510f5338674062489985c00ec))

### Testing

- Real-tailnet lab test for the Tailscale gateway by @bwks ([839cbcf](https://github.com/bwks/sherpa/commit/839cbcfc435cbfa97e5bda08ee5ade8229b7b76f))
- Share one Docker mock for the gateway tests by @bwks ([f647687](https://github.com/bwks/sherpa/commit/f647687e39003226c1eec56c1cca6f5d12c045f1))

## [0.9.0] - 2026-11-23

### Upgrade notes

This is a breaking release. Update the CLI and the server together.

- **Back up first.** The update runs database migration 41. Back up with `sherpa server backup`.
- **The built-in admin account is renamed `sherpa-admin`.** Migration 41 renames `admin` in place, so its password, SSH keys, lock state and labs stay with it.
  - Log in again as `sherpa-admin` with the same password.
  - Recovery is `sudo -u sherpa sherpad user unlock sherpa-admin`.
  - `sherpa-admin` can't start labs, as before. Labs `admin` owned now belong to `sherpa-admin` until they're destroyed.
  - The update refuses to run, leaving the database unchanged, if a user named `sherpa-admin` already exists.
  - `sherpa-admin`, `superuser`, `sysadmin` and any name starting `sherpa-` are reserved, and `admin` stays reserved.
- **Containers join private bridges through veths.** Before, they joined through Docker macvlan networks, which left a bridge with only containers on it without carrier, and stopped Cisco IOL getting unicast traffic.
  - In labs made before 0.9.0, a container on a private bridge keeps its old interface until the node is redeployed (`sherpa redeploy -n <node>`) or the lab is rebuilt.
  - Until then the scanner leaves it alone and logs once per lab that it's from an older release.

### Bug Fixes

- Leave older releases' bridge members alone in the scanner by @bwks ([8e63f1f](https://github.com/bwks/sherpa/commit/8e63f1f4a00ce2217af6ef4f098793aebd431c59))

### Documentation

- Cut the comments #910 adds to one-sentence function docs by @bwks ([7747eec](https://github.com/bwks/sherpa/commit/7747eecaf57b8d4bfd813d726cfb7e33c652021f))

### Features

- Join containers to private bridges through veths by @bwks ([6e9b7d9](https://github.com/bwks/sherpa/commit/6e9b7d9abb2f89e4e6122a92a6f430304a9f8a45))
- Rename the built-in admin account to sherpa-admin by @bwks ([87cbbde](https://github.com/bwks/sherpa/commit/87cbbdefbd8cd641512ffcca4fc608b002b3c525))

### Testing

- Convert cisco-iol to pytest with case IDs by @bwks ([bce4c89](https://github.com/bwks/sherpa/commit/bce4c8978b502bbc7074584013dfb1ceaccf2b6a))

## [0.8.1] - 2026-11-23

### Upgrade notes

- **Cisco IOS family SSH keys:** `cisco_ios`, `cisco_iosl2`, `cisco_iol`, `cisco_ioll2`, CSR, Cat8000v and Cat9000v take only RSA keys of 4096 bits or less. Larger RSA keys are skipped, and `up` and `redeploy` name them. If you have no RSA key of 4096 bits or less, add one (`ssh-keygen -t rsa -b 4096`, then `sherpa server user ssh-key add`). Your SSH client must also offer it: keep it at `~/.ssh/id_rsa`, add it to your agent, or name it with `IdentityFile`.
- **A container that exits during `up`** is reported as a failed node, with its exit code and log tail, and the rest of the lab comes up. `up` used to roll the whole lab back with "failed to get ifindex … not found".
- **LACP on VMs:** a VM's virtio link interfaces report unknown speed and duplex, and a Linux 802.3ad bond sends no LACPDU from a member that isn't full duplex. Run `ethtool -s <port> speed 10000 duplex full` on each member before bonding it.
- **Device DNS:** network device configs now name the lab's boot server as their DNS server, so nodes resolve each other by name. Redeploy existing nodes to pick it up.
- **`sherpa download`** refuses a folder that holds any of the lab's files unless you pass `--force`.

### Bug Fixes

- Skip RSA keys over 4096 bits on the Cisco IOS family by @bwks ([19dd3d3](https://github.com/bwks/sherpa/commit/19dd3d34b6e3f322c1063e790fced32c872db16f))
- Fail an exited container, not up, when its P2p end is gone by @bwks ([5e85526](https://github.com/bwks/sherpa/commit/5e85526ff53a69364cf2224b872d9557bd02d4e3))
- Set VM bond members to full duplex so p2p-links bundles by @bwks ([14c3f76](https://github.com/bwks/sherpa/commit/14c3f76c8b3665db79b4b6896921c880b720d201))
- Quote lab paths in the SSH config and drop the [address]:port known hosts form by @bwks ([d21c9b5](https://github.com/bwks/sherpa/commit/d21c9b5a4ab54cdaa061f09e5d41d2933fe91f4b))
- Refuse a download over any of the lab's files, not only lab-info.toml by @bwks ([c609cb2](https://github.com/bwks/sherpa/commit/c609cb2dfa55b3e07946407acbd56bd5c6cbb00f))
- Make SR Linux search the lab domain by @bwks ([e46772e](https://github.com/bwks/sherpa/commit/e46772e332ea799a63c7ce72bb2fd44eb58d8ebb))
- Put a custom PAN-OS config where PAN-OS bootstrap reads it by @bwks ([3dcb31c](https://github.com/bwks/sherpa/commit/3dcb31c11bbab1d32f6d22ecd9192a374ad6f636))
- Name the boot server as every device's name server by @bwks ([28aa571](https://github.com/bwks/sherpa/commit/28aa571157cd37aa66a822e3fdbabc4fc22d6730))

### Documentation

- Drop comments that retell the RSA key size logic by @bwks ([d75d8e3](https://github.com/bwks/sherpa/commit/d75d8e353e28ad5b2fcdd38e45d0594cee84a911))
- Cut the P2p attach race comments to one-line function docs by @bwks ([865c4fb](https://github.com/bwks/sherpa/commit/865c4fbdd16b3edfaa2175b0503df0e5f446ff52))

### Testing

- Convert private-bridge to pytest with case IDs by @bwks ([2066a0a](https://github.com/bwks/sherpa/commit/2066a0a477a380774eede511ec94973d1a0c9b06))
- Check only interface names in node_interfaces_009 by @bwks ([cec0593](https://github.com/bwks/sherpa/commit/cec05937a5eece2b6b3a7f8051df20ae20453aad))
- Convert nixos-linux to pytest with case IDs by @bwks ([3713c6c](https://github.com/bwks/sherpa/commit/3713c6c3bb4ea71d3cc940b930df827fe7491b00))
- Give the ha lab a second worker and test cluster_cilium_002 by @bwks ([ed545f6](https://github.com/bwks/sherpa/commit/ed545f681c2e31f3d0f1deb4077c25c4be6c057e))
- Log in to Keycloak as the credentials file's [admin] by @bwks ([7043e3c](https://github.com/bwks/sherpa/commit/7043e3cc8ff2e57b6d27c9210cbef0c6db710105))
- Convert talos-linux to pytest with case IDs by @bwks ([4cd0fb1](https://github.com/bwks/sherpa/commit/4cd0fb1f41fe76e4242bca4bc5699dcef69d0450))
- Convert p2p-links to pytest with case IDs by @bwks ([e165f36](https://github.com/bwks/sherpa/commit/e165f36cd0af121fc506967059eaf1320efd34e0))

## [0.8.0] - 2026-11-22

### Upgrade notes

This is a breaking release. Update the CLI and the server together.

- **Back up first.** The update runs database migration 40, which deletes stored `binary_files` and `user_scripts`. Back up with `sherpa server backup`.
- **`[tls] auto_generate_cert` is now `self_generate_cert`.** The old key is ignored, not refused. **If you set `auto_generate_cert = false` to serve your own certificate, rename it to `self_generate_cert = false` before you update.** Otherwise `sherpad` takes the default, `true`, and writes a self-signed certificate over yours on its next start. Your key is kept.
- **The server certificate is regenerated on every start** with the same key, and clients trust the server by its key. Existing clients keep working with no prompt.
- **Manifests:**
  - `binary_files` and `user_scripts` are gone, and a manifest that sets either is refused as an unknown field. Use an ssh provisioner's `files` and `scripts` instead.
  - `text_files`, `startup_scripts` and `systemd_units` are refused on nodes that don't use them. That means every container, network devices, and nodes with ZTP off or their own `ztp.config`.
  - The lab `name` follows the node-name rule.
  - `memory`, `cpu.count`, `boot_disk.size`, `interfaces.data_count`, `ready_check.port` and `ready_timeout` can't be 0.
  - Environment variable keys are checked by `sherpa validate`.
  - All of these apply at `up` and at `redeploy`.
- **Redeploy** refuses a manifest that changes a node's cluster or role. To change a cluster, destroy the lab and run `up` again.
- **API errors:** an unexpected error answers `internal error (ref <id>); see the server log`, and the server logs the ref with the full error. RPC errors no longer carry the error chain as `context`.
- **Cancel** answers `stopped: false` straight away when only a `down` or a scan was running. A `down` can't be cancelled.
- **`sherpa server image pull`** without `--repo` uses the server's default repo for the model. `sherpa server image scan` exits non-zero when it fails to record a version.

### Bug Fixes

- Refuse a node with no image of its version as not found by @bwks ([c29aae1](https://github.com/bwks/sherpa/commit/c29aae197fe60bd57b37ece03dfdaefc1a0c86e1))
- Log a link end the scanner cannot read once by @bwks ([0dc2884](https://github.com/bwks/sherpa/commit/0dc2884d584cd063c461de98a4946e82c97e7480))
- Pull from the server's default repo, and fail a scan that records nothing by @bwks ([e5c884b](https://github.com/bwks/sherpa/commit/e5c884b4272d0e4fcefb30bba62e67d944ca3ced))
- Check environment variable keys in validate, up and redeploy by @bwks ([05e372b](https://github.com/bwks/sherpa/commit/05e372b07760236eb2607b967ce82d4c6756251b))
- Refuse file and script settings on nodes that ignore them by @bwks ([b1ee744](https://github.com/bwks/sherpa/commit/b1ee7443318da091be9289764a630289596fd33c))
- Answer callers by error type, and stop only stoppable ops by @bwks ([8400d65](https://github.com/bwks/sherpa/commit/8400d65c1096a9252ed7564e7e60366a5beb25e4))
- Resolve every schema reference in the OpenAPI document by @bwks ([ddb62ef](https://github.com/bwks/sherpa/commit/ddb62effd65be6532ad05c730b2aa0efb6d50887))
- Check redeploys as up does, keep cluster membership, encode Windows variables by @bwks ([b874f51](https://github.com/bwks/sherpa/commit/b874f51dadc2a93e0a5731539abc7958b51c10f7))
- Check the lab name and zero settings at redeploy, drop the download fallback by @bwks ([3558f1e](https://github.com/bwks/sherpa/commit/3558f1e27482063c464d983b0000bc164e9771bc))
- Validate the lab name and zero settings, check bridges for reused interfaces by @bwks ([a47d82d](https://github.com/bwks/sherpa/commit/a47d82d39a80630813dd2905a5e97104a1173437))
- Renew the TLS certificate on every start, and pin the server's key by @bwks ([9758ff4](https://github.com/bwks/sherpa/commit/9758ff49783575c791f0545bc3a1d89833f5aede))
- Unseal a restarted Vault from the scanner and on resume by @bwks ([f34e3eb](https://github.com/bwks/sherpa/commit/f34e3eb509bf52ed48f87aa2fb70b4889c66d1fe))
- Check a file already at a download's path before reusing it by @bwks ([bd9a842](https://github.com/bwks/sherpa/commit/bd9a842d48e1a2c96f72081a982a4f371665a0be))

### Refactor

- Run up's and redeploy's shared manifest checks from one function by @bwks ([66c9f74](https://github.com/bwks/sherpa/commit/66c9f74d6cd3fade52981ef31b02a43732fb9c67))

## [0.7.2] - 2026-11-22

### Upgrade notes

- **Manifests:** the `[ztp_server]` table and the per-node `ssh` group are gone. A manifest that still sets either is refused as an unknown field, naming the line; delete them from your manifests.
- **Logins:** three failed logins in a row lock an account, and every refusal reads "username and/or password is incorrect". An admin unlocks an account with `sherpa server user unlock <username>` or the Unlock button on the admin users page. If `admin` itself is locked, root stops `sherpad`, runs `sudo -u sherpa sherpad user unlock admin`, and starts `sherpad` again.
- **Server update:**
  - The update backs up the database and its key to `/var/backups/sherpa/update-<time>/` before it migrates, and puts the old release back if the new one fails to start. Backups are kept; remove old ones yourself.
  - `/opt/sherpa`, its `bin` folder and the binaries are now owned by root.
  - The first update with this release's script reinstalls the binaries even at the same version.
- **API:** a request that does not parse answers `400` with the JSON error object and the field's path, never the value sent. It was `422`, or `415` for a missing JSON content type.
- Update the CLI and the server together: `sherpa server user unlock` needs a 0.7.2 server.

### Bug Fixes

- Add profile SSH keys through the shared key service by @bwks ([86a784e](https://github.com/bwks/sherpa/commit/86a784e3f966bb05636bbf880258682b41d44ce9))
- Read forms and queries through serde_path_to_error, and drop PathParams by @bwks ([ca6bef2](https://github.com/bwks/sherpa/commit/ca6bef21845f9c9d28ae001a6bc7ecc54f5b171a))
- Read requests straight into their type, answering with the path only by @bwks ([97d0c13](https://github.com/bwks/sherpa/commit/97d0c13d3f508c02cffe5bdfba3f2f0782c013ed))
- Drop the release checksums by @bwks ([25cb46b](https://github.com/bwks/sherpa/commit/25cb46b5bfbd2c627bd4b4bc4c95171c5556becf))
- Verify every download: release checksums, Docker's apt repository, router digest by @bwks ([fe1f83d](https://github.com/bwks/sherpa/commit/fe1f83dea5b043e9f57f7667a607a31f6ef8aa44))
- Read the device password state from the user's own record by @bwks ([9e084e2](https://github.com/bwks/sherpa/commit/9e084e280c91746f5c8cd097dcc6b151c80d2af9))
- Make /opt/sherpa root's and change nothing as root through a symlink by @bwks ([f3f3d97](https://github.com/bwks/sherpa/commit/f3f3d97e47105c14211e89f529404fedd72450a7))
- Drop the installer suite's stale server SSH key check by @bwks ([7210d9b](https://github.com/bwks/sherpa/commit/7210d9bb9ba368d36c061aac6a65903c8c14f5c8))
- Write a VM's config ISOs and disk images 0600 by @bwks ([757e0f9](https://github.com/bwks/sherpa/commit/757e0f9557f7cdd8c244258a9038f037d352d3a3))
- Download first, back up the database and key, and go back on failure by @bwks ([52115e2](https://github.com/bwks/sherpa/commit/52115e2b744cfdf8cf19eb0010cf0e7aa8c6e5b7))
- Read requests through serde_path_to_error, not serde's text by @bwks ([d48bb4e](https://github.com/bwks/sherpa/commit/d48bb4e4c8178dc8ac5c806c5730b66564179d34))
- Stop on a lab-info.toml that does not parse by @bwks ([eee52b6](https://github.com/bwks/sherpa/commit/eee52b6635ef71ceb7cbcdd12f5c8710153814a2))
- Answer a request that does not parse without the value sent by @bwks ([456aa2d](https://github.com/bwks/sherpa/commit/456aa2d51021c0ee4fd5c3d5d9ac1942c8aec970))
- Recover poisoned read-error lock in image load by @bwks ([cdbb9d6](https://github.com/bwks/sherpa/commit/cdbb9d601354d6039b4f4950a21a2748e9c33fbf))
- Close the comment-number loophole and check ebpf-redirect for unwrap by @bwks ([05f8825](https://github.com/bwks/sherpa/commit/05f88252aaa58354224c45df991db4205a4e6474))
- Up checks node images before connecting to libvirt by @bwks ([1ad3954](https://github.com/bwks/sherpa/commit/1ad3954842dc7226a964011cd42ef98e07c5168a))
- Link --pr sets the task's pull request by @bwks ([b707526](https://github.com/bwks/sherpa/commit/b7075268b99a09d90a280a0e151d91597db2b995))
- Images.toml sources use the host's 0.7 folder names [skip ci] by @bwks ([80c511f](https://github.com/bwks/sherpa/commit/80c511f3dacbba3163296921309fd0b26b995ac1))

### CI

- Run the checks on this pull request by @bwks ([7d34182](https://github.com/bwks/sherpa/commit/7d34182caeb2ddc93a03237dade6e7924547a193))
- Skip the build jobs on docs-only pull requests by @bwks ([30280f6](https://github.com/bwks/sherpa/commit/30280f6d16a158adf3fde11a20e154da0b4a043f))
- Run the checks on the account_keys change by @bwks ([e7526ec](https://github.com/bwks/sherpa/commit/e7526ec671b6cb69f6cdc8912b6f71319ac1ed5c))

### Documentation

- Rewrite AGENT_BUS.md to its design by @bwks ([48f2d32](https://github.com/bwks/sherpa/commit/48f2d32636c6344751220c672003482208db48e6))
- Delete LAB_FOLDER and STATE_MACHINES by @bwks ([b97930e](https://github.com/bwks/sherpa/commit/b97930ec843d8322a7a926038c3c1bc5f7058662))
- Rewrite SERVER, DATABASE, NODE_SETTINGS, GUEST_PROVISIONING, PROVISIONERS and BUILD by @bwks ([93ed6f9](https://github.com/bwks/sherpa/commit/93ed6f9d245107b0f7fecadec61d766bb13b2239))
- Rewrite ZTP, ZTP_ISO, P2P, TALOS and RELEASE to their design by @bwks ([f547808](https://github.com/bwks/sherpa/commit/f547808ad51219d04a24520baefb677e194b0f06))
- Delete stale investigations, PRDs and seven architecture docs by @bwks ([652d687](https://github.com/bwks/sherpa/commit/652d687c181a599b2db942d96dcc9b52f8df8213))
- Add lab identity, lab phase and cancel to the lab lifecycle spec by @bwks ([8669d13](https://github.com/bwks/sherpa/commit/8669d13ca46bc4b1c84381cf51da46e79b9074a7))
- Remove the old per-crate spec folders by @bwks ([ecc0cef](https://github.com/bwks/sherpa/commit/ecc0cef70e352ab9ded5178abd1d5f5a60a4fa48))
- Add the removed-code rule to AGENTS.md and fix the Anyhow line by @bwks ([c3ea749](https://github.com/bwks/sherpa/commit/c3ea7494584de475e8e3068b8b0bd3f3bd7d7219))
- Draft the Install and update spec by @bwks ([a046370](https://github.com/bwks/sherpa/commit/a04637010b317d557d5cf06332defcf601b50fd4))
- Write strings with quotes as raw strings [skip ci] by @bwks ([9aa3f5a](https://github.com/bwks/sherpa/commit/9aa3f5a2b4bb2215a242b639fd27209abdf2aab8))

### Features

- Sherpad user unlock, so root needs no sqlite3 to unlock admin by @bwks ([36e6a67](https://github.com/bwks/sherpa/commit/36e6a6762396c7d3ecac4022e107491f93e87a05))
- Lock an account after 3 failed logins in a row by @bwks ([556a0c2](https://github.com/bwks/sherpa/commit/556a0c2854df6bf6921b8763430584af8f739ed8))
- Make the SSH jump through the Sherpa server optional by @bwks ([d6b41af](https://github.com/bwks/sherpa/commit/d6b41af58ebdf5d7cdeac3cbd48a1795dccd23bb))

### Miscellaneous

- Remove the manifest's ztp_server table by @bwks ([7bfa0ea](https://github.com/bwks/sherpa/commit/7bfa0ea41edbb21cb8f934785de23b493072ffe9))
- Remove code for older agent-bus versions by @bwks ([223ed8a](https://github.com/bwks/sherpa/commit/223ed8ad37565d21e1725b1c73cdbcf5abe03c7e))
- Enforce code rules with Clippy absolute_paths and check scripts by @bwks ([4299613](https://github.com/bwks/sherpa/commit/4299613a4858f27ef82f77a420379e6b4d8978b5))
- Gh-commit commits as the checkout's own identity [skip ci] by @bwks ([0c5b30e](https://github.com/bwks/sherpa/commit/0c5b30ebd54356d7071466a02f785a2ee8011fd1))
- Test specs by behaviour: rules and the lab lifecycle spec [skip ci]

Every test proves one case of a behaviour in a spec and is named by the
case's ID, <behaviour>_<NNN>_<description>. tests/specs/README.md holds
the rules, levels and spec format; tests/specs/lab-lifecycle.md is the
first area spec. AGENTS.md's Testing section points at the README.

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com> by @bwks ([aa9f2c4](https://github.com/bwks/sherpa/commit/aa9f2c453380c0da4a171344eedba77aab474a0a))
- Update instructions by @bwks ([eba745a](https://github.com/bwks/sherpa/commit/eba745ab5fa8470d50df0924627e8722767c4a6d))
- Convert the remaining strings with quotes to raw strings by @bwks ([b45cb5b](https://github.com/bwks/sherpa/commit/b45cb5b77bc8d5d3cbc1b040b84683944d3b7464))
- Write strings that contain quotes as raw strings by @bwks ([6dc7cb8](https://github.com/bwks/sherpa/commit/6dc7cb8d68f06b165bd2106408284f52b85190fd))
- One sherpa-dev lab with nodes dev01 and dev02 [skip ci] by @bwks ([8935958](https://github.com/bwks/sherpa/commit/89359583f7c6d1f1936f1182a844e470764bb3d7))

### Refactor

- Refuse the removed ssh group as an unknown field by @bwks ([403b31f](https://github.com/bwks/sherpa/commit/403b31fd698b1569d5d41e364e75e139efaad424))
- Remove the manifest's per-node ssh group by @bwks ([30df9e6](https://github.com/bwks/sherpa/commit/30df9e656355d1fcb02ef4e79192fc4fcdaaacff))

### Testing

- User_login_033, root unlocks admin with sherpad user unlock end to end by @bwks ([7d9ae4d](https://github.com/bwks/sherpa/commit/7d9ae4d3aa28acc621e252d8104c063cfba3ef13))
- Migrate the lab identity, lab phase and cancel tests to the lab lifecycle spec by @bwks ([a98eb7a](https://github.com/bwks/sherpa/commit/a98eb7a219d346030f6688c11cc99bb94b00d724))
- Check script headers for uv Python and pinned dependencies by @bwks ([2248dcd](https://github.com/bwks/sherpa/commit/2248dcd3c2625b1ccecc8f55a5dab315cb4f2e00))
- Migrate the Install and update tests to their spec by @bwks ([130ebde](https://github.com/bwks/sherpa/commit/130ebde02f4bf6bcd7a2eb123552d1333c42fa6f))
- Move the manifest command cases into a module of their own by @bwks ([0a0922f](https://github.com/bwks/sherpa/commit/0a0922fb828c0956fc794abfe0c6ea93e60272b1))
- Migrate the Manifests tests to their spec by @bwks ([5f5ca5d](https://github.com/bwks/sherpa/commit/5f5ca5def9fb4dd059d77ea00ee708668374729d))
- Migrate the Inspect and web UI tests to their spec by @bwks ([d817841](https://github.com/bwks/sherpa/commit/d817841ddb3989ac887baa374b42ccbfdbef97eb))
- Draft the Inspect and web UI area spec by @bwks ([2eb2b14](https://github.com/bwks/sherpa/commit/2eb2b145ad7d4dce8a78225fe961e4c5e1cee4d7))
- Draft the Manifests area spec by @bwks ([e457cca](https://github.com/bwks/sherpa/commit/e457cca9c8e0167c36c1f6156d97691d2f2b5a4c))
- Migrate the Talos tests to their spec by @bwks ([0039f3b](https://github.com/bwks/sherpa/commit/0039f3b0e9eff678c61049ad23cbec727780ba05))
- Draft the Talos area spec by @bwks ([2d42d01](https://github.com/bwks/sherpa/commit/2d42d019f890ac9e0067bf140a4e58853a715dcd))
- Migrate the Tailnet tests to their spec by @bwks ([79c4343](https://github.com/bwks/sherpa/commit/79c4343f7779364311ede1a545b9cb0a12dec40d))
- Draft the Tailnet area spec by @bwks ([ca862c6](https://github.com/bwks/sherpa/commit/ca862c63ee694d6c4a767f0789a66dbb5f6adf61))
- Give the owner-login lab's file checks their case IDs by @bwks ([4fe3860](https://github.com/bwks/sherpa/commit/4fe386072ceea4a749a215491df71aa71fcfc9ba))
- Convert the p2p-containers lab to a pytest module by @bwks ([3c4e584](https://github.com/bwks/sherpa/commit/3c4e5846f9bb7fb3343c340ee1d56123d9bc0d7b))
- Migrate the Client lab files Rust tests to their spec by @bwks ([b419f9c](https://github.com/bwks/sherpa/commit/b419f9c6148843abe83f4ff43548211f76b93ce3))
- Draft the rest of the Client lab files and secrets spec by @bwks ([6da03c9](https://github.com/bwks/sherpa/commit/6da03c97c89dc1eaf346ab72106bbd158c6c56bb))
- Have the console lab create its own other user by @bwks ([b7696e6](https://github.com/bwks/sherpa/commit/b7696e60ad9c95258b1695f97a29f5f2cb79e232))
- Convert the console lab to a pytest module by @bwks ([7c9e375](https://github.com/bwks/sherpa/commit/7c9e375440ce2bfbd6626020abecb2b57c2a926a))
- Convert the container-ztp lab to a pytest module by @bwks ([ff9b9f6](https://github.com/bwks/sherpa/commit/ff9b9f6659f60ba686bc70a0a74bde8d15e334f3))
- Migrate the provisioning tests to their spec by @bwks ([c5927d0](https://github.com/bwks/sherpa/commit/c5927d062247a8fabb9961911acd24284bdc153b))
- Draft the Provisioning area spec by @bwks ([008e311](https://github.com/bwks/sherpa/commit/008e3118c9fc40681621ef2ae04697d5c5447c82))
- Migrate the ZTP tests to their spec by @bwks ([ce2c015](https://github.com/bwks/sherpa/commit/ce2c01547aefddef8aa94081f9123d5b0a9a2264))
- Add the certificate cases to config_delivery by @bwks ([75569a2](https://github.com/bwks/sherpa/commit/75569a2cddac896e7ab74bdeb2a1419c29f70166))
- Migrate the Consoles tests to their spec by @bwks ([7db902f](https://github.com/bwks/sherpa/commit/7db902f20fb71104fa06756a3159ecb9c649a2d7))
- Draft the Consoles area spec by @bwks ([ad38cf7](https://github.com/bwks/sherpa/commit/ad38cf7f1a91d764897c4a0b5ec61f2a3e07524d))
- Draft the ZTP area spec by @bwks ([488059e](https://github.com/bwks/sherpa/commit/488059e51420622dbf6e81a0020e348aa90000c2))
- Migrate the Accounts and auth tests to their spec by @bwks ([a82b4da](https://github.com/bwks/sherpa/commit/a82b4da7441e475b397ae5edb8d8573a10285d4a))
- Drop the removed ssh field from the Node destructure in db tests by @bwks ([94b4d4c](https://github.com/bwks/sherpa/commit/94b4d4cc9f7b34b8223c4cc8f8a2f0925dcd4fcb))
- Complete the Accounts and auth area spec by @bwks ([d6108ff](https://github.com/bwks/sherpa/commit/d6108fff0eb65fe89753dda46afe0d46389922bf))
- Give the seven unmapped Links and bridges tests a case or delete them by @bwks ([4210615](https://github.com/bwks/sherpa/commit/421061519a1174e26c09146ed8bb052a7c41b88e))
- Migrate the Links and bridges tests to their specs by @bwks ([3d9234b](https://github.com/bwks/sherpa/commit/3d9234be739ebb97b423f507fce85d2015366807))
- Apply the review decisions to the Links and bridges spec draft by @bwks ([fafd934](https://github.com/bwks/sherpa/commit/fafd934244178b1d86e92a40d1760b76b1942578))
- Draft the Links and bridges area spec by @bwks ([31be6c3](https://github.com/bwks/sherpa/commit/31be6c34df29712976d6f8ea822584dcd3884f6b))
- Migrate the Images tests to the Images spec by @bwks ([28da2cd](https://github.com/bwks/sherpa/commit/28da2cdb26da23a96610f10047f96ab922fb71cc))
- Apply the review decisions to the Images spec draft by @bwks ([ceed5d2](https://github.com/bwks/sherpa/commit/ceed5d21c4909ca22b9f3a541442dde4fa16f338))
- Draft the Images area spec by @bwks ([e4c59bd](https://github.com/bwks/sherpa/commit/e4c59bd23cc31c31939b6761bcc07c5a82cb1b75))
- Add vm_start case 011 for clone_method reaching VM nodes by @bwks ([adae9bf](https://github.com/bwks/sherpa/commit/adae9bfd4c7750030a0d03189daae29da4c323a8))
- Migrate the Nodes tests to the Nodes spec by @bwks ([dceaf73](https://github.com/bwks/sherpa/commit/dceaf7312a0f3fd94a306d7ded3ef2cd05018136))
- Split the node down and resume behaviour in the Nodes spec by @bwks ([9f5b22b](https://github.com/bwks/sherpa/commit/9f5b22b1c8aea3c53a085290a934da538018a020))
- Settle the Nodes spec draft's open questions by @bwks ([5de9664](https://github.com/bwks/sherpa/commit/5de966410c2bdbc28661aa4e7a7b4435d8adce4b))
- Revise the Nodes spec draft after review by @bwks ([778f0bf](https://github.com/bwks/sherpa/commit/778f0bf384aba158523de272baf98dcd0fb1626a))
- Draft the Nodes area spec by @bwks ([6a66fac](https://github.com/bwks/sherpa/commit/6a66fac80a198f11ac6304ce072ad958f447b075))
- An admin adding a key to another account is an account_keys case [skip ci] by @bwks ([661f4f6](https://github.com/bwks/sherpa/commit/661f4f68a87b5265ba01c3bbdf84715072c039aa))
- Run the owner login lab test with pytest and a throwaway owner by @bwks ([08dea3a](https://github.com/bwks/sherpa/commit/08dea3a7416cad97606de14b067f0cb4657ad5c8))
- Trim the ssh_access unit cases to what nothing else guards by @bwks ([be82c23](https://github.com/bwks/sherpa/commit/be82c234f8d2d6229265bf2097df32311ed3825f))
- Run the SSH access lab test with pytest by @bwks ([9fa4258](https://github.com/bwks/sherpa/commit/9fa4258ae26c59bb17339ae8e5d4bafe4d1d9d28))
- Migrate the lab lifecycle tests to the behaviour spec by @bwks ([c26920b](https://github.com/bwks/sherpa/commit/c26920bdca49bdae702da2dc1b4e97cf5147ee42))
- Prune the harness and lab runner self-tests by @bwks ([0c7456f](https://github.com/bwks/sherpa/commit/0c7456fbc11716d9b36b2d3ddd56299dc80314e1))
- Second prune of tests that restate the code (shared, agent-bus, db, client, template, topology, Python) by @bwks ([3e9006c](https://github.com/bwks/sherpa/commit/3e9006cdbd45ce819ef4f62811ea3a3dab528ebb))
- Second prune of tests that restate the code (server, container, network, libvirt, iso) by @bwks ([c08a5f1](https://github.com/bwks/sherpa/commit/c08a5f100e7240e9dd589eecd0e60e03339badbf))
- Full-render test of the PAN-OS bootstrap by @bwks ([1833cd3](https://github.com/bwks/sherpa/commit/1833cd3e74674c92c5b3894f7ef4e9d45a2e4db2))
- Delete tests that only restate the code by @bwks ([e0fc84d](https://github.com/bwks/sherpa/commit/e0fc84de2af6db3961229e78ae62950555d93d7c))
- Settle the tests the prune kept as unsure by @bwks ([1beac4f](https://github.com/bwks/sherpa/commit/1beac4f5d5f81afec149b621c2d07c119dc59d03))
- Prune tests that guard no behavior in crates/server, crates/container, crates/network, crates/libvirt and crates/iso by @bwks ([bb559ef](https://github.com/bwks/sherpa/commit/bb559efab963090c930f878ca4430d87cfbf0ebc))
- Prune tests that guard no behavior in crates/shared, crates/agent-bus, crates/db, crates/client, crates/template, crates/topology and tests/ by @bwks ([2e369a2](https://github.com/bwks/sherpa/commit/2e369a2ad9d40d457d183923fbecaf448fc9c5f7))

## [0.7.1] - 2026-11-19

### Upgrade notes

Read "Updating to 0.7.1" on the documentation site's update page before updating, and update the CLI and the server together: `sherpa vnc` needs both on 0.7.1.

- **Back up first.** The update runs database migration 36. Back up with `sherpa server backup`.
- **VNC goes through `sherpad`:**
  - a VM's VNC console is a UNIX socket on the server, and nothing listens on ports 5900 to 6999;
  - instead of an `ssh -L` tunnel, run `sherpa vnc <node>` and point your viewer at the address it prints;
  - only the lab's owner can open it, admins included, one session at a time, with `--force` to take over a session of your own.
- **The VNC port is gone** from `sherpa inspect`, the inspect API (`vnc_port`) and the web UI's node page and nodes table.
- **Nodes running at the upgrade need a stop and resume, or a redeploy,** before `sherpa vnc` works on them. `sherpad` moves stopped nodes to the socket at startup, and logs how many running nodes are still on a port.
- **Node containers take their node name as hostname.** Every container node's Linux hostname is now its node name, not the container ID, after its next `up` or `redeploy`.
- **New: `sonic_linux` as a container** (`kind = "container"`, `docker-sonic-vs`). Build the image with `sudo` as the SONiC page describes; without it the owner has no root.

### Bug Fixes

- A node container's hostname is its node name by @bwks ([a14c675](https://github.com/bwks/sherpa/commit/a14c6754125753358986c5eeeb4ed1a9a45e360a))

### Features

- Sherpa vnc asks the server before it listens, with ?check=true on the console routes by @bwks ([706eed3](https://github.com/bwks/sherpa/commit/706eed34189a83d7c6f47fb79086b6511a2bd7e4))
- VNC is a UNIX socket only sherpad reaches, and sherpa vnc relays it to a local viewer by @bwks ([e112674](https://github.com/bwks/sherpa/commit/e112674ecadabb7540a664c6d0173fcb75985930))
- Each sonic_linux container makes its own SSH host keys by @bwks ([fe41bac](https://github.com/bwks/sherpa/commit/fe41bacbad7bd2fbecaa61ef9fb398d76005025f))
- Sonic_linux gains a container kind (docker-sonic-vs) by @bwks ([48d5032](https://github.com/bwks/sherpa/commit/48d503211993b911bf15d00b1f19b52728843ba4))

### Miscellaneous

- Guest rule: every wait has a deadline by @bwks ([b23f0e2](https://github.com/bwks/sherpa/commit/b23f0e241bc98c37fa87f5d73aa3093c1f9ced92))

### Testing

- Fix the flaky admin_passwords_are_in_no_log_line by @bwks ([20f9b11](https://github.com/bwks/sherpa/commit/20f9b1158fee8c5825d6ffa66028ad1b8e6a2eed))

## [0.7.0] - 2026-11-18

### Upgrade notes

This is a breaking release. Read "Updating to 0.7.0" on the documentation site's update page before updating, and update the CLI and the server together: a 0.7.0 CLI and an older server, or the other way round, don't work together.

- **Back up first.** The update runs database migrations 25 to 35. Back up with `sherpa server backup`, and keep `/opt/sherpa/.secret/db.key` backed up separately.
- **Set a device password before your next `sherpa up` or `sherpa redeploy`** (`sherpa server user device-password`, or the web UI's Profile page). Both refuse to run without one.
- **You log in to nodes as yourself.** New nodes have no `sherpa` account and no `Everest1953!`. Vendor `admin` and `root` accounts take your device password, hashed where the device takes a hash. Labs built before 0.7.0 keep `sherpa` until a node is redeployed.
- **Edit your manifests:**
  - delete `provision_current_user`;
  - use the renamed models: for example `arista_veos` and `arista_ceos` are now `arista_eos`, `juniper_vsrxv3` is `juniper_srxv3`, `cisco_iosv` is `cisco_ios`, and `generic_vm` is `generic` with `kind = "virtual_machine"`;
  - add `kind` where a model has more than one;
  - move SONiC links off `eth33` to `eth52`;
  - drop `ztp = { method = "tftp" }` from vSRX nodes.
  
  `sherpa validate`, `up`, `resume` and `redeploy` refuse old names, and the message names the new model.
- **Image commands take `--kind`,** replacing `--virtual-machine`, `--container` and `--unikernel`. Image API paths carry the kind, and images hold only their kind's settings.
- **The lab SSH key is gone,** and `.sherpa/ssh/key` is no longer written.
- **Consoles go through `sherpad`:**
  - no SSH hop and no `telnet`, and only the lab's owner can open one;
  - nodes running at the upgrade need a stop and resume, or a redeploy, before their console works.
- **Admins can still see and manage other users' labs, but can't log in to their nodes:**
  - they can't download those labs' files or connect to the nodes, and console and VNC details are hidden;
  - `user create` takes no SSH keys, and adding a key is self only.
- **Keycloak and SurrealDB nodes have their own generated admin,** written to the lab folder for the owner. Existing nodes keep the old password until redeployed.
- **Aruba AOS-CX logs in by key only,** with `admin` locked. **vSRX takes its config from CD-ROM only.** **The lab router's HTTP service** serves only the files of HTTP-booting nodes.
- **The installer and update script create the blank disk images** that USB and disk ZTP need.

### Bug Fixes

- Deleting one kind's image keeps the other kind's file at its version by @bwks ([2b2c9e3](https://github.com/bwks/sherpa/commit/2b2c9e3ae981d2c8f6349c87d1ee3d1b19525b7e))
- Another tag of a container image does not block its delete by @bwks ([502093b](https://github.com/bwks/sherpa/commit/502093bee8177b1f546205da795ddaec4613c56a))
- Juniper_srxv3 takes its config from CD-ROM only by @bwks ([a0c11ed](https://github.com/bwks/sherpa/commit/a0c11edb57ccc377ff812ce399ab244c91348df9))
- SurrealDB nodes log at info, so a /signin password stays out of docker logs by @bwks ([2c03349](https://github.com/bwks/sherpa/commit/2c03349e91e906110f80cfe4c3110d08bf50f70a))
- IOS XE day-0 config stops PnP discovery first by @bwks ([033ff7c](https://github.com/bwks/sherpa/commit/033ff7c38f6caeac22384175c3939b2000d6c650))
- Read overlay bases through libvirt, and refuse old names on the CLI by @bwks ([58c8012](https://github.com/bwks/sherpa/commit/58c801213f3d2afdbd88e8700ae80a9e17953ac4))
- Boot server serves over HTTP only the files of HTTP-booting nodes by @bwks ([0cb79b2](https://github.com/bwks/sherpa/commit/0cb79b211a5570e783a65c658941e0df610c1cde))
- AOS-CX config carries no password; owner by key only, admin locked by @bwks ([d8c1b82](https://github.com/bwks/sherpa/commit/d8c1b82b57cb8632b89ec7d6d44d8eb812631bc7))
- Image.import over RPC no longer refuses the caller's token by @bwks ([f2273b6](https://github.com/bwks/sherpa/commit/f2273b6922af5f8ca85cb815d27be595fdb44d44))
- Create missing blank disks on install and update by @bwks ([d56ae7f](https://github.com/bwks/sherpa/commit/d56ae7f7b651a2a7d29825fa54abc3a7461da651))
- Sonic_linux VMs keep their 32 front-panel ports after ZTP by @bwks ([94607cc](https://github.com/bwks/sherpa/commit/94607cc0ce31c1b42665de74d677483d42a0eaa7))
- Pass Flatcar's Ignition file as a libvirt fwcfg entry by @bwks ([bf3e933](https://github.com/bwks/sherpa/commit/bf3e933e581dc0757c1644fb0c979cd416d9ae74))
- Write rendered node configs 0600 in 0700 folders by @bwks ([7c5bc1f](https://github.com/bwks/sherpa/commit/7c5bc1f3a09e96a6e9985dc2c258f8ce8c9aaaf7))
- Point a hand-linked pull request to where its item is counted by @bwks ([94007d7](https://github.com/bwks/sherpa/commit/94007d73bb99d1eb284a51cd5508c1cd89c3f2c4))
- Host waits on the user only while no task is open; guest clock stops at result by @bwks ([7868466](https://github.com/bwks/sherpa/commit/78684669eb23136fe9f4d1fdc55432796b95b0ba))
- Log the removed-settings path once by @bwks ([68b5efe](https://github.com/bwks/sherpa/commit/68b5efe7ddc562a8eb372a76fb4995e14151f7d2))
- Drop the server's ztp_server setting, run init as sherpa only by @bwks ([18ac70b](https://github.com/bwks/sherpa/commit/18ac70be4f4b67b30920dded251822cee11daa58))
- Keep sherpa.toml and the env files sherpa's alone by @bwks ([e35e087](https://github.com/bwks/sherpa/commit/e35e08707f111fcd4750bd23513c962e97aab7ab))

### CI

- Run every client test on Windows, not a filter that matches nothing by @bwks ([390b946](https://github.com/bwks/sherpa/commit/390b9460df51bf4531db8b650bffb8253f5bd084))

### Documentation

- Consoles go through sherpad over a UNIX socket, with sherpa console on its API [skip ci] by @bwks ([04a2605](https://github.com/bwks/sherpa/commit/04a2605be3d2225f4013db8d160b257a935231fa))
- A container image's delete is blocked only by containers that use its tag [skip ci] by @bwks ([80a6477](https://github.com/bwks/sherpa/commit/80a6477accec79a83eb7f5f8c0f96bc6bffdf636))
- Per-kind image settings, image delete and redeploy by version [skip ci] by @bwks ([5ed74a8](https://github.com/bwks/sherpa/commit/5ed74a823375d5fdefeb40bd9040237ffba1262e))
- Keycloak and SurrealDB get per-node admins, and every readiness path reads the Windows marker [skip ci] by @bwks ([aaf4b8c](https://github.com/bwks/sherpa/commit/aaf4b8cb5ef9aae675692b9e4ee63216a8a48b7a))
- Admins cannot connect to other users' nodes, and Windows readiness waits for Sherpa's sshd config [skip ci] by @bwks ([6a88529](https://github.com/bwks/sherpa/commit/6a88529e8e4af1137651fed3ec75b78e7318cc68))
- AOS-CX logs in by key only, and the boot server serves only HTTP boot files [skip ci] by @bwks ([8469ff7](https://github.com/bwks/sherpa/commit/8469ff74018a1fee5b900a847894740b4d562e5f))
- Node models take a kind, and ModelKind carries what depends on both [skip ci] by @bwks ([9960df2](https://github.com/bwks/sherpa/commit/9960df2c3ce273d34e50d7078328c56634685415))
- The install and update scripts make the blank disks [skip ci] by @bwks ([42a10df](https://github.com/bwks/sherpa/commit/42a10df2554edc51ea9a85d4dbe339b636f9ca59))
- No lab SSH key, and Windows has one enabled login [skip ci] by @bwks ([6932a0f](https://github.com/bwks/sherpa/commit/6932a0fce0bb570df429ffec3f77b708b7efe710))
- Flatcar's Ignition file is a libvirt fwcfg entry, 0600 like every volume [skip ci] by @bwks ([09b93c6](https://github.com/bwks/sherpa/commit/09b93c61be0937becd0c0ab23754bb0a1360d088))
- Nodes get the owner's login with their device password [skip ci] by @bwks ([562be71](https://github.com/bwks/sherpa/commit/562be71f6a5061cc026f005926748a96025783f6))
- Scoped commands while iterating, server constants beside their code [skip ci] by @bwks ([2c3ad90](https://github.com/bwks/sherpa/commit/2c3ad90e7ca71a17bbda07feb4bd07a302932d32))
- The removed ztp_server setting and init's account check [skip ci] by @bwks ([a76ca39](https://github.com/bwks/sherpa/commit/a76ca3940c2e31666cad8611a5afa783e48e9f97))
- Modes of the config, env and log files [skip ci] by @bwks ([7598b54](https://github.com/bwks/sherpa/commit/7598b54673f4c9a656b35f7a73501f9afa91fb98))

### Features

- Serial consoles are UNIX sockets only sherpad reaches, and sherpa console goes through its API by @bwks ([7530805](https://github.com/bwks/sherpa/commit/75308052b4fc641d584ebbe1610c539e5b39780b))
- Node images hold only their kind's settings, and fix image delete and redeploy by @bwks ([a2a2653](https://github.com/bwks/sherpa/commit/a2a265355751b68af1e33c7603628a8d1fc40db9))
- Sherpa up's Nodes table has a Kind column by @bwks ([0385650](https://github.com/bwks/sherpa/commit/0385650e0f58b6ebb50b400e8f39eade657b839f))
- Keycloak and SurrealDB get their own admin per node; the published password is gone by @bwks ([186f509](https://github.com/bwks/sherpa/commit/186f509f74f7f80441edc2ec584581d8417eef22))
- Drop the "v" from every renamed model name by @bwks ([fdcb8f0](https://github.com/bwks/sherpa/commit/fdcb8f02d75b92007b0e0cdb42cee507318ba989))
- Move image folders of renamed models at startup by @bwks ([95dcea1](https://github.com/bwks/sherpa/commit/95dcea1ba0f80780a0344cb769adeee80ffb2290))
- Rename and merge node models, and put the kind in image paths by @bwks ([57b30e1](https://github.com/bwks/sherpa/commit/57b30e18cb48f0ef163f66ff82d199429217fdb0))
- Admins can see other users' labs but not log in to their nodes by @bwks ([fda4eff](https://github.com/bwks/sherpa/commit/fda4eff7841a746d29527181504e69c6d4239067))
- Node models take a kind, and image commands take --kind by @bwks ([0cf4763](https://github.com/bwks/sherpa/commit/0cf476348f96815936f88ad3036d92d6c1c2fb39))
- Remove the per-lab SSH key, and leave the owner as Windows' only login by @bwks ([c95ffbb](https://github.com/bwks/sherpa/commit/c95ffbb64aefcb506e6dee33fd3148b7932c4fbb))
- Nodes get the lab owner's login with their device password by @bwks ([efced9f](https://github.com/bwks/sherpa/commit/efced9f3f0e3907421cd6e903d275039ef05bcdc))
- Per-user device password, sealed and set by its owner only by @bwks ([077e957](https://github.com/bwks/sherpa/commit/077e95719b38de469c96d9fa30c8c52355eb3736))
- Generation sections by pull request, not by work item by @bwks ([6735cbb](https://github.com/bwks/sherpa/commit/6735cbb08d366db3177b8aa4759b46265776965c))

### Miscellaneous

- No slow nested VMs in lab tests, and Windows checks run by the host [skip ci] by @bwks ([95a4f2c](https://github.com/bwks/sherpa/commit/95a4f2ca1e17340e6e1ad11b9a7aebd8f136d33c))
- Cut agent waiting with a bigger build cache and debug dev installs [skip ci] by @bwks ([2407836](https://github.com/bwks/sherpa/commit/24078360ff0b67a2e2135a6c1c6bd6447f9382af))
- Seed every VM model the host has into the dev servers by @bwks ([dc23e2b](https://github.com/bwks/sherpa/commit/dc23e2bfe0c712e2ecfb2a698ed42694f6d73696))
- Seed the vEOS Aboot ISO into the dev servers by @bwks ([3b7cd7f](https://github.com/bwks/sherpa/commit/3b7cd7f38b57d5875188a0127fb1d877c6649492))
- Remove the 0.6.4/0.6.5 startup imports and the import mark by @bwks ([6d9ea38](https://github.com/bwks/sherpa/commit/6d9ea38eec6fddb5379dd1cc09a54b3805fba3b5))
- Log the dev servers in as the lab owner, make sherpa a service account by @bwks ([795cb3e](https://github.com/bwks/sherpa/commit/795cb3e086bc6b45574d3a9520e95cadcf370e35))

### Refactor

- Seal text with the hex crate by @bwks ([3624a30](https://github.com/bwks/sherpa/commit/3624a30b768dbd509847663e1b819eeae904df5c))
- Remove the image ZTP username, password and password auth by @bwks ([655d991](https://github.com/bwks/sherpa/commit/655d991c28ea864db71f2befd1d69ada7c12ea6c))
- Remove dead shared exports, move daemon-only constants by @bwks ([d96e2b1](https://github.com/bwks/sherpa/commit/d96e2b19e68c51880a5068f55c07f7aa019c108d))
- Move server-only constants out of shared::konst by @bwks ([54ad4e0](https://github.com/bwks/sherpa/commit/54ad4e064d489a73c54d4c01d062cba0efdf21dc))

### Testing

- Cover Keycloak login and Vault secret sync in the ha lab by @bwks ([28dea0f](https://github.com/bwks/sherpa/commit/28dea0fac72336027f07d9d4499dfe763b26467b))

## [0.6.5] - 2026-11-15

### Upgrade notes

- **Three database migrations (22, 23, 24).** Back up with `sherpa server backup` before updating, as usual. Keep backing up `/opt/sherpa/.secret/db.key` separately.
- **CPU pins live in a new `cpu_pin` table,** and the database itself refuses a vCPU pin another node holds. Existing pins are copied over as they are; when two labs already share a CPU, sherpad warns at every start until one of them gives it back. Pins are held while a lab is stopped.
- **New error code for held pins.** `up` or `redeploy` asking for host CPUs another node holds is refused with JSON-RPC `-32006`, HTTP `409 CPU_PINS_HELD`, and CLI exit code 75. A redeploy holds the node's old and new pins until it finishes. **The memory refusal code `MEMORY_REFUSED` is renamed `TRY_LATER`;** update any script or client that matches on it.
- **More lab files leave the server's lab folders.** At startup sherpad copies what it needs into the database and then deletes the server's `lab-info.toml`, `sherpa_ssh_config`, `sherpa_known_hosts` and Talos `clusters/<cluster>/cluster.toml`, and the old `<node>/` VM boot folders. `sherpa download` still gives the same files, built from the database. Talos `secrets.toml`, `talosconfig` and `kubeconfig` stay on disk.
- **VM boot files are removed once they are copied into the storage pool,** and are kept in `vm-boot.d/<node>/` while a build runs. The empty `dnsmasq.leases` and unused unikernel certificates are no longer written.
- **A redeploy that changes a node's ZTP method restarts the lab's DHCP/DNS server,** so the new boot options take effect. The lab's DHCP and DNS pause for a few seconds; leases survive. A redeploy that keeps the method restarts nothing.
- **`sherpad init` takes the management prefixes:** `--management-prefix-ipv4` / `SHERPA_MANAGEMENT_PREFIX_IPV4` and `--management-prefix-ipv6` / `SHERPA_MANAGEMENT_PREFIX_IPV6`. They are checked before anything is written, and apply only when `init` writes a new config (or with `--force`); an existing `sherpa.toml` is kept.

### Bug Fixes

- Drop the moved pin fields from the boot server's test node by @bwks ([c5a2c6a](https://github.com/bwks/sherpa/commit/c5a2c6ab94e97680c0c0d9e81c81b140441fe3f9))
- Keep the lab's folders on a redeploy, and restart the boot server when boot options change by @bwks ([c8b8ed7](https://github.com/bwks/sherpa/commit/c8b8ed7cf8e7c0da9e19442e1e2a7b1fa644ed11))
- Hold a redeploying node's old pins, and refuse held pins with their own code by @bwks ([3a4f126](https://github.com/bwks/sherpa/commit/3a4f126196b18e2548e07d65eaeac82ff5becfc4))

### Documentation

- The Talos cluster plan in the database, and the cluster.toml import [skip ci] by @bwks ([42cbe96](https://github.com/bwks/sherpa/commit/42cbe969239fdf3ba3d0d8c9a112674fef940f47))
- VM boot files in vm-boot.d, guarded node folders, and the boot server on redeploy [skip ci] by @bwks ([f9eb97e](https://github.com/bwks/sherpa/commit/f9eb97e750ebbd3332eb3adc1a40a3ae3b2dee6c))
- VM boot files, leases and unikernel certificates leave the lab folder [skip ci] by @bwks ([8e9009e](https://github.com/bwks/sherpa/commit/8e9009e6c66b3c9e914dc0925b17efbf37ddd824))

### Features

- Sherpad init takes the IPv6 management prefix by @bwks ([a94494f](https://github.com/bwks/sherpa/commit/a94494f589c513844783821b0177ae58b292e136))
- Sherpad init takes the management prefix by @bwks ([858ac21](https://github.com/bwks/sherpa/commit/858ac21dfd412b35896aed774e57e7d37a5427a6))
- Hold CPU pins in a cpu_pin table whose trigger enforces the pin rules by @bwks ([5f7a814](https://github.com/bwks/sherpa/commit/5f7a8140fc93615f3ec0f80229908e120e90446f))
- Keep the Talos cluster plan in the database by @bwks ([eec8f34](https://github.com/bwks/sherpa/commit/eec8f3444400a9b4f2e8278ec5848d29535b7842))
- Remove VM boot files after the pool upload, and lab files nothing reads by @bwks ([066cf1b](https://github.com/bwks/sherpa/commit/066cf1bbd703af8c041a4b9cbc48e471bdf61c82))
- Build lab-info.toml and the SSH files from the database by @bwks ([35f0b94](https://github.com/bwks/sherpa/commit/35f0b947f481db78838873eea4827dd5f7534032))

### Miscellaneous

- Give the dev servers a management prefix outside the host's by @bwks ([5deffc6](https://github.com/bwks/sherpa/commit/5deffc6dad451fca3b0240911d479dcfff234429))

## [0.6.4] - 2026-11-15

### Upgrade notes

- **Three database migrations (19, 20, 21).** Back up with `sherpa server backup` before updating, as usual. The database now stores each node's readiness check and every lab's manifest parameters, as the manifest writes them. File contents and resolved `$VAR` values are not stored.
- **New key file: `/opt/sherpa/.secret/db.key`.** sherpad creates it on first start and uses it to encrypt the ZTP server password and image ZTP passwords in the database. **Back it up separately from every `server.backup`.** A database backup can't be decrypted without it, and sherpad won't start with a missing or wrong key. The update script creates `/opt/sherpa/.secret` (0700) if it's missing.
- **Image ZTP passwords are encrypted, and never shown again.** Existing ones are encrypted at startup. `image.show`, the CLI and the admin pages say only whether a password is set; the editor takes a new one, or keeps or removes the stored one.
- **Saved manifests are deleted.** sherpad no longer writes `manifest.toml` in each lab's server folder. Existing copies are imported into the database once at startup, then deleted.
- **Web UI redeploy is refused for some nodes.** Nodes whose definition needs file contents or `$VAR` values the server doesn't keep (`ztp.config`, files, scripts, systemd units, SSH key files, `$VAR` environment variables, provisioners) can only be redeployed with `sherpa redeploy -n <node>`. Every node of a lab created before this update is refused on the web until it has been redeployed once from the CLI.
- **Readiness in labs from before this update.** A custom `ready_check.port` or `ready_check.skip` is used by `resume` and the scanner only after the node is redeployed, or the lab is rebuilt. Until then, VMs are checked on their model's port, and containers and unikernels have no port.
- **New lab IDs use your Sherpa username, not your OS username,** as the web UI already did. Existing labs keep their IDs through `.sherpa/lab-info.toml`.
- **`sherpa console` needs no system `telnet` any more,** and works from remote and Windows clients and from folders made by `sherpa download`, as do `ssh`, `link impair`, `inspect`, `down`, `resume` and `destroy`. `console` now needs a login.
- **Containers honour `ready_check.port`.**

### Bug Fixes

- Sherpa console and ssh from Windows terminals, ~. after Alpine prompts by @bwks ([8c824b6](https://github.com/bwks/sherpa/commit/8c824b66f4dc6af7123228ef044ceba06ee36f0b))

### CI

- Build, lint and test the client on macOS (Apple silicon) by @bwks ([5a811a4](https://github.com/bwks/sherpa/commit/5a811a42337105a908954a11463fc78e3cffc06a))

### Documentation

- Lab identity by lab-info.toml, console and link data from inspect [skip ci] by @bwks ([4741bb0](https://github.com/bwks/sherpa/commit/4741bb019ee19156a9cd2da33f278473e01fc258))
- The server reads lab manifests from the database [skip ci] by @bwks ([c6fef81](https://github.com/bwks/sherpa/commit/c6fef81e5196dc4cf24c525f9acd2dfbc256cd17))

### Features

- Per-lab commands work in a downloaded lab's folder by @bwks ([7698746](https://github.com/bwks/sherpa/commit/7698746c97a4bf5ca33b054500a3aa9829b2aca3))
- Give each node's console address and each link's index in inspect by @bwks ([4dc7b27](https://github.com/bwks/sherpa/commit/4dc7b27a6935ec014acac0aba347e4eb70c218b7))
- Refuse web redeploy of nodes imported from a saved manifest by @bwks ([c2e7e90](https://github.com/bwks/sherpa/commit/c2e7e905886985e52b706d25ad2e436c58c6939d))
- Read the lab's manifest from its stored definition by @bwks ([bf1bbe6](https://github.com/bwks/sherpa/commit/bf1bbe6324e661fc910db7e08d38f57ab785c539))
- Store the manifest as written, never file contents by @bwks ([92a0dfd](https://github.com/bwks/sherpa/commit/92a0dfd4c32d278aacf846b5b1f1f775fb2f0b4b))
- Keep the database key in /opt/sherpa/.secret by @bwks ([99f46e5](https://github.com/bwks/sherpa/commit/99f46e5eb0a24afb40e5635cb71cd8d37cd6a9d2))
- Store node_image.ztp_password sealed, never send it out by @bwks ([75d521e](https://github.com/bwks/sherpa/commit/75d521e310740f138ee1566e35e3905ca22e665e))
- Store every manifest parameter as the lab's definition by @bwks ([9ba5f1b](https://github.com/bwks/sherpa/commit/9ba5f1b67c234ccad85db99c5a6524ee8c1744eb))
- Store each node's ready check; the scanner probes it by @bwks ([5ea786f](https://github.com/bwks/sherpa/commit/5ea786fe2ef3b3e3922247dd21c3afe10d0eeae4))
- Containers honour ready_check.port by @bwks ([53a49ad](https://github.com/bwks/sherpa/commit/53a49ad6ba20f32293390d3b1f93838cbdc635a2))
- Sherpa console on Jato's telnet client, through the server by @bwks ([b8f8168](https://github.com/bwks/sherpa/commit/b8f8168bda3f0bebe82bab578e0f2d339e8b8bc9))

### Miscellaneous

- Jato v0.5.1 by tag by @bwks ([6ab0750](https://github.com/bwks/sherpa/commit/6ab075053ec3b62e960c55c1dfc76ffb7f8ebd44))
- Build one crypto provider, drop ring by @bwks ([4b0bec7](https://github.com/bwks/sherpa/commit/4b0bec76a739f99ca49ad0362de8b719b78fe8d7))

## [0.6.3] - 2026-11-14

### Upgrade notes

- No database migration. Back up with `sherpa server backup` before updating, as usual.
- `sherpa resume` and `sherpa redeploy` now restore P2p link carrier as soon as the nodes start, instead of up to 30 seconds later.
- The agent-bus entries below are for the development tool only and change nothing in the server or CLI.

### Bug Fixes

- Generation review fixes: per-PR freeze, unpriced and moved rows, backoff by @bwks ([89d0e9d](https://github.com/bwks/sherpa/commit/89d0e9da9506fc034a8005d148184e72e4dbb232))
- Cap waiting on the user at 30 minutes, human prompts only by @bwks ([71e0599](https://github.com/bwks/sherpa/commit/71e0599a6fb7b77d6ab28fbca217f350a8245eed))
- Resume and redeploy set P2p carrier at once for the nodes they start by @bwks ([58a6cdc](https://github.com/bwks/sherpa/commit/58a6cdc2c37f0e1e643d2d8a252ce14a7bcda76f))
- Track files/record_lock.rs, anchor the files/ ignore rule by @bwks ([e1c6d2b](https://github.com/bwks/sherpa/commit/e1c6d2bc80356f5e759e476a49dc4af268f44dcc))
- Prepend the new changelog section instead of regenerating by @bwks ([5da327b](https://github.com/bwks/sherpa/commit/5da327b7b09c9014c9c18812d12150334b22f2b1))

### Documentation

- MicroVM sandboxes for agent workloads [skip ci] by @bwks ([915ec4d](https://github.com/bwks/sherpa/commit/915ec4df09cb30f0facb3f94c6ab84ee9cf0fd0e))

### Features

- The host writes the Generation section, with time columns by @bwks ([df7af95](https://github.com/bwks/sherpa/commit/df7af955b3fbda18664aaf5fc43842dc28ed7b01))
- Host usage import, pricing, attribution and time buckets by @bwks ([73c2b72](https://github.com/bwks/sherpa/commit/73c2b7227518ceac6fa430e4343e211b08c20766))
- Work items in the record, ended on every outcome by @bwks ([5006a7c](https://github.com/bwks/sherpa/commit/5006a7c3a1065fb66f9639afcde14577263dddae))
- Record lag in agents, retention split, record feature by @bwks ([246be7e](https://github.com/bwks/sherpa/commit/246be7e12002a2421f91a7e38cd0c8f7c3b5dfbc))

### Miscellaneous

- Move a use out of a test function in guest::run by @bwks ([49ed2cd](https://github.com/bwks/sherpa/commit/49ed2cd27936f68052a85453baa5ddac664c3858))

## [0.6.2] - 2026-11-14

### Upgrade notes

- No database migration. Back up with `sherpa server backup` before updating, as usual.
- P2p links now follow their peer: when one end stops, is paused or is destroyed outside Sherpa, the other end's interface loses carrier, and it comes back when the peer returns. `sherpa down` pauses containers, so their peers see link down until `sherpa resume`.
- New container models `cisco_iol` and `cisco_ioll2`. Build the images with bwks/docker-cisco-iol from your own IOL images, then run `sherpa server image scan --container`.
- Update the `sherpa` CLI on every client along with the server; `inspect` now shows each link's state.

### Bug Fixes

- Turn checksum offload off again on IOL management veths after an outside restart by @bwks ([eab693d](https://github.com/bwks/sherpa/commit/eab693df6ab10b2961d9a5c89d9a73b24d964283))

### Features

- Take a P2p link's carrier down when its peer is down by @bwks ([10838ae](https://github.com/bwks/sherpa/commit/10838ae6fc1f512f2e3e9096360eec5cd702bdf9))
- Add Cisco IOL as a container node by @bwks ([26636cc](https://github.com/bwks/sherpa/commit/26636ccae4684af6f36d31b292d23f2997d15fff))
- Repair P2p links broken outside Sherpa and show link state in inspect by @bwks ([bc34084](https://github.com/bwks/sherpa/commit/bc34084d10eacb1d4ba3769b687c6ad44409a38a))

### Miscellaneous

- Drop issue references from Cargo.toml comments by @bwks ([e9ad021](https://github.com/bwks/sherpa/commit/e9ad021a04a5b7a05fb403f915e441f09528844c))
- Speed up dev builds and tests (#583 R1-R5) by @bwks ([42141b6](https://github.com/bwks/sherpa/commit/42141b6ed3abe34b70ddf9fa6ce33fe8d164cb4c))

### Refactor

- Read the host capabilities with quick-xml and drop roxmltree by @bwks ([aef62b7](https://github.com/bwks/sherpa/commit/aef62b74e44e47b06193d0e8fb1a103fd388ef3b))
- Set a VM link's state with a quick-xml event edit by @bwks ([d7fba06](https://github.com/bwks/sherpa/commit/d7fba06d57aea4f86c9b5e5760face47493ef5e1))
- Rename the cisco_iol_l2 model to cisco_ioll2 by @bwks ([7d206b4](https://github.com/bwks/sherpa/commit/7d206b44319f880597aab8d00bd9ded9c533e3da))

## [0.6.1] - 2026-11-13

### Upgrade notes

- Container nodes now get Docker CPU and memory limits from `cpu.count` and `memory` when the manifest sets them. A container without them stays unlimited. `juniper_cevolved` gets its EVO VM's memory plus 2048 MiB and no CPU quota. Container memory limits now count in memory admission, so a lab that fitted before may be refused with the memory refusal error.
- If Docker can't be reached, admission counts containers as using no memory and logs a warning, instead of failing.
- Database migration 18 resets the unused machine, disk and CD-ROM settings of stored container and unikernel images to the defaults. VM images are unchanged. A 0.6.0 server cannot open the database after this, so take a backup (`sherpa server backup`) before updating.
- Update the `sherpa` CLI on every client along with the server.

### Bug Fixes

- Give container and unikernel images the default machine and disk settings by @bwks ([ac117f5](https://github.com/bwks/sherpa/commit/ac117f543afc8bf428be0c19742559daf49496b4))

### Features

- CPU and memory limits for container nodes, counted in admission by @bwks ([4e3eb5d](https://github.com/bwks/sherpa/commit/4e3eb5d86fa1e67ffc3e45b4db8ed555b1be428a))

### Miscellaneous

- Drop SurrealDB image from testdeps and reword DB key doc by @bwks ([b32ce30](https://github.com/bwks/sherpa/commit/b32ce302aa85dd48e51fc5bfff0aedc748f2c48c))

### Refactor

- Build node models from five base shapes by @bwks ([8775ddf](https://github.com/bwks/sherpa/commit/8775ddfa4131b97e49aa4e5d60ce5758cd1f6e6e))

### Testing

- Remove the node model JSON snapshot by @bwks ([c4dfbe6](https://github.com/bwks/sherpa/commit/c4dfbe6980015a2622ddc95e169a92d87ee75a88))
- Snapshot every node model's JSON byte for byte by @bwks ([22fd3db](https://github.com/bwks/sherpa/commit/22fd3db4f15ee9ced7844de36dc72eb477ae87e4))
## [0.6.0] - 2026-11-13

### Breaking changes: read before updating

0.6.0 is a breaking release. Before you update a server:

1. **Servers older than 0.5.0** must update to v0.5.12 first, with that release's update
   script, which moves their data into the embedded database. 0.6.0 no longer reads the old
   SurrealDB database, and its install and update scripts refuse such a server.
2. **Destroy every lab created before 0.5.15** with the release the server runs now. 0.6.0
   removes the server's shared SSH key, which those labs use to reach their nodes. The update
   script checks first: it names those labs, installs nothing and starts the running release
   again. A 0.6.0 `sherpad` refuses to start while such labs exist. `sherpad check-database`
   runs the same check.
3. **Update every manifest.** Node settings are now grouped: `[nodes.cpu]`, `[nodes.numa]`,
   `[nodes.boot_disk]`, `[nodes.interfaces]`, `[nodes.ztp]`, `[nodes.ssh]`,
   `[nodes.ready_check]`, `[nodes.vm]`, `[nodes.container]` and `[nodes.unikernel]`.
   `[nodes.performance_tuning]` is gone. An old flat key such as `cpu_count` is refused with an
   `unknown field` error that names it, and a setting the node's kind does not take is refused.
   See the [old → new key table](https://docs.sherpalabs.net/manifest/#upgrading-manifests-from-flat-keys).
4. **Recreate long-lived labs.** Labs created before the update keep running, but their saved
   manifests use the old keys, so `sherpa resume` falls back to the default readiness settings.
   Destroy and recreate them with an updated manifest.
5. **Image API JSON is nested by group**, both in `sherpa server --output json image show` and
   `GET /api/v1/images/...`. Update any script that reads image details. See the
   [API reference](https://docs.sherpalabs.net/api-reference/#node-images).
6. **A memory refusal has its own codes**: JSON-RPC `-32005`, HTTP `507 INSUFFICIENT_MEMORY`,
   and `sherpa` exit status 75.

Full upgrade notes: [Updating Sherpa](https://docs.sherpalabs.net/install-update/update/sherpa/#updating-to-060).

### Bug Fixes

- Read impairment percentages as checked f64, with no lint exception by @bwks ([0ffbbd4](https://github.com/bwks/sherpa/commit/0ffbbd4f3e9688a2611521247879b50c55b03179))
- A timed-out Vault init no longer looks initialised outside Sherpa by @bwks ([5061755](https://github.com/bwks/sherpa/commit/50617556eb3e5ca70cedd242819daf81ee6b294b))
- Build on Rust 1.100: clippy map_unwrap_or and unused dependencies by @bwks ([7202bd3](https://github.com/bwks/sherpa/commit/7202bd36ec1b3cb3286f00c7c4da29857297b862))
- Every lab runner keeps a partly created lab's ID by @bwks ([ce45518](https://github.com/bwks/sherpa/commit/ce455186f7be0b58dd9ab2db42bd4db30620b476))
- The P2p containers runner keeps a partly created lab's ID by @bwks ([08717fc](https://github.com/bwks/sherpa/commit/08717fcdbc1f5d15e700a02431c427868c5bbe16))
- A container that exits during up fails its node by @bwks ([462c139](https://github.com/bwks/sherpa/commit/462c139d5db4f38e87dbf726a33de9f1fc75d841))
- A reader reports refused and unanswered pulls by @bwks ([1784088](https://github.com/bwks/sherpa/commit/17840885bc37cf9a727234d944f4a3dffd1ee94a))

### CI

- Check lint exceptions in ebpf-redirect too by @bwks ([0caa79f](https://github.com/bwks/sherpa/commit/0caa79fd1c35bfad77feee2f5da285e19850a95a))
- Refuse new lint exceptions in a pre-commit hook and CI by @bwks ([751fdef](https://github.com/bwks/sherpa/commit/751fdef9994798e10e37016b06764b653cbbb415))

### Documentation

- No code blocks in Rust doc comments by @bwks ([faa394c](https://github.com/bwks/sherpa/commit/faa394cfb8344e0832f48973cbf24d098a2f02f6))

### Features

- Remove the shared server SSH key by @bwks ([e2c9c2b](https://github.com/bwks/sherpa/commit/e2c9c2b655bd922c1918842b44751b175a4db307))
- Refuse pre-0.5.0 servers instead of migrating them by @bwks ([9189dc6](https://github.com/bwks/sherpa/commit/9189dc6adadb5ddcd5f05ee7b120960c5eb2945b))
- A memory refusal has its own error code by @bwks ([7a8b652](https://github.com/bwks/sherpa/commit/7a8b6529e14612f575e33a9433100d9ce13cab26))
- A query bound with the wrong parameter count fails to compile by @bwks ([93739a5](https://github.com/bwks/sherpa/commit/93739a5365f81c813315997989fc9699bf3225f9))
- VM suite reports host OOM kills and retries memory refusals alone by @bwks ([61feea4](https://github.com/bwks/sherpa/commit/61feea430f7e26f1578e05f01502f836bbf9b11a))
- Image scan registers container images from local Docker by @bwks ([3cf96b0](https://github.com/bwks/sherpa/commit/3cf96b0de996158c7dffa95b86015b8b84ff317e))

### Miscellaneous

- Drop the persistence.rs allowlist entry, its exception is gone by @bwks ([e31d424](https://github.com/bwks/sherpa/commit/e31d42489c4b54dec78b292444e4550468207625))

### Refactor

- Nest node settings by group in the image API and the manifest by @bwks ([8025b24](https://github.com/bwks/sherpa/commit/8025b24d807d9e5bc6014511224e0f4b2aa7a1c7))
- Drop the Query doc tests and make Query and Bound crate-private by @bwks ([d529fd5](https://github.com/bwks/sherpa/commit/d529fd5e42bf113d04cfe9187138da6b66556882))
- Group NodeConfig fields into settings structs by @bwks ([e81290a](https://github.com/bwks/sherpa/commit/e81290af735553e342e64a0c2956a54253c71996))
- Let Docker match images for the container scan by @bwks ([c16e9fc](https://github.com/bwks/sherpa/commit/c16e9fce48ad68511c8c2a10a28bdccdf6fdbecb))
## [0.5.35] - 2026-11-12

### Bug Fixes

- Catch the record up past one pull batch by @bwks ([364eeae](https://github.com/bwks/sherpa/commit/364eeaec1a19d7a186e2647aa00299d1028dbfee))

### Refactor

- One render_table with a TableLayout by @bwks ([ca9f659](https://github.com/bwks/sherpa/commit/ca9f659b017dda7af05285da699f1da1b5ce8a49))
- Render every terminal table through one helper by @bwks ([a4b3c79](https://github.com/bwks/sherpa/commit/a4b3c79ab076c8ffc29bcd559e77a7b09bef5203))
## [0.5.34] - 2026-11-11

### Bug Fixes

- Re-attach P2p links after any event that recreates a link end by @bwks ([2c5d07f](https://github.com/bwks/sherpa/commit/2c5d07fa3f57390d8feff74f7db5c662ec48df8a))

### Documentation

- Drop Dioxus frontend from the backlog [skip ci] by @bwks ([cae5adf](https://github.com/bwks/sherpa/commit/cae5adf8080efce00be34200651719cc27ec0885))

### Features

- Keep a host record of every message in Turso by @bwks ([0ddedec](https://github.com/bwks/sherpa/commit/0ddedec2131c77646e97451859107a70819ad2f5))
## [0.5.33] - 2026-11-11

### CI

- Release main as it is, after a version bump PR by @bwks ([e1ee031](https://github.com/bwks/sherpa/commit/e1ee0317624a105b26d26091268f96e37b41060c))
- One workspace version, released by a release PR by @bwks ([02671f6](https://github.com/bwks/sherpa/commit/02671f6497fe21530f0671b2ff92ec11bd49f7eb))

### Refactor

- Templates only render; handlers decide with enums by @bwks ([0983761](https://github.com/bwks/sherpa/commit/09837611092bcc72df2f8e1c73f3198e0c0313e9))
## [0.5.32] - 2026-11-11

### Bug Fixes

- One container image reference from pull to create, checked with Docker by @bwks ([becb3d3](https://github.com/bwks/sherpa/commit/becb3d350c6859a726b7b99f883364982f5bd2b8))

### Documentation

- Observed ZTP-off behaviour of cEOS and cJunosEvolved, zensical for the docs [skip ci] by @bwks ([9db5dee](https://github.com/bwks/sherpa/commit/9db5dee16a235531001b97d91b9604d2017f1b6f))
## [0.5.31] - 2026-11-11

### Bug Fixes

- Report gh's error, not the broken pipe, when it ends without reading the body by @bwks ([8f21944](https://github.com/bwks/sherpa/commit/8f219448b9de1fef87cd406f086667282927a5e1))
## [0.5.30] - 2026-11-11

### Features

- One validated ZTP setting, honoured by containers by @bwks ([df7c0f7](https://github.com/bwks/sherpa/commit/df7c0f76fb119fbdd9f253f907d985a9199cf525))

### Refactor

- Raw strings instead of escaped quotes by @bwks ([cb16864](https://github.com/bwks/sherpa/commit/cb16864e8d9da1c1b919b950a046465b1fbc9e84))
## [0.5.29] - 2026-11-10

### Bug Fixes

- Match Generation markers only on their own lines by @bwks ([66fa12c](https://github.com/bwks/sherpa/commit/66fa12c2bbb587a9c695fead1d407095ceb6e655))

### CI

- Release each version once when two pushes race by @bwks ([279d76f](https://github.com/bwks/sherpa/commit/279d76ffb2385a472d0792e182720b40cb7d04be))

### Features

- Keep the PR Generation section and name agents apart from nodes by @bwks ([76c150c](https://github.com/bwks/sherpa/commit/76c150caab1021a086abc373ebc8d7198148dbd4))

### Miscellaneous

- Point the NixOS references at bwks/nixos-image by @bwks ([20cdd8e](https://github.com/bwks/sherpa/commit/20cdd8e70c4c21e382167c0828a1ee87fff29ba9))
- Move the NixOS image recipe to bwks/nixos-image by @bwks ([0406320](https://github.com/bwks/sherpa/commit/040632015eae13b7045bd790f695ea4547d0e7b6))
## [0.5.28] - 2026-11-10

### Bug Fixes

- Remove a lab's lease entry once nothing holds or waits on it by @bwks ([f8444fa](https://github.com/bwks/sherpa/commit/f8444fa7588bf27b35e9d273bd296880f8091169))

### Documentation

- Record the models and cost behind each pull request [skip ci] by @bwks ([0ecc04d](https://github.com/bwks/sherpa/commit/0ecc04d4d2c2401f2f467a148c66a2947af56a4f))
## [0.5.27] - 2026-11-10

### Bug Fixes

- Refuse a lab ID in use before connecting to libvirt by @bwks ([d3abb23](https://github.com/bwks/sherpa/commit/d3abb237795e76d67cdbaf39e2beab1aa20fe414))

### Features

- An explicit lab lifecycle across up, destroy and clean by @bwks ([076bc17](https://github.com/bwks/sherpa/commit/076bc1731450d6e6b2dde9b9bc66441cba579c39))

### Miscellaneous

- Give the guest agents the host's Claude Code attribution by @bwks ([39b5388](https://github.com/bwks/sherpa/commit/39b53888971697e3c9002b6d9e7d914500dd8109))

### Refactor

- Lab detail offers the download from a handler flag by @bwks ([b28e147](https://github.com/bwks/sherpa/commit/b28e147e78750f1f2303a90dd22fc8c4926d5af8))
- Lab detail offers start and stop from a handler flag by @bwks ([a4c67ec](https://github.com/bwks/sherpa/commit/a4c67ec30e31528841e6a80f2275689a2dfc915d))
- Handlers choose the lab badge, templates only render it by @bwks ([1012dba](https://github.com/bwks/sherpa/commit/1012dba0b96f77c12f4a098c765ea59f216a99e1))
- Lab phase badges decided in Rust, not in templates by @bwks ([553db71](https://github.com/bwks/sherpa/commit/553db7126d6d16666bd23ed2891e8cd4ee640aaf))

### Testing

- Drop the test server without libvirt by @bwks ([3354708](https://github.com/bwks/sherpa/commit/335470816227e42c6f825796e534c89c7165dd0c))
## [0.5.26] - 2026-11-10

### Bug Fixes

- Atomic node image import and one default image per model by @bwks ([6c3df9d](https://github.com/bwks/sherpa/commit/6c3df9d409b12aabe398e53730f7fe4d8c818abc))
## [0.5.25] - 2026-11-10

### Bug Fixes

- Retry the changelog PR merge instead of falling back to auto-merge by @bwks ([f522ee7](https://github.com/bwks/sherpa/commit/f522ee75113efa14723b2207c003fc6c5365fe34))
## [0.5.24] - 2026-11-10

### Features

- Keep the bus seed and Claude token out of the agent environment by @bwks ([f2e30cc](https://github.com/bwks/sherpa/commit/f2e30cce8c36170b616b44310b5433dbb3e8026f))
- An explicit node lifecycle the scanner cannot overwrite by @bwks ([b39537b](https://github.com/bwks/sherpa/commit/b39537b6d03f182af7719bf6182782c92e32551c))

### Miscellaneous

- Install the beautiful-rust Claude Code plugin in dev servers by @bwks ([63dc3ca](https://github.com/bwks/sherpa/commit/63dc3ca5c7fbfe06de0d5b605b8b1a90b5b1c1e7))
## [0.5.23] - 2026-11-10

### Bug Fixes

- Revoke sessions on logout, password change and user deletion by @bwks ([d6d6f4e](https://github.com/bwks/sherpa/commit/d6d6f4ee9edb8ff0063e21e6cbfd0a4d63e98aea))
- Setup.sh can run again on a provisioned server by @bwks ([83cb353](https://github.com/bwks/sherpa/commit/83cb353e651b280ae6d754cbc740abff757a9c31))

### Miscellaneous

- No issue number in the session migration comment by @bwks ([b96f7e4](https://github.com/bwks/sherpa/commit/b96f7e4de12a2ff9a30ad47f6b78258a6c2ddd0a))
## [0.5.20] - 2026-11-10

### Bug Fixes

- The lab create Import tab can submit by @bwks ([10ce83b](https://github.com/bwks/sherpa/commit/10ce83b94049566ef23b474a28a4babaf9c101ee))

### Features

- Read-only GitHub for every task, write token in memory by @bwks ([972fa6f](https://github.com/bwks/sherpa/commit/972fa6ff1abd593f23dfeaff005ae1eaf6ef66f1))

### Miscellaneous

- Two identical dev servers, dev and agent-2 by @bwks ([2cb2372](https://github.com/bwks/sherpa/commit/2cb23723279681579029db0b880988050d9f7a26))
## [0.5.19] - 2026-11-10

### Features

- Numa_memory_mode lets a VM prefer its NUMA node by @bwks ([77b1fda](https://github.com/bwks/sherpa/commit/77b1fdaf157abac1abbd3cad342075ec24ccf85c))
## [0.5.18] - 2026-11-10

### Bug Fixes

- Refuse nodes that do not fit in host memory (behaviour change: up, redeploy and resume now refuse; see [host_memory] in sherpa.toml) by @bwks ([3e81a7a](https://github.com/bwks/sherpa/commit/3e81a7af4b99cc087fc340557c56f9cb0cbf777f))
- Trust the project mise.toml in guest checkouts by @bwks ([006aed2](https://github.com/bwks/sherpa/commit/006aed22835f07b0f4c6d52b5c666735d3367939))

### Refactor

- Overcommit_percent instead of a float ratio by @bwks ([b0176cc](https://github.com/bwks/sherpa/commit/b0176cc56dac9dd0a49a9d97d87c9d5522ba5d55))
- Read the capabilities XML with roxmltree by @bwks ([e227f51](https://github.com/bwks/sherpa/commit/e227f51ac4272ee8a0bee2b4c9f88731715e1be4))

### Testing

- Size the admission test from the server's free guest memory by @bwks ([8671785](https://github.com/bwks/sherpa/commit/86717855b6137459236568db9f8e1ef58450d174))
## [0.5.17] - 2026-11-09

### Bug Fixes

- Run mkdocs on a uv-managed Python 3.15, not system python [skip ci] by @bwks ([8456581](https://github.com/bwks/sherpa/commit/845658105a8aec9c543f5f5fdba8093195cbe361))

### Documentation

- Document implicit state machines and their invalid states [skip ci] by @bwks ([bd98840](https://github.com/bwks/sherpa/commit/bd988402851a2721c1e5ded6db8d98165b1ed335))

### Features

- Tracing spans on I/O and lifecycle functions by @bwks ([a10e988](https://github.com/bwks/sherpa/commit/a10e98861334516c8957eb6efea6a08f9736d856))
- Review hardening and TLS on the bus by @bwks ([f2ed7f7](https://github.com/bwks/sherpa/commit/f2ed7f70d11aef9962ded8dc0342537626725c01))

### Miscellaneous

- Bump version to 0.5.17 by @bwks ([39d8f88](https://github.com/bwks/sherpa/commit/39d8f88133514db8bf8738f413bba9b9e193d04b))
- Run CI on the branch head by @bwks ([3a42523](https://github.com/bwks/sherpa/commit/3a425232512552337dec46c0b3c3fef1958dae24))
- Uv shebangs for the Python scripts, fix verify self-test by @bwks ([dbf913e](https://github.com/bwks/sherpa/commit/dbf913ef062eef1e362a380420d4cc7155b479e3))
- Run all harness Python on uv's Python 3.15 by @bwks ([3bf92ad](https://github.com/bwks/sherpa/commit/3bf92adc7f9fc0327705100b2a9db7d8a3cd9c63))
- Require Python 3.15 for the host-side scripts by @bwks ([c34acbc](https://github.com/bwks/sherpa/commit/c34acbcbfa58f7073574e5d14a3588b9af9f0df0))
- Let uv own Python through pyproject.toml by @bwks ([e3e1428](https://github.com/bwks/sherpa/commit/e3e1428b54b714244d0ba753afdb5f0149fc9413))
- Add uv to mise.toml for Python dependencies by @bwks ([8336f55](https://github.com/bwks/sherpa/commit/8336f55546321bf19957cb829feb77a280e3024e))
- Add a project mise.toml and declare toolchain components by @bwks ([e91e12a](https://github.com/bwks/sherpa/commit/e91e12aac82f5fd18e7f882f27d649d86231ce24))
- Bump version to 0.5.16 by @bwks ([53b4e63](https://github.com/bwks/sherpa/commit/53b4e63933d2b4070f0b8cfdbbedaec4e3ca4750))

### Testing

- An answer refuses --model and --github by @bwks ([5873717](https://github.com/bwks/sherpa/commit/5873717694104f23360c65e9b01d578fc272ee7c))
## [0.5.16] - 2026-11-09

### Bug Fixes

- Make the server SSH key 0600 and tighten existing keys on start by @bwks ([faa2ea3](https://github.com/bwks/sherpa/commit/faa2ea354760e3f15a2482fdc91db05b7d44e8a9))

### Features

- Read lab files from the .sherpa directory by @bwks ([e5f69e2](https://github.com/bwks/sherpa/commit/e5f69e25571bc432066fae5feafe8b86c4107600))

### Miscellaneous

- Group the loose SSH lab files with the other older-client lab files in .gitignore [skip ci] by @bwks ([890207e](https://github.com/bwks/sherpa/commit/890207e56a4c18f5ef128528d50acde20b2f44b9))
## [0.5.15] - 2026-11-08

### Bug Fixes

- Fail and retry on download errors by @bwks ([8afb201](https://github.com/bwks/sherpa/commit/8afb201553eec2393a6928f5432f5a7f2b25baa1))
- Prune logs, private state files, listener journal, safer git by @bwks ([74db2d0](https://github.com/bwks/sherpa/commit/74db2d0af6394bf495d537c916bb80acf5a09992))

### Documentation

- Architecture doc with diagrams [skip ci] by @bwks ([771461e](https://github.com/bwks/sherpa/commit/771461e0db48da23e91708c2097fa0bb0da6b4ba))

### Features

- Keep generated lab files in a .sherpa directory by @bwks ([2e46563](https://github.com/bwks/sherpa/commit/2e465636f24f3b2c92c41f8f0cabbbc60ea6e45b))
- Per-lab SSH keys instead of the shared server key by @bwks ([16fc557](https://github.com/bwks/sherpa/commit/16fc557815f4248508774e03b6b80aeebb18d01b))
- Agents status command with guest heartbeats by @bwks ([c16cf1d](https://github.com/bwks/sherpa/commit/c16cf1d8b49f7cbdd06669b11121dd19cc2eb80e))
- Enroll guest agents automatically, one key each by @bwks ([5f717cb](https://github.com/bwks/sherpa/commit/5f717cbd00df059497fe72ed414740a420602007))
- Worker lab, model per task, shared test key by @bwks ([d761973](https://github.com/bwks/sherpa/commit/d761973290d25481ecb4a9825c3be434280426f8))
- Keep guest state across restarts, one agent per name by @bwks ([8936ae4](https://github.com/bwks/sherpa/commit/8936ae4cf23e2a621a4364fd050bc91c64946115))
- Reuse the prompt cache across tasks, and run guests on Opus 5.5 by @bwks ([776ae6f](https://github.com/bwks/sherpa/commit/776ae6f731d2c8ac4fa4c017dc1a913e94687f78))
- Cost and usage per run and per task by @bwks ([8653162](https://github.com/bwks/sherpa/commit/865316292e9b929b72489d8007a0db775bd9ac6b))
- Find the bus from the lab, not a hard-coded address by @bwks ([fd28a43](https://github.com/bwks/sherpa/commit/fd28a43c97a985933a6b82ebd6a35922d5a32884))
- Cancel a running or queued task by @bwks ([3d54dff](https://github.com/bwks/sherpa/commit/3d54dffc576d85182f109b299b4edfbcb8fd99f9))
- GitHub access only for tasks that are given it by @bwks ([c4fa9b8](https://github.com/bwks/sherpa/commit/c4fa9b82a15962a3ae179e769275d02747621922))
- NKey authentication and per-agent permissions by @bwks ([de0136f](https://github.com/bwks/sherpa/commit/de0136f42366471003ade1dff4751f9474fc6001))
- Skip permission checks in guests and report usage by @bwks ([4124278](https://github.com/bwks/sherpa/commit/412427826e90158afdcb705996de8fe8f6153372))
- NATS message channel between the host agent and guest agents by @bwks ([8c1c830](https://github.com/bwks/sherpa/commit/8c1c830abf2ec61e1b778f680ee38ef8ede26ad9))

### Miscellaneous

- Bump version to 0.5.15 by @bwks ([fd4f642](https://github.com/bwks/sherpa/commit/fd4f642b60adbcb3161f9bd1a1395165ff9f4548))
- Drop the version bump from this PR by @bwks ([ae80a95](https://github.com/bwks/sherpa/commit/ae80a95930c8de6ca1591e38575ca3c7d07a8978))
## [0.5.14] - 2026-11-08

### Features

- Show the lab description in every interface by @bwks ([ee780a7](https://github.com/bwks/sherpa/commit/ee780a79925fc662f199c0d0cac337fbc9ac06e7))
## [0.5.13] - 2026-11-07

### Bug Fixes

- Expect each release's own database directory mode by @bwks ([b11d2ed](https://github.com/bwks/sherpa/commit/b11d2edcca4b57bff5607bfcb51f6500df59d4cf))
- Database directory mode and theme toggle in the test expectations by @bwks ([e208df7](https://github.com/bwks/sherpa/commit/e208df7ced3a67ba5a39aaee51aa2b3748a1ff33))
- Lifecycle bugs from the server review [skip ci] by @bwks ([61d5aeb](https://github.com/bwks/sherpa/commit/61d5aeb61e0f42514c36fa46cd32fa7e97a1ed7b))
- Close the security holes from the server review [skip ci] by @bwks ([3c2ff1d](https://github.com/bwks/sherpa/commit/3c2ff1ded382062cf0556fa57596e3487b79834d))
- Trust, SSH config and config-default fixes from the review [skip ci] by @bwks ([ad897c5](https://github.com/bwks/sherpa/commit/ad897c57d66041e1312ed8dd91bd26c469ac1b01))
- First client clean-up, the fixes [skip ci] by @bwks ([2643cae](https://github.com/bwks/sherpa/commit/2643cae71cd7983ebbb4b15cba32cc991880dfbb))

### Documentation

- The overlay test runs as root by @bwks ([dfc7e43](https://github.com/bwks/sherpa/commit/dfc7e43a80e8d51d4587e9a6a90aadac99443359))

### Miscellaneous

- Bump version to 0.5.13 by @bwks ([552faca](https://github.com/bwks/sherpa/commit/552faca7d2be67cd242b7bc748c4571b0046c416))
- Raw strings instead of escaped quotes across the workspace [skip ci] by @bwks ([b20675a](https://github.com/bwks/sherpa/commit/b20675ac0261c6733d0d6f1ab051fb613c21de4f))
- Whole-path route docs, raw strings over escaped quotes [skip ci] by @bwks ([4233bd9](https://github.com/bwks/sherpa/commit/4233bd974bb7f42439c4c1cb2d451dcc496a366f))
- Hold the version until the crate clean-up is done by @bwks ([4f32f3c](https://github.com/bwks/sherpa/commit/4f32f3c360e550fb2c8fe794684adca6b38c4e1f))

### Refactor

- Hold sherpad to clippy pedantic, split long functions, one test binary [skip ci] by @bwks ([4c9b52b](https://github.com/bwks/sherpa/commit/4c9b52b833d093ebc7978e4a817bdf7dd4f8da03))
- Askama_web templates, dead code and unused deps [skip ci] by @bwks ([cf91b86](https://github.com/bwks/sherpa/commit/cf91b8690f7ed23531f78fbf03f214f9eab10a48))
- Split up and redeploy by stage [skip ci] by @bwks ([0003476](https://github.com/bwks/sherpa/commit/0003476a017ca453cd9b75a5d6d3d12767aa0ccd))
- Format user dates with jiff strftime [skip ci] by @bwks ([3aa37ed](https://github.com/bwks/sherpa/commit/3aa37ed7dc4bea339613a5deedf52af3a2536c65))
- One RPC dispatcher, handlers split by resource [skip ci] by @bwks ([c121dba](https://github.com/bwks/sherpa/commit/c121dbaac3a3238d1fa2075fcf070e13c66666e6))
- Hold the crate to clippy pedantic [skip ci] by @bwks ([d36a49d](https://github.com/bwks/sherpa/commit/d36a49d30c073115a36f46e972f441a3604e1496))
- Check enum values by type, not by rebuilt triggers [skip ci] by @bwks ([2474f9c](https://github.com/bwks/sherpa/commit/2474f9c06ad7f79ce717d031be5e0a8cd7f82490))
- Hold the crate to clippy pedantic, remove the importer [skip ci] by @bwks ([97a65f4](https://github.com/bwks/sherpa/commit/97a65f496df26f39f64de263127f4c87e9f5e6a7))
- Use the Emoji constants in certificate messages [skip ci] by @bwks ([f91f8c6](https://github.com/bwks/sherpa/commit/f91f8c6020bfd254243eb820ba4f1a48cc35ba85))
- Hold the crate to clippy pedantic [skip ci] by @bwks ([508d36c](https://github.com/bwks/sherpa/commit/508d36c67e3bfd025d5f9583c0ca286150dfa242))
- Say a bad file mode is invalid in its context [skip ci] by @bwks ([68eeae5](https://github.com/bwks/sherpa/commit/68eeae5b11afdba41d4ef77aa819c68c679bd20e))
- The mode conversion owns its error message [skip ci] by @bwks ([827d0b4](https://github.com/bwks/sherpa/commit/827d0b4a52859e2fe80fabaf9514213e508c5a33))
- One conversion from octal mode digits to bits [skip ci] by @bwks ([e3eb73a](https://github.com/bwks/sherpa/commit/e3eb73aa2f413819565f29c6eb7baa46f8843912))
- Hold the crate to clippy pedantic [skip ci] by @bwks ([95b19a6](https://github.com/bwks/sherpa/commit/95b19a6fb52cd0f706fb3bc6cac9d5abe498c81d))
- Hold the crate to clippy pedantic [skip ci] by @bwks ([f48a5a9](https://github.com/bwks/sherpa/commit/f48a5a9e3885b7c737ea20e589ad3623165691e5))
- Hold the crate to clippy pedantic [skip ci] by @bwks ([ac3ffc9](https://github.com/bwks/sherpa/commit/ac3ffc925aaaedef489c0e6250056a823f3eda67))
- Hold the crate to clippy pedantic [skip ci] by @bwks ([3210ad5](https://github.com/bwks/sherpa/commit/3210ad585745f83b5661e964805ed36c0a2a726e))
- Hold the crate to clippy pedantic [skip ci] by @bwks ([97cb3fb](https://github.com/bwks/sherpa/commit/97cb3fb31c81b6e3814eea9409713defdc42f266))
- Hold the crate to clippy pedantic by @bwks ([d74c1db](https://github.com/bwks/sherpa/commit/d74c1db337202401967a1d02f5e45af20c2c0a93))

### Testing

- Run the live tailnet test in the VM code suite when given a key by @bwks ([5bc8cb7](https://github.com/bwks/sherpa/commit/5bc8cb7bc05a733c851d82b65297028357ecf044))
- Make the client tests pass on Windows [skip ci] by @bwks ([0ada732](https://github.com/bwks/sherpa/commit/0ada7328d4f6d0c4c80e60fc765e965455bba623))
- Build the VM suite at the same target path every run by @bwks ([b888e25](https://github.com/bwks/sherpa/commit/b888e25d2ce99e286a20ecca7f15e6738d63dc43))
- Cache the VM suite's test build in Redis on the host by @bwks ([d341dd1](https://github.com/bwks/sherpa/commit/d341dd1ca56e4538615b29649cdb0ac79e39c5f2))
- Wait for the test database's health endpoint by @bwks ([d2d3e67](https://github.com/bwks/sherpa/commit/d2d3e674dbc08a386ac053d387a418a209edd481))
- Build the VM suite's tests once and run the executables by @bwks ([5117f31](https://github.com/bwks/sherpa/commit/5117f31b5b9137b30d29fb4709cd7861b1541336))
## [0.5.12] - 2026-11-05

### Features

- Keycloak login and Vault secrets for Talos clusters by @bwks ([6326281](https://github.com/bwks/sherpa/commit/632628170f31533d40650250c86335abab0df463))
## [0.5.11] - 2026-11-05

### Bug Fixes

- Gate the Unix permission check in the Vault credentials test by @bwks ([e98407f](https://github.com/bwks/sherpa/commit/e98407f0cf50fb9481f1d531bc4455c818706ef3))

### Features

- Lab CA certificates, Vault over TLS with init and unseal, Keycloak by @bwks ([b347dd8](https://github.com/bwks/sherpa/commit/b347dd8985764318ab40ac2979b7fc37acf6bd87))

### Refactor

- Drop wrapper functions in the Vault and lab CA code by @bwks ([462aa5d](https://github.com/bwks/sherpa/commit/462aa5d0ef97b830cf8365556bbb049974129e96))
## [0.5.10] - 2026-11-05

### Features

- Cilium CNI for Sherpa-built Talos clusters by @bwks ([5551038](https://github.com/bwks/sherpa/commit/555103844d4019b01fc2ca0a389ed7790d2a8a90))
## [0.5.9] - 2026-11-05

### CI

- Keep the coverage job within the runner's disk by @bwks ([e1507dd](https://github.com/bwks/sherpa/commit/e1507dd23a47688b744e4fe97994e79956005612))

### Features

- Juniper_cevolved container node model by @bwks ([f0b7a55](https://github.com/bwks/sherpa/commit/f0b7a5596058b1c7774e39a115f303b8329695d8))
## [0.5.8] - 2026-11-04

### Bug Fixes

- Fixes for srlinux, vsrx, iosv by @bwks ([afc7999](https://github.com/bwks/sherpa/commit/afc7999432d6841d173c16e65433b6a0fe4540ed))
## [0.5.7] - 2026-11-04

### Features

- Owner accounts on network devices, Windows and generic VMs by @bwks ([45357aa](https://github.com/bwks/sherpa/commit/45357aa02549dcbb8d98798f0e19e41964230742))

### Miscellaneous

- Bump version to 0.5.7 by @bwks ([c5842eb](https://github.com/bwks/sherpa/commit/c5842eb5f7949b0502bbbe9f0558aa242a4a9e38))
## [0.5.6] - 2026-11-03

### Features

- Record where a lab was started from by @bwks ([910d17c](https://github.com/bwks/sherpa/commit/910d17caffa8f66e3390dfea5980cbe5d444fe70))
- Per-node hardware watchdog in the manifest by @bwks ([94cace9](https://github.com/bwks/sherpa/commit/94cace9db5492ad169517a7e6278dd7c366b5d69))

### Miscellaneous

- Bump version to 0.5.6 by @bwks ([77b0c41](https://github.com/bwks/sherpa/commit/77b0c410d72d46d2ffbd8c416ad666c33693b5e8))
## [0.5.5] - 2026-11-03

### Bug Fixes

- Commit the schema and query SQL files by @bwks ([fa9c4aa](https://github.com/bwks/sherpa/commit/fa9c4aa7effdebca3244de206cc311253695d11b))

### CI

- Cache Rust builds in the PR workflow by @bwks ([d5f077a](https://github.com/bwks/sherpa/commit/d5f077a6ad9c9446ba09d250f588db258d395490))
- Skip PR checks on the release bot's changelog PR by @bwks ([d59a003](https://github.com/bwks/sherpa/commit/d59a0031cd72323d5ebac9f02e16cba2ee0ab3c5))

### Features

- Check SQL files against the schema at build time by @bwks ([49b027b](https://github.com/bwks/sherpa/commit/49b027bdff2e05f59fddc9253f75ad841c4df79c))

### Miscellaneous

- Bump version to 0.5.5 by @bwks ([a3fc27a](https://github.com/bwks/sherpa/commit/a3fc27a2e8000004ea5e7920420091d3d31f5535))

### Refactor

- Move every table's queries to checked SQL files by @bwks ([421d620](https://github.com/bwks/sherpa/commit/421d62081778c67ecbe6823b5cb6959af48591b9))
## [0.5.4] - 2026-11-03

### Bug Fixes

- Remove the watchdog from VM domains by @bwks ([c0c4f7b](https://github.com/bwks/sherpa/commit/c0c4f7b76ce5c203144b387dddd13c1eeaef21c5))
- Default data interface counts for CSR1000v and IOSvL2 by @bwks ([73ea9f1](https://github.com/bwks/sherpa/commit/73ea9f12ced4f35c53a80ebabdbf769787a326cc))
## [0.5.3] - 2026-11-03

### Documentation

- Record the Talos lab test in the ISO writer notes [skip ci] by @bwks ([64ac064](https://github.com/bwks/sherpa/commit/64ac064f7b455773f291b4483a3fc67a91b92a06))
- Document the ISO writer in depth [skip ci] by @bwks ([e716066](https://github.com/bwks/sherpa/commit/e716066c0c604e8b1cec2794d7f096c4fda4586f))

### Features

- Build ZTP ISOs with a Rust ISO 9660 writer by @bwks ([434ae91](https://github.com/bwks/sherpa/commit/434ae918a3d721ed715cdd195e98408ae12ca046))

### Refactor

- Move the ISO writer into its own iso crate by @bwks ([9beabc9](https://github.com/bwks/sherpa/commit/9beabc91dfc1fd3963f905974e8bf723c01ce345))
- Keep the ISO writer constants in its module by @bwks ([ced4e24](https://github.com/bwks/sherpa/commit/ced4e2478477a9d689a7f1ec80d3b8302f717663))
## [0.5.2] - 2026-11-02

### Features

- NixOS lab nodes by @bwks ([e8c08ee](https://github.com/bwks/sherpa/commit/e8c08ee4b06687b422109edd65abf5cfe87bb446))
## [0.5.1] - 2026-11-02

### Bug Fixes

- Read sherpa.env only through systemd by @bwks ([6348c36](https://github.com/bwks/sherpa/commit/6348c362ac57fc7aef5a2a20f7d307ea016dd5d1))
## [0.5.0] - 2026-11-02

### Documentation

- How to work on the dev server by @bwks ([13c2787](https://github.com/bwks/sherpa/commit/13c2787c084695aa597e0d8c0397c815ef9ea7d3))

### Features

- Embed the database in sherpad with Turso by @bwks ([c2a404a](https://github.com/bwks/sherpa/commit/c2a404afdcec1a68f6ca5e8ada6ce156b43f08e1))

### Miscellaneous

- Remove leftover SurrealDB references by @bwks ([88a1e29](https://github.com/bwks/sherpa/commit/88a1e2971b7233ae065d6cdb842281221c5149d9))

### Testing

- Allow pre-0.5.0 database settings after an upgrade by @bwks ([f65af90](https://github.com/bwks/sherpa/commit/f65af9099935ae57e95bdc0e37caf231782a4b3d))
- Install the dev server's tools with mise [skip ci] by @bwks ([118bc52](https://github.com/bwks/sherpa/commit/118bc52fcd46ae65d8a6155d6e80b444952e3bf3))
## [0.4.18] - 2026-11-01

### Features

- Unattended sherpad init and sherpa login by @bwks ([ee11212](https://github.com/bwks/sherpa/commit/ee11212997912d0e93c61f00bcb6b2707d76aa6f))
- Set transparent hugepages to madvise by @bwks ([2048891](https://github.com/bwks/sherpa/commit/20488914f38f46184cbe9065afbc6937c11876aa))

### Testing

- Add the Sherpa dev server environment by @bwks ([1b43540](https://github.com/bwks/sherpa/commit/1b435402b50a7b800b3c1f28078d2a51662f8728))
## [0.4.17] - 2026-11-01

### Features

- Add performance tuning for virtual machine nodes by @bwks ([7201458](https://github.com/bwks/sherpa/commit/72014584fbb4f145280922a33efc5652fe0ca859))
## [0.4.16] - 2026-10-31

### Bug Fixes

- Let cEOS save its startup-config by @bwks ([e903896](https://github.com/bwks/sherpa/commit/e90389689d22ede81f4f2949b7b4bd29decb794f))

### Miscellaneous

- Bump version to 0.4.16 by @bwks ([0825c25](https://github.com/bwks/sherpa/commit/0825c2552df60cd3b1db8bef24758742b2101f87))
## [0.4.15] - 2026-10-31

### Bug Fixes

- Keep destroying a lab when libvirt setup fails by @bwks ([45be319](https://github.com/bwks/sherpa/commit/45be319afced479fb30171c551ad8c5fa201f53f))

### Miscellaneous

- Bump version to 0.4.15 by @bwks ([b51af32](https://github.com/bwks/sherpa/commit/b51af321d1aceff0295d6cfeec5b00f3076332de))
## [0.4.14] - 2026-10-31

### Bug Fixes

- Turn STP off on the management bridge, retry FRR boot apk by @bwks ([9e45d04](https://github.com/bwks/sherpa/commit/9e45d042ddae38bf80c4d45d505cdbbc7ee95728))

### Features

- Make every link a P2p eBPF link by @bwks ([34d9990](https://github.com/bwks/sherpa/commit/34d999088a0316c89a18e33f84c7174fe1784a10))

### Miscellaneous

- Bump version to 0.4.14 by @bwks ([15fdf78](https://github.com/bwks/sherpa/commit/15fdf78b8dd1cc09476e13be1fb4f99d7ec375b9))
## [0.4.13] - 2026-10-31

### Bug Fixes

- Start containers with skip_ready_check during sherpa up by @bwks ([1a4df3a](https://github.com/bwks/sherpa/commit/1a4df3a1b6803298d1ad932043737d0732c94d79))

### Miscellaneous

- Bump version to 0.4.13 by @bwks ([1783528](https://github.com/bwks/sherpa/commit/17835280b4c3627a780ad8202dada2326cf63ba9))
## [0.4.12] - 2026-10-31

### Bug Fixes

- Create P2p container interfaces from the host, with no command in the image by @bwks ([c3c5a68](https://github.com/bwks/sherpa/commit/c3c5a68c87a255b1b03463f6dd7705cb416733f5))

### Miscellaneous

- Bump version to 0.4.12 by @bwks ([6e78371](https://github.com/bwks/sherpa/commit/6e78371a9f17724aaea17fbd7134c9aba3f49b73))
## [0.4.11] - 2026-10-31

### Bug Fixes

- Exit non-zero when the server reports a failure by @bwks ([a3bdc6e](https://github.com/bwks/sherpa/commit/a3bdc6e8bef87342cfed1d6421b2eab5c2bfe5da))

### Miscellaneous

- Bump version to 0.4.11 by @bwks ([5fbf8f0](https://github.com/bwks/sherpa/commit/5fbf8f0081f3ba1a729f1508ebca9ef62397d5ce))
## [0.4.10] - 2026-10-31

### Bug Fixes

- Attach P2p redirects as TC filters, not TCX by @bwks ([005e6ca](https://github.com/bwks/sherpa/commit/005e6cad954f4b820433b0f3712f50e823f683bb))
- Connect containers in private bridges by @bwks ([42e2c14](https://github.com/bwks/sherpa/commit/42e2c14700a42ff60a8aa5cb7e90dc810bd6b871))

### Miscellaneous

- Bump version to 0.4.10 by @bwks ([ffbecf4](https://github.com/bwks/sherpa/commit/ffbecf4408b8d6d22934429263a8799396d30f85))

### Testing

- Skip the renamed live tailnet test [skip ci] by @bwks ([1242f76](https://github.com/bwks/sherpa/commit/1242f76f7c4a0b184b377ab6c28cfc0d32a1349d))
## [0.4.9] - 2026-10-30

### Features

- Enable the full Hyper-V enlightenment set for Windows by @bwks ([6926015](https://github.com/bwks/sherpa/commit/6926015b16e742442a7393e0cf8e2e4aedc2a181))

### Miscellaneous

- Bump version to 0.4.9 by @bwks ([2787096](https://github.com/bwks/sherpa/commit/2787096a7438d7d636d8e14a94594108e994b8b9))
## [0.4.8] - 2026-10-30

### Bug Fixes

- Run scripts on shells without a login option by @bwks ([3dbaa9d](https://github.com/bwks/sherpa/commit/3dbaa9dda26f3faa138166ed6aa5623fc8f55a2a))

### Features

- Provision SSH nodes concurrently by @bwks ([cfe6338](https://github.com/bwks/sherpa/commit/cfe63380c19cef3f1525a1aac210ae7fffb88315))

### Miscellaneous

- Use the jato v0.4.3 release tag by @bwks ([8232c28](https://github.com/bwks/sherpa/commit/8232c280eb9bc8b641f692e47b56efcc40e39e8c))
- Bump version to 0.4.8 by @bwks ([ac5cf12](https://github.com/bwks/sherpa/commit/ac5cf128a823c2962d2003ef5cf340d806038228))
## [0.4.7] - 2026-10-28

### Bug Fixes

- Run ssh provisioner scripts in a login shell by @bwks ([ae5c296](https://github.com/bwks/sherpa/commit/ae5c296c98f9ac2e3b22c8dcbc5131ec3dfe40ba))

### Miscellaneous

- Bump version to 0.4.7 by @bwks ([3e168bf](https://github.com/bwks/sherpa/commit/3e168bf453371dc05ca2b140e5045fe045fa0cc9))
## [0.4.6] - 2026-10-28

### Bug Fixes

- Resolve $NAME values in env files from the client by @bwks ([7ce899b](https://github.com/bwks/sherpa/commit/7ce899bcbde12f39979b682166d7da752c2eaffe))

### Miscellaneous

- Bump version to 0.4.6 by @bwks ([cc9a02d](https://github.com/bwks/sherpa/commit/cc9a02ddea97ca4d7db83ee4ef98b32699f726bb))
## [0.4.5] - 2026-10-28

### Bug Fixes

- Run commands on the main thread again by @bwks ([49abd6e](https://github.com/bwks/sherpa/commit/49abd6e4d613ce6751b9abb8f57f7beed0cbced9))

### Miscellaneous

- Bump version to 0.4.5 by @bwks ([295ecb8](https://github.com/bwks/sherpa/commit/295ecb88679b19d044737b04a1d338546383650b))
## [0.4.4] - 2026-10-28

### Features

- Record lab node host keys and check them strictly by @bwks ([8b7edda](https://github.com/bwks/sherpa/commit/8b7edda9e004e0d6bfc7b7c43701934b2fd6b311))

### Miscellaneous

- Bump version to 0.4.4 by @bwks ([338771b](https://github.com/bwks/sherpa/commit/338771b9b75ded4393b47c6ba56ae0da846e4f9f))
## [0.4.3] - 2026-10-27

### Bug Fixes

- Fail at once for a node missing from the lab SSH config by @bwks ([da2ab3f](https://github.com/bwks/sherpa/commit/da2ab3f01147e42727faf85a75ef6229977eca62))
- Run commands on a thread with an 8 MiB stack by @bwks ([421a4f2](https://github.com/bwks/sherpa/commit/421a4f27f3a13dec581db4ce3b3fa08c802c100a))

### Features

- Run SSH provisioners through Jato instead of ssh and scp by @bwks ([241bfb0](https://github.com/bwks/sherpa/commit/241bfb0af0643d7c5857cebcc58206e152f66a90))
- Ask for a key passphrase or password as ssh does by @bwks ([8da91d9](https://github.com/bwks/sherpa/commit/8da91d9bfbf918dd46632a746479fa10cf39aa24))
- Run sherpa ssh through Jato instead of the system ssh by @bwks ([7f3511e](https://github.com/bwks/sherpa/commit/7f3511ed59b5325265df25e14cb20a8862246a75))

### Miscellaneous

- Bump version to 0.4.3 by @bwks ([8581ff3](https://github.com/bwks/sherpa/commit/8581ff39c97f70721c20613193befd53e0f5b662))
- Pin Jato to its v0.4.0 release by @bwks ([548480b](https://github.com/bwks/sherpa/commit/548480b3a45298d797c6bc00172813d0b6c6e5a1))
- Update Jato to its release-v0.4.0 branch head by @bwks ([7148dfc](https://github.com/bwks/sherpa/commit/7148dfc4281f4a377618578b94da96e7e25a2998))

### Refactor

- Use Jato's terminal prompts and interactive shell by @bwks ([8d62fb4](https://github.com/bwks/sherpa/commit/8d62fb47b3a304f431c90b03c8d5a7a0f9546af0))

### Testing

- Log in to VM guests with Jato instead of the system ssh by @bwks ([be47218](https://github.com/bwks/sherpa/commit/be47218b161d522782ae8d5e219243f56753187a))
## [0.4.2] - 2026-10-27

### Features

- Confirm an SSH server answers before a VM counts as ready by @bwks ([97859c2](https://github.com/bwks/sherpa/commit/97859c26c4e309d2b926b3252cbe7938735329cc))

### Miscellaneous

- Bump version to 0.4.2 by @bwks ([e88561c](https://github.com/bwks/sherpa/commit/e88561c4b3b3cbd0f22996751bdd02ac73f4a1ec))
## [0.4.1] - 2026-10-27

### Bug Fixes

- Make node.key and private text files readable only by admins by @bwks ([e2f3ae9](https://github.com/bwks/sherpa/commit/e2f3ae99ffb11c04ae4ee4b401c8b6e166947b08))

### Miscellaneous

- Bump version to 0.4.1 by @bwks ([01a0b02](https://github.com/bwks/sherpa/commit/01a0b02663f6e5e9e077ebd9bd7cf267844e35ba))
## [0.4.0] - 2026-10-25

### Features

- Log the gateway out on down and destroy, enroll it again on resume by @bwks ([1657206](https://github.com/bwks/sherpa/commit/1657206b8ce3dd3db9eb852568aedaafa7ea2b61))

### Miscellaneous

- Bump version to 0.4.0 by @bwks ([04f5d57](https://github.com/bwks/sherpa/commit/04f5d579f5bacbd0503531d3fdbcc1d6dcd344b0))
## [0.3.99] - 2026-10-25

### Bug Fixes

- Give redeploy owner test users SSH keys by @bwks ([3cbaae8](https://github.com/bwks/sherpa/commit/3cbaae8e91d7824f4a6ca21ba0755449f3a4c4f8))

### Features

- Store node CPU, memory and a fixed VNC port in the database by @bwks ([67002bf](https://github.com/bwks/sherpa/commit/67002bfea36e4e3fbe2062a3ac3657dbcd35412f))

### Miscellaneous

- Bump version to 0.3.99 by @bwks ([d5a70cf](https://github.com/bwks/sherpa/commit/d5a70cf267e7aff5f87128d4eeb728eec5653f88))

### Testing

- Run test environment VMs with 16 vCPUs and 32 GB by @bwks ([880f2ba](https://github.com/bwks/sherpa/commit/880f2ba967eec1c44ed0024cec846a1841b2a429))
## [0.3.98] - 2026-10-25

### Bug Fixes

- Start containers whose image has no ip command by @bwks ([3c504bb](https://github.com/bwks/sherpa/commit/3c504bb829d25d9fb7aca15b7668e70cabc01abe))

### Features

- Container provisioner for secret files by @bwks ([497a88c](https://github.com/bwks/sherpa/commit/497a88c8b16679cdced500a5afcc82fdd73af6c2))
- Personal accounts on FreeBSD and OpenBSD, with each OS's admin tools by @bwks ([b83d8a6](https://github.com/bwks/sherpa/commit/b83d8a6660e59f2298988f69b01f5776b6a2850c))

### Miscellaneous

- Bump version to 0.3.98 by @bwks ([0c7f186](https://github.com/bwks/sherpa/commit/0c7f186ab164b16f48c8867921c81d96fcac3a0a))
## [0.3.97] - 2026-10-25

### Bug Fixes

- Build the client tests on Windows by @bwks ([636448c](https://github.com/bwks/sherpa/commit/636448c9ab5ed681845cbbf2bfb8f9198f777a24))
- Resolve text_files when redeploying a node by @bwks ([dc6fc74](https://github.com/bwks/sherpa/commit/dc6fc743636d2f5874f085a9b956767f88635881))

### Features

- Add client-side SSH provisioners for node secrets by @bwks ([333bb2f](https://github.com/bwks/sherpa/commit/333bb2fb797fbb0bb5397df5309e944e35c80627))

### Miscellaneous

- Bump version to 0.3.97 by @bwks ([dd45e42](https://github.com/bwks/sherpa/commit/dd45e421bec65995c2461201c72db2819b940d07))
## [0.3.96] - 2026-10-25

### Bug Fixes

- Keep lab data readable only by sherpa, admins and QEMU by @bwks ([cba2e48](https://github.com/bwks/sherpa/commit/cba2e48595e2206906022f18968ca8125681f60d))

### Documentation

- Document guest provisioning in its own architecture doc [skip ci] by @bwks ([76a453d](https://github.com/bwks/sherpa/commit/76a453d313f8d04e46fdae8d8e39134e31a937bb))

### Miscellaneous

- Bump version to 0.3.96 by @bwks ([f268f2c](https://github.com/bwks/sherpa/commit/f268f2cd82f3c659f2e51f3b5db2b2331c56c8d4))
## [0.3.95] - 2026-10-25

### Bug Fixes

- Stage guest files and use each OS's native tools by @bwks ([ef56b96](https://github.com/bwks/sherpa/commit/ef56b9671d3d39d5a3624f767f8a5601de764d9c))
- Defer text files and run user scripts as the guest account by @bwks ([b305ca8](https://github.com/bwks/sherpa/commit/b305ca8c28384b1ac67ed1e215e8021f241b9301))

### Documentation

- Prefer local branches over worktrees [skip ci] by @bwks ([515e0c5](https://github.com/bwks/sherpa/commit/515e0c58c6e301324da0c89fa2a3da72bc82ea60))

### Features

- Show node names as <name>.<lab-id> in node tables by @bwks ([622bb07](https://github.com/bwks/sherpa/commit/622bb07c76b6b4aec396031e72a2ad088efd9485))

### Miscellaneous

- Bump version to 0.3.95 by @bwks ([52476ff](https://github.com/bwks/sherpa/commit/52476ff1742211d90fc6efa304f942896da8bd97))
## [0.3.94] - 2026-10-18

### Features

- Node Peak icon and Soda Pop as the only web UI theme [skip ci] by @bwks ([289c565](https://github.com/bwks/sherpa/commit/289c56566a2b69ef779b8aa905faf4a583b24166))

### Miscellaneous

- Bump crate versions to 0.3.94 by @bwks ([8a81f9d](https://github.com/bwks/sherpa/commit/8a81f9ddb4b1b9e182b918c5cb775c7a1ce1678f))

### Refactor

- Write manifests with serde instead of toml_edit by @bwks ([24be342](https://github.com/bwks/sherpa/commit/24be342a1777dbd42dcfd75b59fe8dcac94db60c))
## [0.3.93] - 2026-10-18

### Bug Fixes

- Reject manifest management addresses by @bwks ([30f27bc](https://github.com/bwks/sherpa/commit/30f27bcdca799d867d1d43e15a93d0dea6888e31))

### Features

- Require SSH keys to start labs; CLI key management by @bwks ([2b9a85c](https://github.com/bwks/sherpa/commit/2b9a85c2b175d4c6ab2415285195f53eba0fde6b))
- Protected built-in admin account by @bwks ([8590da7](https://github.com/bwks/sherpa/commit/8590da7c5abc60d14a96239a78b47866006781c8))
- Guest-safe, case-insensitive server usernames by @bwks ([211bd25](https://github.com/bwks/sherpa/commit/211bd257725a38a27e2768778591866eed0a6897))

### Miscellaneous

- Bump crate versions to 0.3.93 by @bwks ([298912c](https://github.com/bwks/sherpa/commit/298912c749065dc16f8bec22cb1764d7cf455a33))
- Upgrade tabled to 0.22 to drop proc-macro-error2 by @bwks ([599cbd8](https://github.com/bwks/sherpa/commit/599cbd8813d031681262a4a722114c4b59edc81d))

### Refactor

- Dissolve the validate crate into owning crates by @bwks ([04a0ff1](https://github.com/bwks/sherpa/commit/04a0ff1f4470a503359ddcc9920aadb5a203eea9))
## [0.3.92] - 2026-10-18

### Bug Fixes

- Keep lab operations safe across client disconnects; stop them on request by @bwks ([83184bc](https://github.com/bwks/sherpa/commit/83184bc44b86373db6d01b34fbc89a68abe43a10))

### Miscellaneous

- Bump crate versions to 0.3.92 by @bwks ([7c2c906](https://github.com/bwks/sherpa/commit/7c2c90694c3668ee2ec5b68b99705fb80ee39480))
## [0.3.91] - 2026-10-18

### Bug Fixes

- Stop orphaned lab operations, unblock HA clusters, shut down cleanly by @bwks ([415ee49](https://github.com/bwks/sherpa/commit/415ee49b53d2f079fcf311b5137ecb51666875ae))

### Documentation

- Talos architecture, investigation and test spec [skip ci] by @bwks ([fd93809](https://github.com/bwks/sherpa/commit/fd93809fe9c3db02757864450257a7fbedb363c6))

### Features

- Define Talos clusters in a talos_clusters manifest section by @bwks ([1cfd8a3](https://github.com/bwks/sherpa/commit/1cfd8a3116f97d46cd4ba6f52728049239a88763))
- Split lab management addresses into fixed blocks by @bwks ([292db21](https://github.com/bwks/sherpa/commit/292db21e9891bb87f341401b7d2ea8ca508b9731))
- Look up the Talos vanilla schematic from the Image Factory by @bwks ([4a7b028](https://github.com/bwks/sherpa/commit/4a7b028fa812a5510e7228f886c1296dca8e6c26))
- Build Talos Kubernetes clusters during lab up by @bwks ([d12148c](https://github.com/bwks/sherpa/commit/d12148c587cbaf2de6ea2e24e894cc9964926369))
- Generate Talos cluster secrets and machine configs by @bwks ([de83bbd](https://github.com/bwks/sherpa/commit/de83bbd890b46863fc3378739b8bbb2ec78f8b37))
- Add the talos_linux node model by @bwks ([fab1499](https://github.com/bwks/sherpa/commit/fab1499ba64cf189062e470f5ccaa6aa0c997fa5))

### Miscellaneous

- Ignore local HANDOVER.md session notes [skip ci] by @bwks ([af4ae8f](https://github.com/bwks/sherpa/commit/af4ae8f0960366fce5ca97158a198bbcd9da9cf9))
- Bump crate versions to 0.3.91 by @bwks ([a4fab03](https://github.com/bwks/sherpa/commit/a4fab037b77033fd234309eaee811eda4fb43fab))
- Updaet agenet instructions by @bwks ([5275cb8](https://github.com/bwks/sherpa/commit/5275cb88c4a2537b3ff0ab1df720ee39bf3d7dfa))

### Refactor

- Declare consts and statics directly under use statements by @bwks ([5563aae](https://github.com/bwks/sherpa/commit/5563aaebe12f49f3d3d053351244d3fc1a14383d))
- Move Talos lab integration out of the module file by @bwks ([0aa2f46](https://github.com/bwks/sherpa/commit/0aa2f46ac0771b1ab00e7dd029248f08f0b8129a))
- Remove secret file wrapper functions in the client by @bwks ([c15e7dc](https://github.com/bwks/sherpa/commit/c15e7dcb4fd35a25d09ba45cc24e1905a07ff45e))

### Testing

- Drive Talos clusters end to end through the sherpa CLI by @bwks ([79c2b51](https://github.com/bwks/sherpa/commit/79c2b5134a7a099137fa725574a6e169ac64110f))
- Add an end-to-end Talos cluster integration test by @bwks ([6851349](https://github.com/bwks/sherpa/commit/6851349108c0f8b567d172cc96c8834fb3cebf0d))
## [0.3.90] - 2026-10-17

### Bug Fixes

- Refuse to delete users who own labs, on every transport by @bwks ([43127e8](https://github.com/bwks/sherpa/commit/43127e8062d92fe921ee5b53108b2cd47933d448))
- Enforce lab authorization in services from a database-backed identity by @bwks ([9202373](https://github.com/bwks/sherpa/commit/9202373b8e9baf3fa33128867cc528ccd24ecf31))
- Write guest cloud-init documents as JSON by @bwks ([84371db](https://github.com/bwks/sherpa/commit/84371db6865d8f6145fce32d82c13c7df801ad51))

### Miscellaneous

- Bump crate versions to 0.3.90 by @bwks ([65833ab](https://github.com/bwks/sherpa/commit/65833abe8b554a09d562eff59ef7ca70546c7ae0))
- Move test tooling, specs and environments under tests/ by @bwks ([a968509](https://github.com/bwks/sherpa/commit/a968509d37e5c3dce8b7ad06d0ce795f6adda1cd))
## [0.3.89] - 2026-10-17

### Bug Fixes

- Reserve lab subnets in the database and wait for readiness on resume by @bwks ([76dc926](https://github.com/bwks/sherpa/commit/76dc9263fe92dcbe7745ed783bef6b5bedf85c9c))

### Miscellaneous

- Bump version to v0.3.89 by @bwks ([5bb12b0](https://github.com/bwks/sherpa/commit/5bb12b01e40a9b0bfff2632e9bee1c3abf29b48c))
- Setup vm tests by @bwks ([44a56cb](https://github.com/bwks/sherpa/commit/44a56cbd0778816cbbcadf46d04b1636101c8795))
- Remove ansible, pyats and nornir config management support by @bwks ([4e0f169](https://github.com/bwks/sherpa/commit/4e0f169faf0aac1b37d1d39e7c14d9b40b687720))

### Testing

- Test updates by @bwks ([9c9e1c7](https://github.com/bwks/sherpa/commit/9c9e1c713913766eb8dec495d3d6f6de1c8e6ace))
## [0.3.88] - 2026-10-14

### Bug Fixes

- Remove production expect() calls and avoidable unsafe, bump to v0.3.88 by @bwks ([e1e0181](https://github.com/bwks/sherpa/commit/e1e0181ae87830912555a82e0a0ae668307cd0c9))

### Documentation

- Add docs/investigations and move the Juniper vSRX notes there [skip ci] by @bwks ([c4c86e5](https://github.com/bwks/sherpa/commit/c4c86e5919e14a7db44326f06c8fc7c899a94dab))
- Apply prompt audit fixes to AGENTS.md and project skills [skip ci] by @bwks ([d028dc5](https://github.com/bwks/sherpa/commit/d028dc5bc041a864c05b7845b1610301b55f0b2b))
- Clean up AGENTS.md [skip ci] by @bwks ([a19d3e0](https://github.com/bwks/sherpa/commit/a19d3e02059eab1fc4777b16a1f6648befc3684f))
- Remove UNIKERNEL-IMAGES.md, now covered by sherpa-docs [skip ci] by @bwks ([cdd7aa5](https://github.com/bwks/sherpa/commit/cdd7aa5c8c06bd2d8ade08682d2bab9a781aa1d7))
- Remove README-IPV6.md, now covered by sherpa-docs [skip ci] by @bwks ([7daed2a](https://github.com/bwks/sherpa/commit/7daed2a0e0f60c8892503f876f0410d9d8828948))

### Miscellaneous

- Restore test code that used unsafe env var changes by @bwks ([814d161](https://github.com/bwks/sherpa/commit/814d161b3b52938f85f3b0ea04d0b685e55851e5))
- Align .agents skills with .claude skills [skip ci] by @bwks ([2f97e47](https://github.com/bwks/sherpa/commit/2f97e47f38194a11cc89ad9d9b373e74dfb6f6ab))
## [0.3.87] - 2026-10-13

### Documentation

- Remove CURRENT_USER.md, now covered by sherpa-docs [skip ci] by @bwks ([b0b56b6](https://github.com/bwks/sherpa/commit/b0b56b6d3cfc1fa96c9cac4f629ae024f271d4d6))
- Remove MANIFEST.md, now covered by sherpa-docs [skip ci] by @bwks ([f48efdf](https://github.com/bwks/sherpa/commit/f48efdf7a9fbf9b9b94258636642966ce1a3fcef))
- Use a placeholder password in the API login example [skip ci] by @bwks ([d7d42ff](https://github.com/bwks/sherpa/commit/d7d42ff5938cb49af07ec9a68999380843c783b5))
- Add docs/architecture for application architecture [skip ci] by @bwks ([820b27c](https://github.com/bwks/sherpa/commit/820b27c1a5642f7c797fafb14b83cc818df55f09))

### Miscellaneous

- Bump to v0.3.87 and point Tailscale warnings at the docs site by @bwks ([0d69059](https://github.com/bwks/sherpa/commit/0d69059a2c36182e23f4382b4aa3a6640d3ee5a3))
- Remove stale documentation and unreferenced scripts by @bwks ([324a232](https://github.com/bwks/sherpa/commit/324a232911b92e9881546ec33c7846afb5cc1a52))
## [0.3.86] - 2026-10-13

### Features

- Add optional lab descriptions to manifests by @bwks ([178bc2a](https://github.com/bwks/sherpa/commit/178bc2a52b60350d01bc7e4addac6c5a8a8fbc26))
## [0.3.85] - 2026-10-11

### Bug Fixes

- Wrap Tailscale status output within 80 columns by @bwks ([ea17c15](https://github.com/bwks/sherpa/commit/ea17c155535f3826cadcb1978a8ac918c5ffb989))
## [0.3.84] - 2026-10-11

### Features

- Provision lab owner accounts in Linux VMs by @bwks ([03a9cc0](https://github.com/bwks/sherpa/commit/03a9cc0c894b48e497ea3a938b854e57d8ee25ea))
## [0.3.83] - 2026-10-11

### Features

- Provision VM boot disks with QCOW2 overlays by @bwks ([3b05975](https://github.com/bwks/sherpa/commit/3b05975777f344168dc965840d852b9b21ca0d9f))
## [0.3.82] - 2026-10-10

### Features

- Add Omarchy Linux cloud-init VM support by @bwks ([dcf60b0](https://github.com/bwks/sherpa/commit/dcf60b0ec10b4625474eb0fa6fd5eab9dc04115a))
## [0.3.81] - 2026-10-10

### Features

- Simplify web UI themes and default to Soda Pop by @bwks ([1b0f079](https://github.com/bwks/sherpa/commit/1b0f079b5cb27ba48c98304365fa3cc833ab66b5))
## [0.3.80] - 2026-10-03

### Bug Fixes

- Use GitHub App for changelog PRs [skip ci] by @bwks ([711e3ba](https://github.com/bwks/sherpa/commit/711e3ba4ae1d03eab9fd2a5ae91395d3ffc32b8d))

### Documentation

- Record release-test baseline cleanup [skip ci] by @bwks ([5c28fa6](https://github.com/bwks/sherpa/commit/5c28fa6c0c31494d36a7ebd53ca8cc16bb702098))

### Miscellaneous

- E2e tests by @bwks ([b1a4545](https://github.com/bwks/sherpa/commit/b1a454559f2ed36a035eb2f57577b53dfaafbaab))
- Sherpa install/uninstall testing by @bwks ([cba3c37](https://github.com/bwks/sherpa/commit/cba3c377c8863a677d8cc42ff0abc8a378ec982e))

### Testing

- Verify release cleanup and failure handling in VMs by @bwks ([2070f3e](https://github.com/bwks/sherpa/commit/2070f3ee77d36dc8c74f39a1c6d4a5eaeb4a22af))
## [0.3.79] - 2026-10-03

### Features

- Add configurable per-lab Tailscale gateways by @bwks ([e43719b](https://github.com/bwks/sherpa/commit/e43719b3a0076bcf43be10b2bd65f18a6045a35b))

### Miscellaneous

- Bump all crates to v0.3.79 by @bwks ([723bfb8](https://github.com/bwks/sherpa/commit/723bfb8fa7e96c7aa8d92675998def29efed95a1))
## [0.3.78] - 2026-08-19

### Bug Fixes

- Render admin image errors with Askama by @bwks ([f59fd1d](https://github.com/bwks/sherpa/commit/f59fd1d564a6cf42b561f418067b1d032c318a22))

### Miscellaneous

- Consolidate workspace dependencies by @bwks ([c8f4038](https://github.com/bwks/sherpa/commit/c8f40386132df17147e4fa1fa1f2ce51dcadf7e1))
## [0.3.77] - 2026-08-19

### Bug Fixes

- Recover from stale session cookies by @bwks ([a7a4c03](https://github.com/bwks/sherpa/commit/a7a4c03fb3dfaa222cbd88307279fb06a8d3169c))

### Miscellaneous

- Bump workspace version to 0.3.77 by @bwks ([fb280f6](https://github.com/bwks/sherpa/commit/fb280f6a1643538e4d434fd7cfb39db4fd21cfde))
## [0.3.76] - 2026-08-18

### Bug Fixes

- Gate Unix-only anyhow import by @bwks ([84ab2ff](https://github.com/bwks/sherpa/commit/84ab2ff2452e2e4bbda5cfdff7abd3f83acdd79e))
- Secure SSH private keys on Windows by @bwks ([84f1987](https://github.com/bwks/sherpa/commit/84f1987cfa62df3339a6eddad6ca1bd6203259cf))

### Miscellaneous

- Bump workspace version to 0.3.76 by @bwks ([787427f](https://github.com/bwks/sherpa/commit/787427fdb7e42eef92e5160b5ffb2938dc393f5b))
## [0.3.75] - 2026-08-18

### CI

- Run clippy and coverage in parallel by @bwks ([abe7214](https://github.com/bwks/sherpa/commit/abe7214fa711992e30fbebc699c956cda3b21dca))

### Features

- Infrahub node by @bwks ([0af6fe7](https://github.com/bwks/sherpa/commit/0af6fe7123efb8ca1890e707f5f025089f374870))

### Miscellaneous

- Obey clippy by @bwks ([73aaebf](https://github.com/bwks/sherpa/commit/73aaebf07916b5f235fad9a1a459790b6c9259ce))

### Refactor

- Isolate surrealdb in database crate by @bwks ([eb26206](https://github.com/bwks/sherpa/commit/eb262064d165bb7ac6d4cd8733e5e4dcecd823c9))
## [0.3.74] - 2026-07-01

### Documentation

- Updating docs and PRD for work items by @bwks ([52dfd20](https://github.com/bwks/sherpa/commit/52dfd20bf86b257a2c3d789c6c24d862d46d9022))

### Features

- Disable transport preferred on cisco console/vty lines by @bwks ([369e20b](https://github.com/bwks/sherpa/commit/369e20b150564fdfbdc28be014c202a7eb145caa))

### Miscellaneous

- Version bump by @bwks ([91cb83b](https://github.com/bwks/sherpa/commit/91cb83be57cb80d095431c96f0fdd49727097e0d))
- Attach claude model to skills by @bwks ([2c27409](https://github.com/bwks/sherpa/commit/2c27409431cb9f1e2170047a94fbc0c9bad7cc86))
## [0.3.73] - 2026-04-25

### Features

- Clean up stale ssh configs by @claude ([0ef48f3](https://github.com/bwks/sherpa/commit/0ef48f35c210c54645c899578f742b7441487ab7))

### Miscellaneous

- Add shared pi skills by @bwks ([d12c1fc](https://github.com/bwks/sherpa/commit/d12c1fc24a59259b70b2b44039db68f8cb2188b1))
- Bump crate versions to 0.3.73 by @bwks ([3cae09d](https://github.com/bwks/sherpa/commit/3cae09dd53f7abc8fc2587cb7f273d04a88d0a9d))
- Compile optimizations by @claude ([5293f88](https://github.com/bwks/sherpa/commit/5293f8802a4bd2b347165bff0b7cdd88ab649d2b))
- Compile optimizations by @claude ([93621f3](https://github.com/bwks/sherpa/commit/93621f37c4a03c57ed329ba35833ae31f00f99c9))
## [0.3.72] - 2026-04-25

### Documentation

- Unikernels by @claude ([11c2908](https://github.com/bwks/sherpa/commit/11c290838a56f65896b176f4b3d85909c9eeb614))

### Features

- Data interface count for nodes in manifest by @claude ([4d9f432](https://github.com/bwks/sherpa/commit/4d9f4324f80d7c9ddead44b2695bade46b06609b))

### Miscellaneous

- Bump crate versions to 0.3.72 by @claude ([b95c658](https://github.com/bwks/sherpa/commit/b95c658c7c9d22ad0961f3179b4a5ce60f8450f9))
## [0.3.71] - 2026-04-13

### Features

- Clone unikraft ELF per-lab and allow zero data interfaces by @claude ([03962a5](https://github.com/bwks/sherpa/commit/03962a58f942f71c594024e22a2fcee4155b4eb2))

### Miscellaneous

- Version bump 0.3.70 → 0.3.71 by @claude ([4a51487](https://github.com/bwks/sherpa/commit/4a5148770cc08cbd74dcc0993fdd02cc1e70a64e))
- Integration test manifest by @bwks ([609d379](https://github.com/bwks/sherpa/commit/609d379df307571cf3b9ae5de8e1d92b4b30d0be))
## [0.3.70] - 2026-04-13

### Bug Fixes

- Use unique namespaces in seed admin user tests by @claude ([bc7bffd](https://github.com/bwks/sherpa/commit/bc7bffd419062225b55e90e0e76ab5564ccfa8d9))

### Miscellaneous

- Adopt cargo-nextest and add dev/testdeps script by @claude ([f1dcbbb](https://github.com/bwks/sherpa/commit/f1dcbbb396dc124c4eb4da14c5ea5ff6f194495d))
- Version bump 0.3.69 → 0.3.70 by @claude ([6343c09](https://github.com/bwks/sherpa/commit/6343c09f4867da7f6fd45b31b77b70b238173ea0))
- Add gh-branch, gh-commit, and gh-push skills by @claude ([50592fd](https://github.com/bwks/sherpa/commit/50592fdc9644f25875c00a1a8b8e92c206694ef5))
- Remove code examples from docstrings by @claude ([4941ff1](https://github.com/bwks/sherpa/commit/4941ff103df200a5a2e4237a2d6604fe2622ee2d))

### Testing

- Integration test runs by @bwks ([53fa3d2](https://github.com/bwks/sherpa/commit/53fa3d28f9b01b96a2a1760ca557f6016af31bc5))
## [0.3.69] - 2026-04-12

### Features

- Unikernel support by @bwks ([93681ea](https://github.com/bwks/sherpa/commit/93681ea5021b17b0ca5c43ca294ecf7cb2f66ca7))

### Miscellaneous

- Version bump by @bwks ([7444875](https://github.com/bwks/sherpa/commit/7444875dec1e72961ea6937086cd1230e5f1bf6d))
## [0.3.68] - 2026-04-11

### Miscellaneous

- Version bump by @bwks ([d2774d6](https://github.com/bwks/sherpa/commit/d2774d62ee0a6b348863c011d04f4647edd1ab8d))

### Testing

- Duplicate lab action test by @bwks ([4c12d5f](https://github.com/bwks/sherpa/commit/4c12d5f7d5b794cef1e3a5843795c63e135d53e1))
## [0.3.67] - 2026-04-10

### Bug Fixes

- Concurrent lab operation detection by @bwks ([30bea68](https://github.com/bwks/sherpa/commit/30bea68bb8fa6e2521974ee2869f7416d07c1c78))

### Miscellaneous

- Version bump by @bwks ([5b5c6f5](https://github.com/bwks/sherpa/commit/5b5c6f542d45bb7373bf7d47fcd819b7f1e3c963))

### Testing

- Duplicate lab action test by @bwks ([4105de9](https://github.com/bwks/sherpa/commit/4105de9efe787bbba67ead7877d60769a1e88c87))
- Duplicate lab action test by @bwks ([bb11e9f](https://github.com/bwks/sherpa/commit/bb11e9f7049482a65de825c7696bba0766546f22))
## [0.3.66] - 2026-04-09

### Features

- Sodapop theme by @bwks ([5ee0d13](https://github.com/bwks/sherpa/commit/5ee0d134aa1e5878c022513519c4ec4cfa08923d))

### Miscellaneous

- Version bump by @bwks ([a3fc297](https://github.com/bwks/sherpa/commit/a3fc29754a57ffe7cabe021c88177e5773e5462e))
- Theme dropdown ordering by @bwks ([fe484bf](https://github.com/bwks/sherpa/commit/fe484bf25ff68bd76c272f9f4e243a110a5e55df))
## [0.3.65] - 2026-04-08

### Features

- Nats container by @bwks ([86b6f68](https://github.com/bwks/sherpa/commit/86b6f685cc25fe5bd33be6eb2c6bb408215b1f4e))
- Forgejo container by @bwks ([a882edb](https://github.com/bwks/sherpa/commit/a882edb3207b40d15174e43be3aa7e96a0a42a20))
- Nats container by @bwks ([b2fa1bb](https://github.com/bwks/sherpa/commit/b2fa1bbc5545b738656171f7c3a0aa6eed01818b))

### Miscellaneous

- Version bump by @bwks ([8ecb0b5](https://github.com/bwks/sherpa/commit/8ecb0b5b5c424704f717a2b7445f1eda4cbf1e23))
## [0.3.64] - 2026-04-08

### Features

- Lab download by @bwks ([84033a3](https://github.com/bwks/sherpa/commit/84033a34f2c5e95170ee562ad1c3c298d40235cb))

### Miscellaneous

- Version bump by @bwks ([5056d97](https://github.com/bwks/sherpa/commit/5056d9735d1c5bd25cd42196bd831d36b362768a))
## [0.3.63] - 2026-04-06

### Bug Fixes

- Console available before up completes by @bwks ([8726d8a](https://github.com/bwks/sherpa/commit/8726d8ae2092e0219d6e91c5fba8250a61f6cefb))
- Api docs route by @bwks ([4b0c43c](https://github.com/bwks/sherpa/commit/4b0c43cfc47886273de58a803d0b02e4aa663b65))

### Miscellaneous

- Version bump by @bwks ([de43daf](https://github.com/bwks/sherpa/commit/de43daf3f528d0da4c1dc62d98b9fd4307070580))
## [0.3.62] - 2026-04-06

### Miscellaneous

- Version bump by @bwks ([e2579e9](https://github.com/bwks/sherpa/commit/e2579e99b7182b9c93d65130f2bce60d9e248f7f))
## [0.3.61] - 2026-04-06

### Bug Fixes

- Lab templates by @bwks ([e623a8d](https://github.com/bwks/sherpa/commit/e623a8d2d009b30ccdaf387170d9628e6cc391f6))
- Dark mode flash by @bwks ([e7da437](https://github.com/bwks/sherpa/commit/e7da437d2bba20dce9fcbd0ed1f3879b5420ebab))
- Graceful shutdown fix by @bwks ([fe80198](https://github.com/bwks/sherpa/commit/fe80198cd0742fb4baa61653f4b533da9e07925a))

### Features

- Lab state tracking by @bwks ([48b5d2f](https://github.com/bwks/sherpa/commit/48b5d2f0b65f9e42cfa69fdf47a25f4b7d41b057))

### Miscellaneous

- Version bump by @bwks ([d14c8a1](https://github.com/bwks/sherpa/commit/d14c8a1986fdcfdfd0eb45d67cd82e0dba2139ef))
- Version bump by @bwks ([128fe73](https://github.com/bwks/sherpa/commit/128fe7383a05b46054f619e23a8190dac06cade4))
## [0.3.60] - 2026-04-06

### Bug Fixes

- Name saved manifest as .json by @bwks ([881825c](https://github.com/bwks/sherpa/commit/881825ce76c94faf1f74830262163588abcb815e))

### Documentation

- Use Rust LSP server by @bwks ([1e701d9](https://github.com/bwks/sherpa/commit/1e701d97e9c6b2aab4c4b50057d0fc82f8ac4cbe))

### Features

- Jobs page by @bwks ([5a7222b](https://github.com/bwks/sherpa/commit/5a7222ba86c8d60ec04290d152c2a90b1218b389))
- Client/server version comparison check by @bwks ([a21e30b](https://github.com/bwks/sherpa/commit/a21e30b120d8b3ce5f2f92a292c2d8cf58da2f8f))

### Miscellaneous

- Version bump by @bwks ([497b61a](https://github.com/bwks/sherpa/commit/497b61a1db5ff184fe072136539313f586f6a23e))
- Version bump by @bwks ([4cd3bff](https://github.com/bwks/sherpa/commit/4cd3bff25451706eb684f5d8c43073a09b5e8438))
## [0.3.58] - 2026-04-05

### Features

- Status scanner service by @bwks in [#224](https://github.com/bwks/sherpa/pull/224) ([e54c8d1](https://github.com/bwks/sherpa/commit/e54c8d1351020958f16f9507c9718b85601a4f84))
- Scanner service by @bwks ([ab56eb1](https://github.com/bwks/sherpa/commit/ab56eb1c07d70bdf3093e20d13e61545780e17fd))

### Miscellaneous

- Version bump by @bwks ([b11f165](https://github.com/bwks/sherpa/commit/b11f165f380f6fa7b7913f62f810770e50f42032))
## [0.3.57] - 2026-04-05

### Features

- Node detail page by @bwks ([60e3e1e](https://github.com/bwks/sherpa/commit/60e3e1e8516df22d4d3386a9111887d7ef76147a))
- Node redeploy by @bwks ([2cc5975](https://github.com/bwks/sherpa/commit/2cc597533811a1778a15717a8d29fae2a2b0cfaf))
- Node stop/start by @bwks ([5f6eb9d](https://github.com/bwks/sherpa/commit/5f6eb9da603f4564f92e91a41b69a46a8c33b9ef))
- Lab actions by @bwks ([2f7c7bc](https://github.com/bwks/sherpa/commit/2f7c7bc35b00dc71977fd17e128db329c7d6e37a))

### Miscellaneous

- Update buttons to use common settings by @bwks ([7fb6626](https://github.com/bwks/sherpa/commit/7fb66261f41754e0506be231101026318e0c3ae7))
- Update project file by @bwks ([de8923a](https://github.com/bwks/sherpa/commit/de8923ab93d59f5387b521985200c16376ad4b55))
- Add version bump skill by @bwks ([8100527](https://github.com/bwks/sherpa/commit/810052779a54977c5a52d0fe497e973b9ceb8ec2))
- Version bump by @bwks ([e389dca](https://github.com/bwks/sherpa/commit/e389dca9d615db00af682b2ac4a8ec437fd7fec5))
## [0.3.56] - 2026-04-05

### Features

- Version bump by @bwks ([5de19b9](https://github.com/bwks/sherpa/commit/5de19b9e26d9e09c79b2b574e4f2caa362d20c55))
- Dashboards by @bwks ([16ba40f](https://github.com/bwks/sherpa/commit/16ba40fc507f65d5dc80ee50323092bb75779b76))
## [0.3.55] - 2026-04-05

### Documentation

- Agent instructions by @bwks ([75f0bdf](https://github.com/bwks/sherpa/commit/75f0bdf923ac15f43c88769e6d9408d9c4618483))

### Features

- Image scan tool by @bwks ([fdfb923](https://github.com/bwks/sherpa/commit/fdfb923864ea84bc9ef77e94859ef05df7a16049))
- Clean lab by @bwks ([0be8d0e](https://github.com/bwks/sherpa/commit/0be8d0e670ad69a8783f7feee90635416fbe3aff))

### Miscellaneous

- Admin routes by @bwks ([22c212c](https://github.com/bwks/sherpa/commit/22c212c1d422b5b7a0fbc071b4fc2b4827244f93))
- Version bump by @bwks ([853c150](https://github.com/bwks/sherpa/commit/853c1501565daffea09314953befaf465e4d248b))
- Version bump by @bwks ([ef52250](https://github.com/bwks/sherpa/commit/ef5225094aeb848b9a0eff94993a04852eb16ee3))
- Rename node-images to images by @bwks ([cc3cead](https://github.com/bwks/sherpa/commit/cc3cead959bb4ca01d1e5a1fdd31ccf1a0c1d06c))
## [0.3.54] - 2026-04-05

### Features

- Lab create via web-ui by @bwks ([9104c56](https://github.com/bwks/sherpa/commit/9104c565a3bcdc4235535943c8eec7acf45a60cd))
- Create lab web-ui by @bwks ([bd18543](https://github.com/bwks/sherpa/commit/bd18543289a66ab57b666c5dfeb1592dc55466ec))

### Miscellaneous

- Update tasks by @bwks ([476d1ba](https://github.com/bwks/sherpa/commit/476d1ba156243d4ca9824ae7c2efdc49b19fe53e))
- Version bump by @bwks ([e968fe7](https://github.com/bwks/sherpa/commit/e968fe7044664f82497735552218cd15f21c7eb8))
- Qc skill to run formating, clippy and tests by @bwks ([e9afe12](https://github.com/bwks/sherpa/commit/e9afe124a7f0d90ca75f81c7e6d6bd0d1f6ac825))
- Qc skill to run formating, clippy and tests by @bwks ([dcdbc32](https://github.com/bwks/sherpa/commit/dcdbc3257d5b0b103bfd2d4a44f8a3b30913b67d))
- Fix imports by @bwks ([5437164](https://github.com/bwks/sherpa/commit/5437164d5088872006f635999e3b96298ca0fd65))
## [0.3.53] - 2026-04-05

### Features

- Favicon colour change. by @bwks ([73fac4e](https://github.com/bwks/sherpa/commit/73fac4efc33b52f6fc90e6a63c458b98badc0bbd))

### Miscellaneous

- Version bump by @bwks ([6ef5525](https://github.com/bwks/sherpa/commit/6ef55259f98ad1eab015d2fd6fd227c44c161b67))
## [0.3.52] - 2026-04-05

### Features

- Web based image upload by @bwks ([af26588](https://github.com/bwks/sherpa/commit/af265883db83d5852bcfc22d60f49939063ea11f))
- Image upload by @bwks ([023fee0](https://github.com/bwks/sherpa/commit/023fee0fde7d23d02ea21bdf809fc7b6c5b6d674))
- Favicon by @bwks ([33fc67f](https://github.com/bwks/sherpa/commit/33fc67f6b297cb6b5563e5793ea3300dc456d324))
- Web-ui themes by @bwks ([aafb770](https://github.com/bwks/sherpa/commit/aafb770842a2796f4225ce7d49e928083025421b))

### Miscellaneous

- Chore version bump by @bwks ([071e2ad](https://github.com/bwks/sherpa/commit/071e2ad6ded2cf660a03d04c76c2c44dd2bad140))
- Version bump by @bwks ([29c6741](https://github.com/bwks/sherpa/commit/29c6741b446478c477317cb4014ca112ac6098f0))
## [0.3.50] - 2026-04-04

### Features

- Web-ui updates by @bwks ([ff846f4](https://github.com/bwks/sherpa/commit/ff846f4477298d9747a4cc74a927a157e8605d6a))

### Miscellaneous

- Version bump by @bwks ([127c074](https://github.com/bwks/sherpa/commit/127c0749ccec8af5a53c01861b56cbe72eca509c))
## [0.3.49] - 2026-04-04

### Bug Fixes

- Resolve 6 installer bugs identified in test spec review by @claude ([f697e05](https://github.com/bwks/sherpa/commit/f697e0597b2b8573b492fba3acfdb4b27f9503fe))

### Documentation

- Update project tasks by @bwks ([8972092](https://github.com/bwks/sherpa/commit/8972092c01613ba8dcee0da4cd406b1e1f71db0a))

### Miscellaneous

- Version bump by @bwks ([1de988b](https://github.com/bwks/sherpa/commit/1de988b8cce3a6b271487797320869549f9fe79f))
## [0.3.48] - 2026-04-04

### Features

- Kali linux node by @bwks ([df3cf37](https://github.com/bwks/sherpa/commit/df3cf3744b890a760cdbfe6dbf910bad2d514e3f))
- Kali linux node by @bwks ([9798220](https://github.com/bwks/sherpa/commit/97982202b34f41a9d88b5a818f588e7106576220))

### Miscellaneous

- Obey clippy by @bwks ([732b059](https://github.com/bwks/sherpa/commit/732b059a9e4112bf6123b91a513983bcc8c1221b))
- Version bump by @bwks ([78fdfa5](https://github.com/bwks/sherpa/commit/78fdfa56080e4f686c0b3b29b25bf92b145322f4))

### Testing

- Additional tests by @bwks ([29a0436](https://github.com/bwks/sherpa/commit/29a0436ebe96e7c316d3931c0422c73159136a57))
## [0.3.47] - 2026-04-04

### Miscellaneous

- Update actions by @bwks ([e071d54](https://github.com/bwks/sherpa/commit/e071d54c6917ed38d09a53c8b15f575b730fee84))
- Test coverage report. by @bwks ([3ec02f1](https://github.com/bwks/sherpa/commit/3ec02f1827c8a9331c9ebe2dc7b04c20799f5b9f))
- Version bump by @bwks ([2fe71a3](https://github.com/bwks/sherpa/commit/2fe71a39afea8480ec73e3c9f34bbec4bdb88b5c))
- Apply rustfmt by @bwks ([d369dad](https://github.com/bwks/sherpa/commit/d369dad28c7b8b86816570989d030ea6250f061b))

### Testing

- Fix integration test failures and enforce dead_code = forbid by @bwks ([997bf75](https://github.com/bwks/sherpa/commit/997bf7567c3493f7d7f35a65566ef31ac026d951))
- Code coverage by @bwks ([d595449](https://github.com/bwks/sherpa/commit/d59544943293f6f257d4410f3410a75cb13f06c5))
## [0.3.46] - 2026-04-03

### Bug Fixes

- Update testdb port mapping for SurrealDB v3.0.0 by @bwks ([40f261a](https://github.com/bwks/sherpa/commit/40f261ae986d1ed1488ffc2f6b317b747a868a89))

### Documentation

- Update integration test plan with current status by @bwks ([c5ab24a](https://github.com/bwks/sherpa/commit/c5ab24a1981e5742bfb689fe0b566ab6e2c4cc48))

### Features

- Update instal sciprt by @bwks ([5587b7b](https://github.com/bwks/sherpa/commit/5587b7baba274ef4fefe16870e7a598e56ee9d14))
- Add forbid unsafe_code, fix netem serialization, bump to 0.3.46 ([6285a95](https://github.com/bwks/sherpa/commit/6285a95c2e1121c1dd1800508147a2a07bbafd52))
- Add integration test harness and server integration tests by @bwks ([b077f06](https://github.com/bwks/sherpa/commit/b077f062b55c8ae7e150ae3a16630b69095761f4))
- Web-ui sidebar by @bwks ([2dd1dde](https://github.com/bwks/sherpa/commit/2dd1dde53e909755002b395e2ad5561dbb246b26))

### Miscellaneous

- Obey clippy by @bwks ([066f023](https://github.com/bwks/sherpa/commit/066f023b3782d0dc19369f3f3ccfe65d3fb2e69e))
- Remove docstring code examples from extractors by @bwks ([eddfb89](https://github.com/bwks/sherpa/commit/eddfb894c4ec395127b7ea6e5e1eb86d3af0de24))
- Update ztp methods for VMs by @bwks ([3d36531](https://github.com/bwks/sherpa/commit/3d365316205da1448b0dfc5fe9035c95df40f4f5))

### Testing

- Allow unsafe code in tests by @bwks ([c3b5d5e](https://github.com/bwks/sherpa/commit/c3b5d5ecee163b6a27e711da7065bf01ba70cf1c))
## [0.3.45] - 2026-04-03

### Bug Fixes

- Update elf location and add to git for CI tests by @bwks ([5954d2a](https://github.com/bwks/sherpa/commit/5954d2a68fd58bc688864d1c57856e8d0db8b25e))
- Update elf location and add to git for CI tests by @bwks ([9ef90c1](https://github.com/bwks/sherpa/commit/9ef90c1e6480d48cbf31af7f0b24b3e31f4e35f1))

### Documentation

- Project update by @bwks ([c249c2e](https://github.com/bwks/sherpa/commit/c249c2ecdfab52b94cd7129947e0298d5d87fe5c))
- P2p link imparement by @bwks ([39b0961](https://github.com/bwks/sherpa/commit/39b0961d55a422e8759e7c1740cc2548984e3914))

### Features

- Feat(p2p link)

version: v0.3.45
- Direct p2p links between nodes using eBPF forwarding
- Link impairment with TC by @bwks in [#194](https://github.com/bwks/sherpa/pull/194) ([90ed4b2](https://github.com/bwks/sherpa/commit/90ed4b2a9de3e28af2028029f661783f25b9a966))
- P2p imparement api endpoints by @bwks ([fb9029d](https://github.com/bwks/sherpa/commit/fb9029d7b3c27eb5a6cfaed8a1eaf87d91d0df49))
- P2p interface instrumentation by @bwks ([0861086](https://github.com/bwks/sherpa/commit/0861086d491cbe7d465778c2f74b82016256d58e))
- Ebpf p2p link by @bwks ([79b9347](https://github.com/bwks/sherpa/commit/79b9347f0c006fdbfaa993eebdd8eb019e170db3))

### Miscellaneous

- Obey clippy by @bwks ([842963c](https://github.com/bwks/sherpa/commit/842963c900fd7ac6036a6cddea68c06850245e53))
- Version bump by @bwks ([54ae462](https://github.com/bwks/sherpa/commit/54ae462c228e32a8ba187866b5ac10bd89f1da2e))

### Testing

- P2p link integration tests by @bwks ([481e204](https://github.com/bwks/sherpa/commit/481e204d6288cdf51677b0468692b4db768658e3))
## [0.3.44] - 2026-04-02

### Documentation

- Project tasks by @bwks ([ee6d4a9](https://github.com/bwks/sherpa/commit/ee6d4a99d3ab40c3ff7e6947ddccf0605c7f2688))

### Features

- Swagger docs by @bwks ([8059d89](https://github.com/bwks/sherpa/commit/8059d89ee49f7c3ba29528c1aacc8388284008d0))
- API endpoint updates by @bwks ([0529004](https://github.com/bwks/sherpa/commit/0529004f4c5eef747e5766f9a5d2d2c480575afb))
- Openapi spec doc by @bwks ([585acd2](https://github.com/bwks/sherpa/commit/585acd2bf20e39c63f7a36c01a771000fdb93ab7))

### Miscellaneous

- Version bump by @bwks ([126f4ba](https://github.com/bwks/sherpa/commit/126f4ba0599180e371e8c5ecc0f8b084fe979b30))
## [0.3.43] - 2026-04-02

### Documentation

- Proect tracker update by @bwks ([fd9cfc9](https://github.com/bwks/sherpa/commit/fd9cfc99a282b76c878db8825dfd771042482adb))

### Features

- Otel metrics and tracing instrumentation by @bwks ([4e24511](https://github.com/bwks/sherpa/commit/4e2451183235eeb0106132a8808759fd0d1d03b9))

### Miscellaneous

- Version bump by @bwks ([944c9b2](https://github.com/bwks/sherpa/commit/944c9b272b84c48ebe95cb234600cf8a4c8e54a2))
## [0.3.42] - 2026-04-01

### Features

- Streaming image import command by @bwks ([5fc19c3](https://github.com/bwks/sherpa/commit/5fc19c39acaad755d37d819791c6ded5d8ef3c10))
- Add signoz server model by @bwks ([7448e59](https://github.com/bwks/sherpa/commit/7448e59f63f8e3804fe268221ba9238741411611))

### Miscellaneous

- Version bump by @bwks ([73cb5c2](https://github.com/bwks/sherpa/commit/73cb5c2ea4fee406d5a388ead252691ba482615d))
- Version bump by @bwks ([7f9845c](https://github.com/bwks/sherpa/commit/7f9845c4700035eaa7a51a10abbf16e7f6d91ad8))
## [0.3.41] - 2026-04-01

### Features

- Open telemetry support by @bwks ([f10ae05](https://github.com/bwks/sherpa/commit/f10ae0511c9d509751d540d0df631676a52e947b))

### Miscellaneous

- Version bump by @bwks ([68b9ae3](https://github.com/bwks/sherpa/commit/68b9ae39510b2329211ee4f5cfa5be871a6ecc9e))
## [0.3.40] - 2026-04-01

### Bug Fixes

- Deny expect and unwrap by @bwks ([ba35ed1](https://github.com/bwks/sherpa/commit/ba35ed1ca3b7b55a167d32bcd8bbeeec6f702055))

### Features

- API spec by @bwks ([77a42c7](https://github.com/bwks/sherpa/commit/77a42c775d86548fa5dc1c060954ba89989e7204))
- Container image import by @bwks ([3a3e459](https://github.com/bwks/sherpa/commit/3a3e45923cc530fb1f914156619e639f9b7d42b0))

### Miscellaneous

- Version bump + doc by @bwks ([790cd26](https://github.com/bwks/sherpa/commit/790cd26f0f19b2921bb478930f27b36f5cbe8994))
- API endpoint stubs by @bwks ([c6c862a](https://github.com/bwks/sherpa/commit/c6c862ad49df8291eceea5b4abca38a8461fc48c))

### Testing

- Manifest tests by @bwks ([8848b7e](https://github.com/bwks/sherpa/commit/8848b7ef59d318b1c20722c1926e4cb0fe95559b))
- Update server tests by @bwks ([ad24b4e](https://github.com/bwks/sherpa/commit/ad24b4e69d2d4a705b44b8775453c57da45ae281))
- Validation test specs by @bwks ([a8ed628](https://github.com/bwks/sherpa/commit/a8ed628f6441efafedc2ade9757a49ed4f29ca1d))
## [0.3.39] - 2026-03-31

### Features

- Mongo db container support by @bwks ([58e7d6a](https://github.com/bwks/sherpa/commit/58e7d6a6c8a2ef76a35a8d99bf5d7c90fd1c13c0))
- Web-ui colour themes by @bwks ([e51bc82](https://github.com/bwks/sherpa/commit/e51bc82bd5585e5d7d3fa38889b826aa40fd66d8))
- Dark mode web-ui by @bwks ([c4d09ef](https://github.com/bwks/sherpa/commit/c4d09ef82907f11bc6171cf5f73cbebc54b51926))
- Web-ui ab information updates by @bwks ([d618aa5](https://github.com/bwks/sherpa/commit/d618aa5f398f892d1fef24ca5140d7e1dccc90c9))

### Miscellaneous

- Version bump by @bwks ([91ce3fb](https://github.com/bwks/sherpa/commit/91ce3fb86bfc3948bf0f54e378877f235e6f2e20))
- Version bump by @bwks ([dc3dc64](https://github.com/bwks/sherpa/commit/dc3dc641ce2208fd5b2fb5c146357cb89bd676c5))
- Obey clippy by @bwks ([e09794f](https://github.com/bwks/sherpa/commit/e09794f6e71256e965f4e67213667fbb1cb7b741))
## [0.3.38] - 2026-03-29

### Bug Fixes

- Use shared DB connection by @bwks ([2f21e0e](https://github.com/bwks/sherpa/commit/2f21e0ed3549fb5ea60f7dd03db3f23dca8cdde4))

### Documentation

- Comment by @bwks ([427ea96](https://github.com/bwks/sherpa/commit/427ea968bcf6ec634621397c4c9a754947b6b085))

### Miscellaneous

- Version bump by @bwks ([f9d245a](https://github.com/bwks/sherpa/commit/f9d245a93c4148308f5d9ef7180f8b2b4a47c216))

### Testing

- Server test specs by @bwks ([a35247c](https://github.com/bwks/sherpa/commit/a35247c25d6f9ae44a13f580a9115cebbdc9881c))
## [0.3.37] - 2026-03-29

### Features

- User text_files by @bwks ([a3dd94b](https://github.com/bwks/sherpa/commit/a3dd94b4f156b270eea6f2963165a078c5d63409))
- User text_files by @bwks ([ed0cfd9](https://github.com/bwks/sherpa/commit/ed0cfd9d440b64fa21fcd67493e126ba6fa59904))

### Miscellaneous

- Version bump by @bwks ([992d74b](https://github.com/bwks/sherpa/commit/992d74b9ff660c57f1123a72c717925843bdc574))

### Testing

- Manifest tests by @bwks ([ab4d215](https://github.com/bwks/sherpa/commit/ab4d2152335adf2d0ed83188c39ed4f091a3c7fc))
## [0.3.36] - 2026-03-28

### Bug Fixes

- Ssh config and isolated network by @bwks ([a4e91da](https://github.com/bwks/sherpa/commit/a4e91da9fb814d84d6e683103a0bcc9a41bea2ed))

### Features

- Powershell installer by @bwks ([add815f](https://github.com/bwks/sherpa/commit/add815f4764df9419b7cc74093ba87eefca409dc))
- Powershell installer by @bwks ([1eb1b1d](https://github.com/bwks/sherpa/commit/1eb1b1d1e5864fcde6d71e94438565b023854a1a))
- Powershell installer by @bwks ([35462f8](https://github.com/bwks/sherpa/commit/35462f8c6e101ef6f047c90cbea42ff6232e1d1b))

### Miscellaneous

- Version bump by @bwks ([f91b3ad](https://github.com/bwks/sherpa/commit/f91b3ad193f7546ce003850daf0186923a0680c9))
- Version bump by @bwks ([799d616](https://github.com/bwks/sherpa/commit/799d616a6cf3370883a4653c7636289746da171b))
- Remove custom manifest definition by @bwks ([8cdfda2](https://github.com/bwks/sherpa/commit/8cdfda254d1629057e2a2e0497fc49df21e2d902))
- Remove the vscode extension by @bwks ([909167e](https://github.com/bwks/sherpa/commit/909167e5f88cef02e3b6bd8652a42f0a8f5fbbb2))
## [0.3.34] - 2026-03-28

### Bug Fixes

- Select lab manifest file by @bwks ([8b02f3e](https://github.com/bwks/sherpa/commit/8b02f3e02866a4ab683edd57d346c5cc82728372))
- Restructure test-installer into correct SKILL.md layout ([c00451b](https://github.com/bwks/sherpa/commit/c00451b665933897ea5bcfbfb59d829e4bb2f5f6))

### Documentation

- Add VM-based test run instructions to HOW-TO-RUN.md ([19b3f6c](https://github.com/bwks/sherpa/commit/19b3f6c41542a04937f93fa2531ba1b775198077))

### Features

- Sftp/scp server by @bwks ([9d1c0ca](https://github.com/bwks/sherpa/commit/9d1c0ca27853228708c737eff4912434c13a4c1b))

### Miscellaneous

- Pipelines by @bwks ([375a0c3](https://github.com/bwks/sherpa/commit/375a0c32af9692e7ab9f4c7ae4bdc7b66bdee288))
- Version bump by @bwks ([b90fe4b](https://github.com/bwks/sherpa/commit/b90fe4b28f09b4bdd6bd3f977909e89f53e97f07))
- Pipelines by @bwks ([b9e8719](https://github.com/bwks/sherpa/commit/b9e87198bd64a597ab949d93f00b8a2bea8166c3))
- [ci skip] merge BATS install test suite ([8f06b59](https://github.com/bwks/sherpa/commit/8f06b599b812f73ad8246d2c71b21a51ea9dd089))
- Add /test-installer slash command ([a84dcac](https://github.com/bwks/sherpa/commit/a84dcac11568edde5a7950e79f9d8984e2836991))

### Testing

- Ssh test specs by @bwks ([9039ba0](https://github.com/bwks/sherpa/commit/9039ba0eac33cc2fb9bb7af3942423f3fa4eb81e))
- Test scripts by @bwks ([e30d3ac](https://github.com/bwks/sherpa/commit/e30d3acb98b2271ff67ef58c1ddbcc550caded44))
- Fix and expand BATS tests after dev02 end-to-end run ([4559c1d](https://github.com/bwks/sherpa/commit/4559c1db246106f81be6e6fec9e397fa39c87d84))
- Add BATS test suite for sherpa_install.sh ([41d04f8](https://github.com/bwks/sherpa/commit/41d04f8b656c3237007d2a9f14ea53fda6f7b160))
## [0.3.33] - 2026-03-26

### Bug Fixes

- Container cleanup by @bwks ([89ff831](https://github.com/bwks/sherpa/commit/89ff83142afc543f45cd27cf24b33c6fdd6789d6))

### Features

- CLI image show command by @bwks ([127866b](https://github.com/bwks/sherpa/commit/127866b6d827ef661aaa44e3cd288df894d0189b))

### Miscellaneous

- Version bump by @bwks ([2790887](https://github.com/bwks/sherpa/commit/2790887a4018aed25572aa4f76969eb163402a7d))
- USB disk ordering by @bwks ([9543d77](https://github.com/bwks/sherpa/commit/9543d77d51c76928875805e5d5fe5614ca014946))
## [0.3.32] - 2026-03-26

### Features

- User defined scripts by @bwks ([4627796](https://github.com/bwks/sherpa/commit/46277963cdede9f87ec4fe8e045166a7260e5b9d))
- Install test specs by @bwks ([4330ba4](https://github.com/bwks/sherpa/commit/4330ba48548b68b4a0e234fe5d032b5070aa40e7))
- Install test specs by @bwks ([a459331](https://github.com/bwks/sherpa/commit/a459331a2082b313e5bf71f79e2e4f638411fa02))
- Windows devbox node support by @bwks ([7816406](https://github.com/bwks/sherpa/commit/7816406849cd749a0bb33050d5fe4b2af0fb66a5))
- Devbox linux by @bwks ([0d42ebd](https://github.com/bwks/sherpa/commit/0d42ebd4e66e91c94102ad1f0e043995ed9648bf))

### Miscellaneous

- Formattging by @bwks ([a909c4c](https://github.com/bwks/sherpa/commit/a909c4c653cefeb3a85e06cee9365f40e7ab31dd))
- Version bump by @bwks ([f4ea130](https://github.com/bwks/sherpa/commit/f4ea130455310e3b07e3e45fc04bd2c5e04037ff))
- Delete makefile by @bwks ([c69c4d6](https://github.com/bwks/sherpa/commit/c69c4d64fe14a9d8d65f7a190a2f7c19a1198724))
## [0.3.31] - 2026-03-21

### Documentation

- How to run tests by @bwks ([d2ada77](https://github.com/bwks/sherpa/commit/d2ada77e497b46d52c4bbd0f5b2538a46d442325))
- Test specs by @bwks ([4367163](https://github.com/bwks/sherpa/commit/43671637fa9d99caa1ef3c91b2f56bdefb461067))

### Features

- Network tests by @claude ([fc39aa0](https://github.com/bwks/sherpa/commit/fc39aa01506fb192ac875159aaaac4e88af42836))
- Network tests by @claude ([5153850](https://github.com/bwks/sherpa/commit/51538506ca023ed9fee874024b82923cedb0f1f4))
- Network test cases updates by @bwks ([2a07c9e](https://github.com/bwks/sherpa/commit/2a07c9e6c34ccc8969257b0ca7bc5e99bcbe94c9))
- Libvirt test cases updates by @bwks ([dee8dd2](https://github.com/bwks/sherpa/commit/dee8dd25d088b1aa9f698452aa79fc42023240e8))
- Container test cases updates by @bwks ([bb2ec96](https://github.com/bwks/sherpa/commit/bb2ec96a32eaa6aa40898ebbf4cb6bbbdd04cacc))
- Container test cases updates by @bwks ([941d707](https://github.com/bwks/sherpa/commit/941d707baefd026fa9a9027c0b6892dca4148e1c))
- Db test cases updates by @bwks ([e0da481](https://github.com/bwks/sherpa/commit/e0da481a3a216a0cbecbfc768e21584409a49ea0))
- Shared test cases updates by @bwks ([de5195e](https://github.com/bwks/sherpa/commit/de5195ea4c62bca0d4d7b4290b7089647af252a4))
- Manifest test cases updates by @bwks ([c7a7fc8](https://github.com/bwks/sherpa/commit/c7a7fc86495750c1b32bbcd8bed7f0ddbbfd5e16))
- Template test cases updates by @bwks ([c6fc694](https://github.com/bwks/sherpa/commit/c6fc6946ca0c32de58818f0c8a7380e933a0723f))
- Validate test cases updates by @bwks ([58a0093](https://github.com/bwks/sherpa/commit/58a0093980d355500803f1d644511d928b11234e))

### Miscellaneous

- Shared test cases updates by @bwks ([0a1f376](https://github.com/bwks/sherpa/commit/0a1f376d0e54e169b0085b276e8cd36ec702b138))
## [0.3.30] - 2026-03-21

### Bug Fixes

- Container run fixes by @bwks ([beefafb](https://github.com/bwks/sherpa/commit/beefafb1aafc551f3e4eea60c385465e9ad107d4))

### Features

- Hashicorp Vault Container support by @bwks ([68a2acc](https://github.com/bwks/sherpa/commit/68a2acc84483262c7b5ec2408c42d43b1b3ceb7f))
- Gitlab-cd image support by @bwks ([01ab60b](https://github.com/bwks/sherpa/commit/01ab60b8efd8a3aecfdc23d82ac6a2f6c0afdd3f))

### Miscellaneous

- Version bump by @bwks ([593f6b0](https://github.com/bwks/sherpa/commit/593f6b07340799d2e1c8cddb0451d1c0475ab638))
## [0.3.29] - 2026-03-20

### Bug Fixes

- Libvirt network ensure active by @bwks ([b99a585](https://github.com/bwks/sherpa/commit/b99a58532fadc27b5cae8627ac374e1b8382014f))

### Features

- Jenkins and virt servers by @bwks ([0b6b4b1](https://github.com/bwks/sherpa/commit/0b6b4b10a340ade053e21221a813f00decff7836))
- Nautobot server support by @bwks ([23955e6](https://github.com/bwks/sherpa/commit/23955e6610e10b78e9a420f8267781d954210b8a))
- Add netbox server support by @bwks ([065ecb7](https://github.com/bwks/sherpa/commit/065ecb750b22f1d04c5beafa05b0f5dd6f532a4d))

### Miscellaneous

- Version bump by @bwks ([76db777](https://github.com/bwks/sherpa/commit/76db7777fad9e78f6681dbb5ee0a5f045bd0a8a8))
## [0.3.28] - 2026-03-19

### Features

- Ipv6 templates and server listener by @bwks ([daae958](https://github.com/bwks/sherpa/commit/daae958b7845753a669e400bb90e4429092a5476))
- Ipv6 redeploy by @bwks ([7d7e7da](https://github.com/bwks/sherpa/commit/7d7e7da391906a398e55f9769a77030694020620))
- Ipv6 node configs by @bwks ([baf2457](https://github.com/bwks/sherpa/commit/baf245796c1bdd787d5e245deaa6768d974e4e2b))
- Ipv6  cloud-init templates by @bwks ([5aa54b0](https://github.com/bwks/sherpa/commit/5aa54b063b2eedf476b15078d871872c854682e8))
- Ipv6 networks libvirt and docker by @bwks ([7cf7bcc](https://github.com/bwks/sherpa/commit/7cf7bcc0cce96425f692dda9b424e7d8b08e0c85))
- Ipv6 update schema and helpers by @bwks ([16efc40](https://github.com/bwks/sherpa/commit/16efc406568ac933af3e7baab4e1d88bc5670e2f))
- IPv6 initial stubs by @bwks ([272b225](https://github.com/bwks/sherpa/commit/272b225ae549dbf6c3745be85b51d37b69893df2))
- ENV vars for virtual machines by @bwks ([45ed6cf](https://github.com/bwks/sherpa/commit/45ed6cf50f230c482e7724c8c5a7746e63f2389a))

### Miscellaneous

- Obey clippy by @bwks ([63ce8ef](https://github.com/bwks/sherpa/commit/63ce8ef03368379821798453d8f8360fd5c52332))
- Obey clippy by @bwks ([de9a724](https://github.com/bwks/sherpa/commit/de9a72407d0fdb28cf68f9e6e576d86b21af341f))
- Version bump by @bwks ([dc2ec60](https://github.com/bwks/sherpa/commit/dc2ec60570da1d8aee44009259472c0ed377fc73))
## [0.3.27] - 2026-03-17

### Features

- Paloalto pavm support by @bwks ([350014f](https://github.com/bwks/sherpa/commit/350014fe97e666ff9d1a17502e906f58fec224a7))
- Add support for paloalto_panos by @bwks ([da2123e](https://github.com/bwks/sherpa/commit/da2123e619358c8c854a4cf4f589305e64efa3b3))

### Miscellaneous

- V0.3.27

V0.3.27 by @bwks in [#144](https://github.com/bwks/sherpa/pull/144) ([baa7353](https://github.com/bwks/sherpa/commit/baa7353091e05096c135b803f7fa0984d428c9b6))
- Version bump by @bwks ([e007d8d](https://github.com/bwks/sherpa/commit/e007d8d1cb8616d5f119cc7713bdb66038ea5ad0))
## [0.3.26] - 2026-03-16

### Features

- Startup scripts by @bwks ([ece9290](https://github.com/bwks/sherpa/commit/ece9290c35caff4bf281dd05c98ee26cdac782d2))

### Miscellaneous

- Obey clippy by @bwks ([1a43a46](https://github.com/bwks/sherpa/commit/1a43a46b9921e4f5007f691b72ff3562b26bc01a))
- Version bump by @bwks ([ceb22fe](https://github.com/bwks/sherpa/commit/ceb22fe74d29a0ecb2bb39f8e045de8e8fc54f04))
## [0.3.25] - 2026-03-15

### Miscellaneous

- V0.3.25

chore: css styling by @bwks in [#140](https://github.com/bwks/sherpa/pull/140) ([f111f74](https://github.com/bwks/sherpa/commit/f111f7435045505c90ecea4052018b80c3e8497b))
- Version bump by @bwks ([2ffdb96](https://github.com/bwks/sherpa/commit/2ffdb96a7d92444e8c0dcaf402f56c43c41a2a97))
- Css styling by @bwks ([7ce70de](https://github.com/bwks/sherpa/commit/7ce70de07840f28f217c790f62246a8d73737fbb))
## [0.3.24] - 2026-03-15

### Bug Fixes

- Inline and custom css styling by @bwks ([723d001](https://github.com/bwks/sherpa/commit/723d001980edd1ea112eb41394b775ac4f585b85))

### Features

- TailwindCSS and HTMx local serve by @bwks ([7c7a8d5](https://github.com/bwks/sherpa/commit/7c7a8d585d46db939b1c017ca0b15445b77b8b3e))

### Miscellaneous

- Remove test from ci pipeline by @bwks ([9aac9ea](https://github.com/bwks/sherpa/commit/9aac9eaccb2a600e6a16f8291ec9e370c79bfc80))
- Version bump by @bwks ([4ae0e12](https://github.com/bwks/sherpa/commit/4ae0e12cb5935019179f58dcfb63a19cdfe3968b))
- V0.3.24

V0.3.24 by @bwks in [#137](https://github.com/bwks/sherpa/pull/137) ([f26aea0](https://github.com/bwks/sherpa/commit/f26aea074b19bbc01005fc4a51f053d9e566de6e))
- Refactory admin check by @bwks ([6758475](https://github.com/bwks/sherpa/commit/67584758a7e1d0e5a877d99531f4af958419bab3))
- Stying updates by @bwks ([9c1a2de](https://github.com/bwks/sherpa/commit/9c1a2dea5ededda4640308857d324705de624090))
- Lab details page styling by @bwks ([aa2ae7a](https://github.com/bwks/sherpa/commit/aa2ae7a0bd9e292ad893025e1d3d71fefb7d50b6))
- Template organization + some styling changes by @bwks ([7ff85be](https://github.com/bwks/sherpa/commit/7ff85bef2be9fbaf0c58d96ab5c49682866c2dea))
- Refactor admin templates by @bwks ([bf3cae3](https://github.com/bwks/sherpa/commit/bf3cae3a69e754aca0061f6656645717569b4f4b))
## [0.3.23] - 2026-03-14

### Bug Fixes

- Cisco iosvrv9000 by @bwks ([de32366](https://github.com/bwks/sherpa/commit/de32366c31184e974dcabe3b190ec0eb6f235876))
- Sonic linux ztp user by @bwks ([4e93268](https://github.com/bwks/sherpa/commit/4e932689b4581d05d59cf725e57a2973381b37e5))

### Miscellaneous

- V0.3.23

chore: version bump by @bwks in [#135](https://github.com/bwks/sherpa/pull/135) ([5646419](https://github.com/bwks/sherpa/commit/564641944b897ef929c1f5837ba91f5cc0fdb291))
- Version bump by @bwks ([c0da5aa](https://github.com/bwks/sherpa/commit/c0da5aae862ad6c63f3d0c18b87a2765dda606b8))
- Attempted (failed) to fix vsrxv3 by @bwks ([3444e6e](https://github.com/bwks/sherpa/commit/3444e6eef994b54a49a16fa89a6439e5992cdb02))
- Juniper_vevolved ztp fixes by @bwks ([4829b37](https://github.com/bwks/sherpa/commit/4829b3730921d396d7ffbe11e52048e46e2b203f))
## [0.3.22] - 2026-03-13

### Features

- TLS certs per lab by @bwks ([6a4c51c](https://github.com/bwks/sherpa/commit/6a4c51c9fd7a95165be3e0c4d3dcfd40900618af))

### Miscellaneous

- V0.3.22

chore: stable toolchain by @bwks in [#132](https://github.com/bwks/sherpa/pull/132) ([a770a08](https://github.com/bwks/sherpa/commit/a770a0899179a60b309166c31f9b0458c2108102))
- Stable toolchain by @bwks ([26905f3](https://github.com/bwks/sherpa/commit/26905f3b632e07bb0733c04828f03d16ea87a7b1))
- Version bump by @bwks ([30cb249](https://github.com/bwks/sherpa/commit/30cb24901c44dcd3dafeea23fe4ea1e552e47f65))
- Fix formatting by @bwks ([8f71b87](https://github.com/bwks/sherpa/commit/8f71b8790c1e27e262fcfff6e68fb3cfa567f6f9))
## [0.3.21] - 2026-03-11

### Features

- Add frr support by @bwks ([d9257d7](https://github.com/bwks/sherpa/commit/d9257d7dc1eb47e6b6fd8324adfad51530bdce1d))
- Mikrotik chr support by @bwks ([d5cf120](https://github.com/bwks/sherpa/commit/d5cf12021051d28ba2e9d3a74be0ad613707493e))
- Mikrotik CHR as a suppored device by @bwks ([bbcb1fc](https://github.com/bwks/sherpa/commit/bbcb1fc2b424273c7cc9b4a58ebfee7d8d3cf93f))
- Cisco iol build scripts by @bwks ([bccbb04](https://github.com/bwks/sherpa/commit/bccbb04ca0e7d73e254c5ad15a0610a4af3dfdf2))

### Miscellaneous

- V0.3.21

V0.3.21 by @bwks in [#129](https://github.com/bwks/sherpa/pull/129) ([4ec53ba](https://github.com/bwks/sherpa/commit/4ec53ba28058c77846737980a66cf1cb09353521))
- Version bump by @bwks ([60fd143](https://github.com/bwks/sherpa/commit/60fd14303e195fd89f794d18145368d39f7868be))
- Remove iol build scripts by @bwks ([629dad1](https://github.com/bwks/sherpa/commit/629dad1e981af4daab294c362c0edceab4dcd920))
## [0.3.20] - 2026-03-10

### Features

- Add mgmt_mac to node db table by @bwks ([da37ccd](https://github.com/bwks/sherpa/commit/da37ccdc2ae666db15b14a2f63186331141b0812))
- Redeploy node + refactor up command by @bwks ([7b37dde](https://github.com/bwks/sherpa/commit/7b37dde702541e337fcda83afe44a30e89fe0422))
- Stop/resume nodes by @bwks ([4447d05](https://github.com/bwks/sherpa/commit/4447d054b6c0d771e9ea64648323b5c955c868f9))
- Image download by @bwks ([a6a0073](https://github.com/bwks/sherpa/commit/a6a00731e669114bf1b349d87d16c4603e388654))
- Allow user supplied ZTP configs for some models by @bwks ([1648c12](https://github.com/bwks/sherpa/commit/1648c12407c66a01ef86ab96ca4bfc4b8b395b0a))
- Skip ready check and adustable ready timeout for lab by @bwks ([eea0dd4](https://github.com/bwks/sherpa/commit/eea0dd435ac38ae90ac557b210b25df2d6ae679f))
- Pull sherpa-router as part of install script by @bwks ([b9794c4](https://github.com/bwks/sherpa/commit/b9794c4f8e8fde2bd95557fe2bbabc9295937922))

### Miscellaneous

- V0.3.20

V0.3.20 by @bwks in [#126](https://github.com/bwks/sherpa/pull/126) ([feb5feb](https://github.com/bwks/sherpa/commit/feb5feb26e21cd3993d50742eb49e99e1ed46f1e))
- Version bump by @bwks ([4a3308e](https://github.com/bwks/sherpa/commit/4a3308eba99bfe2b3510f658a521c8430691a71c))
## [0.3.19] - 2026-03-08

### Features

- Container disabled interfaces by @bwks ([bf13335](https://github.com/bwks/sherpa/commit/bf133358a70d7485f957f63fae109c10e24dc7b6))
- Add all interfaces to containers by @bwks ([1b0b269](https://github.com/bwks/sherpa/commit/1b0b269ef1a4334fc726e9e2d3856ee1273ade5c))
- Enable lldp by @bwks ([50858cf](https://github.com/bwks/sherpa/commit/50858cf21d03358a5b0bafdbc4d94e8a65ca23da))

### Miscellaneous

- V0.3.19

V0.3.19 by @bwks in [#124](https://github.com/bwks/sherpa/pull/124) ([77c145c](https://github.com/bwks/sherpa/commit/77c145cb1c75240aff19b3a86ae76eab87cc40e8))
- Formatting by @bwks ([c90c035](https://github.com/bwks/sherpa/commit/c90c035308a4b6c58110a5af8e929b07c0dcaed9))
- Version bump by @bwks ([ff99156](https://github.com/bwks/sherpa/commit/ff991569258c05bcdd77e813f52d8cb4931cd081))
## [0.3.18] - 2026-03-07

### Bug Fixes

- Fix version being ignore from manifest.toml file. by @bwks ([e2aba5a](https://github.com/bwks/sherpa/commit/e2aba5ab2cb44838149813b08d9dec91d08749e4))

### Documentation

- Rebuild bins [ci skip] by @bwks ([9eca50f](https://github.com/bwks/sherpa/commit/9eca50f4fce11a81999a55d19d1f3e541674a4f4))

### Features

- Windows server ztp config updates by @bwks ([46e47ea](https://github.com/bwks/sherpa/commit/46e47eab206b34e93d9582c1bf4ba1b3910a6776))
- Default flag for image import by @bwks ([95c53bf](https://github.com/bwks/sherpa/commit/95c53bfdfe0acb0ff8e20c240cec34d203b94c27))
- Show vnc port by @bwks ([59e2dba](https://github.com/bwks/sherpa/commit/59e2dba1702975f351a7ef9d8a32a6ea2f5440e8))
- Windows server bios/machine type by @bwks ([2358b4b](https://github.com/bwks/sherpa/commit/2358b4b4b1d9ec2f01d9bff9d1ddd76a2582f17c))
- Enable VNC by @bwks ([7811197](https://github.com/bwks/sherpa/commit/7811197966fe013454f43156259ea87667dca1b6))
- Windows server 2022 support by @bwks ([6c40896](https://github.com/bwks/sherpa/commit/6c408966a7356cdf8d7d3e17d47ab5715777cd42))
- Sherpa update script by @bwks ([baf75e3](https://github.com/bwks/sherpa/commit/baf75e33c8ed0f38e1597ea9e3919b54aa85dd88))

### Miscellaneous

- V0.3.18

V0.3.18 by @bwks in [#121](https://github.com/bwks/sherpa/pull/121) ([cfac78b](https://github.com/bwks/sherpa/commit/cfac78b792bac81ef729d791041bdfd1abb54c68))
- Version bump by @bwks ([30b2b46](https://github.com/bwks/sherpa/commit/30b2b46401b6ef2f2f0858ea06d04b85d9a62276))
- Rebuild script executable by @bwks ([7ef1568](https://github.com/bwks/sherpa/commit/7ef1568a1efcedd6bc8bc56428e6c101d4eee896))
- Add rebuild script for development by @bwks ([603908a](https://github.com/bwks/sherpa/commit/603908a1cfa05b5e2f823584a910126196ad14cd))
- Add outputs for sherpd status by @bwks ([914ba0e](https://github.com/bwks/sherpa/commit/914ba0e12432ed121be82109d1dfcee170a68aee))
## [0.3.17] - 2026-03-07

### Miscellaneous

- Github release fix by @bwks ([3abbf9c](https://github.com/bwks/sherpa/commit/3abbf9c3776a9289228c8c23ab586fcb10880cf2))
- Fix CI permissions by @bwks ([7e26df0](https://github.com/bwks/sherpa/commit/7e26df00a1828ac83f9f9bc3d484f270c0dcaf42))
- Version bump + github release fix by @bwks ([b332afe](https://github.com/bwks/sherpa/commit/b332afe7a471593f3bf81ec2cf20f9de5a6354d2))
- Version bump + github release fix by @bwks ([ac2e57e](https://github.com/bwks/sherpa/commit/ac2e57e4aa186e7bb18766deb4319c348827402e))
- Version bump by @bwks ([71a4f11](https://github.com/bwks/sherpa/commit/71a4f1139346ffbea6a32dbf80ac2df1a8d29e62))
- Explicit ws port declaration by @bwks ([32d2002](https://github.com/bwks/sherpa/commit/32d2002ef3368758225bd9dd58bba758369fa9f4))
- Sherpa server http port by @bwks ([d0f4098](https://github.com/bwks/sherpa/commit/d0f4098ad51bc7e51d0696ecbdac6a5b10205f5a))
- Check running on ubuntu system 2404 by @bwks ([a6e48d7](https://github.com/bwks/sherpa/commit/a6e48d7bbb671b19879ec3012cd7384a9dbb29e5))
- Sherpa user no-login by @bwks ([892f46e](https://github.com/bwks/sherpa/commit/892f46ec722aa09d0173839666ee74e0851bd4d5))
- Sever ipv4 semantics by @bwks ([6782ad0](https://github.com/bwks/sherpa/commit/6782ad05ebca5af066e4cef2bd7bc4c8c8bbe547))
- Configurable server ports by @bwks ([f0a1e60](https://github.com/bwks/sherpa/commit/f0a1e60ae0474b301bb7fd162299645115a2c2b9))
- Sherpa server ipv4 env var name by @bwks ([0b4adf2](https://github.com/bwks/sherpa/commit/0b4adf25af9d6a1fe9684e5a3725887b321e0a26))
- Libvirt service refactor by @bwks ([b00c84f](https://github.com/bwks/sherpa/commit/b00c84fcb4e64b5883fec25d3efb337a4416d194))
## [0.3.15] - 2026-03-06

### Features

- Add image set default command by @bwks ([e413b22](https://github.com/bwks/sherpa/commit/e413b2232ada7ed714ed76b10a20e41a2d3a6223))

### Miscellaneous

- Version bump by @bwks ([2c939ae](https://github.com/bwks/sherpa/commit/2c939ae7bfecc1b564f0d652ce47bb4766b6bc1c))
## [0.3.14] - 2026-03-06

### Features

- Feat - nokia srlinux interface links by @bwks ([5e01fe8](https://github.com/bwks/sherpa/commit/5e01fe804247a96bd359e2fdf5a3b261b092dccc))

### Miscellaneous

- Chore version bump + clippy by @bwks ([4c14c0d](https://github.com/bwks/sherpa/commit/4c14c0d710ee55fd98b813b498d2b121be8b295f))
- Bug track container readyness by @bwks ([cc125c7](https://github.com/bwks/sherpa/commit/cc125c73f5db37dfa5966c97e013655faac6b629))
## [0.3.13] - 2026-03-06

### Miscellaneous

- Formatting fixes by @bwks ([a862739](https://github.com/bwks/sherpa/commit/a8627398b620c8a1aba95c4dbf8e0de9aca4bf3e))
- (chore): version bump by @bwks ([0760073](https://github.com/bwks/sherpa/commit/0760073fa60af194f52c46c5a29ba807755ab3f7))
- (doc): update build docs by @bwks ([7a6b816](https://github.com/bwks/sherpa/commit/7a6b816099abee8ad02c95f6c731fd6214d07d60))
- (feat): nokia srlinux container by @bwks ([5efce9a](https://github.com/bwks/sherpa/commit/5efce9a45e35e0b74ddf952b4707318a119c0f76))
- (bug) fix nokia image scan by @bwks ([b131bb4](https://github.com/bwks/sherpa/commit/b131bb49cfff4178d6d2789e458b9f35eaa86aee))
## [0.3.12] - 2026-03-05

### Bug Fixes

- Fix login cookie problem by @bwks ([4e74849](https://github.com/bwks/sherpa/commit/4e748496a75693112ae542fca63996d10be48f30))

### Features

- Check virt extensions on install script by @bwks ([f07c291](https://github.com/bwks/sherpa/commit/f07c291d4a5f81e6db27d6289d9959afbde93630))
- Ipv4 router and gateway to db by @bwks ([622f9b5](https://github.com/bwks/sherpa/commit/622f9b554c68ac2f40f483cafcf98a9595eebb0d))

### Miscellaneous

- Clippy rules by @bwks ([89044bc](https://github.com/bwks/sherpa/commit/89044bcb421b8ab45520bb337c38446fb4dc19c4))
- Version bump by @bwks ([45afaa5](https://github.com/bwks/sherpa/commit/45afaa52878fc7f130ef0a5307e68e98d331c0ea))
- Comments by @bwks ([07351d1](https://github.com/bwks/sherpa/commit/07351d1a2509e946fbbdeb05ecf03b353bbcd53c))
- Static assest by @bwks ([e6c955b](https://github.com/bwks/sherpa/commit/e6c955b21b2e410516f713ea5641739ee691d7a0))
- Add flag to auto-accept destory by @bwks ([c78096a](https://github.com/bwks/sherpa/commit/c78096a6a223d25039a8650a95d2d0b958eff119))
## [0.3.11] - 2026-03-04

### Bug Fixes

- Fix netlink permissions and image import error by @bwks ([3d7ed39](https://github.com/bwks/sherpa/commit/3d7ed39ee55e3e494012df8ddf92591eb353624c))

### Miscellaneous

- Bump version by @bwks ([f4cfd58](https://github.com/bwks/sherpa/commit/f4cfd58f0537d6bbb8d7691833f82c70ab3dd6ac))
- Add delete image by @bwks ([1c3a50e](https://github.com/bwks/sherpa/commit/1c3a50e561d614a3f4ad4d405d610bea853661f6))
## [0.3.10] - 2026-03-03

### Bug Fixes

- Fix widows path issue by @bwks ([5048677](https://github.com/bwks/sherpa/commit/5048677691253af2d59ca9974f3df570e49fba08))

### Miscellaneous

- Vesrsion bump by @bwks ([ceda6e0](https://github.com/bwks/sherpa/commit/ceda6e0573eb61014143154b0a094ce7b84ad1f1))
## [0.3.9] - 2026-03-03

### Bug Fixes

- Fix tests and remove unused dependencies by @bwks ([de10083](https://github.com/bwks/sherpa/commit/de10083597072271db89e1974f30531eb71314b1))
- Fix destroy for clean and destory vms by @bwks ([61e0a43](https://github.com/bwks/sherpa/commit/61e0a439aeaf8183fd1a5b846c97ddc5e673fce8))

### Miscellaneous

- Version bump by @bwks ([0c84f73](https://github.com/bwks/sherpa/commit/0c84f730539acb8fcb55335a421404fd79f000a1))
- Server status by @bwks ([1801b56](https://github.com/bwks/sherpa/commit/1801b5646cf64e5f6e4a483bab28d166b7c4d289))
- Move init and doctor to sherpad by @bwks ([966fee9](https://github.com/bwks/sherpa/commit/966fee9b43310546ccaf961a492c04fc7c6218a9))
- Remove sherpactl bin by @bwks ([cf2b534](https://github.com/bwks/sherpa/commit/cf2b53424aeedcaff81dd24b59f5c5fd6e8599c3))
- Move sherpactl commands to the sherpa client by @bwks ([dd36f18](https://github.com/bwks/sherpa/commit/dd36f185b16f2dcd39a143e834163bda776187a6))
- Version bump by @bwks ([208535c](https://github.com/bwks/sherpa/commit/208535cb8892bfe5838692a5e5e661a0fd8f1e41))
- Auto cleanup resources on failed lab up by @bwks ([ca9cd6d](https://github.com/bwks/sherpa/commit/ca9cd6d6eee2474e72a48495687a38ee03d40be2))
- Move clean command ot shperactl by @bwks ([684ea91](https://github.com/bwks/sherpa/commit/684ea91baaf28ed9f7e6acf21a1b2fcd3c6940e9))
- Remove vm subcommand from client by @bwks ([62e5a65](https://github.com/bwks/sherpa/commit/62e5a659c875691abbf227d2e26c26a5e83a4f22))
## [0.3.6] - 2026-03-03

### Miscellaneous

- Version bump by @bwks ([e640af7](https://github.com/bwks/sherpa/commit/e640af78e94e94d075650f07e8b5f780eb520bc4))
- Certificate processing by @bwks ([5aa48bc](https://github.com/bwks/sherpa/commit/5aa48bc397fcf482167b2a2b9695e85b15121646))
## [0.3.5] - 2026-03-02

### Miscellaneous

- Version bump by @bwks ([e29722d](https://github.com/bwks/sherpa/commit/e29722dc937c9e3987de9b2a5dc79cbf83372ba9))
- Delete unused files by @bwks ([5a1e1b1](https://github.com/bwks/sherpa/commit/5a1e1b169f7c95d2a6262d87f9d7fd0865c9b558))
- New groups loading by @bwks ([4bde1f3](https://github.com/bwks/sherpa/commit/4bde1f3095d8d426c0f223312007f3a5dce90548))
- Update path constants by @bwks ([cd26982](https://github.com/bwks/sherpa/commit/cd26982e893e4f9832af5937e554daec4507461e))
- Init commands and install script by @bwks ([3939bbb](https://github.com/bwks/sherpa/commit/3939bbbd4dbd437d5e5914a0afbe82fb0d596652))
- Sherpa init updates by @bwks ([9889139](https://github.com/bwks/sherpa/commit/988913988d6e8ee8bea1474256e3c0b4269116ad))

### Testing

- Test by @bwks ([3fde69c](https://github.com/bwks/sherpa/commit/3fde69cff1346d2faf4c3f4a570accb14b31ce5a))
- Tests by @bwks ([258bbc8](https://github.com/bwks/sherpa/commit/258bbc8278b05c7de3f0957b763ee754f28efa3f))
## [0.3.4] - 2026-03-02

### Miscellaneous

- Version bump by @bwks ([50ae7a5](https://github.com/bwks/sherpa/commit/50ae7a55284bcd2b273451e5d6e6c8ea15da006d))
- Init script fixes by @bwks ([f528eb4](https://github.com/bwks/sherpa/commit/f528eb4140a1dee0e584eca080294b2b9ae9ce14))
## [0.3.3] - 2026-03-02

### Miscellaneous

- Version bump + installer by @bwks ([db24f2c](https://github.com/bwks/sherpa/commit/db24f2cf2b7abc86676d2b4d10e8ac374d11fc16))
- Edit boot disk size by @bwks ([0380f29](https://github.com/bwks/sherpa/commit/0380f293320b99ba8c23e98bc34c558b125a87d9))
- Add sherpactl to devops build by @bwks ([593a8e2](https://github.com/bwks/sherpa/commit/593a8e274d32cfedde5f01e5d289e06a6563e408))
## [0.3.2] - 2026-03-01

### Bug Fixes

- Fix tests by @bwks ([3f77118](https://github.com/bwks/sherpa/commit/3f771181a0fcf57484f6e59584ce1b2ab960535e))

### Miscellaneous

- Changelog by @bwks ([b14fd72](https://github.com/bwks/sherpa/commit/b14fd72e1b1e4a2216c774567c301cd38bd9140c))
- Version bump by @bwks ([13899de](https://github.com/bwks/sherpa/commit/13899de3c3bf1f329d33cc82565800f5f6130379))
- Management network to DB by @bwks ([3838309](https://github.com/bwks/sherpa/commit/38383096bbca5cf9868693a7a7f8406d2a11d1d1))
- Lab loopbacks, wss for sherpactl commands, new lab init by @bwks ([555efa6](https://github.com/bwks/sherpa/commit/555efa61abba4da52ea50cf426b68e450ff071b9))
## [0.3.1] - 2026-02-28

### Bug Fixes

- Fix tests by @bwks ([f20b2b9](https://github.com/bwks/sherpa/commit/f20b2b930dd0aa2e2e568fc2b0322d4090ec0578))
- Fixes for server up by @bwks ([dc4acd9](https://github.com/bwks/sherpa/commit/dc4acd9c615dbed45de704baa2a29b2f1e030d21))
- Fix linux data interfaces by @bwks ([ed8352a](https://github.com/bwks/sherpa/commit/ed8352a1569e13434daac515750f3b589c4ece32))
- Fix DNS resolution for lab hosts by @bwks ([9f51317](https://github.com/bwks/sherpa/commit/9f51317c1ec20a92deae4a050f1a9d3848cee3b4))
- Fix dhcp/dns configs by @bwks ([0b29187](https://github.com/bwks/sherpa/commit/0b29187a163e226aa03d20c4d05d42e920de8a65))
- Fix errors by @bwks ([0698b21](https://github.com/bwks/sherpa/commit/0698b2103d6e182e313c94d5ce4acc868b8b8fdf))
- Fix init bug by @bwks ([e95de62](https://github.com/bwks/sherpa/commit/e95de62625c0b376ba25849dde1919df0f740d3e))
- Fix name order and interface order bugs by @bwks ([531d45d](https://github.com/bwks/sherpa/commit/531d45dbe48b9d8daa7c78af94b279260019cbe4))
- Fix domain template and docs by @bwks ([2c5d446](https://github.com/bwks/sherpa/commit/2c5d44641e74d5e6ac0f533e8b96971220bf23c9))

### CI

- Cisco iosv by @bwks ([46f481d](https://github.com/bwks/sherpa/commit/46f481db666fd796beb9636fd8f0f68a1e6c297f))
- Cisco cdrom ztp devices by @bwks ([4a33d9a](https://github.com/bwks/sherpa/commit/4a33d9a0973e4ad756bc9fa34183e2f36dfa549c))
- Cisco cumulus user template by @bwks ([f8b046e](https://github.com/bwks/sherpa/commit/f8b046eb1c73db89f412936b12dfd23d5df66bc4))
- Cisco nxos user template by @bwks ([3612b00](https://github.com/bwks/sherpa/commit/3612b00eaf8bcf43269a007fdc649da7ae0def7f))
- Cisco iosxr user template by @bwks ([9327759](https://github.com/bwks/sherpa/commit/9327759275987f9b066def978aa5e10c0d91a0db))
- Cisco iosxe template by @bwks ([110caee](https://github.com/bwks/sherpa/commit/110caee7ab1094dccfa3608c2ab00787201ea13c))
- Cisco ios by @bwks ([d87f6b5](https://github.com/bwks/sherpa/commit/d87f6b58176ee2bcd91de4c0fac85a0488de311e))
- Cisco asa template user by @bwks ([0954c66](https://github.com/bwks/sherpa/commit/0954c664707cce36436821ff4fe73631ced775b4))
- Cisco iosxr template by @bwks ([abe02f7](https://github.com/bwks/sherpa/commit/abe02f78abc918cd5d780f635ec4931269391319))
- Cisco iosxe dns by @bwks ([c218d01](https://github.com/bwks/sherpa/commit/c218d01c5085212b76f9c3224f9005d4026c8168))
- Cisco ios dns by @bwks ([942b173](https://github.com/bwks/sherpa/commit/942b173f125e46e72ce517f79bf0bd7393739123))
- Cisco asav dns by @bwks ([9b3f3c5](https://github.com/bwks/sherpa/commit/9b3f3c5f4795ff20864541ed4bcf6ab4d4bffc1a))
- Cisco asa template by @bwks ([28b6681](https://github.com/bwks/sherpa/commit/28b668131a90774b3cbd9d88ff8676414734a020))
- Cisco iosxr by @bwks ([d4cbe28](https://github.com/bwks/sherpa/commit/d4cbe28a556edbdf6ebf2853541b6d00b07a8d55))
- Cisco nxos by @bwks ([9663f34](https://github.com/bwks/sherpa/commit/9663f34377e9b8aef99d80cd38a55b42078fc098))
- Cisco ios template by @bwks ([9413be2](https://github.com/bwks/sherpa/commit/9413be29745bb8e3193c2bf7d2bed85f550a8851))
- Cisco iosxe template by @bwks ([25d36bd](https://github.com/bwks/sherpa/commit/25d36bd70a1ad2fb73972da0297feb4c6c0bc4b1))
- Cisco iosxr by @bwks ([f901215](https://github.com/bwks/sherpa/commit/f901215257bfc3431b9d5f3e9bcee63e75cbd0ec))
- Cisco asa and nexus by @bwks ([d555a55](https://github.com/bwks/sherpa/commit/d555a55b9109aa5801e0e95051707b496e2fb02f))

### Documentation

- Doctor command by @bwks ([7afc4bb](https://github.com/bwks/sherpa/commit/7afc4bb0a1e012e756787fb3b659b23d5eefdcf4))
- Docker compose by @bwks ([80bc95f](https://github.com/bwks/sherpa/commit/80bc95f8656d412b9152e1fc484d4db990a33582))
- Docs by @bwks ([15dd720](https://github.com/bwks/sherpa/commit/15dd720b969a1e577664e166cd802fa4ca82fdc3))
- Docs by @bwks ([258d5e9](https://github.com/bwks/sherpa/commit/258d5e9e157fd0a7adb02feec666b1920fa0e901))
- Docs by @bwks ([5cf3722](https://github.com/bwks/sherpa/commit/5cf37221bed01544de66cedc648abe8dad359577))
- Docs by @bwks ([4648d4f](https://github.com/bwks/sherpa/commit/4648d4fec336e85b4136eb98ef9a6cbefb57e01b))
- Docs, remove unused imports by @bwks ([6b9d330](https://github.com/bwks/sherpa/commit/6b9d330129b446b4b42a5d100e5d2842856352a1))
- Docs by @bwks ([1a1ccf3](https://github.com/bwks/sherpa/commit/1a1ccf3661465d5144f1a0c26de889ec29d7e4dc))
- Docs by @bwks ([d92ac9b](https://github.com/bwks/sherpa/commit/d92ac9bbaa0bdd8bdc91d15816d7eaa090b96d07))
- Docs by @bwks ([cc3e8da](https://github.com/bwks/sherpa/commit/cc3e8dabc09f0232732f434757ed067aea4050d0))
- Docs by @bwks ([561a64e](https://github.com/bwks/sherpa/commit/561a64eea68ac966457d8d4ff439e439c356e7b9))

### Features

- Features from client up by @bwks ([b02bd6f](https://github.com/bwks/sherpa/commit/b02bd6f0d9e41b8b8ac8ae50a7f7d47a1a4efb36))

### Miscellaneous

- Version bump by @bwks ([ab262c3](https://github.com/bwks/sherpa/commit/ab262c38cc8e90c8a78ed6e3cbff3d10674f5cdf))
- Github actions by @bwks ([39420f6](https://github.com/bwks/sherpa/commit/39420f68c78e536eeb14a92ef95a05536dee14bb))
- Version bump by @bwks ([4b35866](https://github.com/bwks/sherpa/commit/4b35866d84ed7715200deccf3317fe2860a43364))
- Update default devices by @bwks ([cacd6dc](https://github.com/bwks/sherpa/commit/cacd6dc20afda1ac66c1c8325a50a66f18c557b8))
- New client command by @bwks ([2948d10](https://github.com/bwks/sherpa/commit/2948d10bb68cc0b51c0f646bc4bddb77d992f662))
- Removed unused unikernel command by @bwks ([13418ed](https://github.com/bwks/sherpa/commit/13418ed8c137b2671d59836b98a36ca47071bfbf))
- Container  commands by @bwks ([8eb012d](https://github.com/bwks/sherpa/commit/8eb012d7a31f6006ad802f20e6203910f2a955b3))
- Remove unused import by @bwks ([4bc0682](https://github.com/bwks/sherpa/commit/4bc06829ec3c42ef79facd782fbc8873c5ac8c83))
- Down/resume commands by @bwks ([6b31092](https://github.com/bwks/sherpa/commit/6b3109293f298d84dd5a7358fae54c69a2ad3490))
- Bignumint warning fix by @bwks ([b1106da](https://github.com/bwks/sherpa/commit/b1106dad7d518085001e63ed6a16d045c1815a98))
- Init command by @bwks ([7cb020f](https://github.com/bwks/sherpa/commit/7cb020ffee503f269756f63fc35c9d3a73853a8e))
- Windows paths by @bwks ([6a53c42](https://github.com/bwks/sherpa/commit/6a53c42fa584b7ac3f0273bee4d08f29dd3780aa))
- Init comand by @bwks ([61b63cb](https://github.com/bwks/sherpa/commit/61b63cb56cdd81c0b8a11507241effcc59d37b2a))
- Path fixes for windows by @bwks ([87c7106](https://github.com/bwks/sherpa/commit/87c710666aae5aaece01538d004c809a87c67857))
- Windows client fixes by @bwks ([61aea18](https://github.com/bwks/sherpa/commit/61aea18371b66bfe1477ee9e3619ac11ada3235f))
- Arista aboot dir by @bwks ([561efb0](https://github.com/bwks/sherpa/commit/561efb0f4e7d122a457cb2ced12542590cad944a))
- Up streaming web-ui lab status by @bwks ([993e10a](https://github.com/bwks/sherpa/commit/993e10a76437d573b759c894ea99eee3d8e7d6f6))
- Up streaming web-ui lab status by @bwks ([3e5d903](https://github.com/bwks/sherpa/commit/3e5d9036754e27d762419d4fcc3df23afff437b4))
- Destroy html streaming response by @bwks ([d6b5070](https://github.com/bwks/sherpa/commit/d6b5070a2911ad3f220a873d6dfb0173e958ac44))
- Destroy progress streaming by @bwks ([ebfe743](https://github.com/bwks/sherpa/commit/ebfe74309a555d21bd615dae9404d17abc9c1afb))
- Update up status icons and messages by @bwks ([d6eb24b](https://github.com/bwks/sherpa/commit/d6eb24b3da37c98ee8b2dc0cd7e7e679336a0155))
- Remote latest flag by @bwks ([cbefd1a](https://github.com/bwks/sherpa/commit/cbefd1aedd0223aede5d3a1e908e15f03d2026c3))
- Labs view for admins by @bwks ([0737477](https://github.com/bwks/sherpa/commit/07374770fa210d6fb8a0bdd2e427b39141e10cc9))
- Node image admin pages and double default bug by @bwks ([ed556f8](https://github.com/bwks/sherpa/commit/ed556f82a6c61929aad2f17a9790e8a0b4b9554c))
- Rename node_config to node_image in db by @bwks ([80201d3](https://github.com/bwks/sherpa/commit/80201d3bf32fc74b45fd3b03a1fbe970018bdfc1))
- Roll back active node_config setting by @bwks ([3045451](https://github.com/bwks/sherpa/commit/3045451934e0f43f6b697438668982b054dd8fea))
- Container imags by @bwks ([50d3783](https://github.com/bwks/sherpa/commit/50d37835fc43f76393b55fb4778eb1cbe2926fd7))
- Scan vm images and impor to db by @bwks ([b8069cc](https://github.com/bwks/sherpa/commit/b8069ccd980b762e21232d884ca09c0e9d60aa69))
- Set node seed values to inactive by @bwks ([a780b11](https://github.com/bwks/sherpa/commit/a780b113eb2a02050d8b582fb7f8d0a4e5ea1c87))
- Add active flag by @bwks ([f26e589](https://github.com/bwks/sherpa/commit/f26e589d6d2babec52cf0e40a2351fecfb61a612))
- List images by @bwks ([148e665](https://github.com/bwks/sherpa/commit/148e66517ab2929a04bc94f4c5a3bfa2b51f33ba))
- Image import by @bwks ([d2787f8](https://github.com/bwks/sherpa/commit/d2787f8cde0a4cdd4e521e0807b399d12a98442a))
- Clean command by @bwks ([0274272](https://github.com/bwks/sherpa/commit/0274272ce95ea32e703538b6440ddfb547932617))
- Link details for cli by @bwks ([6b9e426](https://github.com/bwks/sherpa/commit/6b9e4269b502826833bc270d9dbb79433e902e15))
- Descriptions by @bwks ([db54b31](https://github.com/bwks/sherpa/commit/db54b31ee8df8dc140d4ade8438431d6530b2928))
- Lab link/bridge details by @bwks ([b1e0088](https://github.com/bwks/sherpa/commit/b1e0088bb6f3e9d4ffaff0309a2e020070cd01ee))
- Db back references by @bwks ([fab9ce0](https://github.com/bwks/sherpa/commit/fab9ce0f513ec6add4c6f9a7e74384e1cc4c29ad))
- Migrate inspect and destroy by @bwks ([413aec1](https://github.com/bwks/sherpa/commit/413aec194dd7700633eec8bd3260291b07d0f8ee))
- Migrate up command to ws by @bwks ([9d0aa12](https://github.com/bwks/sherpa/commit/9d0aa12cc1834d11e955b37cb993fdffdbcd7e5a))
- Obey clippy by @bwks ([be39f7e](https://github.com/bwks/sherpa/commit/be39f7e87d32dcdbd413bef94d683a912cf2ee37))
- Node state column by @bwks ([87bf920](https://github.com/bwks/sherpa/commit/87bf920f217c1b91fbeb14d375a671ff96ded71f))
- Dev scripts by @bwks ([096094c](https://github.com/bwks/sherpa/commit/096094c685a13b2ef2a8d9ca5dcc23f4acd4ed3b))
- Update tests by @bwks ([6449f2e](https://github.com/bwks/sherpa/commit/6449f2ea79e06de69812e755431d241ef55fe903))
- Node state by @bwks ([df5b349](https://github.com/bwks/sherpa/commit/df5b3497867f9873ba7e883b04ea9d34081d5dcb))
- Add node state to db by @bwks ([bba314c](https://github.com/bwks/sherpa/commit/bba314cc3566577e608f0f24b855f1144800ef8b))
- Add referential delete to db by @bwks ([f9d8329](https://github.com/bwks/sherpa/commit/f9d8329127b956d204b9c1b17bcd816b4efd897e))
- Add management ipv4 address t db by @bwks ([f10cf79](https://github.com/bwks/sherpa/commit/f10cf79da01fc74311fa9611ab3477ec6f2bd502))
- Add container nodes to ssh config by @bwks ([de11ffa](https://github.com/bwks/sherpa/commit/de11ffa47becb8ab49ad3798d5f304fedae285b5))
- Migrate to surrealdb 3.0 by @bwks ([37f2727](https://github.com/bwks/sherpa/commit/37f2727d92a167d7db5ec7139604e00e991b35a1))
- Update node_config urls by @bwks ([05eeca1](https://github.com/bwks/sherpa/commit/05eeca1f78a53164a445b5cfaba4045913623d5a))
- Web ui for default node_config by @bwks ([bce0607](https://github.com/bwks/sherpa/commit/bce060700a2e6ff13fc3b9bff5ef54f67ec92996))
- Phase 1 web-ui/db update for multi-version by @bwks ([396f408](https://github.com/bwks/sherpa/commit/396f40836c0ca8b1a66664b76bab4214e773a4a3))
- Version editing by @bwks ([614ad2a](https://github.com/bwks/sherpa/commit/614ad2ad5c07cff48a6faf5a54852f65271156d7))
- How default nodes in web-ui by @bwks ([77dc9f8](https://github.com/bwks/sherpa/commit/77dc9f84e0b4b97c1ccfea35f9ff55e939747b63))
- Set default value on node_config db model by @bwks ([c32f095](https://github.com/bwks/sherpa/commit/c32f095feb6216cabfbe122ade3bc1d8a8cce470))
- Node_config edit by @bwks ([0f6e426](https://github.com/bwks/sherpa/commit/0f6e426ae44669cd6b727b2e53946efdc382b78e))
- Vm/contaner image validation by @bwks ([c819a3b](https://github.com/bwks/sherpa/commit/c819a3b461315c1621f2ba688171d48b669173ad))
- Handle options by @bwks ([61b09a7](https://github.com/bwks/sherpa/commit/61b09a78751625bd8e69438a66d91d4f066261d3))
- Node config webui by @bwks ([ce46da4](https://github.com/bwks/sherpa/commit/ce46da441b064ebd6fb0692b36ca3c75065588df))
- Admin dashboard by @bwks ([23e4774](https://github.com/bwks/sherpa/commit/23e4774f02c0f3a3308dfbe903b84024abd59168))
- Profile web page by @bwks ([9851256](https://github.com/bwks/sherpa/commit/985125699a47d8b3484ad8a012c008bd6bcef934))
- Lab details page by @bwks ([d2f9029](https://github.com/bwks/sherpa/commit/d2f9029d0b9d3a8d03c51148349ae53021761d9d))
- User reg by @bwks ([a2ce95a](https://github.com/bwks/sherpa/commit/a2ce95aa72931dccc0b9ba9ab014ef1d7b771be1))
- Login/register pages by @bwks ([daa4e27](https://github.com/bwks/sherpa/commit/daa4e27670f0eba60d15168ffc8c662d19b45c89))
- Initial webui stubs by @bwks ([172e2b2](https://github.com/bwks/sherpa/commit/172e2b28ca0109059cb276e28af39ae0d4e8d854))
- Inspect api endpoint by @bwks ([8116d3f](https://github.com/bwks/sherpa/commit/8116d3fa2a2675d13cb2a61411b08fd29acf3385))
- Format log timestamps by @bwks ([779287b](https://github.com/bwks/sherpa/commit/779287b4fbc4ed786335118d5fdb2c71e29e59e8))
- Client cert management by @bwks ([15fab1e](https://github.com/bwks/sherpa/commit/15fab1ebe240dd3e1ae64276eb1279c95a79047f))
- Use server cert for secure client connections by @bwks ([0741c4b](https://github.com/bwks/sherpa/commit/0741c4b7166325b10288ad65982fb1c661ecf7f4))
- Initial tls implementation by @bwks ([b5cc5b9](https://github.com/bwks/sherpa/commit/b5cc5b98e13c8779a0ec1e27850566fedf78435d))
- Jiff migration by @bwks ([993b783](https://github.com/bwks/sherpa/commit/993b783a1483eddf987d8bd1d25af183d1eb743e))
- Tables by @bwks ([48aefb4](https://github.com/bwks/sherpa/commit/48aefb4a2b76b2eb8e65d54455d6fc606a535b4b))
- Table implementation by @bwks ([b4a11ab](https://github.com/bwks/sherpa/commit/b4a11abf0ebb670810010aa7ff90aca1f834de4f))
- Formatting outputs by @bwks ([dcbfaeb](https://github.com/bwks/sherpa/commit/dcbfaeb5d4a13a945f0121cb520258c8773a817a))
- Rpc errors by @bwks ([a35359d](https://github.com/bwks/sherpa/commit/a35359d539b4d91ff8983a8060e91fcd3075ce15))
- Node status by @bwks ([039d976](https://github.com/bwks/sherpa/commit/039d97603931b6c00de1e14f03b2d00382ba8682))
- Graceful close of rpc/websocket conenction by @bwks ([b9cacbc](https://github.com/bwks/sherpa/commit/b9cacbc646c1d6bfb2ab9e48bd2285ba2bcb1cfa))
- Clean up by @bwks ([9dec93a](https://github.com/bwks/sherpa/commit/9dec93a2fe69e5c620f197d7dae337265875da0a))
- Stub out sherpactl cmd/functions by @bwks ([8cce82c](https://github.com/bwks/sherpa/commit/8cce82c0edbe42f499bc191041454f1f5be6df13))
- Auth by @bwks ([0a0f748](https://github.com/bwks/sherpa/commit/0a0f7486901e4ce5452cea0aedf1478d6c02ab17))
- Auth impl by @bwks ([dad45f5](https://github.com/bwks/sherpa/commit/dad45f5783eeb6e73a0cf071b1dce882cacfa0b5))
- Auth stubs by @bwks ([1532689](https://github.com/bwks/sherpa/commit/1532689255716305017327bf05d98979fd22cc41))
- Auth stubs by @bwks ([4a6d788](https://github.com/bwks/sherpa/commit/4a6d78897324a9a1d0b0e584207df435705e1ee9))
- Utils logging by @bwks ([0a8d8ea](https://github.com/bwks/sherpa/commit/0a8d8ea9ae06576afb652dff040c8d1d32260a70))
- Infra service logging by @bwks ([e2a833b](https://github.com/bwks/sherpa/commit/e2a833b5a795c4d1dcffe4239ba733f61dbf936d))
- Logging for container crate by @bwks ([d93bbc6](https://github.com/bwks/sherpa/commit/d93bbc6383ddb9b51aa967bb0c0c28ab5fc91141))
- Logging/tracing by @bwks ([d171c89](https://github.com/bwks/sherpa/commit/d171c89d263782e638946dc2e697da763c74c2d2))
- Systemd service by @bwks ([2a56cb8](https://github.com/bwks/sherpa/commit/2a56cb83e5c900d369003a0b4651d675c16d40e2))
- Remove unused imports by @bwks ([29ac7dd](https://github.com/bwks/sherpa/commit/29ac7dd0adf4e9638097e1f587de0efea4db61e4))
- Ignore test toml files by @bwks ([ca12f4b](https://github.com/bwks/sherpa/commit/ca12f4b9d8c947a6abda3a7e4ba30b398f601217))
- Add username to requests by @bwks ([a2fa6d7](https://github.com/bwks/sherpa/commit/a2fa6d7d7908cb198d39db7d97871b6fb5f45380))
- Bridges + validators by @bwks ([e43560e](https://github.com/bwks/sherpa/commit/e43560e3bfb542db7eb3d563bed2892f29b24750))
- SSH config by @bwks ([3c4ac7d](https://github.com/bwks/sherpa/commit/3c4ac7ddf371d40b82428988687dc4dba2bb22d6))
- Server listen port/ip by @bwks ([0936742](https://github.com/bwks/sherpa/commit/0936742cae8374adc1195f4472c58455e027654f))
- Ssh config files by @bwks ([4a5ea1c](https://github.com/bwks/sherpa/commit/4a5ea1c7c7583badeb6a71f0873993676e3a0278))
- Local ssh config by @bwks ([6ff0318](https://github.com/bwks/sherpa/commit/6ff0318050d2f5ceec532dd6fc409347917c2ee6))
- Sonic/flatcar ztp by @bwks ([3e2fb4e](https://github.com/bwks/sherpa/commit/3e2fb4e382579ee0162647b4ca66a7687c66e259))
- Cisco ASA by @bwks ([18b1e93](https://github.com/bwks/sherpa/commit/18b1e93d0dd05e24030805beb653c26ab62db973))
- Arista veos by @bwks ([7417864](https://github.com/bwks/sherpa/commit/74178642d0650371070cc8d11b0d9110869dbdc9))
- Ceos/veos node models in up working. by @bwks ([38135c2](https://github.com/bwks/sherpa/commit/38135c2c1c99ee53ae9737bf4a4bd065545b88c1))
- Destroy ws impl by @bwks ([07a596d](https://github.com/bwks/sherpa/commit/07a596d7892cb33edbfba58180708ac04ea36d91))
- Inspect client command by @bwks ([3831a92](https://github.com/bwks/sherpa/commit/3831a92f959136a635a737fbe979106cbc7e6ba2))
- Lab inspection handler by @bwks ([60f53b9](https://github.com/bwks/sherpa/commit/60f53b9b1ab27ca9fc37c532aab406241ce8eb72))
- Core rpc functionality by @bwks ([c94aa29](https://github.com/bwks/sherpa/commit/c94aa291d8d9294a47c5dc2f451cd9ab58d5c506))
- Websockets working by @bwks ([0e55b12](https://github.com/bwks/sherpa/commit/0e55b1230b3bcd36bbe59beb07971c7b94117055))
- Inital serer stub by @bwks ([41677b1](https://github.com/bwks/sherpa/commit/41677b135af4704f720507ca567d03fe4b23f780))
- Manifest validator + command by @bwks ([036226a](https://github.com/bwks/sherpa/commit/036226a9eb9f95f00d0ed9c68864081467ee5cb5))
- Mgmt interfaces linux by @bwks ([f974ece](https://github.com/bwks/sherpa/commit/f974ecef599b9d611ab47381d1439e6bee89150e))
- Link validation by @bwks ([29993f4](https://github.com/bwks/sherpa/commit/29993f490e642d16bf9bb36a8e2aa677821c0c87))
- Db user during init by @bwks ([cb169a6](https://github.com/bwks/sherpa/commit/cb169a691d4abab6d20e470d5e8fb480dd6fdc55))
- Install scripts by @bwks ([0ec277c](https://github.com/bwks/sherpa/commit/0ec277cd7cff02cb8a3fdc0a96d90caa90f65e6a))
- Remove unneded sql by @bwks ([0c932f2](https://github.com/bwks/sherpa/commit/0c932f20d96343fc159877de02412143cce8490a))
- Project tasks by @bwks ([7d7ab44](https://github.com/bwks/sherpa/commit/7d7ab44783bebc014e9a1e33eca1207687a7494c))
- Change to private bridge, update destroy bridge prefix by @bwks ([213aae9](https://github.com/bwks/sherpa/commit/213aae9fe2873e81a576af41f68ce5e3d4b3f30c))
- Bridge interface connections by @bwks ([b5b5f05](https://github.com/bwks/sherpa/commit/b5b5f05a5b52b192b3d97d0ecf27e15612de1ef1))
- Clean up interface logic by @bwks ([67cc016](https://github.com/bwks/sherpa/commit/67cc0167f3fb1365e10efeab75f7e8af35bef68f))
- More clean up by @bwks ([db36322](https://github.com/bwks/sherpa/commit/db36322f889bc8962b9aeaa1c29d66b3e7001014))
- Clean up by @bwks ([b86ca5f](https://github.com/bwks/sherpa/commit/b86ca5f663f5bba3b29c1d65b01c81b5697489db))
- Clean up by @bwks ([b237c9d](https://github.com/bwks/sherpa/commit/b237c9d710bb4a554217477aed4345a550c75a7a))
- Node iterface mapping by @bwks ([4cc1f0c](https://github.com/bwks/sherpa/commit/4cc1f0c59b1ef55a167cb6424cdb8978a5aa0202))
- Manifest link processing by @bwks ([41f5458](https://github.com/bwks/sherpa/commit/41f545815eda645c8eb1ae650b5ac925b07de595))
- Update imports by @bwks ([781b5c8](https://github.com/bwks/sherpa/commit/781b5c8f9679221e3ffb3d9d958eeaf929341593))
- Migrate util/data to shared lib by @bwks ([ab8604d](https://github.com/bwks/sherpa/commit/ab8604d554f6be8bace0fe3807d640296da9d967))
- Moved konst to shared crate. work on private bridge by @bwks ([ffc5edb](https://github.com/bwks/sherpa/commit/ffc5edba7ebc29b7873d3e133ec11bbb2eedab4f))
- Add bridge to manifest/db/etc by @bwks ([c74ac23](https://github.com/bwks/sherpa/commit/c74ac23fcee1c6e23d49be47f4393e578940d88d))
- P2p container links working by @bwks ([9f33ab6](https://github.com/bwks/sherpa/commit/9f33ab68e128e80e283cf00cefca1e09be98a3ac))
- Naming/docs by @bwks ([216419e](https://github.com/bwks/sherpa/commit/216419e3919a286cd7c839f612e11440d09e3a4b))
- Add lldp by @bwks ([94ad94d](https://github.com/bwks/sherpa/commit/94ad94d08f6e6b0afe0694723352f0b3daad405d))
- Management network updates by @bwks ([b2cd06e](https://github.com/bwks/sherpa/commit/b2cd06ec3a8f1ef089ade24b8782557416fef5fc))
- Reserved network per node by @bwks ([723c7e6](https://github.com/bwks/sherpa/commit/723c7e6f9baa1451867500c54fb5036cf11c744e))
- Dedicated isolated brideg per node by @bwks ([19f5290](https://github.com/bwks/sherpa/commit/19f5290b433e7f1d19135700f3c91f5ebc0fb1cd))
- Node config ids by @bwks ([342514f](https://github.com/bwks/sherpa/commit/342514fd9962104749ebcb20213aaab366b902fd))
- Lab user by @bwks ([f313db3](https://github.com/bwks/sherpa/commit/f313db398836b237da41fcd3882ef27386db4749))
- DB connection settings by @bwks ([dc653e4](https://github.com/bwks/sherpa/commit/dc653e4ea36803179b2bee0d477da9c9e3b27c32))
- Check for existing lab by @bwks ([ea303b4](https://github.com/bwks/sherpa/commit/ea303b46e71c43ae3489676f1c9615238f56142c))
- Change inv management to conf managment by @bwks ([8c27ca5](https://github.com/bwks/sherpa/commit/8c27ca525a291cc447d08c2805026a4850dcb246))
- Update init command by @bwks ([83438eb](https://github.com/bwks/sherpa/commit/83438eba77d723dfbd3cdbd27df1049b3afb8384))
- Node config from database by @bwks ([919e0e7](https://github.com/bwks/sherpa/commit/919e0e7842c967bba1990a19475897f2b7e0c5ae))
- Id getters by @bwks ([c6e425b](https://github.com/bwks/sherpa/commit/c6e425b490e3f453d606094cb5b5c3af232121a3))
- Link index by @bwks ([8142169](https://github.com/bwks/sherpa/commit/8142169e665af7656e9e1b923f485394c679bdda))
- Link crud by @bwks ([04b89dc](https://github.com/bwks/sherpa/commit/04b89dcacef78eac5a1bb374eba590a4e4000d99))
- Node crud by @bwks ([76e7c19](https://github.com/bwks/sherpa/commit/76e7c19dfd7d434ba07f9c6c1c03bdcfb9c01997))
- Db schema seperation by @bwks ([6bb5ef7](https://github.com/bwks/sherpa/commit/6bb5ef703f0d4808869b019f24d706dfa77e58ee))
- Lab crud by @bwks ([fe1db3b](https://github.com/bwks/sherpa/commit/fe1db3b6a65ef758af879cf3c6745455bf004119))
- Lab crud by @bwks ([f3e0c9a](https://github.com/bwks/sherpa/commit/f3e0c9acb620a3ff42a9e6dbc6b6598e0d789e95))
- User crud by @bwks ([4994706](https://github.com/bwks/sherpa/commit/4994706147be698e8a8a3c9ba3e21ca73bc75d5a))
- Db schema by @bwks ([de70f4e](https://github.com/bwks/sherpa/commit/de70f4e800a2b545a51ae0ef5e97a7ee37f9314c))
- Node_config tests by @bwks ([88fd139](https://github.com/bwks/sherpa/commit/88fd13935a22134aa4915961b3e6653bd217ab9a))
- Node_config tests by @bwks ([2bbfc6e](https://github.com/bwks/sherpa/commit/2bbfc6e68c6fa82ae8d51dbc23915df91e069bd8))
- Node_model seeders by @bwks ([fe9c914](https://github.com/bwks/sherpa/commit/fe9c9147d864524c98188d8fd5ce1a1a40de71eb))
- Add nodes to db init by @bwks ([ab6f6fc](https://github.com/bwks/sherpa/commit/ab6f6fcab2608271e07e33d11336c8356bb42944))
- Db related by @bwks ([33df142](https://github.com/bwks/sherpa/commit/33df14230c92282b8369abc48d94b8d6a17baf5c))
- Renamed dev -> node, update schema, some clean up by @bwks ([3a9b803](https://github.com/bwks/sherpa/commit/3a9b803b165194e9a5b9deefba7b4164103f482a))
- Update gitignore by @bwks ([bdf33eb](https://github.com/bwks/sherpa/commit/bdf33eb32135080e4ef92871df6326fb9ab4b87d))
- Cargo lock changes by @bwks ([963e5f7](https://github.com/bwks/sherpa/commit/963e5f760fb8f4764940387ecb82cc617b4ba9c7))
- Database massaging by @bwks ([0b81846](https://github.com/bwks/sherpa/commit/0b81846d22b4ca3f402b0831e17286a012907f7e))
- Lab links to db by @bwks ([2706733](https://github.com/bwks/sherpa/commit/2706733e87d431d9f5a36d34f89f0c23268acc32))
- Do models by @bwks ([03608fa](https://github.com/bwks/sherpa/commit/03608faece2dd931033075efeac0b65a00246599))
- Vm -> container connectivity + DB modeling by @bwks ([537b91e](https://github.com/bwks/sherpa/commit/537b91ed34ea274fbfb456fd33b145c6cb670a4f))
- Add bridged connections for p2p links

This allows for packet capture at the interface level and connectivity
between vms and containers by @bwks ([433e6de](https://github.com/bwks/sherpa/commit/433e6dee3820d53a8d99dfc7534fb1beb597029d))
- Surrealdb container by @bwks ([7f67953](https://github.com/bwks/sherpa/commit/7f67953c4d70c715c2ee765a96b12c867c3543d2))
- Clean up by @bwks ([22410a7](https://github.com/bwks/sherpa/commit/22410a73a88d2253ecdb0c1cedef9b2c116c6265))
- Move lab dir to dir under /opt/sherpa/labs/<lab-id> by @bwks ([90b3bf5](https://github.com/bwks/sherpa/commit/90b3bf5d7cb494ae5387ab4e9942123429adc685))
- Remove unessecary disk cloning and clean up by @bwks ([c7ff847](https://github.com/bwks/sherpa/commit/c7ff847e7011fc9c3cf7844e842abb2edbe94f4e))
- Add FTD, add SRL/cEOS containers, + many more by @bwks ([1941b96](https://github.com/bwks/sherpa/commit/1941b967d5c727740adaec8029e00f4ced041641))
- Change devices to nodes and update config paths by @bwks ([8d72cc9](https://github.com/bwks/sherpa/commit/8d72cc9bcbd48f9af017a3ef08df2106c5398a3f))
- Add blogs by @bwks ([0c0486e](https://github.com/bwks/sherpa/commit/0c0486e7e39b1692a120d3e6c921f47ed944da85))
- Ise mgmt ip make it required by @bwks ([d3af8de](https://github.com/bwks/sherpa/commit/d3af8de96a1a318db56658178e90cb703cc1f750))
- Alpine linux / cisco ise by @bwks ([1cfbdff](https://github.com/bwks/sherpa/commit/1cfbdff159934ca2233cec8aab3e2af7a288523f))
- BSD nodes by @bwks ([054ca67](https://github.com/bwks/sherpa/commit/054ca67cca5ba523a7cf65f493c8f3badbf00cd0))
- Static ip assignments by @bwks ([fcd6437](https://github.com/bwks/sherpa/commit/fcd64373487285c6e681e89b69badc3f9769daf8))
- Cumulus static ips by @bwks ([0130f82](https://github.com/bwks/sherpa/commit/0130f8276ecab25ca86201e2cf603dbb266da4c4))
- Update templates to use static ip's by @bwks ([f3a5138](https://github.com/bwks/sherpa/commit/f3a5138e64fa11f1f22659a78a06f6f7cbdce5f7))
- Iosxrv/juniper devcies by @bwks ([8011d80](https://github.com/bwks/sherpa/commit/8011d80be2bf2742f806d51f1f6cad87685a3215))
- Xr9kv by @bwks ([09b9846](https://github.com/bwks/sherpa/commit/09b984610cc215900d5b61af7cab297a86406e27))
- Nexus9300 by @bwks ([ebc73b7](https://github.com/bwks/sherpa/commit/ebc73b7a2dc2f86d68704706c181ec40684f8fee))
- Sonic_linux by @bwks ([2212a96](https://github.com/bwks/sherpa/commit/2212a966acbff7163a4bc69ff8c44b4612f8d355))
- Sonic linux by @bwks ([1f422bd](https://github.com/bwks/sherpa/commit/1f422bdf425eff5fcaafd9a0b09d7c4679022365))
- Iosvl2 by @bwks ([e253c0f](https://github.com/bwks/sherpa/commit/e253c0f263563ff4cd80a2ff12c7a11ce271a334))
- Blank disk images by @bwks ([75800a7](https://github.com/bwks/sherpa/commit/75800a73af672a7e79d8aedea9aa5761d1743cc0))
- Move import to a subcommand of image and iosxe template updates by @bwks ([416c13d](https://github.com/bwks/sherpa/commit/416c13d2ca7e39947a213c1e8c86aa7b53835fb8))
- Windows server by @bwks ([215f679](https://github.com/bwks/sherpa/commit/215f6799c56b0ff7f4e4a2fd4b48e2b10b0e7b17))
- Aruba AOSCX by @bwks ([49245b1](https://github.com/bwks/sherpa/commit/49245b1bdfaaab5aca24c6b45ce16b15a61e4220))
- Update to use /opt/sherpa directory by @bwks ([d2654fd](https://github.com/bwks/sherpa/commit/d2654fd5c6322c4582a0e09531eeb97deb8c52e5))
- Add default nodes by @bwks ([2612d27](https://github.com/bwks/sherpa/commit/2612d276dd6fad1d025921634172288673f4da51))
- Add manifest.rs back by @bwks ([628d831](https://github.com/bwks/sherpa/commit/628d83185410e425265396c5398c5a24fe72317f))
- Node params and change device to node by @bwks ([a98db8c](https://github.com/bwks/sherpa/commit/a98db8c7f38468e3bd3c93f722951f5cbb111b9b))
- Remove .bu file by @bwks ([325ae77](https://github.com/bwks/sherpa/commit/325ae77876ce0c4a185298eee03a044d26b527c0))
- Add openbsd by @bwks ([4eb82ab](https://github.com/bwks/sherpa/commit/4eb82abcd9198fd0699308c33daf397b0a3ad4f5))
- Set device ip addresses by @bwks ([22fd5dd](https://github.com/bwks/sherpa/commit/22fd5ddec777fa9061ad672db715ba46eb3b4139))
- Client/server model by @bwks ([99d88b7](https://github.com/bwks/sherpa/commit/99d88b727a1b68eb444b0d1d6910efa326e11059))
- Moved crates to crates dir and stub out api server endpoints by @bwks ([6039885](https://github.com/bwks/sherpa/commit/6039885cbc883b20b6dcb2acda8b89390c2886bc))
- Unused import by @bwks ([ac579a6](https://github.com/bwks/sherpa/commit/ac579a6209e808d126fd77b971519b45141a467a))
- Use macro for interfaces by @bwks ([8f0b71d](https://github.com/bwks/sherpa/commit/8f0b71d9bf96b8da5d5c5789f59a14f701065149))
- Interfaces by @bwks ([d6bebb6](https://github.com/bwks/sherpa/commit/d6bebb61bad19b3e8a0a73c7a24b1483a203c328))
- Add interface names to libvirt xml by @bwks ([13af941](https://github.com/bwks/sherpa/commit/13af941544255a0cac84df86d0fba83369cde891))
- Use detailed links by @bwks ([08b8d90](https://github.com/bwks/sherpa/commit/08b8d9097b25f043e8bfc8ae0d3d4ebace5e8142))
- Use interface names instead of index numbers by @bwks ([41d123e](https://github.com/bwks/sherpa/commit/41d123e5e27ecfe29f46cbc68fdc4057465cf0ac))
- Igore non-project files by @bwks ([bd882fa](https://github.com/bwks/sherpa/commit/bd882fa0ffcfe12eac1533584e1f17057dd8a6dd))
- Sonic Linux ZTP by @bwks ([56c9b0c](https://github.com/bwks/sherpa/commit/56c9b0c846f73cb2ae232ec2ea4ff19456bb9e5c))
- Sonic Linux by @bwks ([b7f6351](https://github.com/bwks/sherpa/commit/b7f635185ffab5867b0f515c9b1d64547ac1b686))
- Obey clippy by @bwks ([591173f](https://github.com/bwks/sherpa/commit/591173f37d36771662af2558be54fea3bbe96623))
- Obey clippy by @bwks ([87d7224](https://github.com/bwks/sherpa/commit/87d72241d91318c8753efed579e80d6956be1d87))
- Bridge interface by @bwks ([942d7f0](https://github.com/bwks/sherpa/commit/942d7f0b75295008d533ce1649d945d3ddbce811))
- Migrate to ipnet by @bwks ([7a1aa7e](https://github.com/bwks/sherpa/commit/7a1aa7effa6f98b28769c15d6bfb66622c0eb053))
- Lab subnets by @bwks ([f315f1a](https://github.com/bwks/sherpa/commit/f315f1a18009d50ec1b79edcbdd903a7a752ba3b))
- Dedicated lab networks by @bwks ([2a0dbcf](https://github.com/bwks/sherpa/commit/2a0dbcf32623ad177a20176a0ded96fea534da7f))
- Device ztp + working on SONiC by @bwks ([f9c88ae](https://github.com/bwks/sherpa/commit/f9c88ae24f1106db27b27424530b8ea744bbab4f))
- Update lab vm/containr ids by @bwks ([04d3b37](https://github.com/bwks/sherpa/commit/04d3b37414e9a4a66fb77c61fc9f3d1e8376aa3f))
- Update lab vm/containr ids by @bwks ([11e84a8](https://github.com/bwks/sherpa/commit/11e84a8ff6ce91b5e623b11209e2464e36a4b046))
- Compare DHCP via MAC address rather than hostname by @bwks ([4fe570e](https://github.com/bwks/sherpa/commit/4fe570ed8c07e33885c9731e55385c62dbfb0478))
- Alpine linux and comainer router workflow by @bwks ([f8cb42b](https://github.com/bwks/sherpa/commit/f8cb42b4505d5050ac58e222b4a1c77205ad5c0f))
- Isolated network + lab router by @bwks ([019ead7](https://github.com/bwks/sherpa/commit/019ead796d2d7124e999a0562d24a108b509feb1))
- Remove mac address device type bindings by @bwks ([932cc65](https://github.com/bwks/sherpa/commit/932cc65fe02861527afb69390d1ba248b8f0010b))
- Container configs by @bwks ([b6b9501](https://github.com/bwks/sherpa/commit/b6b9501e789338e99a29f00a209fb350d6696449))
- Use containers for services by @bwks ([929f40a](https://github.com/bwks/sherpa/commit/929f40affe73745ca2350e21f1cc7d2a0559d226))
- Add dnsmasq config template by @bwks ([1b9b59c](https://github.com/bwks/sherpa/commit/1b9b59c2c25644b83c8a8cba2d94ec07116edd7a))
- Wupdate boot server checks by @bwks ([1fef0f9](https://github.com/bwks/sherpa/commit/1fef0f9803f2036e187bf1468b77103bb93121cb))
- Update boot server checks by @bwks ([c7cb330](https://github.com/bwks/sherpa/commit/c7cb330880b724a7b4b3dc87152a298aa7328582))
- Update inspect and refactor dhcp leases gathering by @bwks ([4ac79bc](https://github.com/bwks/sherpa/commit/4ac79bc344187a0964c6a21a7496bb295abd1939))
- Update inspect and refactor dhcp leases gathering by @bwks ([547285a](https://github.com/bwks/sherpa/commit/547285a4a6af3a24e0f9dad6ff7c40861b4509f7))
- Error context by @bwks ([66afb45](https://github.com/bwks/sherpa/commit/66afb456773d27e5aaea3253390451da38842dbf))
- It compiles by @bwks ([b11b231](https://github.com/bwks/sherpa/commit/b11b2314ecf230ceedbb8850c74a389a06860853))
- Add validate lib by @bwks ([b02e67b](https://github.com/bwks/sherpa/commit/b02e67be582e7d7540ac417d97428b5f2fbf61a7))
- More import fixes: by @bwks ([c2f1424](https://github.com/bwks/sherpa/commit/c2f142433e35e92247fce0fb51fe51dda9f9a9b3))
- More errors by @bwks ([243523e](https://github.com/bwks/sherpa/commit/243523e899a18a0a224c8d0a68d6c9daf14c2543))
- Clean up errors by @bwks ([ac3aaac](https://github.com/bwks/sherpa/commit/ac3aaac0130caa05eb82257fcc41030ebbc25ca0))
- Clean up data module by @bwks ([6bfc37b](https://github.com/bwks/sherpa/commit/6bfc37b67ce6de8d79f44b9f47443f6254d86118))
- Data reorg by @bwks ([a74ea24](https://github.com/bwks/sherpa/commit/a74ea24356a9d473384f2dd191695c59470284b8))
- Update imports by @bwks ([d3b9d50](https://github.com/bwks/sherpa/commit/d3b9d5032dd31c3d3eec7437fc75643b8a1a9bdb))
- Container util by @bwks ([709d251](https://github.com/bwks/sherpa/commit/709d251187c2770cd05672b8aa3a88e3c240860b))
- Add core module by @bwks ([4ec838b](https://github.com/bwks/sherpa/commit/4ec838bf95ac529117828b11f31c13a32bf88a91))
- Initial workspaces layout by @bwks ([95e94ff](https://github.com/bwks/sherpa/commit/95e94ff729867aff5a72c6e4d97c5139586e5390))
- Mgmt network by @bwks ([13c4d5e](https://github.com/bwks/sherpa/commit/13c4d5eb89cce6a218c84a50427113aaa9ffa0cb))
- Lab vms dhcp from boot server by @bwks ([f07b137](https://github.com/bwks/sherpa/commit/f07b1377254bdf2cb6d487a4ffd5ff0a1d7bda41))
- Clean up unused code by @bwks ([770f6c8](https://github.com/bwks/sherpa/commit/770f6c8157963e6f0cedadda9f64ca0134e9a89f))
- Coredns working by @bwks ([1c6364a](https://github.com/bwks/sherpa/commit/1c6364a712ecc91fa23f1cdde2efd810db4791a0))
- Use coredns as dns server by @bwks ([c4c3df5](https://github.com/bwks/sherpa/commit/c4c3df50da65cf0415f04745ff5ff2a063f874f4))
- Container import from disk by @bwks ([0bfd506](https://github.com/bwks/sherpa/commit/0bfd506aa5c4ef397e07ef3362d10f6ceb5f79eb))
- Use bollard for container operations by @bwks ([d9f84f1](https://github.com/bwks/sherpa/commit/d9f84f157e05059db718dbff98276fa0a054f116))
- Add srlinux container download by @bwks ([51024de](https://github.com/bwks/sherpa/commit/51024de2bfd8aa541271c5ace97e5b72204dc99e))
- Update container pull by @bwks ([21075d9](https://github.com/bwks/sherpa/commit/21075d90593b390495709b023d4fa2dee55cc002))
- Container image pull by @bwks ([224fc61](https://github.com/bwks/sherpa/commit/224fc61ea6c2f2e9b7efe2f77bb35c620715f245))
- Moved back to askama by @bwks ([0b7d497](https://github.com/bwks/sherpa/commit/0b7d497e2f95b939b2f19bce032ceed2f4edeb45))
- Networking ztp server by @bwks ([e7abf8c](https://github.com/bwks/sherpa/commit/e7abf8c7a11140aa309160982a3ddddaaa51248a))
- Formatting by @bwks ([d13ba27](https://github.com/bwks/sherpa/commit/d13ba279002dab30ef220afdaf755735e182b2de))
- Typo by @bwks ([d99df92](https://github.com/bwks/sherpa/commit/d99df9269aef1045569dd91136c7d73f1dcf84de))
- Disable updates on flatcar_linux by @bwks ([ba466ed](https://github.com/bwks/sherpa/commit/ba466ed970bf27be249db2bc0ba80d399892b8fd))
- K8s control plane by @bwks ([59d32e6](https://github.com/bwks/sherpa/commit/59d32e68a8a3b189017efd6f7384ad82ddcb0d99))
- K8s certs by @bwks ([a7d261f](https://github.com/bwks/sherpa/commit/a7d261f5710e3c50a64f601350f0a1523db21a64))
- Getting started by @bwks ([8591eb8](https://github.com/bwks/sherpa/commit/8591eb8560f75ab549cc5de920e9cfb0060355ed))
- Disk creation scripts by @bwks ([36904d1](https://github.com/bwks/sherpa/commit/36904d154370b0bb55b5f283554b87e9d4b1f79d))
- Dependencies by @bwks ([d092b29](https://github.com/bwks/sherpa/commit/d092b29e3f659aa38ed60731b7dfabcacf86dd77))
- Add makefile by @bwks ([f1afefa](https://github.com/bwks/sherpa/commit/f1afefa9870e60493255a17dab582aae3f7c383c))
- Add box command by @bwks ([dfecdd0](https://github.com/bwks/sherpa/commit/dfecdd0a21ebbd77a718d92fe656780ea60e320a))
- Ceos working by @bwks ([f444309](https://github.com/bwks/sherpa/commit/f444309230809cfa070b6c04e312e7af6be7f1a3))
- Working on ceos ignition config by @bwks ([d2f0bab](https://github.com/bwks/sherpa/commit/d2f0bab59fc0fc34733b9e274e10233c879a1432))
- Clean up by @bwks ([c6bdb08](https://github.com/bwks/sherpa/commit/c6bdb081b806d098cbc83137e17f35ce5911671b))
- Obey clippy by @bwks ([33a1a72](https://github.com/bwks/sherpa/commit/33a1a723004b2c03efb663656b11aa7e04ff8182))
- Update ssh port for contianer host vms by @bwks ([c9e66d7](https://github.com/bwks/sherpa/commit/c9e66d7deba6999f51290597f0c1269fd3670487))
- Initial arista ceos by @bwks ([a2fb6d7](https://github.com/bwks/sherpa/commit/a2fb6d75540f3f561a90361eba9d9ce07a7aad21))
- Create disk script by @bwks ([f6558ca](https://github.com/bwks/sherpa/commit/f6558ca34bce21fc08ff5e0d48813aa7bdf2e3de))
- Container disk size check by @bwks ([a336e02](https://github.com/bwks/sherpa/commit/a336e02761d9a7d1270625056f9d008cd87d15f0))
- Nokia srlinux by @bwks ([82b6dbf](https://github.com/bwks/sherpa/commit/82b6dbfd054af156316b2ccbc1886209ad6ebeaf))
- Add vm/contanier device kinds by @bwks ([a0b236c](https://github.com/bwks/sherpa/commit/a0b236c46a74ed818782a70e6ae953816b93e4d4))
- Add initial container cli commands by @bwks ([e646be7](https://github.com/bwks/sherpa/commit/e646be729c77447a49d35aebf85d109cc59439f8))
- Juniper vevolved ztp updates by @bwks ([166c73b](https://github.com/bwks/sherpa/commit/166c73b7e5f3330e0fcb6b248b0d0f6740af3e5c))
- Junos blank disk script by @bwks ([caac1d3](https://github.com/bwks/sherpa/commit/caac1d3ccc54f3638cf28eb9ad7d7c0c2e361506))
- Juniper vevolved ztp by @bwks ([cd498a7](https://github.com/bwks/sherpa/commit/cd498a7c2eae95eb475a520a92077ea87ab14102))
- Working on juniper vevolved by @bwks ([c7b443e](https://github.com/bwks/sherpa/commit/c7b443eee690c252733113222b56e91c85128d34))
- Aruba aos template user by @bwks ([29f1c0a](https://github.com/bwks/sherpa/commit/29f1c0a1588f17bbfd65ab1e75181c9d2b860e9d))
- Arista template user by @bwks ([3cd7d17](https://github.com/bwks/sherpa/commit/3cd7d17f83e5add724691f0662d0f5ce849f3b99))
- Juniper vsrx boot and ztp by @bwks ([0e7aabc](https://github.com/bwks/sherpa/commit/0e7aabc855a211910caf0fc654e1e30b98ae5530))
- Update juniper vrouter/switch by @bwks ([de95618](https://github.com/bwks/sherpa/commit/de95618bf3c916b501141061486227c1107aa494))
- Juniper ztp config by @bwks ([a03c373](https://github.com/bwks/sherpa/commit/a03c37319e26429705972a9cac3064fa007231c6))
- Updates for juniper vsrx by @bwks ([55f4c83](https://github.com/bwks/sherpa/commit/55f4c834f4dfd80fa12ec58eb7cca3c0c5bcbb0d))
- Qemu command line args by @bwks ([f27e395](https://github.com/bwks/sherpa/commit/f27e395aa1c28daf070ab9f6d7d7c41d6f0ede0d))
- Add cpu model for domain templates by @bwks ([236b834](https://github.com/bwks/sherpa/commit/236b83459f7f114d431e36738fecf6851e8cde5a))
- Create symlink for latest file by @bwks ([a77d2a9](https://github.com/bwks/sherpa/commit/a77d2a9311b00ec3d749271fc6ef6f7f48ec5928))
- Qemu cmd line args by @bwks ([4128394](https://github.com/bwks/sherpa/commit/4128394fc96c80f7fc328e36f9c067845665e971))
- Flatcar docs by @bwks ([5625125](https://github.com/bwks/sherpa/commit/56251252cdfccfb7bf64e9a3431c311d236d9e50))
- Xml namespace by @bwks ([38446b4](https://github.com/bwks/sherpa/commit/38446b47523f59363d610cb0d9b5b97c90c38603))
- Debug derive by @bwks ([20f5863](https://github.com/bwks/sherpa/commit/20f5863258b78d06868efc73f19ba72fcd95a41b))
- Comments by @bwks ([dc0c6b5](https://github.com/bwks/sherpa/commit/dc0c6b54a132c77ef7b5524def7b12fb75042197))
- Reserved interfaces by @bwks ([e19f09d](https://github.com/bwks/sherpa/commit/e19f09d449078588f3b0f3d3fb6e3a0fadcbf19e))
- Remove comments by @bwks ([d3ca65f](https://github.com/bwks/sherpa/commit/d3ca65f79d8b3f3989843a134594d92f4acd593f))
- Removed vrf config from templates by @bwks ([763ca14](https://github.com/bwks/sherpa/commit/763ca14710260817e0b1e686ec7fa3ab55960338))
- Ios vrf by @bwks ([497c22c](https://github.com/bwks/sherpa/commit/497c22c1a358424e1c68c5b6501400698bfd6619))
- Add vrf mgmt to arista by @bwks ([21e72f5](https://github.com/bwks/sherpa/commit/21e72f5db21f3ca6f6e484e607553aeb72998091))
- Update devices and links by @bwks ([b3092d2](https://github.com/bwks/sherpa/commit/b3092d236db0cce675d2f17d47064cff98ac82b2))
- Rename connections to links by @bwks ([47aa0ac](https://github.com/bwks/sherpa/commit/47aa0acae0b643da01cd821943914124ed5103cd))
- Remove comments by @bwks ([1c15e70](https://github.com/bwks/sherpa/commit/1c15e70072fa2f67eefad53e9a73c09cd57dfdfa))
- Nokia srlinux and aruba ceos containers by @bwks ([068de1f](https://github.com/bwks/sherpa/commit/068de1f1c482cbd7a2adaa4403b2ada445ffbee6))
- Add scp server configs by @bwks ([97b2dd5](https://github.com/bwks/sherpa/commit/97b2dd5a43dbfd8433b9d9d1d4e7e6a9e5c29679))
- Migrate to rinja by @bwks ([9e4c985](https://github.com/bwks/sherpa/commit/9e4c985759a7e97132e7dd6995bb0d4c9b29772d))
- Update interfaces assignments by @bwks ([8b1ef06](https://github.com/bwks/sherpa/commit/8b1ef06cb867f141e523cfb74cf04b8b5c1897b3))
- Outputs by @bwks ([2d5645a](https://github.com/bwks/sherpa/commit/2d5645ab453dc18d21c33b1620cb71a8131196ee))
- Update interface names and blackhole check by @bwks ([456e082](https://github.com/bwks/sherpa/commit/456e082588d6cd0a56387ca41d1abdfcf0de34dd))
- Update pyats testbed by @bwks ([68080d2](https://github.com/bwks/sherpa/commit/68080d201dde796baae58590d11e73896e732fb6))
- Obey clippy by @bwks ([a27dd1e](https://github.com/bwks/sherpa/commit/a27dd1ed4068244495c5c68908f1bb45236d392a))
- Pyats testbed file by @bwks ([0ca70b3](https://github.com/bwks/sherpa/commit/0ca70b3b573e4fc7683d9b0e4ee17593fd457144))
- Update disk names with types by @bwks ([143505c](https://github.com/bwks/sherpa/commit/143505ca9501a6128a4f77cd7df6c87d9a413459))
- Add name to manifest file by @bwks ([aae08c0](https://github.com/bwks/sherpa/commit/aae08c0bf82f7535ed8136534fa645e81b920731))
- Aruba ztp by @bwks ([73c0138](https://github.com/bwks/sherpa/commit/73c0138a0c73b0cff104391c4c02d74bb3276a7a))
- Add support for cisco iosv/l2v config disk by @bwks ([966663d](https://github.com/bwks/sherpa/commit/966663d7a18d4903af04884c0f76559a92134fbb))
- Update cdrom bus by @bwks ([74ef749](https://github.com/bwks/sherpa/commit/74ef7490575d17d023fcf5ed87506384dbbecdeb))
- Outputs by @bwks ([8e3a40f](https://github.com/bwks/sherpa/commit/8e3a40f339b7260097500c40c46a958f4cf09f59))
- Remove ztp disabled vms from readiness check by @bwks ([0545997](https://github.com/bwks/sherpa/commit/0545997b8b36121d6a432ae483be46006310e843))
- Clean up by @bwks ([a58b3c5](https://github.com/bwks/sherpa/commit/a58b3c50945eec24843ff87d418191b4609d66a0))
- Management interfaces by @bwks ([913d255](https://github.com/bwks/sherpa/commit/913d255751ad605334073a043d21af993e418976))
- Udpate management interfaces by @bwks ([9826e64](https://github.com/bwks/sherpa/commit/9826e64254369d6610a6eca5cdc743bb31794d26))
- Update manifest output file by @bwks ([4bc477f](https://github.com/bwks/sherpa/commit/4bc477f6de23a4b0927ba58a32b3f3bca39ac360))
- Ztp server optional fix by @bwks ([51a837b](https://github.com/bwks/sherpa/commit/51a837b7b72c2f9908820ecb04c01c550a9947dd))
- Add validators for devices and interfaces from manifest by @bwks ([582ba2d](https://github.com/bwks/sherpa/commit/582ba2d469aae9d09bba069b2796d95fac44645f))
- Update device id placement and management interface logic by @bwks ([7910e13](https://github.com/bwks/sherpa/commit/7910e1392890faea3152908dcebb372601ad19bf))
- Update device id placement and management interface logic by @bwks ([2da683c](https://github.com/bwks/sherpa/commit/2da683c5df6eb2ad29fff84e3da049358c56c23a))
- Ignition config by @bwks ([939802e](https://github.com/bwks/sherpa/commit/939802ee648c3ea0c9c4f5b75f20a1f3c6f3528a))
- Interface types by @bwks ([b227f6b](https://github.com/bwks/sherpa/commit/b227f6b7847dcd9e89613a3d92dcf7506bbb69f1))
- Update default machinetypes by @bwks ([f875779](https://github.com/bwks/sherpa/commit/f875779b10cfbf13d7ad00722dd120fbb051263c))
- Update cloud-init ztp method by @bwks ([354ec60](https://github.com/bwks/sherpa/commit/354ec603dd9e895d9dfc56a5cca0b4854acd69da))
- Udpate cli clean command by @bwks ([a22ca83](https://github.com/bwks/sherpa/commit/a22ca83e4d41e2c327476bc682e7787b3ae35de9))
- Cloud init config by @bwks ([e3a57cd](https://github.com/bwks/sherpa/commit/e3a57cd365c11dd8016f711025be070d5defd8f9))
- Stub cloud-init structs by @bwks ([babfcc8](https://github.com/bwks/sherpa/commit/babfcc8b027751844a673752f541ad4b00fa341d))
- Nxos dns template by @bwks ([b381d4e](https://github.com/bwks/sherpa/commit/b381d4ed8edd455b1ee0294144ebd27dd3054e64))
- Aruba dns config by @bwks ([c2f0e97](https://github.com/bwks/sherpa/commit/c2f0e97a4026eb638a3c8c3d67a7c20d4ac6c702))
- Update arista template by @bwks ([3c7e7cc](https://github.com/bwks/sherpa/commit/3c7e7cc1a4b82358639d900047456455e64f7196))
- Dns data by @bwks ([4ea8d7f](https://github.com/bwks/sherpa/commit/4ea8d7f5271c0479f65f97ab9185e0296cfa4f76))
- Ssh template by @bwks ([71156f2](https://github.com/bwks/sherpa/commit/71156f2f703561061cbf41f15eb55057fd5613a6))
- Domain template by @bwks ([0ecd046](https://github.com/bwks/sherpa/commit/0ecd046bb1419c641270406b209a73862be328a4))
- Templates by @bwks ([5fd994c](https://github.com/bwks/sherpa/commit/5fd994cbfca40a4d3eca040e6c3c0d91f65aba6a))
- Cloud init template by @bwks ([12c73d7](https://github.com/bwks/sherpa/commit/12c73d79e27e1c790eeb1ff35c859f7b3f6fda0d))
- Juniper junos template by @bwks ([8c155c1](https://github.com/bwks/sherpa/commit/8c155c1a4ca4036924324c2a3a6cf16782f80e58))
- Juniper junos template by @bwks ([216b126](https://github.com/bwks/sherpa/commit/216b1261c553b97434d57849b8cc9777c1245fea))
- Aruba aos template by @bwks ([c446262](https://github.com/bwks/sherpa/commit/c4462624b4f8f613a443a901d41630dc9ef877fb))
- Arista template by @bwks ([21ef8d6](https://github.com/bwks/sherpa/commit/21ef8d662ba6149ea68851fc7e7e26ec5501fae8))
- Cumulus bootstrap template by @bwks ([cd6aba5](https://github.com/bwks/sherpa/commit/cd6aba5d1cc0fffc41947ffccb8358ddeabb8819))
- Vsrx by @bwks ([0c482f0](https://github.com/bwks/sherpa/commit/0c482f00800a4a0ea7e650fe88533acd002d7f46))
- Virtual machine types by @bwks ([013a2fd](https://github.com/bwks/sherpa/commit/013a2fd8929489c19804ee4b4dab38ac80ebf836))
- Boot mac by @bwks ([0fdb51b](https://github.com/bwks/sherpa/commit/0fdb51b0eb2a3d05c9bd6db175a356fbe0cc2f37))
- Arista USB bootstrap by @bwks ([c614ddc](https://github.com/bwks/sherpa/commit/c614ddcf91161d4194e5b2547dd1dc64bf85e8ab))
- Cumulus dns by @bwks ([ed2de6f](https://github.com/bwks/sherpa/commit/ed2de6fd66251fa9dbf775e00b9c2098e88c1220))
- Usb ztp disks by @bwks ([c0bd67b](https://github.com/bwks/sherpa/commit/c0bd67b0310dcfeb3abea5563105b857258424c2))
- Arista template dns update by @bwks ([f20e847](https://github.com/bwks/sherpa/commit/f20e847aa06fe963d43b505fde421d807383ed2d))
- Update cisco iosxe template by @bwks ([32d4eea](https://github.com/bwks/sherpa/commit/32d4eea8392ce07c3a990af3748358c77048ed03))
- Juniper devices by @bwks ([6af6a83](https://github.com/bwks/sherpa/commit/6af6a835eb6e77118c1262db667558477c1b1bb6))
- Clean up by @bwks ([de681f8](https://github.com/bwks/sherpa/commit/de681f8576642cba81853be35e733a8252eb7b6d))
- Clean up by @bwks ([1f3128f](https://github.com/bwks/sherpa/commit/1f3128f7670440612b6bfe6444385796dbc9cdb6))
- Config clean up by @bwks ([b6aacc3](https://github.com/bwks/sherpa/commit/b6aacc3eac616fd4a0ab8c97935854bdda2a8cf1))
- Clean up by @bwks ([e13fab0](https://github.com/bwks/sherpa/commit/e13fab06fb3ff3e8fee1e046dc7eae33b2dc49f8))
- Use XxHash32 hash for lab id by @bwks ([3bef39a](https://github.com/bwks/sherpa/commit/3bef39a5faad600666e4c0a415fde68b13cf2b7e))
- Update defaults by @bwks ([e640594](https://github.com/bwks/sherpa/commit/e6405944cf3aedab52639b728ef776228295012a))
- Tftp boot server service by @bwks ([c6d03ed](https://github.com/bwks/sherpa/commit/c6d03edb5fefca0b3bfc8870da6ef19ca1eda324))
- Update docs by @bwks ([660ed33](https://github.com/bwks/sherpa/commit/660ed33a4821dad0cff6964e2a142d3c362ce12c))
- Hidden files options by @bwks ([1696757](https://github.com/bwks/sherpa/commit/16967571b08601fa43ed729652e7f1d28b5b7882))
- Boot server by @bwks ([182d1c5](https://github.com/bwks/sherpa/commit/182d1c58718cc4a811e148e5fc792ee80a81a3c6))
- Flatcar linux ignition provisioning by @bwks ([9d17a94](https://github.com/bwks/sherpa/commit/9d17a9446ac6beb19e1b2a6a2e09a6f2991ba7dd))
- Flatcar linux working by @bwks ([97c1dbc](https://github.com/bwks/sherpa/commit/97c1dbc849e47a4a9fdbcac8cbb306afe9b258bc))
- Update cumulus defaults by @bwks ([1af2425](https://github.com/bwks/sherpa/commit/1af242543012ef7b54813f59bbfa4e9f88a26208))
- Cumulus ztp by @bwks ([155009b](https://github.com/bwks/sherpa/commit/155009bbafa099e564be44c21639130ac99a76ce))
- Update ztp configs by @bwks ([8cc850c](https://github.com/bwks/sherpa/commit/8cc850cc3397f327f437382178491e027547e0c5))
- Add networks cleaner by @bwks ([c527617](https://github.com/bwks/sherpa/commit/c527617b01246f8d7ff2c702d39fe6c8e77771be))
- RSA SSH key generation and password auth + SSH config file by @bwks ([8cecce8](https://github.com/bwks/sherpa/commit/8cecce8e057e19b95d553d440845f6532e83b833))
- Add vm readiness check by @bwks ([a631adf](https://github.com/bwks/sherpa/commit/a631adfd22ac41f996522599aef05d3c8ec888af))
- Udpate ssh config and methods by @bwks ([0fbbc4b](https://github.com/bwks/sherpa/commit/0fbbc4b2ea435e6aaaf41aada671d67846fe2add))
- WIP device bootstrap by @bwks ([c849192](https://github.com/bwks/sherpa/commit/c8491921f61b7cdcc6e25adfe91356286619e12f))
- Update box dir permissions by @bwks ([f23e886](https://github.com/bwks/sherpa/commit/f23e886cc1666ba447a28b28e18d17b6d08f0aa1))
- Dhcp boot options, mtu settings by @bwks ([b53c0cd](https://github.com/bwks/sherpa/commit/b53c0cd9a4bac41518df897ac1b3dd4440f0148f))
- Update environment inpsection by @bwks ([510ec50](https://github.com/bwks/sherpa/commit/510ec50e54fb8df83807cab1d1400f35661e6b7b))
- Add VM ip lookup by @bwks ([ba76660](https://github.com/bwks/sherpa/commit/ba76660807532bbf86e249b55dc92230cebf856f))
- Update docs and cumulus settings by @bwks ([15533bf](https://github.com/bwks/sherpa/commit/15533bf94a5f37f935a1cb3e0432e06514f21068))
- Add user, ssh, cloud-init by @bwks ([b270e8a](https://github.com/bwks/sherpa/commit/b270e8a988f7b36e3b1142cc055ec93142653f16))
- Update vm templates by @bwks ([815f743](https://github.com/bwks/sherpa/commit/815f743d260feca411dda058512e73b49d1421b7))
- Add vmx option, update docs by @bwks ([f9a33ad](https://github.com/bwks/sherpa/commit/f9a33ad5acad76913070dfff6c87a076a67ffcf8))
- Update template, update nokia vsr, add bios option, use config file by @bwks ([f077190](https://github.com/bwks/sherpa/commit/f077190333b5b7458744fe30c3dba26db7b00fb8))
- Update iosxr9kv + make connections optional by @bwks ([4f25eff](https://github.com/bwks/sherpa/commit/4f25eff4129852aea1045dd6488a8c519dc4f16c))
- Update iosxr9kv + make connections optional by @bwks ([6f58f51](https://github.com/bwks/sherpa/commit/6f58f513fa22f1a9bfa4f8bf63f9125607674efb))
- Update cisco asav defaults by @bwks ([fe6d87d](https://github.com/bwks/sherpa/commit/fe6d87d63ef6751e273c05ebaa443518c6349984))
- Update import option and add cisco asav+nexus by @bwks ([66b2698](https://github.com/bwks/sherpa/commit/66b2698586695e2a63b1d8e9cca181238c4e91d7))
- Add option to clean up disks by @bwks ([8fbe24d](https://github.com/bwks/sherpa/commit/8fbe24d25e97d72dfe9272c363ffb1fb02738a94))
- Update opensuse by @bwks ([87d84e5](https://github.com/bwks/sherpa/commit/87d84e5ccddfb116ce4c565ae7cb8d5a79c2fb3f))
- Add multiple linux flavors: rhel, suse, centos by @bwks ([e10f84a](https://github.com/bwks/sherpa/commit/e10f84a00b6c9fbac45090c439016420c7107f50))
- Update tempaltes, add juniper vrouter/switch, docs by @bwks ([d0f4b16](https://github.com/bwks/sherpa/commit/d0f4b168c90db25f82168abc8cb337fd497de595))
- Fedora linux + docs by @bwks ([e292cd1](https://github.com/bwks/sherpa/commit/e292cd10bd91b1f53afcd31478a1b08cb39f0df5))
- Update template and docs by @bwks ([2363267](https://github.com/bwks/sherpa/commit/23632671a9bd674ba89eb3a24eb5c9a56a95225b))
- Update template by @bwks ([16dcb6e](https://github.com/bwks/sherpa/commit/16dcb6e5d229b7a071607673909c3b4cd36cf7c9))
- Update template by @bwks ([b220cda](https://github.com/bwks/sherpa/commit/b220cdad113ef5973de36d5f6842165c7e883f34))
- Paralell disk clone by @bwks ([5a4e233](https://github.com/bwks/sherpa/commit/5a4e233b22538f3cff70943ee7a74a8678bf2792))
- Spin up vm's in parralell by @bwks ([f714644](https://github.com/bwks/sherpa/commit/f7146440346606ea1e62b0fbeb231e0065bfd660))
- Increase clone stream size by @bwks ([9b2e269](https://github.com/bwks/sherpa/commit/9b2e269424552084b8b86723fe353c200480878f))
- Init networks and mgmt interfaces by @bwks ([273ce7d](https://github.com/bwks/sherpa/commit/273ce7d8700839e5611b6152849c7b867d5ee6f8))
- Sherpanet by @bwks ([a418828](https://github.com/bwks/sherpa/commit/a4188283ece57e137d992d94165c35fea78f2ddc))
- Add sherpanet boot network by @bwks ([6f4ad3c](https://github.com/bwks/sherpa/commit/6f4ad3c85284442b9ea3cee458e1f78c86d24575))
- Telnet connection by @bwks ([874bd99](https://github.com/bwks/sherpa/commit/874bd9971e2febc45b0c139f3a3666274d91d97c))
- Telnet console by @bwks ([186e0f8](https://github.com/bwks/sherpa/commit/186e0f8b99fba9cbc8c0c387f3bca621a137d59e))
- Update delete method by @bwks ([45c0cea](https://github.com/bwks/sherpa/commit/45c0ceabf35cade8beec28e06226eb18d44383a1))
- Suspend/resume vm by @bwks ([4bcf781](https://github.com/bwks/sherpa/commit/4bcf781ec77fcae3bdef3d2f189bc37c96711c59))
- Formatting by @bwks ([d1c4a3b](https://github.com/bwks/sherpa/commit/d1c4a3bf4ed3ddf1643db4d2b6793db01ec85efb))
- Remove unwraps by @bwks ([d6465bf](https://github.com/bwks/sherpa/commit/d6465bfe29852d5860c9d72baec51c1da7e3dad0))
- Remove print statement by @bwks ([336251f](https://github.com/bwks/sherpa/commit/336251f1e7d53f428ce3a2b4758646b5eab3bccf))
- Obey clippy by @bwks ([43d6ef5](https://github.com/bwks/sherpa/commit/43d6ef51e7a6c072b238c08493080149db63e2b4))
- Remove device id from template by @bwks ([2ddc563](https://github.com/bwks/sherpa/commit/2ddc563abf0059fabe83e6c0ff929fdd7747a616))
- Disk clone and delete by @bwks ([20aaa56](https://github.com/bwks/sherpa/commit/20aaa56fa308889c5196ea297290cc7db1ef3010))
- Clone disk image by @bwks ([cdad178](https://github.com/bwks/sherpa/commit/cdad178093d20499eb552c8362742501906ce648))
- Template updates by @bwks ([228e0de](https://github.com/bwks/sherpa/commit/228e0de7aa9280a6b907d9815fc9286ccf9f73ac))
- Device tempalte and interface stitching by @bwks ([bd87b3b](https://github.com/bwks/sherpa/commit/bd87b3b8d360d73a4287963a82226e439b6cca3a))
- Ports find domain template by @bwks ([ca29066](https://github.com/bwks/sherpa/commit/ca2906663c2b9fc30d1cf2c97aa12c062d67ca29))
- Remove un-needed cli args by @bwks ([abb2d12](https://github.com/bwks/sherpa/commit/abb2d122360a949e0dd9000b541aa057cbbd8e90))
- Add ip by @bwks ([e9755cb](https://github.com/bwks/sherpa/commit/e9755cbade1f7b7b575d86c358f376609e2a5dcb))
- Device interfaces by @bwks ([edf63ac](https://github.com/bwks/sherpa/commit/edf63ac381d4eefbb758985a4d78aefd9d9470a4))
- Interface connections by @bwks ([bfa6673](https://github.com/bwks/sherpa/commit/bfa667384197bf657d9e6366a6894b2bfdd8e777))
- Update sherpa vm management commands by @bwks ([6d1d2cd](https://github.com/bwks/sherpa/commit/6d1d2cda447afda95eb0316197e398bdbcb0a11e))
- Clone vm before bringing up by @bwks ([73b0b62](https://github.com/bwks/sherpa/commit/73b0b6235825dcf89e26005b31cc090093044bb9))
- Clone vm before bringing up by @bwks ([6fea8d2](https://github.com/bwks/sherpa/commit/6fea8d2fb6420d27590d0421bf6c9fb9e35d46d6))
- Clone vm before bringing up by @bwks ([5dafcc4](https://github.com/bwks/sherpa/commit/5dafcc41967c62f973c6abe67f5b1e5bc25e4b9a))
- Clone vm before bringing up by @bwks ([1068326](https://github.com/bwks/sherpa/commit/1068326db1fe5494556c2a6e273543b579a4175a))
- Add random id by @bwks ([04a0342](https://github.com/bwks/sherpa/commit/04a03426792a493693cce4e213da1f94195813fd))
- Sherpa initialization by @bwks ([71324d5](https://github.com/bwks/sherpa/commit/71324d57b0ade23f3dab93d5dbd1e1643d5bcf07))
- Dir/config path handling by @bwks ([57a9420](https://github.com/bwks/sherpa/commit/57a94202ae90f4d1b0068f95d78b70a600ec6cad))
- Folder creation by @bwks ([2b17733](https://github.com/bwks/sherpa/commit/2b177336e5ae0e8753b3a7898ac0acd000668822))
- Qemu image by @bwks ([d7ac764](https://github.com/bwks/sherpa/commit/d7ac76404ab5a4d30f7cf47b62f7b2427ecb6ad8))
- Qemu image by @bwks ([6dcda3a](https://github.com/bwks/sherpa/commit/6dcda3a24036b30e576d3c7898d298cff82e6368))
- Use config file to create devices by @bwks ([db4d499](https://github.com/bwks/sherpa/commit/db4d499d4052c9717cc152b68668f0dd07ac839a))
- Config/manifest files by @bwks ([6536340](https://github.com/bwks/sherpa/commit/6536340aabe3d0acc32a75ac9a39a1088315c19e))
- Machine types by @bwks ([b8be9bf](https://github.com/bwks/sherpa/commit/b8be9bf47b13b4705aefeda003a71d2ccce7b8b0))
- Config/manifest loading by @bwks ([986db58](https://github.com/bwks/sherpa/commit/986db58007c83e9152e5918659d15ebbafa19ac2))
- Remove duplicates by @bwks ([d3c099c](https://github.com/bwks/sherpa/commit/d3c099c48c980a559b538e15fa98b1a3e3569f05))
- Remove async by @bwks ([ecb4354](https://github.com/bwks/sherpa/commit/ecb43542fb41470062c1b41e4383db117456c112))
- Async vm creationg by @bwks ([8d88a1e](https://github.com/bwks/sherpa/commit/8d88a1e7e1a5d5ea39a1d2889cbb337076c18e40))
- Template by @bwks ([efb5989](https://github.com/bwks/sherpa/commit/efb598977658fa09e122786bdb9bb430481206bc))
- Template update by @bwks ([dc777c6](https://github.com/bwks/sherpa/commit/dc777c6b132840a97699e12474a3a2c569b37c88))
- Network interfaces by @bwks ([46787a7](https://github.com/bwks/sherpa/commit/46787a7cb444a7517cc7c1c4c4ce49910345e06b))
- Vm build via xml' by @bwks ([ed60c04](https://github.com/bwks/sherpa/commit/ed60c041398811cadc9bc3933246f80166a747b2))
- Libvirt domain by @bwks ([198af47](https://github.com/bwks/sherpa/commit/198af475e7bc5bb7557dacc4bf782737c5e1a8c9))
- Xml models by @bwks ([2164c3f](https://github.com/bwks/sherpa/commit/2164c3fb05f890efc41d06a4355daff2d04f2141))
- Vm management stubs by @bwks ([8d03526](https://github.com/bwks/sherpa/commit/8d03526b752b1f2321d5fdaea4c177625215d39b))
- Libvirt provider by @bwks ([124d1c2](https://github.com/bwks/sherpa/commit/124d1c28ea109bd589347d189ac2e740b7c171b5))
- Qemu setup by @bwks ([30c378c](https://github.com/bwks/sherpa/commit/30c378c8600e0fcec4f2211334b5f2ab53960caf))
- Add cli flag by @bwks ([199092b](https://github.com/bwks/sherpa/commit/199092b955c160808e122847666a9fdfc3260338))
- Formatting toml by @bwks ([f8f6582](https://github.com/bwks/sherpa/commit/f8f65829ecc958478878c91a4f5f8d29196a469c))
- Device models by @bwks ([5e9728b](https://github.com/bwks/sherpa/commit/5e9728b55eea0884eed4a91dc5627af592a5aba6))
- Libvirt stubs by @bwks ([7e72d4e](https://github.com/bwks/sherpa/commit/7e72d4ee245b5e7a2193e219329652044ced837f))
- Clean up unused symbols by @bwks ([2ad197a](https://github.com/bwks/sherpa/commit/2ad197aedba5d280197ec7fd5f0725d2df93cd24))
- Device model configs by @bwks ([050967d](https://github.com/bwks/sherpa/commit/050967d195ef47599b95583aa53273d3c332e931))
- Interface model / device type ser/deser by @bwks ([2392e2e](https://github.com/bwks/sherpa/commit/2392e2ee4da0fdda17f5f56a6cb4a8fef93241c9))
- Models by @bwks ([801d9b1](https://github.com/bwks/sherpa/commit/801d9b1c8bfea949ee303c4d631078be513f8a46))
- Config and manifest by @bwks ([5fc224c](https://github.com/bwks/sherpa/commit/5fc224cd6a8f49c33a5e428732c381357a804207))
- More stubs by @bwks ([c064943](https://github.com/bwks/sherpa/commit/c064943c8ebede360aecad3f3190a43bc3daf089))
- Stubs by @bwks ([e7185d2](https://github.com/bwks/sherpa/commit/e7185d28f81adff8f298109cff6df1682ce57f68))
- Initial cli stubs by @bwks ([672eb90](https://github.com/bwks/sherpa/commit/672eb90d527ff65f764239c3fedb6e524cec4f91))
- Scooby dooby doooooooo by @bwks ([8956850](https://github.com/bwks/sherpa/commit/8956850c4ddad1c7810d6b442083fc1c4264f3a7))

### Refactor

- Refactor emojis by @bwks ([66e39d9](https://github.com/bwks/sherpa/commit/66e39d92cd02a1fd1487e2d222846bb3648218a0))
- Refactor container lib by @bwks ([2338a08](https://github.com/bwks/sherpa/commit/2338a08f1e6eab1ee78e2a74957a7aa70af37ae3))
- Refactor by @bwks ([b68ac93](https://github.com/bwks/sherpa/commit/b68ac938dbef8a9d6c8015554df85cd2a900eb00))
- Refactor disks by @bwks ([439cef5](https://github.com/bwks/sherpa/commit/439cef58972fa9ed30f1a043173b3a80de1f72a3))
- Refactor boot server by @bwks ([80a4e2e](https://github.com/bwks/sherpa/commit/80a4e2e4bac48cee1586b2fa6390aa53be35eb19))
- Refactor up cli command by @bwks ([483226e](https://github.com/bwks/sherpa/commit/483226ea7c3f9c1d40604199ad142851a4ed9891))
- Refactor data and update cli commands by @bwks ([36d7de8](https://github.com/bwks/sherpa/commit/36d7de8e7dcfc0a3bc6c7dbad5af11bab79507a0))
- Refactor init cli command by @bwks ([37cb9b5](https://github.com/bwks/sherpa/commit/37cb9b5ca8d9de9e5aa122acd21a6e528e6850ab))
- Refactor down cli command by @bwks ([4866122](https://github.com/bwks/sherpa/commit/4866122fbf645363bc9a18c3c8e2dd15009d858d))
- Refactor resume cli command by @bwks ([225f29e](https://github.com/bwks/sherpa/commit/225f29eefe71f6510cbbe49b604f08d2577b3f6d))
- Refactor destroy cli command by @bwks ([0d9e154](https://github.com/bwks/sherpa/commit/0d9e1541f2f54098ef270c949d406e0dadfd829b))
- Refactor cli inspect by @bwks ([5ab850f](https://github.com/bwks/sherpa/commit/5ab850fc6a7d97c776cb40bf0f2058fe2051eb03))
- Refactor cli import and doctor by @bwks ([e5498da](https://github.com/bwks/sherpa/commit/e5498da7f1475a0e512d5b7a477416e12e77cf81))
- Refactor data and update cli commands by @bwks ([7620e3d](https://github.com/bwks/sherpa/commit/7620e3dd5325537600d27f06e51a128fc740fd7d))
- Refactor data by @bwks ([940a4e2](https://github.com/bwks/sherpa/commit/940a4e2ab1820a8c63f58d12f2110e2258fe65b5))
- Refactor const by @bwks ([5132ae1](https://github.com/bwks/sherpa/commit/5132ae1ce67eeda0d1e233b3fb8cf4f3767d588a))

### Testing

- Test by @bwks ([a8d1b79](https://github.com/bwks/sherpa/commit/a8d1b79dbde16de48cfbfc99b25b7f0d64bae237))

