//! Stages 4 to 6 for a Firecracker microVM: fresh ZTP seed ISO, rootfs provisioning,
//! starting via `sherpa-firecrackerd`, re-attaching P2p links, and waiting for readiness.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result};
use shared::data::{
    BridgeInterface, DbLink, InterfaceData, InterfaceState, LinkReport, NodeInterface,
    NodeSetupData, OperationEvent, PeerInterface, PeerSide, RecordId, StatusKind,
};
use shared::konst::ZTP_DIR;
use shared::util;
use tracing::instrument;

use super::context::Redeploy;
use super::ready::wait_until_ready;
use crate::konst::{NODE_CONFIG_DIR_MODE, SHERPA_MANAGEMENT_NETWORK_NAME};
use crate::services::boot_server;
use crate::services::console;
use crate::services::micro_vm;
use crate::services::node_lifecycle::{self, query_runtimes};
use crate::services::node_ops::{self, LabZtp};
use crate::services::p2p_links::{
    KernelHost, LabLinks, RecreatedEnd, data_interface_indices, follow_started_links,
    node_bridge_interfaces, node_links, reattach_node_links, report_links,
};
use crate::tls::lab_ca::NodeCertPaths;

/// Reconfigure, provision, and start a redeployed Firecracker microVM, re-attach its links,
/// and wait for it to become ready.
#[instrument(skip_all, fields(lab_id = %redeploy.lab_id, node_name = %redeploy.node_name), level = "debug")]
pub(super) async fn redeploy_micro_vm(
    redeploy: &mut Redeploy<'_>,
    cert_paths: &NodeCertPaths,
) -> Result<Vec<LinkReport>> {
    let lab_id = redeploy.lab_id.as_str();
    let node_name = redeploy.node_name.as_str();
    let progress = redeploy.progress;

    let ztp_dir = format!("{}/{ZTP_DIR}", redeploy.lab_dir);
    util::create_dir_with_permissions(Path::new(&ztp_dir), NODE_CONFIG_DIR_MODE)?;

    let ztp_result = node_ops::generate_micro_vm_ztp(
        &mut redeploy.target_node,
        &redeploy.node_image,
        &LabZtp {
            lab_id,
            lab_dir: &redeploy.lab_dir,
            images_dir: &redeploy.state.config.images_dir,
            dns: &redeploy.dns,
            mgmt_net: &redeploy.mgmt_net,
            progress,
            owner_account: &redeploy.owner_account,
        },
        redeploy.ipv4,
        redeploy.db_node.mgmt_mac.as_deref(),
        Some(cert_paths),
    )?;

    if boot_server::refresh_boot_server(
        &redeploy.state.db,
        &redeploy.state.docker,
        lab_id,
        &redeploy.lab_record_id,
        &redeploy.lab_dir,
        &redeploy.mgmt_net,
        &ztp_result.ztp_record,
    )
    .await?
    {
        let _ = progress.send_status(
            format!("Boot server recreated with the new boot options of node: {node_name}"),
            StatusKind::Done,
        );
    }

    let db = &redeploy.state.db;
    let lab_links = LabLinks::load(db, lab_id, &redeploy.lab_record_id).await?;
    let links = node_links(lab_links.links(), &redeploy.node_record_id);
    let db_bridges = db::list_bridges(db, &redeploy.lab_record_id).await?;
    let bridge_interfaces = node_bridge_interfaces(&db_bridges, &redeploy.node_record_id);
    let node_images = db::list_node_images(db)
        .await
        .context("Failed to list node images for microVM kernel resolution")?;

    let setup_data = build_setup_data(redeploy, &links, &bridge_interfaces)?;
    let provision = micro_vm::build_provision(micro_vm::ProvisionInput {
        lab_id,
        lab_dir: &redeploy.lab_dir,
        config: &redeploy.state.config,
        node: &redeploy.target_node,
        node_data: &setup_data,
        node_image: &redeploy.node_image,
        node_images: &node_images,
        mgmt_mac: &ztp_result.mac_address,
        staged_seed_iso: ztp_result.staged_seed_iso,
    })?;

    console::create_console_dir(lab_id)?;
    let boot_dir = node_ops::vm_boot_dir(&redeploy.lab_dir, node_name);
    let mut leases = vec![redeploy.image_guard.clone()];
    if let Some(kernel_guard) = &redeploy.kernel_guard {
        leases.push(kernel_guard.clone());
    }
    let started = async {
        let provisioned = micro_vm::provision_disks(provision, leases, progress).await?;
        micro_vm::start_provisioned(&redeploy.state.firecracker, provisioned, progress).await
    }
    .await;
    let _ = node_ops::remove_vm_boot_dir(Path::new(&boot_dir));
    started?;

    node_lifecycle::record(
        &redeploy.state.db,
        redeploy.operation,
        &redeploy.node_record_id,
        OperationEvent::Launched,
    )
    .await?;

    let link_reports = reattach_and_follow_links(redeploy, &lab_links).await;
    wait_until_ready(redeploy).await?;
    Ok(link_reports)
}

