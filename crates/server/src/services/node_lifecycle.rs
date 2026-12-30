//! Moving nodes through their lifecycle, and the one table that maps libvirt's and Docker's
//! states to `Runtime`.
//!
//! The allowed moves are in `shared::data::NodeState::on_operation` and `on_observation`.
//! Here they are written:
//!
//! - `record` applies an operation's event. It takes the operation's `LabOperation`, so only
//!   code holding the lab's lease can call it.
//! - `observe` applies what the scanner saw. It takes an `ObservedLab`, which the scanner only
//!   gets while no operation holds the lab.
//!
//! Each write is a compare-and-set on the state the node was read in. When another writer moved
//! the node in between, the event is evaluated again against the new state, so it is never
//! applied to a state it was not meant for. A lab's status is derived from its nodes when it is
//! read, so it follows every write, scanner or not.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use bollard::Docker;
use bollard::secret::ContainerStateStatusEnum;
use firecracker::{FirecrackerClient, FirecrackerError, MicroVmState};
use libvirt::Qemu;
use shared::data::{
    DbNode, Halt, NodeKind, NodeState, Observation, OperationEvent, RecordId, Runtime,
};
use tokio::task;
use tracing::instrument;
use virt::sys::{
    VIR_DOMAIN_BLOCKED, VIR_DOMAIN_CRASHED, VIR_DOMAIN_NOSTATE, VIR_DOMAIN_PAUSED,
    VIR_DOMAIN_PMSUSPENDED, VIR_DOMAIN_RUNNING, VIR_DOMAIN_SHUTDOWN, VIR_DOMAIN_SHUTOFF,
};

use crate::services::error::ServiceError;
use crate::services::lab_operations::{LabOperation, ObservedLab};

/// What libvirt and Docker reported in one query. A runtime that did not answer is `None`:
/// unknown this time, not empty, as empty would make every one of its nodes missing.
pub(crate) struct Runtimes {
    pub(crate) domains: Option<HashMap<String, u32>>,
    pub(crate) containers: Option<HashMap<String, ContainerStateStatusEnum>>,
    pub(crate) micro_vms: Option<HashMap<String, MicroVmState>>,
}

/// How often a write that lost a race to another writer is tried again.
const WRITE_ATTEMPTS: usize = 3;

/// What libvirt's domain state `code` means for a node. `None` is a domain that does not exist.
#[must_use]
pub fn libvirt_runtime(code: Option<u32>) -> Runtime {
    match code {
        None => Runtime::Absent,
        Some(VIR_DOMAIN_RUNNING) => Runtime::Running,
        Some(VIR_DOMAIN_SHUTOFF) => Runtime::Stopped(Halt::Off),
        Some(VIR_DOMAIN_PAUSED) => Runtime::Stopped(Halt::Paused),
        Some(VIR_DOMAIN_CRASHED) => Runtime::Faulted("crashed"),
        Some(VIR_DOMAIN_SHUTDOWN) => Runtime::Transitional("shutting down"),
        Some(VIR_DOMAIN_BLOCKED) => Runtime::Transitional("blocked"),
        Some(VIR_DOMAIN_PMSUSPENDED) => Runtime::Transitional("suspended"),
        Some(VIR_DOMAIN_NOSTATE | _) => Runtime::Transitional("in no state"),
    }
}

/// What a Docker container's status means for a node. `None` is a container that does not
/// exist.
#[must_use]
pub fn container_runtime(status: Option<ContainerStateStatusEnum>) -> Runtime {
    match status {
        None => Runtime::Absent,
        Some(ContainerStateStatusEnum::RUNNING) => Runtime::Running,
        Some(ContainerStateStatusEnum::EXITED | ContainerStateStatusEnum::CREATED) => {
            Runtime::Stopped(Halt::Off)
        }
        Some(ContainerStateStatusEnum::PAUSED) => Runtime::Stopped(Halt::Paused),
        Some(ContainerStateStatusEnum::DEAD) => Runtime::Faulted("dead"),
        Some(ContainerStateStatusEnum::RESTARTING) => Runtime::Transitional("restarting"),
        Some(ContainerStateStatusEnum::REMOVING) => Runtime::Transitional("being removed"),
        Some(ContainerStateStatusEnum::EMPTY) => Runtime::Transitional("in no state"),
    }
}

/// What a Firecracker microVM's state means for a node. `None` is a microVM that does not exist.
#[must_use]
pub fn firecracker_runtime(state: Option<MicroVmState>) -> Runtime {
    match state {
        None => Runtime::Absent,
        Some(MicroVmState::Running) => Runtime::Running,
        Some(MicroVmState::Stopped) => Runtime::Stopped(Halt::Off),
        Some(MicroVmState::Crashed) => Runtime::Faulted("crashed"),
    }
}

