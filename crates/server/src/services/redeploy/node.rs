//! The redeploy operation: load and check, tear the node down, build it again, and record the
//! account the lab's SSH config logs in to it with.

use std::path::Path;
use std::sync::{Arc, OnceLock, Weak};
use std::time::Instant;

use anyhow::{Context, Result};
use dashmap::DashMap;
use opentelemetry::KeyValue;
use tokio::sync::Mutex;
use tracing::instrument;

use super::container::{redeploy_container, redeploy_sandbox};
use super::context::{Redeploy, load_redeploy};
use super::micro_vm::redeploy_micro_vm;
use super::teardown::{destroy_node, recreate_vm_networks};
use super::vm::redeploy_vm;
use crate::auth::context::AuthContext;
use crate::auth::policy::{require_lab_owner, require_lab_starter};
use crate::daemon::state::AppState;
use crate::services::error::{ServiceCategory, ServiceError};
use crate::services::guest_account;
use crate::services::lab_definition;
use crate::services::lab_lifecycle;
use crate::services::lab_operations::{self, Operation};
use crate::services::node_lifecycle;
use crate::services::node_ops;
use crate::services::node_resources;
use crate::services::progress::ProgressSender;
use crate::tls::lab_ca::{self, NodeIdentity};

use shared::data;
use shared::data::{
    LinkReport, NodeCpuPins, OperationEvent, RedeployRequest, RedeployResponse, StatusKind,
};
use shared::validators::effective_ztp;

// Redeploy updates the lab's shared definition and folder. Serialize redeploys within each lab
// so one node's update cannot interleave with another node's concurrent one.
static REDEPLOY_LOCKS: OnceLock<DashMap<String, Weak<Mutex<()>>>> = OnceLock::new();

/// Redeploy a single node: destroy existing + recreate with fresh ZTP
///
/// Only the lab owner may redeploy, even for admins: the node is rebuilt with the owner's
/// own SSH keys and account. Authorization is checked before any progress is sent or the
/// lab lock is taken. `request.username` is ignored.
///
/// A node whose rebuild fails after it was torn down is recorded `Failed`.
#[instrument(skip(ctx, request, state, progress), fields(username = %ctx.username, lab_id = %request.lab_id, node_name = %request.node_name))]
pub async fn redeploy_node(
    ctx: &AuthContext,
    request: RedeployRequest,
    state: &AppState,
    progress: ProgressSender,
) -> Result<RedeployResponse> {
    let start_time = Instant::now();
    let lab_id = request.lab_id.clone();
    let node_name = request.node_name.clone();
    require_lab_starter(ctx)?;
    require_lab_owner(ctx, &state.db, &lab_id).await?;
    let owner = db::get_user(&state.db, &ctx.username)
        .await
        .context("Failed to look up the lab owner")?;
    guest_account::require_ssh_key(&owner)?;
    let device_password = guest_account::require_device_password(&state.db, &owner).await?;
    let owner_account = guest_account::from_user(&owner, device_password)?;
    // Destroying the lab stops this operation; see `lab_operations`.
    let operation = lab_operations::begin(&lab_id, Operation::Redeploy).await;
    // Check again under the lease: a destroy that finished while this waited has removed the lab,
    // and only a lab `up` has built, and no destroy has started on, has nodes to operate on.
    let db_lab = require_lab_owner(ctx, &state.db, &lab_id).await?;
    lab_lifecycle::require_ready(&db_lab)?;
    let lab_lock = lab_lock(&lab_id);
    let _lab_guard = lab_lock.lock().await;

    tracing::info!(
        lab_id = %lab_id,
        node_name = %node_name,
        "Starting node redeploy"
    );

    let mut redeploy = load_redeploy(
        ctx,
        request,
        &db_lab,
        owner_account,
        state,
        &progress,
        &operation,
    )
    .await?;

    // The node holds its old and its new pins from admission until it keeps the new ones; a
    // failure before then gives the new ones back.
    let links = match tear_down_and_rebuild(&mut redeploy).await {
        Ok(links) => links,
        Err(error) => {
            keep_old_pins(&mut redeploy).await;
            return Err(error);
        }
    };

    operation.ensure_active()?;
    // The lab's SSH config, built from the database when the client downloads it, logs in to
    // the node with the account it was rebuilt with.
    db::update_node_ssh_username(
        &state.db,
        redeploy.node_record_id.clone(),
        redeploy.lab_info.ssh_username(&node_name),
    )
    .await
    .context("Node redeployed, but failed to record its SSH account")?;

    let total_time = start_time.elapsed().as_secs();

    state.metrics.operation_duration.record(
        start_time.elapsed().as_secs_f64(),
        &[KeyValue::new("operation.type", "redeploy")],
    );

    let response = RedeployResponse {
        success: true,
        node_name: node_name.clone(),
        message: format!("Node '{node_name}' redeployed successfully"),
        total_time_secs: total_time,
        links,
    };

    tracing::info!(
        lab_id = %lab_id,
        node_name = %node_name,
        total_time_secs = total_time,
        "Node redeploy completed"
    );

    Ok(response)
}

