//! What re-attaching links and setting their carrier does to the host, behind a trait so the
//! transitions can be tested without a kernel, Docker or libvirt.

use std::sync::Arc;

use anyhow::{Context, Result, anyhow};
use bollard::Docker;
use libvirt::Qemu;
use tokio::task;
use tracing::instrument;

use super::veths::ContainerVeth;
use crate::services::node_ops;

use shared::data::LinkImpairment;
use shared::util;

/// A container's management interface, the one Docker attaches to the management network.
const CONTAINER_MGMT_INTERFACE: &str = "eth0";

/// One end of a link, as its carrier is read and set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EndDevice {
    Veth(String),
    Tap { domain: String, tap: String },
    MicroVmTap(String),
}

/// The host operations that re-attach links, make container veths and set carrier.
pub(crate) trait LinkHost {
    /// The index of interface `iface`, or `None` when it does not exist.
    async fn ifindex(&self, iface: &str) -> Result<Option<u32>>;

    /// Whether the interface with index `ifindex` has the P2p redirect on its ingress. An end
    /// made again never has it.
    async fn has_redirect(&self, ifindex: u32) -> Result<bool>;

    /// Redirect what arrives on `iface` to the interface with index `peer_ifindex`, replacing
    /// any redirect it has.
    fn attach_redirect(&self, iface: &str, peer_ifindex: u32) -> Result<()>;

    /// Make the egress impairment of the interface with index `ifindex` be `impairment`: set,
    /// or removed when it is clear.
    async fn sync_netem(&self, ifindex: u32, impairment: &LinkImpairment) -> Result<()>;

    /// The PID of container `container`, whose network namespace its veths go in.
    async fn container_pid(&self, container: &str) -> Result<u32>;

    /// Whether container `container` has interface `iface` in its network namespace.
    async fn container_has_interface(&self, container: &str, iface: &str) -> Result<bool>;

    /// Make `veth` in process `pid`'s network namespace and join its host end to its bridge.
    async fn create_veth(&self, veth: &ContainerVeth, pid: u32) -> Result<()>;

    /// Whether end `end` has carrier, or `None` when it does not exist: a veth that is not
    /// there, a domain that is not running.
    async fn carrier(&self, end: &EndDevice) -> Result<Option<bool>>;

    /// Give end `end` carrier, or take it away.
    async fn set_carrier(&self, end: &EndDevice, up: bool) -> Result<()>;

    /// The index of the host end of container `container`'s management veth.
    async fn management_veth(&self, container: &str) -> Result<u32>;

    /// Whether transmit checksum offload is on for the interface with index `ifindex`.
    fn tx_checksum_offload_on(&self, ifindex: u32) -> Result<bool>;

    /// Turn transmit checksum offload off on the interface with index `ifindex`.
    fn disable_tx_checksum_offload(&self, ifindex: u32) -> Result<()>;
}

/// Make `veth` in process `pid`'s namespace, with offload off when its model needs it.
#[instrument(skip(host, veth), fields(host_veth = %veth.host_veth), level = "debug")]
pub(crate) async fn make_veth(host: &impl LinkHost, veth: &ContainerVeth, pid: u32) -> Result<()> {
    host.create_veth(veth, pid).await?;
    if !veth.model_kind.needs_host_checksums() {
        return Ok(());
    }
    let ifindex = host
        .ifindex(&veth.host_veth)
        .await?
        .ok_or_else(|| anyhow!("veth {} is gone after it was made", veth.host_veth))?;
    host.disable_tx_checksum_offload(ifindex).with_context(|| {
        format!(
            "failed to turn transmit checksum offload off on {}",
            veth.host_veth
        )
    })
}

/// The real host: the kernel through `network`, Docker, and libvirt.
pub(crate) struct KernelHost<'a> {
    docker: &'a Docker,
    qemu: &'a Arc<Qemu>,
}

impl<'a> KernelHost<'a> {
    pub(crate) fn new(docker: &'a Docker, qemu: &'a Arc<Qemu>) -> Self {
        Self { docker, qemu }
    }
}