/// Every container's status, by container name, from one Docker listing. The listing's states
/// are the inspection's, under another type, so they go through `container_runtime` too.
///
/// # Errors
/// When Docker cannot list the containers.
#[instrument(skip(docker), level = "debug")]
pub async fn container_states(
    docker: &Docker,
) -> Result<HashMap<String, ContainerStateStatusEnum>> {
    let containers = container::list_containers(docker)
        .await
        .context("Failed to list Docker containers")?;

    let mut states = HashMap::with_capacity(containers.len());
    for c in &containers {
        let name = match &c.names {
            Some(names) if !names.is_empty() => {
                // Docker names have a leading '/'
                names[0].trim_start_matches('/').to_string()
            }
            _ => continue,
        };
        if let Some(status) = c.state
            && let Ok(status) = ContainerStateStatusEnum::from_str(status.as_ref())
        {
            states.insert(name, status);
        }
    }
    Ok(states)
}

impl Runtimes {
    /// Whether both libvirt and Docker answered.
    pub(crate) fn answered(&self) -> bool {
        self.domains.is_some() && self.containers.is_some()
    }

    /// Whether `sherpa-firecrackerd` answered.
    pub(crate) fn micro_vms_answered(&self) -> bool {
        self.micro_vms.is_some()
    }

    /// What the runtime reports for the node of `kind` whose domain, container, or microVM is
    /// named `runtime_name`, or `None` when its runtime was not queried.
    pub(crate) fn runtime_of(&self, kind: NodeKind, runtime_name: &str) -> Option<Runtime> {
        Some(match kind {
            NodeKind::VirtualMachine | NodeKind::Unikernel => {
                libvirt_runtime(self.domains.as_ref()?.get(runtime_name).copied())
            }
            NodeKind::Container => {
                container_runtime(self.containers.as_ref()?.get(runtime_name).copied())
            }
            NodeKind::MicroVm => {
                firecracker_runtime(self.micro_vms.as_ref()?.get(runtime_name).copied())
            }
        })
    }
}

/// Query libvirt, Docker, and `sherpa-firecrackerd` at the same time, for every domain's, container's,
/// and microVM's state.
#[instrument(skip_all, level = "debug")]
pub(crate) async fn query_runtimes(
    docker: &Docker,
    qemu: &Arc<Qemu>,
    firecracker: &FirecrackerClient,
) -> Runtimes {
    let (domains, containers, micro_vms) = tokio::join!(
        query_libvirt_states(Arc::clone(qemu)),
        container_states(docker),
        query_firecracker_states(firecracker),
    );
    Runtimes {
        domains: domains
            .inspect_err(|e| tracing::error!(error = %e, "Failed to query libvirt states"))
            .ok(),
        containers: containers
            .inspect_err(|e| tracing::error!(error = %e, "Failed to query Docker states"))
            .ok(),
        micro_vms,
    }
}

/// Query `sherpa-firecrackerd` for all microVM states. Returns `None` when `sherpa-firecrackerd` cannot be
/// reached so existing microVM nodes keep their recorded state.
async fn query_firecracker_states(
    firecracker: &FirecrackerClient,
) -> Option<HashMap<String, MicroVmState>> {
    match firecracker.list_vms().await {
        Ok(vms) => Some(vms.into_iter().map(|vm| (vm.id, vm.state)).collect()),
        Err(error)
            if matches!(
                error.downcast_ref::<FirecrackerError>(),
                Some(FirecrackerError::DaemonUnavailable { .. })
            ) =>
        {
            tracing::trace!("sherpa-firecrackerd unavailable during runtime query");
            None
        }
        Err(error) => {
            tracing::error!(error = %error, "Failed to query Firecracker microVM states");
            None
        }
    }
}

/// Query libvirt for all domain states. Must run in `spawn_blocking` since
/// libvirt calls are blocking FFI.
async fn query_libvirt_states(qemu: Arc<Qemu>) -> Result<HashMap<String, u32>> {
    task::spawn_blocking(move || -> Result<HashMap<String, u32>> {
        let conn = qemu.connect().context("Failed to connect to libvirt")?;
        let domains = conn
            .list_all_domains(0)
            .context("Failed to list libvirt domains")?;

        let mut states = HashMap::with_capacity(domains.len());
        for domain in &domains {
            let name = match domain.get_name() {
                Ok(name) => name,
                Err(e) => {
                    tracing::debug!(error = %e, "Failed to get domain name, skipping");
                    continue;
                }
            };
            let state_code = match domain.get_state() {
                Ok((state, _reason)) => state,
                Err(e) => {
                    tracing::debug!(domain = %name, error = %e, "Failed to get domain state");
                    continue;
                }
            };
            states.insert(name, state_code);
        }
        Ok(states)
    })
    .await
    .context("libvirt query task panicked")?
}

