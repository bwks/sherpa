//! The login names each node model takes for the lab owner's account.
//!
//! A Sherpa username is 3 to 32 of `a-z 0-9 _ -`, starting with a letter or `_`
//! (`shared::validators::validate_guest_username`). Most models take every such name. The ones
//! below take fewer, and a name they cannot take is refused before anything is created, never
//! shortened or changed: a changed name would make the SSH config, the docs and what the person
//! types disagree. Each limit is from the vendor's documentation:
//!
//! - Windows: at most 20 characters (Microsoft, `New-LocalUser`).
//! - Cisco NX-OS: at most 28 characters, starting with a letter or digit (Nexus 9000 security
//!   configuration guide, "Configuring User Accounts and RBAC").
//! - Arista EOS: starting with a letter or digit (EOS User Manual, "User Security").
//! - PAN-OS: at most 31 characters (PAN-OS web interface help, Device > Administrators).
//! - OpenBSD: at most 31 characters (`adduser(8)`).
//! - NetBSD: at most 16 characters (`useradd(8)`, `LOGIN_NAME_MAX`).

use anyhow::{Result, bail};

use shared::data::{ModelKind, NodeModel};

use crate::services::error::ServiceError;

/// What a model takes beyond the Sherpa username rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LoginNameRule {
    max_length: usize,
    alphanumeric_first: bool,
}

/// The longest Sherpa username, which every other model takes.
const SHERPA_MAX_LENGTH: usize = 32;

/// The login names `model` takes.
fn login_name_rule(model: NodeModel) -> LoginNameRule {
    let (max_length, alphanumeric_first) = match model {
        NodeModel::WindowsServer | NodeModel::DevboxWindows => (20, false),
        NodeModel::CiscoNexus9300 => (28, true),
        NodeModel::AristaEos => (SHERPA_MAX_LENGTH, true),
        NodeModel::PaloaltoPanos | NodeModel::OpenBsd => (31, false),
        NodeModel::NetBsd => (16, false),
        _ => (SHERPA_MAX_LENGTH, false),
    };
    LoginNameRule {
        max_length,
        alphanumeric_first,
    }
}

