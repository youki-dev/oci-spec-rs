use crate::error::OciSpecError;

use derive_builder::Builder;
use getset::{Getters, Setters};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(
    Builder, Clone, Debug, Default, Deserialize, Getters, Setters, Eq, PartialEq, Serialize,
)]
#[serde(rename_all = "camelCase")]
#[builder(
    default,
    pattern = "owned",
    setter(into, strip_option),
    build_fn(error = "OciSpecError")
)]
#[getset(get = "pub", set = "pub")]
/// FreeBSD contains platform-specific configuration for FreeBSD based
/// containers.
pub struct FreeBSD {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Devices which are accessible in the container
    devices: Option<Vec<FreeBSDDevice>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Jail definition for this container
    jail: Option<FreeBSDJail>,
}

#[derive(
    Builder, Clone, Debug, Default, Deserialize, Getters, Setters, Eq, PartialEq, Serialize,
)]
#[serde(rename_all = "camelCase")]
#[builder(
    default,
    pattern = "owned",
    setter(into, strip_option),
    build_fn(error = "OciSpecError")
)]
#[getset(get = "pub", set = "pub")]
/// An additional device made accessible inside a FreeBSD container.
pub struct FreeBSDDevice {
    /// Device path relative to /dev, such as "pf".
    path: PathBuf,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Permission bits for the device, represented as a numeric file mode.
    mode: Option<u32>,
}

#[derive(
    Builder, Clone, Debug, Default, Deserialize, Getters, Setters, Eq, PartialEq, Serialize,
)]
#[serde(rename_all = "camelCase")]
#[builder(
    default,
    pattern = "owned",
    setter(into, strip_option),
    build_fn(error = "OciSpecError")
)]
#[getset(get = "pub", set = "pub")]
/// FreeBSDJail describes how to configure the container's jail
pub struct FreeBSDJail {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Name of the parent jail. An omitted value selects the host.
    parent: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Whether to create private host identity settings or inherit them.
    host: Option<FreeBSDSharing>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Sharing policy for IPv4 networking.
    ip4: Option<FreeBSDSharing>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Numeric IPv4 addresses available to the container.
    ip4_addr: Option<Vec<String>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Sharing policy for IPv6 networking.
    ip6: Option<FreeBSDSharing>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Numeric IPv6 addresses available to the container.
    ip6_addr: Option<Vec<String>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Whether to create a private network stack or inherit the parent's.
    vnet: Option<FreeBSDSharing>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Interface on which the runtime manages the container's IP aliases.
    interface: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Interfaces moved into the container's virtual network.
    vnet_interfaces: Option<Vec<String>>,

    #[serde(default, rename = "sysvmsg", skip_serializing_if = "Option::is_none")]
    /// Sharing policy for System V message queues.
    /// The runtime defaults to "new" when this field is omitted.
    sysv_msg: Option<FreeBSDSharing>,

    #[serde(default, rename = "sysvsem", skip_serializing_if = "Option::is_none")]
    /// Sharing policy for System V semaphores.
    /// The runtime defaults to "new" when this field is omitted.
    sysv_sem: Option<FreeBSDSharing>,

    #[serde(default, rename = "sysvshm", skip_serializing_if = "Option::is_none")]
    /// Sharing policy for System V shared memory.
    /// The runtime defaults to "new" when this field is omitted.
    sysv_shm: Option<FreeBSDSharing>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Mount visibility: 0 exposes all host mounts, 1 exposes mounts below
    /// the container root, and 2 exposes only the container root.
    /// The runtime defaults to 2 when this field is omitted.
    /// See jail(8) for details
    enforce_statfs: Option<u8>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Capabilities permitted inside the jail.
    allow: Option<FreeBSDJailAllow>,
}

#[derive(
    Builder, Clone, Debug, Default, Deserialize, Getters, Setters, Eq, PartialEq, Serialize,
)]
#[serde(rename_all = "camelCase")]
#[builder(
    default,
    pattern = "owned",
    setter(into, strip_option),
    build_fn(error = "OciSpecError")
)]
#[getset(get = "pub", set = "pub")]
/// Capabilities that may be enabled or disabled for a FreeBSD jail.
pub struct FreeBSDJailAllow {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Allow changing the container's hostname.
    set_hostname: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Allow creating raw sockets.
    raw_sockets: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Allow changing filesystem flags.
    chflags: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Filesystem types that may be mounted or unmounted inside the jail.
    mount: Option<Vec<String>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Allow changing filesystem quotas.
    quotas: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Allow socket address families beyond IPv4, IPv6, and Unix.
    socket_af: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Allow locking and unlocking memory with mlock and munlock.
    mlock: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Allow binding to ports below 1024.
    reserved_ports: Option<bool>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Control the jail's super-user capability.
    suser: Option<bool>,
}

#[derive(Default, Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
/// These values are used to control access to features in the container, either
/// disabling the feature, sharing state with the parent or creating new private
/// state in the container.
pub enum FreeBSDSharing {
    #[default]
    /// Disable access to the facility.
    Disable,

    /// Create private state for the container.
    New,

    /// Share the state of the parent jail or host.
    Inherit,
}