/// Apply `event`, from the operation holding `_operation`, to node `node_id`, and return the
/// node's new state.
///
/// # Errors
/// When the node's state does not allow the event, a [`ServiceError::Conflict`] says why (the
/// `Refused`'s message); also when the node does not exist or the database fails.
#[instrument(skip(db, _operation), level = "debug")]
pub async fn record(
    db: &db::Database,
    _operation: &LabOperation,
    node_id: &RecordId,
    event: OperationEvent,
) -> Result<NodeState> {
    let mut node = db::get_node(db, node_id.clone()).await?;
    for _ in 0..WRITE_ATTEMPTS {
        let to = node
            .state
            .on_operation(event)
            .map_err(|refused| ServiceError::Conflict(refused.to_string()))?;
        match write(db, &node, to).await? {
            Some(moved) => return Ok(moved.state),
            None => node = db::get_node(db, node_id.clone()).await?,
        }
    }
    bail!(
        "Node {} kept changing state; {event} not recorded",
        node.name
    )
}

/// Apply what the scanner saw of `node`, read under `_observed`, and return its new state:
/// `None` when another writer moved it since it was read, which leaves it for the next cycle.
///
/// # Errors
/// When the database fails.
#[instrument(skip(db, _observed, node), fields(node_name = %node.name), level = "debug")]
pub async fn observe(
    db: &db::Database,
    _observed: &ObservedLab,
    node: &DbNode,
    observation: Observation,
) -> Result<Option<NodeState>> {
    let to = node.state.on_observation(observation);
    if to != node.state {
        tracing::info!(node = %node.name, from = %node.state, to = %to, "Node state changed");
    }
    Ok(write(db, node, to).await?.map(|moved| moved.state))
}