async fn reattach_and_follow_links(
    redeploy: &Redeploy<'_>,
    lab_links: &LabLinks,
) -> Vec<LinkReport> {
    let host = KernelHost::new(&redeploy.state.docker, &redeploy.state.qemu);
    let outcomes = reattach_node_links(
        &host,
        lab_links,
        &redeploy.node_record_id,
        RecreatedEnd::Domain,
    )
    .await;
    let link_reports = report_links(
        &host,
        lab_links,
        &redeploy.node_record_id,
        Some(redeploy.progress),
        &redeploy.state.link_states,
        outcomes,
    )
    .await;
    follow_started_links(
        &host,
        lab_links,
        &HashSet::from([redeploy.node_record_id.clone()]),
        &query_runtimes(
            &redeploy.state.docker,
            &redeploy.state.qemu,
            &redeploy.state.firecracker,
        )
        .await,
        &redeploy.state.link_states,
        &redeploy.state.unreadable_ends,
    )
    .await;
    link_reports
}

fn build_setup_data(
    redeploy: &Redeploy<'_>,
    links: &[&DbLink],
    bridge_interfaces: &HashMap<String, String>,
) -> Result<NodeSetupData> {
    let model_kind = redeploy.node_image.model_kind()?;
    let data_indices = data_interface_indices(
        &redeploy.node_image,
        redeploy.data_interface_count,
        &redeploy.node_name,
    )?;
    let mut interfaces = vec![InterfaceData {
        name: util::interface_from_idx(model_kind, 0)?,
        index: 0,
        state: InterfaceState::Enabled,
        data: NodeInterface::Management,
    }];
    for idx in data_indices {
        let iface_name = util::interface_from_idx(model_kind, idx)?;
        let data = link_or_bridge_data(
            &redeploy.node_record_id,
            &redeploy.node_name,
            redeploy.db_node.index,
            &iface_name,
            idx,
            links,
            bridge_interfaces,
        );
        interfaces.push(InterfaceData {
            name: iface_name,
            index: idx,
            state: InterfaceState::Enabled,
            data,
        });
    }
    Ok(NodeSetupData {
        name: redeploy.node_name.clone(),
        index: redeploy.db_node.index,
        management_network: format!("{SHERPA_MANAGEMENT_NETWORK_NAME}-{}", redeploy.lab_id),
        isolated_network: None,
        reserved_network: None,
        interfaces,
    })
}

fn link_or_bridge_data(
    node_id: &RecordId,
    node_name: &str,
    node_index: u16,
    iface_name: &str,
    iface_index: u8,
    links: &[&DbLink],
    bridge_interfaces: &HashMap<String, String>,
) -> NodeInterface {
    for link in links {
        if link.node_a == *node_id && link.int_a == iface_name {
            return NodeInterface::Peer(PeerInterface {
                link_index: link.index,
                this_node: node_name.to_owned(),
                this_node_index: node_index,
                this_interface: iface_name.to_owned(),
                this_interface_index: iface_index,
                this_side: PeerSide::A,
                peer_node: String::new(),
                peer_node_index: 0,
                peer_interface: link.int_b.clone(),
                peer_interface_index: 0,
                peer_side: PeerSide::B,
            });
        }
        if link.node_b == *node_id && link.int_b == iface_name {
            return NodeInterface::Peer(PeerInterface {
                link_index: link.index,
                this_node: node_name.to_owned(),
                this_node_index: node_index,
                this_interface: iface_name.to_owned(),
                this_interface_index: iface_index,
                this_side: PeerSide::B,
                peer_node: String::new(),
                peer_node_index: 0,
                peer_interface: link.int_a.clone(),
                peer_interface_index: 0,
                peer_side: PeerSide::A,
            });
        }
    }
    if let Some(bridge) = bridge_interfaces.get(iface_name) {
        return NodeInterface::Bridge(BridgeInterface {
            name: bridge.clone(),
        });
    }
    NodeInterface::Disabled
}