/// The lab's redeploy lock, shared by every redeploy of the lab while one holds it.
fn lab_lock(lab_id: &str) -> Arc<Mutex<()>> {
    let locks = REDEPLOY_LOCKS.get_or_init(DashMap::new);
    locks.retain(|_, lock| lock.strong_count() > 0);
    let mut entry = locks.entry(lab_id.to_owned()).or_default();
    if let Some(lock) = entry.upgrade() {
        lock
    } else {
        let lock = Arc::new(Mutex::new(()));
        *entry = Arc::downgrade(&lock);
        lock
    }
}

/// Record the node's rebuild, clear its host key, then tear it down and build it again, and
/// report its links. A node whose rebuild fails is recorded `Failed`.
async fn tear_down_and_rebuild(redeploy: &mut Redeploy<'_>) -> Result<Vec<LinkReport>> {
    // Every check has passed, so the node is torn down now. Until then a refused redeploy
    // leaves it, its state and its host key as they were. A node another operation is building
    // is refused here.
    node_lifecycle::record(
        &redeploy.state.db,
        redeploy.operation,
        &redeploy.node_record_id,
        OperationEvent::RebuildStarted,
    )
    .await
    .map_err(|error| match ServiceError::find(&error) {
        Some(refusal) if refusal.category() == Some(ServiceCategory::Conflict) => {
            ServiceError::Conflict(format!(
                "Cannot redeploy node '{}': {refusal}",
                redeploy.node_name
            ))
            .into()
        }
        _ => error.context(format!("Cannot redeploy node '{}'", redeploy.node_name)),
    })?;
    // The rebuilt node, and its sandbox's sshd, get new host keys, recorded again once ready.
    db::update_node_host_key(&redeploy.state.db, redeploy.node_record_id.clone(), None).await?;
    if let Some(sandbox) = &mut redeploy.vm_sandbox {
        db::update_vm_sandbox_host_key(&redeploy.state.db, &sandbox.node, None).await?;
        sandbox.ssh_host_key = None;
    }
    // A link that is not attached is reported with the result; it does not fail the node.
    match rebuild(redeploy).await {
        Ok(links) => Ok(links),
        Err(error) => {
            mark_failed(redeploy).await;
            Err(error)
        }
    }
}

/// Give back the new pins a failed redeploy claimed, unless it already kept them: the node
/// keeps the pins it had before, as its old domain may still run on them.
async fn keep_old_pins(redeploy: &mut Redeploy<'_>) {
    for old in redeploy.admission.take_pins_before() {
        if let Err(error) =
            db::retain_cpu_pins(&redeploy.state.db, &redeploy.lab_record_id, &old).await
        {
            tracing::warn!(
                lab_id = %redeploy.lab_id,
                node_name = %redeploy.node_name,
                error = %error,
                "Failed to give back the failed redeploy's new CPU pins; the node holds its old and new ones until it is redeployed or destroyed"
            );
        }
    }
}