/// Write state `to` for `node` if it is still in the state it was read in. `None` when another
/// writer moved it first.
async fn write(db: &db::Database, node: &DbNode, to: NodeState) -> Result<Option<DbNode>> {
    if to == node.state {
        return Ok(Some(node.clone()));
    }
    let node_id = node.id.clone().context("Node missing record ID")?;
    db::update_node_state_from(db, node_id, node.state, to).await
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::services::lab_operations::{Operation, begin, try_observe};
    use db::{
        DefaultRequest, LabDetails, LabNetworks, create_lab, create_node, create_user,
        upsert_node_image,
    };
    use shared::data::{LabState, ModelKind, NodeModel, Probe, Refused};

    #[test]
    fn node_state_012_a_runtime_that_cannot_be_asked_leaves_its_nodes_as_recorded() {
        let containers =
            HashMap::from([("r1-abc12345".to_string(), ContainerStateStatusEnum::RUNNING)]);
        let runtimes = Runtimes {
            domains: None,
            containers: Some(containers),
            micro_vms: None,
        };
        // libvirt did not answer: its nodes are undecided, not missing.
        assert_eq!(
            runtimes.runtime_of(NodeKind::VirtualMachine, "r1-abc12345"),
            None
        );
        assert_eq!(
            runtimes.runtime_of(NodeKind::Unikernel, "r1-abc12345"),
            None
        );
        // Docker answered, so its nodes are still decided.
        assert_eq!(
            runtimes.runtime_of(NodeKind::Container, "r1-abc12345"),
            Some(Runtime::Running)
        );
    }

    /// A database with one lab of `count` nodes, each `Building` as `up` inserts them.
    pub(crate) async fn lab_of(
        lab_id: &str,
        count: u16,
    ) -> (db::Database, RecordId, Vec<RecordId>) {
        let db = db::open_in_memory().await.unwrap();
        db::apply_schema(&db).await.unwrap();
        let user = create_user(&db, "alice".to_string(), "TestPass123!", false, vec![])
            .await
            .unwrap();
        let networks = LabNetworks {
            management_network: "172.31.1.0/24".to_string(),
            gateway_ipv4: "172.31.1.1".to_string(),
            router_ipv4: "172.31.1.2".to_string(),
            management_network_v6: None,
            loopback_network_v6: None,
            gateway_ipv6: None,
            router_ipv6: None,
        };
        let lab = create_lab(
            &db,
            lab_id,
            lab_id,
            &user,
            &networks,
            &LabDetails::default(),
        )
        .await
        .unwrap();
        let image = upsert_node_image(
            &db,
            ModelKind::default_for(NodeModel::UbuntuLinux).node_config(),
            DefaultRequest::Keep,
        )
        .await
        .unwrap();
        let mut nodes = Vec::new();
        for index in 1..=count {
            let node = create_node(
                &db,
                &format!("node{index}"),
                index,
                image.id.clone().unwrap(),
                lab.id.clone().unwrap(),
            )
            .await
            .unwrap();
            nodes.push(node.id.unwrap());
        }
        (db, lab.id.unwrap(), nodes)
    }

    /// The lab's status, derived from its nodes as every reader derives it.
    async fn lab_status(db: &db::Database, lab_id: &str) -> LabState {
        let lab = db::get_lab(db, lab_id).await.unwrap();
        let states: Vec<NodeState> = db::list_nodes_by_lab(db, lab.id.unwrap())
            .await
            .unwrap()
            .iter()
            .map(|node| node.state)
            .collect();
        LabState::derive(&states)
    }

    #[tokio::test]
    async fn lab_status_005_a_labs_status_changes_with_the_operations_write_to_its_node() {
        // The lab status does not wait for the scanner.
        let (db, _, nodes) = lab_of("lc-ops01", 1).await;
        let operation = begin("lc-ops01", Operation::Up).await;
        let node = &nodes[0];

        record(&db, &operation, node, OperationEvent::Launched)
            .await
            .unwrap();
        assert_eq!(lab_status(&db, "lc-ops01").await, LabState::Starting);
        let state = record(&db, &operation, node, OperationEvent::Ready)
            .await
            .unwrap();
        assert_eq!(state, NodeState::Running);
        assert_eq!(lab_status(&db, "lc-ops01").await, LabState::Running);
    }

    #[tokio::test]
    async fn node_state_013_an_operation_cannot_mark_running_a_node_stopped_meanwhile() {
        // `up` probed the node ready, and `down` stopped it before `up` wrote it.
        let (db, _, nodes) = lab_of("lc-ops02", 1).await;
        let up = begin("lc-ops02", Operation::Up).await;
        let down = begin("lc-ops02", Operation::Down).await;
        let node = &nodes[0];
        record(&db, &up, node, OperationEvent::Launched)
            .await
            .unwrap();
        record(&db, &down, node, OperationEvent::Stopped)
            .await
            .unwrap();

        let error = record(&db, &up, node, OperationEvent::Ready)
            .await
            .unwrap_err();
        assert_eq!(
            ServiceError::find(&error),
            Some(&ServiceError::Conflict(
                Refused {
                    state: NodeState::Stopped,
                    event: OperationEvent::Ready
                }
                .to_string()
            ))
        );
        assert_eq!(
            db::get_node(&db, node.clone()).await.unwrap().state,
            NodeState::Stopped
        );
    }

    #[tokio::test]
    async fn node_state_014_a_stale_scan_does_not_overwrite_an_operations_newer_state() {
        // The scanner read the node, then an operation moved it before the write.
        let (db, _, nodes) = lab_of("lc-obs01", 1).await;
        let stale = db::get_node(&db, nodes[0].clone()).await.unwrap();
        {
            let operation = begin("lc-obs01", Operation::Up).await;
            record(&db, &operation, &nodes[0], OperationEvent::Launched)
                .await
                .unwrap();
            record(&db, &operation, &nodes[0], OperationEvent::Stopped)
                .await
                .unwrap();
        }
        let observed = try_observe("lc-obs01").unwrap();
        let running = Observation {
            runtime: Runtime::Running,
            probe: Probe::NotProbed,
        };
        // The scanner read the node `Building`, which it never moves; read it `Starting`.
        let mut stale_starting = stale.clone();
        stale_starting.state = NodeState::Starting;

        let written = observe(&db, &observed, &stale_starting, running)
            .await
            .unwrap();
        assert_eq!(written, None);
        assert_eq!(
            db::get_node(&db, nodes[0].clone()).await.unwrap().state,
            NodeState::Stopped
        );
    }

    #[tokio::test]
    async fn node_failure_008_a_failed_node_stays_failed_across_scans() {
        let (db, _, nodes) = lab_of("lc-obs03", 1).await;
        {
            let operation = begin("lc-obs03", Operation::Up).await;
            record(&db, &operation, &nodes[0], OperationEvent::Failed)
                .await
                .unwrap();
        }
        let observed = try_observe("lc-obs03").unwrap();
        for runtime in [
            Runtime::Absent,
            Runtime::Running,
            Runtime::Stopped(Halt::Off),
        ] {
            let node = db::get_node(&db, nodes[0].clone()).await.unwrap();
            let observation = Observation {
                runtime,
                probe: Probe::Ready,
            };
            assert_eq!(
                observe(&db, &observed, &node, observation).await.unwrap(),
                Some(NodeState::Failed)
            );
        }
        assert_eq!(lab_status(&db, "lc-obs03").await, LabState::Failed);
    }
}
