//! Stages 4 to 6 for a VM: its configuration, disks, interfaces and domain, and waiting for it
//! to become ready.

use std::collections::{HashMap, HashSet};
use std::mem;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::slice;

use anyhow::{Context, Result};
use tracing::instrument;

use super::context::Redeploy;
use super::ready::wait_until_ready;
use crate::konst::{NODE_CONFIG_DIR_MODE, SHERPA_MANAGEMENT_NETWORK_NAME, TFTP_DIR_MODE};
use crate::services::boot_server;
use crate::services::console;
use crate::services::node_lifecycle::{self, query_runtimes};
use crate::services::node_ops::{self, DomainParts, LabZtp, VmZtpResult};
use crate::services::node_resources;
use crate::services::p2p_links::{
    KernelHost, LabLinks, RecreatedEnd, data_interface_indices, follow_started_links,
    node_bridge_interfaces, node_links, reattach_node_links, report_links,
};
use crate::tls::lab_ca::NodeCertPaths;

use shared::data;
use shared::data::{DbLink, LinkReport, OperationEvent, RecordId, StatusKind};
use shared::konst::{KVM_OUI, MTU_JUMBO_NET, TFTP_DIR, ZTP_DIR};
use shared::util;

/// Configure the VM again, clone its disks, create its domain on its links, bridges and
/// networks, re-attach its links, and wait for it to become ready (stages 4 to 6). Returns its
/// links' states.
#[instrument(skip_all, fields(lab_id = %redeploy.lab_id, node_name = %redeploy.node_name), level = "debug")]
pub(super) async fn redeploy_vm(
    redeploy: &mut Redeploy<'_>,
    cert_paths: &NodeCertPaths,
) -> Result<Vec<LinkReport>> {
    let vm_ztp = configure_vm(redeploy, cert_paths).await?;
    let lab_id = redeploy.lab_id.as_str();
    let node_name = redeploy.node_name.as_str();
    let progress = redeploy.progress;

    let db = &redeploy.state.db;
    let lab_links = LabLinks::load(db, lab_id, &redeploy.lab_record_id).await?;
    let links = node_links(lab_links.links(), &redeploy.node_record_id);
    let db_bridges = db::list_bridges(db, &redeploy.lab_record_id).await?;
    let interfaces = vm_interfaces(
        &redeploy.node_image,
        &redeploy.node_record_id,
        &vm_ztp.mac_address,
        data_interface_indices(
            &redeploy.node_image,
            redeploy.data_interface_count,
            node_name,
        )?,
        &links,
        &node_bridge_interfaces(&db_bridges, &redeploy.node_record_id),
    )?;

    let node_idx = redeploy.db_node.index;
    let isolated_net = node_ops::node_isolated_network_data(node_name, node_idx, lab_id);
    let reserved_network = if redeploy.node_image.interfaces.reserved_count > 0 {
        node_ops::node_reserved_network_data(node_name, node_idx, lab_id).network_name
    } else {
        String::new()
    };
    let has_disabled = interfaces
        .iter()
        .any(|i| matches!(i.connection_type, data::ConnectionTypes::Disabled));

    let domain = node_ops::build_domain_template(
        &redeploy.target_node,
        &redeploy.node_image,
        lab_id,
        &redeploy.state.config.qemu_bin,
        DomainParts {
            disks: vm_ztp.disks,
            interfaces,
            consoles: console::console_sockets(lab_id, node_idx)?,
            management_network: format!("{SHERPA_MANAGEMENT_NETWORK_NAME}-{lab_id}"),
            isolated_network: isolated_net.network_name,
            reserved_network,
        },
        vm_ztp.firmware,
        &node_resources::resources_of(&redeploy.db_node),
    )?;

    let _ = progress.send_status(format!("Creating VM: {node_name}"), StatusKind::Progress);
    // A lab started before consoles moved behind sherpad has no console folder yet.
    console::create_console_dir(lab_id)?;
    node_ops::create_vm(redeploy.qemu_conn.clone(), domain, progress).await?;
    node_lifecycle::record(
        &redeploy.state.db,
        redeploy.operation,
        &redeploy.node_record_id,
        OperationEvent::Launched,
    )
    .await?;

    let host = KernelHost::new(&redeploy.state.docker, &redeploy.state.qemu);
    let outcomes = reattach_node_links(
        &host,
        &lab_links,
        &redeploy.node_record_id,
        RecreatedEnd::Domain,
    )
    .await;
    let link_reports = report_links(
        &host,
        &lab_links,
        &redeploy.node_record_id,
        Some(progress),
        &redeploy.state.link_states,
        outcomes,
    )
    .await;
    // Re-attach takes a paused peer as up; decide the links as the next scan would.
    follow_started_links(
        &host,
        &lab_links,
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

    // Set isolated bridge DOWN to remove carrier from disabled VM interfaces
    if has_disabled {
        network::set_link_state(&isolated_net.bridge_name, false).await?;
    }

    wait_until_ready(redeploy).await?;
    Ok(link_reports)
}

/// Generate the VM's configuration again and clone its disks (stage 4): the network boot files
/// of a ZTP method it no longer has are removed, the lab's boot server is recreated when its
/// config changed, and its boot files are removed once its disks are cloned.
/// The returned result's disks to clone are taken: they are cloned.
async fn configure_vm(
    redeploy: &mut Redeploy<'_>,
    cert_paths: &NodeCertPaths,
) -> Result<VmZtpResult> {
    let ztp_dir = format!("{}/{ZTP_DIR}", redeploy.lab_dir);
    util::create_dir_with_permissions(Path::new(&ztp_dir), NODE_CONFIG_DIR_MODE)?;
    util::create_dir_with_permissions(Path::new(&format!("{ztp_dir}/{TFTP_DIR}")), TFTP_DIR_MODE)?;

    let mut vm_ztp = node_ops::generate_vm_ztp(
        &mut redeploy.target_node,
        &redeploy.node_image,
        &LabZtp {
            lab_id: &redeploy.lab_id,
            lab_dir: &redeploy.lab_dir,
            images_dir: &redeploy.state.config.images_dir,
            dns: &redeploy.dns,
            mgmt_net: &redeploy.mgmt_net,
            progress: redeploy.progress,
            owner_account: &redeploy.owner_account,
        },
        redeploy.ipv4,
        redeploy.db_node.mgmt_mac.as_deref(),
        Some(cert_paths),
    )?;

    let lab_id = redeploy.lab_id.as_str();
    let node_name = redeploy.node_name.as_str();
    node_ops::remove_stale_network_boot_files(&redeploy.lab_dir, node_name, vm_ztp.ztp_record.ztp)?;
    let progress = redeploy.progress;
    if boot_server::refresh_boot_server(
        &redeploy.state.db,
        &redeploy.state.docker,
        lab_id,
        &redeploy.lab_record_id,
        &redeploy.lab_dir,
        &redeploy.mgmt_net,
        &vm_ztp.ztp_record,
    )
    .await?
    {
        let _ = progress.send_status(
            format!("Boot server recreated with the new boot options of node: {node_name}"),
            StatusKind::Done,
        );
    }
    let _ = progress.send_status(
        format!("ZTP regenerated for node: {node_name}"),
        StatusKind::Done,
    );

    let boot_dir = PathBuf::from(node_ops::vm_boot_dir(&redeploy.lab_dir, node_name));
    let _ = progress.send_status(
        format!("Cloning disks for node: {node_name}"),
        StatusKind::Progress,
    );
    node_ops::clone_node_disks(
        redeploy.qemu_conn.clone(),
        mem::take(&mut vm_ztp.clone_disks),
        lab_id,
        progress,
        vec![redeploy.image_guard.clone()],
        slice::from_ref(&boot_dir),
    )
    .await?;
    Ok(vm_ztp)
}

/// The VM's interfaces: management, reserved, then each data interface on its P2p link, on
/// its private bridge, or, disabled, on the node's isolated network.
fn vm_interfaces(
    node_image: &data::NodeConfig,
    node: &RecordId,
    mgmt_mac: &str,
    data_indices: RangeInclusive<u8>,
    links: &[&DbLink],
    bridge_interfaces: &HashMap<String, String>,
) -> Result<Vec<data::Interface>> {
    let image_mtu = node_image
        .interface_device()
        .with_context(|| format!("Node image {} is not a virtual machine's", node_image.model))?
        .mtu;
    let mut interfaces = vec![data::Interface {
        name: util::dasher(&node_image.interfaces.management.to_string()),
        num: 0,
        mtu: image_mtu,
        mac_address: mgmt_mac.to_owned(),
        connection_type: data::ConnectionTypes::Management,
        tap: None,
    }];

    for idx in 1..*data_indices.start() {
        interfaces.push(data::Interface {
            name: format!("int{idx}"),
            num: idx,
            mtu: image_mtu,
            mac_address: util::random_mac(KVM_OUI),
            connection_type: data::ConnectionTypes::Reserved,
            tap: None,
        });
    }

    for idx in data_indices {
        let interface_name = util::interface_from_idx(node_image.model_kind()?, idx)?;
        let tap = links.iter().find_map(|link| {
            if link.node_a == *node && link.int_a == interface_name {
                Some(&link.tap_a)
            } else if link.node_b == *node && link.int_b == interface_name {
                Some(&link.tap_b)
            } else {
                None
            }
        });
        let (name, mtu, connection_type) = match (tap, bridge_interfaces.get(&interface_name)) {
            (Some(tap), _) => (tap.clone(), MTU_JUMBO_NET, data::ConnectionTypes::P2p),
            (None, Some(bridge_name)) => (
                bridge_name.clone(),
                image_mtu,
                data::ConnectionTypes::PrivateBridge,
            ),
            // Disabled: on the node's isolated network.
            (None, None) => (
                util::dasher(&interface_name),
                image_mtu,
                data::ConnectionTypes::Disabled,
            ),
        };
        interfaces.push(data::Interface {
            name,
            num: idx,
            mtu,
            mac_address: util::random_mac(KVM_OUI),
            connection_type,
            tap: None,
        });
    }
    Ok(interfaces)
}

#[cfg(test)]
mod tests {
    use super::*;

    use shared::data::{BridgeKind, ConnectionTypes, LinkImpairment, ModelKind};

    fn link(node_a: &str, int_a: &str, node_b: &str, int_b: &str) -> DbLink {
        DbLink {
            id: None,
            index: 0,
            kind: BridgeKind::P2p,
            node_a: RecordId::new("node", node_a),
            node_b: RecordId::new("node", node_b),
            int_a: int_a.to_string(),
            int_b: int_b.to_string(),
            lab: RecordId::new("lab", "lab"),
            tap_a: "tapa".to_string(),
            tap_b: "tapb".to_string(),
            impairment_a_to_b: LinkImpairment::default(),
            impairment_b_to_a: LinkImpairment::default(),
        }
    }

    #[test]
    fn node_interfaces_003_a_vms_interfaces_are_management_reserved_then_each_data_one() {
        let mut image = data::NodeConfig::ubuntu_linux();
        image.interfaces.reserved_count = 1;
        let first = util::interface_from_idx(ModelKind::default_for(image.model), 2).unwrap();
        let second = util::interface_from_idx(ModelKind::default_for(image.model), 3).unwrap();
        let third = util::interface_from_idx(ModelKind::default_for(image.model), 4).unwrap();
        // The node is on the B end of its link.
        let peer_link = link("peer", "eth1", "vm", &first);
        let other_link = link("peer", &second, "other", &second);
        let bridges = HashMap::from([(second.clone(), "brs0-lab".to_string())]);

        let interfaces = vm_interfaces(
            &image,
            &RecordId::new("node", "vm"),
            "52:54:00:00:00:01",
            2..=4,
            &[&peer_link, &other_link],
            &bridges,
        )
        .unwrap();

        let summary: Vec<(u8, &str, &ConnectionTypes)> = interfaces
            .iter()
            .map(|i| (i.num, i.name.as_str(), &i.connection_type))
            .collect();
        assert_eq!(
            summary,
            vec![
                (
                    0,
                    util::dasher(&image.interfaces.management.to_string()).as_str(),
                    &ConnectionTypes::Management
                ),
                (1, "int1", &ConnectionTypes::Reserved),
                (2, "tapb", &ConnectionTypes::P2p),
                (3, "brs0-lab", &ConnectionTypes::PrivateBridge),
                (4, util::dasher(&third).as_str(), &ConnectionTypes::Disabled),
            ]
        );
        assert_eq!(interfaces[0].mac_address, "52:54:00:00:00:01");
        assert_eq!(interfaces[2].mtu, MTU_JUMBO_NET);
    }
}