/// Tear the node down and build it again (stages 2 to 6), and report its links.
async fn rebuild(redeploy: &mut Redeploy<'_>) -> Result<Vec<LinkReport>> {
    destroy_node(redeploy).await?;
    // The node is rebuilt from the manifest's version of its image, which may be another.
    let image_id = redeploy
        .node_image
        .id
        .clone()
        .context("The node's image has no ID")?;
    if redeploy.db_node.image != image_id {
        redeploy.db_node = db::update_node_image_ref(
            &redeploy.state.db,
            redeploy.node_record_id.clone(),
            &image_id,
        )
        .await
        .context("Failed to record the node's new image")?;
    }
    if matches!(redeploy.node_image.kind(), data::NodeKind::VirtualMachine) {
        recreate_vm_networks(redeploy)?;
    }

    let _ = redeploy.progress.send_status(
        format!("Regenerating ZTP for node: {}", redeploy.node_name),
        StatusKind::Progress,
    );

    // Its vCPUs and memory follow the manifest.
    redeploy.db_node = node_resources::store_node_resources(
        &redeploy.state.db,
        &redeploy.db_node,
        node_resources::planned_resources(&redeploy.target_node, &redeploy.node_image),
    )
    .await?;
    // The old domain is gone, so the node keeps only its new pins.
    db::retain_cpu_pins(
        &redeploy.state.db,
        &redeploy.lab_record_id,
        &NodeCpuPins::of(
            &redeploy.node_name,
            &redeploy.target_node.cpu,
            &redeploy.target_node.boot_disk,
        ),
    )
    .await
    .context("Failed to give back the node's old CPU pins")?;
    redeploy.admission.take_pins_before();
    // The new manifest's readiness check is stored before the node starts, so that this
    // redeploy's wait, `resume` and the scanner all read it.
    redeploy.db_node = db::update_node_ready_check(
        &redeploy.state.db,
        redeploy.node_record_id.clone(),
        &node_ops::stored_ready_check(
            redeploy.target_node.model_kind,
            &redeploy.target_node.ready_check,
            effective_ztp(redeploy.target_node.ztp.method, &redeploy.node_image),
            redeploy.target_node.ztp.config.is_some(),
        ),
    )
    .await?;

    // The node's definition, and the lab settings a redeploy applies, are what it is rebuilt
    // from now: the manifest as written, or, when the client sent no parts as written, the
    // manifest with the node's stored ones.
    let definition = if let Some(definition) = &redeploy.definition.as_written {
        definition.clone()
    } else {
        let stored = lab_definition::stored_as_written(
            &redeploy.state.db,
            &redeploy.lab_record_id,
            &redeploy.node_name,
        )
        .await?;
        lab_definition::definition(&redeploy.definition.manifest, stored.as_ref())?
    };
    db::store_redeployed_node(
        &redeploy.state.db,
        &redeploy.lab_record_id,
        &redeploy.node_record_id,
        &redeploy.node_name,
        &definition,
    )
    .await
    .context("Failed to store the node's definition")?;

    // Reissue the node's certificate from the lab's saved CA, for its current addresses.
    let cert_paths = lab_ca::issue_node_certificate(
        &redeploy.lab_ca,
        Path::new(&redeploy.certs_dir),
        NodeIdentity {
            name: &redeploy.node_name,
            lab_id: &redeploy.lab_id,
            ipv4: redeploy.ipv4,
            ipv6: redeploy.ipv6,
        },
    )?;

    match redeploy.node_image.kind() {
        data::NodeKind::Container if redeploy.target_node.model_kind.runs_in_sandbox() => {
            redeploy_sandbox(redeploy, &cert_paths).await
        }
        data::NodeKind::Container => redeploy_container(redeploy, &cert_paths).await,
        data::NodeKind::VirtualMachine => redeploy_vm(redeploy, &cert_paths).await,
        data::NodeKind::MicroVm => redeploy_micro_vm(redeploy, &cert_paths).await,
        data::NodeKind::Unikernel => Err(ServiceError::Invalid(
            "Redeploy not supported for unikernel nodes".to_owned(),
        )
        .into()),
    }
}

/// Record the node as failed, so it is not left `Building` or `Starting`. The redeploy's own
/// error is the one returned, so a failure here is only logged.
async fn mark_failed(redeploy: &Redeploy<'_>) {
    if let Err(error) = node_lifecycle::record(
        &redeploy.state.db,
        redeploy.operation,
        &redeploy.node_record_id,
        OperationEvent::Failed,
    )
    .await
    {
        tracing::warn!(
            lab_id = %redeploy.lab_id,
            node_name = %redeploy.node_name,
            error = %error,
            "Failed to record the node's failed redeploy"
        );
    }
}
