//! Phase 3: the lab's database records, its nodes' interfaces, and their isolated and reserved
//! networks.

use anyhow::{Context, Result, anyhow};
use tracing::instrument;

use super::context::LabBuild;
use super::links::{find_bridge_interface, find_interface_link};
use super::networks::ReservedLab;
use super::nodes::get_node_image;
use crate::konst::SHERPA_MANAGEMENT_NETWORK_NAME;
use crate::services::node_ops;
use crate::services::node_resources;

use db::Database;

use shared::data;
use shared::data::{LabSubnets, NodeSshUsername, RecordId, StatusKind};
use shared::util;
use shared::validators::{effective_data_interface_count, effective_ztp};

/// The lab's record and subnets, and its nodes: their records, kinds and interface plans.
pub(super) struct NodeRecords {
    pub(super) lab_record: data::DbLab,
    pub(super) lab_record_id: RecordId,
    pub(super) subnets: LabSubnets,
    pub(super) container_nodes: Vec<topology::NodeExpanded>,
    pub(super) unikernel_nodes: Vec<topology::NodeExpanded>,
    pub(super) vm_nodes: Vec<topology::NodeExpanded>,
    pub(super) micro_vm_nodes: Vec<topology::NodeExpanded>,
    pub(super) lab_node_data: Vec<data::LabNodeData>,
    pub(super) node_setup_data: Vec<data::NodeSetupData>,
}

/// Record the account each node's SSH config logs in with: the owner's login on the nodes in
/// `ssh_usernames`, and the shared `sherpa` account on the rest, which a new node has already.
/// `download` builds the lab's files from it.
#[instrument(skip_all, level = "debug")]
pub(super) async fn store_ssh_usernames(
    db: &Database,
    lab_node_data: &[data::LabNodeData],
    ssh_usernames: &[NodeSshUsername],
) -> Result<()> {
    for entry in ssh_usernames {
        let node = lab_node_data
            .iter()
            .find(|node| node.name == entry.node_name)
            .with_context(|| format!("No node record for SSH account of '{}'", entry.node_name))?;
        db::update_node_ssh_username(db, db::get_node_id(&node.record)?, Some(&entry.username))
            .await
            .with_context(|| {
                format!("Failed to record the SSH account of '{}'", entry.node_name)
            })?;
    }
    Ok(())
}

/// Record every node of the lab `up` reserved, and its resources, plan each node's interfaces,
/// and create the isolated and reserved networks of nodes that need them. Then store
/// `manifest` as the lab's definition, with the records it describes.
#[instrument(skip_all, fields(lab_id = %build.lab_id))]
pub(super) async fn create_node_records(
    build: &LabBuild<'_>,
    manifest: &topology::Manifest,
    reserved: ReservedLab,
    nodes_expanded: &[topology::NodeExpanded],
    node_images: &[data::NodeConfig],
    links_detailed: &[topology::LinkDetailed],
    bridges_detailed: &[topology::BridgeDetailed],
) -> Result<NodeRecords> {
    let LabBuild { lab_id, db, .. } = *build;
    let ReservedLab {
        record: lab_record,
        subnets: networks,
    } = reserved;
    let management_network = format!("{SHERPA_MANAGEMENT_NETWORK_NAME}-{lab_id}");

    tracing::info!(lab_id = %lab_id, lab_name = %lab_record.name, "Creating node database records");

    let lab_record_id = db::get_lab_id(&lab_record).context("Failed to get lab record ID")?;

    let mut container_nodes: Vec<topology::NodeExpanded> = vec![];
    let mut unikernel_nodes: Vec<topology::NodeExpanded> = vec![];
    let mut vm_nodes: Vec<topology::NodeExpanded> = vec![];
    let mut micro_vm_nodes: Vec<topology::NodeExpanded> = vec![];

    let mut lab_node_data = vec![];
    let mut node_setup_data = vec![];

    for node in nodes_expanded {
        let node_image = get_node_image(node.model_kind, node.version.as_deref(), node_images)?;
        let node_interfaces_detailed =
            plan_interfaces(node, &node_image, links_detailed, bridges_detailed)?;
        let lab_node = create_single_node_record(db, &lab_record_id, node, &node_image).await?;

        lab_node_data.push(data::LabNodeData {
            name: node.name.clone(),
            model_kind: node.model_kind,
            index: node.index,
            record: lab_node,
        });

        match node_image.kind() {
            data::NodeKind::Container => container_nodes.push(node.clone()),
            data::NodeKind::Unikernel => unikernel_nodes.push(node.clone()),
            data::NodeKind::VirtualMachine => vm_nodes.push(node.clone()),
            data::NodeKind::MicroVm => micro_vm_nodes.push(node.clone()),
        }

        node_setup_data.push(
            node_setup(
                build,
                node,
                &node_image,
                node_interfaces_detailed,
                &management_network,
            )
            .await?,
        );
    }

    tracing::info!(
        lab_id = %lab_id,
        total_nodes = nodes_expanded.len(),
        containers = container_nodes.len(),
        vms = vm_nodes.len(),
        unikernels = unikernel_nodes.len(),
        micro_vms = micro_vm_nodes.len(),
        "Created all node database records"
    );
    db::store_lab_definition(db, &lab_record_id, manifest)
        .await
        .context("Failed to store the lab's definition")?;

    Ok(NodeRecords {
        lab_record,
        lab_record_id,
        subnets: networks,
        container_nodes,
        unikernel_nodes,
        vm_nodes,
        micro_vm_nodes,
        lab_node_data,
        node_setup_data,
    })
}