impl LinkHost for KernelHost<'_> {
    async fn ifindex(&self, iface: &str) -> Result<Option<u32>> {
        network::find_ifindex(iface).await
    }

    async fn has_redirect(&self, ifindex: u32) -> Result<bool> {
        network::has_p2p_redirect(ifindex)
            .await
            .with_context(|| format!("failed to read the redirect of ifindex {ifindex}"))
    }

    fn attach_redirect(&self, iface: &str, peer_ifindex: u32) -> Result<()> {
        network::attach_p2p_redirect(iface, peer_ifindex)
            .with_context(|| format!("failed to attach the eBPF redirect on {iface}"))
    }

    async fn sync_netem(&self, ifindex: u32, impairment: &LinkImpairment) -> Result<()> {
        network::sync_netem(ifindex, impairment)
            .await
            .with_context(|| format!("failed to set the impairment on ifindex {ifindex}"))
    }

    async fn container_pid(&self, container: &str) -> Result<u32> {
        container::get_container_pid(self.docker, container).await
    }

    #[instrument(skip(self), level = "debug")]
    async fn container_has_interface(&self, container: &str, iface: &str) -> Result<bool> {
        let pid = container::get_container_pid(self.docker, container).await?;
        network::container_has_interface(pid, iface).await
    }

    #[instrument(skip(self, veth), fields(host_veth = %veth.host_veth, pid), level = "debug")]
    async fn create_veth(&self, veth: &ContainerVeth, pid: u32) -> Result<()> {
        let target_name = util::container_interface_name(veth.model_kind, veth.interface_idx)?;
        let state = node_ops::netns_veth_state(veth.model_kind, veth.admin_down);
        network::create_veth_in_netns(&veth.host_veth, &veth.host_alias, &target_name, pid, state)
            .await
            .with_context(|| {
                format!("failed to create interface {target_name} in the container")
            })?;
        if let Some(bridge_name) = &veth.bridge {
            network::enslave_to_bridge(&veth.host_veth, bridge_name).await?;
        }
        tracing::info!(
            host_veth = %veth.host_veth,
            target = %target_name,
            admin_down = veth.admin_down,
            pid,
            "Created container veth"
        );
        Ok(())
    }

    #[instrument(skip(self), level = "debug")]
    async fn carrier(&self, end: &EndDevice) -> Result<Option<bool>> {
        match end {
            EndDevice::Veth(iface) => network::link_is_up(iface).await,
            EndDevice::Tap { domain, tap } => {
                let qemu = Arc::clone(self.qemu);
                let (domain, tap) = (domain.clone(), tap.clone());
                task::spawn_blocking(move || {
                    let conn = qemu.connect()?;
                    libvirt::interface_link_up(&conn, &domain, &tap)
                })
                .await
                .context("The libvirt link state read panicked")?
            }
            // Firecracker does not expose virtio-net carrier toggling.
            EndDevice::MicroVmTap(_) => Ok(None),
        }
    }

    #[instrument(skip(self), level = "debug")]
    async fn set_carrier(&self, end: &EndDevice, up: bool) -> Result<()> {
        match end {
            EndDevice::Veth(iface) => network::set_link_state(iface, up).await,
            EndDevice::Tap { domain, tap } => {
                let qemu = Arc::clone(self.qemu);
                let (domain, tap) = (domain.clone(), tap.clone());
                task::spawn_blocking(move || {
                    let conn = qemu.connect()?;
                    libvirt::set_interface_link(&conn, &domain, &tap, up)
                })
                .await
                .context("The libvirt link state change panicked")?
            }
            EndDevice::MicroVmTap(_) => Ok(()),
        }
    }

    #[instrument(skip(self), level = "debug")]
    async fn management_veth(&self, container: &str) -> Result<u32> {
        let pid = container::get_container_pid(self.docker, container).await?;
        network::container_veth_peer_ifindex(pid, CONTAINER_MGMT_INTERFACE).await
    }

    fn tx_checksum_offload_on(&self, ifindex: u32) -> Result<bool> {
        network::tx_checksum_offload_on(ifindex)
    }

    fn disable_tx_checksum_offload(&self, ifindex: u32) -> Result<()> {
        network::disable_tx_checksum_offload(ifindex)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn micro_vm_022_micro_vm_p2p_end_treats_carrier_read_and_write_as_no_op() {
        let docker =
            Docker::connect_with_http("http://127.0.0.1:2375", 1, bollard::API_DEFAULT_VERSION)
                .unwrap();
        let qemu = Arc::new(Qemu::default());
        let host = KernelHost::new(&docker, &qemu);
        let end = EndDevice::MicroVmTap("tpa0-abcd1234".to_owned());

        assert_eq!(host.carrier(&end).await.unwrap(), None);
        host.set_carrier(&end, false).await.unwrap();
        host.set_carrier(&end, true).await.unwrap();
    }
}