/// Check that node `node_name`, of `model_kind`, can take `username` as its login. The rule is
/// the model's, whatever its kind; the message names the kind of a model with several.
///
/// # Errors
///
/// `ServiceError::LoginNameTooLong` when the name is longer than the model takes, and
/// `ServiceError::LoginNameFirstCharacter` when it starts with a character the model does not
/// take, each carrying the node, the model and the name.
pub fn validate_login_name(model_kind: ModelKind, node_name: &str, username: &str) -> Result<()> {
    let rule = login_name_rule(model_kind.model());
    let length = username.chars().count();
    if length > rule.max_length {
        bail!(ServiceError::LoginNameTooLong {
            node: node_name.to_owned(),
            model_kind,
            username: username.to_owned(),
            max_length: rule.max_length,
            length,
        });
    }
    if rule.alphanumeric_first
        && !username
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
    {
        bail!(ServiceError::LoginNameFirstCharacter {
            node: node_name.to_owned(),
            model_kind,
            username: username.to_owned(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::data::NodeKind;

    use crate::services::guest_account::node_account;
    use crate::services::guest_account::tests::test_account;

    const KEY: &str =
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJbRB5JhR5JhR5JhR5JhR5JhR5JhR5JhR5JhR5JhR5Jh";

    /// A name of `length` characters, starting with `first`.
    fn name(first: char, length: usize) -> String {
        let mut name = String::from(first);
        name.push_str(&"a".repeat(length - 1));
        name
    }

    fn models_take_names_up_to_their_limit_and_refuse_longer_ones() {
        for (model, limit) in [
            (NodeModel::WindowsServer, 20),
            (NodeModel::CiscoNexus9300, 28),
            (NodeModel::PaloaltoPanos, 31),
            (NodeModel::OpenBsd, 31),
            (NodeModel::NetBsd, 16),
            (NodeModel::DevboxWindows, 20),
        ] {
            assert!(
                validate_login_name(ModelKind::default_for(model), "n1", &name('a', limit)).is_ok()
            );
            let error =
                validate_login_name(ModelKind::default_for(model), "n1", &name('a', limit + 1))
                    .unwrap_err();
            assert_eq!(
                error.downcast_ref::<ServiceError>(),
                Some(&ServiceError::LoginNameTooLong {
                    node: "n1".to_owned(),
                    model_kind: ModelKind::default_for(model),
                    username: name('a', limit + 1),
                    max_length: limit,
                    length: limit + 1,
                })
            );
        }
    }

    fn nx_os_and_eos_refuse_a_leading_underscore() {
        for model in [NodeModel::CiscoNexus9300, NodeModel::AristaEos] {
            let error =
                validate_login_name(ModelKind::default_for(model), "sw1", "_svc").unwrap_err();
            assert_eq!(
                error.downcast_ref::<ServiceError>(),
                Some(&ServiceError::LoginNameFirstCharacter {
                    node: "sw1".to_owned(),
                    model_kind: ModelKind::default_for(model),
                    username: "_svc".to_owned(),
                })
            );
            assert!(validate_login_name(ModelKind::default_for(model), "sw1", "svc_1").is_ok());
        }
    }

    fn both_kinds_of_eos_take_its_rule_and_the_message_names_the_kind() {
        for kind in [NodeKind::VirtualMachine, NodeKind::Container] {
            let model_kind = ModelKind::new(NodeModel::AristaEos, Some(kind)).unwrap();
            let error = validate_login_name(model_kind, "sw1", "_svc").unwrap_err();
            assert!(
                matches!(
                    error.downcast_ref::<ServiceError>(),
                    Some(ServiceError::LoginNameFirstCharacter { model_kind: refused, .. })
                        if *refused == model_kind
                ),
                "{error}"
            );
        }
    }

    fn other_models_take_every_sherpa_username() {
        for model in [
            NodeModel::UbuntuLinux,
            NodeModel::FreeBsd,
            NodeModel::JuniperSrxv3,
            NodeModel::CiscoIos,
            NodeModel::NokiaSrlinux,
            NodeModel::PaloaltoPanos,
            NodeModel::WindowsServer,
        ] {
            assert!(validate_login_name(ModelKind::default_for(model), "n1", "_svc").is_ok());
        }
        for model in [NodeModel::UbuntuLinux, NodeModel::JuniperSrxv3] {
            assert!(
                validate_login_name(ModelKind::default_for(model), "n1", &name('a', 32)).is_ok()
            );
        }
    }

    /// A model that cannot take the owner's name is refused when its account is made, naming the
    /// node and the limit.
    fn the_account_of_a_node_is_refused_a_name_its_model_cannot_take() {
        let long = test_account(&"a".repeat(21), &[KEY]);
        let image = ModelKind::default_for(NodeModel::WindowsServer).node_config();
        let error = node_account(&long, "win1", &image).unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<ServiceError>(),
                Some(ServiceError::LoginNameTooLong { node, max_length: 20, .. }) if node == "win1"
            ),
            "{error}"
        );
        let image = ModelKind::default_for(NodeModel::UbuntuLinux).node_config();
        assert!(node_account(&long, "vm1", &image).is_ok());
    }

    #[test]
    fn owner_login_010_a_model_that_cannot_take_the_owners_name_is_refused_others_take_all() {
        models_take_names_up_to_their_limit_and_refuse_longer_ones();
        nx_os_and_eos_refuse_a_leading_underscore();
        both_kinds_of_eos_take_its_rule_and_the_message_names_the_kind();
        other_models_take_every_sherpa_username();
        the_account_of_a_node_is_refused_a_name_its_model_cannot_take();
    }
}