async fn create_single_node_record(
    db: &db::Database,
    lab_record_id: &data::RecordId,
    node: &topology::NodeExpanded,
    node_image: &data::NodeConfig,
) -> Result<data::DbNode> {
    tracing::info!(
        node_name = %node.name,
        node_kind = ?node_image.kind(),
        node_model = ?node_image.model,
        "Creating node database record"
    );
    let lab_node = db::create_node(
        db,
        &node.name,
        node.index,
        db::get_image_id(node_image)?,
        lab_record_id.clone(),
    )
    .await?;
    let lab_node = node_resources::store_node_resources(
        db,
        &lab_node,
        node_resources::planned_resources(node, node_image),
    )
    .await?;
    db::update_node_ready_check(
        db,
        db::get_node_id(&lab_node)?,
        &node_ops::stored_ready_check(
            node.model_kind,
            &node.ready_check,
            effective_ztp(node.ztp.method, node_image),
            node.ztp.config.is_some(),
        ),
    )
    .await
}

/// The node's interfaces, by index: management, reserved, then each data interface on its link
/// or bridge, or disabled.
fn plan_interfaces(
    node: &topology::NodeExpanded,
    node_image: &data::NodeConfig,
    links_detailed: &[topology::LinkDetailed],
    bridges_detailed: &[topology::BridgeDetailed],
) -> Result<Vec<data::InterfaceData>> {
    let mut node_interfaces_detailed: Vec<data::InterfaceData> = vec![];
    let data_interface_count =
        effective_data_interface_count(&node.name, node.interfaces.data_count, node_image)?;
    let first_data_interface_idx = node_image
        .interfaces
        .reserved_count
        .checked_add(1)
        .ok_or_else(|| anyhow!("Reserved interface count overflow for node {}", node.name))?;
    let max_interface_idx = node_image
        .interfaces
        .reserved_count
        .checked_add(data_interface_count)
        .ok_or_else(|| anyhow!("Data interface count overflow for node {}", node.name))?;

    for idx in 0..=max_interface_idx {
        let interface_name = util::interface_from_idx(node.model_kind, idx)?;
        let interface_idx = idx;
        let mut interface_state = data::InterfaceState::Enabled;
        let mut interface_data = data::NodeInterface::Disabled;

        if idx == 0 {
            interface_data = data::NodeInterface::Management;
        } else if idx < first_data_interface_idx {
            interface_data = data::NodeInterface::Reserved;
        } else {
            if let Some(data) = find_interface_link(&node.name, &interface_name, links_detailed) {
                interface_data = data;
            }
            if let Some(data) = find_bridge_interface(&node.name, &interface_name, bridges_detailed)
            {
                interface_data = data;
            }
            interface_state = data::InterfaceState::Disabled;
        }

        node_interfaces_detailed.push(data::InterfaceData {
            name: interface_name.clone(),
            index: interface_idx,
            state: interface_state,
            data: interface_data,
        });
    }
    Ok(node_interfaces_detailed)
}

/// Create the node's isolated network, when it has disabled interfaces, and a VM's reserved
/// network, and return the node's setup data.
#[instrument(skip_all, fields(lab_id = %build.lab_id, node_name = %node.name), level = "debug")]
async fn node_setup(
    build: &LabBuild<'_>,
    node: &topology::NodeExpanded,
    node_image: &data::NodeConfig,
    node_interfaces_detailed: Vec<data::InterfaceData>,
    management_network: &str,
) -> Result<data::NodeSetupData> {
    let LabBuild {
        lab_id,
        qemu_conn,
        progress,
        ..
    } = *build;
    let has_disabled_interfaces = node_interfaces_detailed
        .iter()
        .any(|i| matches!(i.data, data::NodeInterface::Disabled));

    let node_isolated_network = if matches!(
        node_image.kind(),
        data::NodeKind::VirtualMachine | data::NodeKind::Container
    ) && has_disabled_interfaces
    {
        Some(node_ops::node_isolated_network_data(
            &node.name, node.index, lab_id,
        ))
    } else {
        None
    };

    let node_reserved_network = if matches!(node_image.kind(), data::NodeKind::VirtualMachine)
        && node_image.interfaces.reserved_count > 0
    {
        Some(node_ops::node_reserved_network_data(
            &node.name, node.index, lab_id,
        ))
    } else {
        None
    };

    if let Some(network) = node_isolated_network.clone() {
        let _ = progress.send_status(
            format!("Creating isolated network for node: {}", node.name),
            StatusKind::Progress,
        );
        tracing::info!(
            lab_id = %lab_id,
            node_name = %node.name,
            network_type = "isolated",
            "Creating node isolated network"
        );
        match node_image.kind() {
            data::NodeKind::VirtualMachine => {
                let node_isolated_network = libvirt::IsolatedNetwork {
                    network_name: network.network_name,
                    bridge_name: network.bridge_name,
                };
                node_isolated_network.create(qemu_conn)?;
            }
            data::NodeKind::Container => {
                network::create_bridge(&network.bridge_name, &network.network_name).await?;
            }
            data::NodeKind::Unikernel | data::NodeKind::MicroVm => {
                tracing::warn!(
                    node_name = %node.name,
                    "Skipping isolated network creation for unikernel or microVM node"
                );
            }
        }
    }

    if let Some(network) = node_reserved_network.clone() {
        let _ = progress.send_status(
            format!("Creating reserved network for node: {}", node.name),
            StatusKind::Progress,
        );
        tracing::info!(
            lab_id = %lab_id,
            node_name = %node.name,
            network_type = "reserved",
            "Creating node reserved network"
        );
        let node_reserved_network = libvirt::ReservedNetwork {
            network_name: network.network_name,
            bridge_name: network.bridge_name,
        };
        node_reserved_network.create(qemu_conn)?;
    }

    Ok(data::NodeSetupData {
        name: node.name.clone(),
        index: node.index,
        management_network: management_network.to_owned(),
        isolated_network: node_isolated_network,
        reserved_network: node_reserved_network,
        interfaces: node_interfaces_detailed,
    })
}

#[cfg(test)]
mod tests {
    use shared::data::{ModelKind, NodeModel};

    use crate::services::lab_definition::tests::lab_with;

    use super::*;

    #[tokio::test]
    async fn each_nodes_ssh_account_is_stored_with_its_record() {
        let (db, lab) = lab_with(&[
            ("vm1", NodeModel::AlpineLinux),
            ("web", NodeModel::PostgresqlDb),
        ])
        .await;
        let lab_node_data: Vec<data::LabNodeData> =
            db::list_nodes_by_lab(&db, lab.id.clone().unwrap())
                .await
                .unwrap()
                .into_iter()
                .map(|record| data::LabNodeData {
                    name: record.name.clone(),
                    model_kind: ModelKind::default_for(NodeModel::AlpineLinux),
                    index: record.index,
                    record,
                })
                .collect();
        let usernames = [NodeSshUsername {
            node_name: "vm1".to_owned(),
            username: "alice".to_owned(),
        }];

        store_ssh_usernames(&db, &lab_node_data, &usernames)
            .await
            .unwrap();

        let stored: Vec<(String, Option<String>)> =
            db::list_nodes_by_lab(&db, lab.id.clone().unwrap())
                .await
                .unwrap()
                .into_iter()
                .map(|node| (node.name, node.ssh_username))
                .collect();
        assert_eq!(
            stored,
            [
                ("vm1".to_owned(), Some("alice".to_owned())),
                ("web".to_owned(), None)
            ]
        );
    }
}
