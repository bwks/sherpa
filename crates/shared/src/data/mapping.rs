use std::path::Path;

use serde_derive::{Deserialize, Serialize};

use super::disk::{
    DiskBuses, DiskDevices, DiskDrivers, DiskFormats, DiskImageCloneMethod, DiskTargets,
};

/// Data used to clone a disk for VM creation.
#[derive(Clone, Debug)]
pub struct CloneDisk {
    pub src: String,
    pub dst: String,
    pub disk_size: Option<u16>,
    pub method: DiskImageCloneMethod,
}

/// A file a domain disk opens, and whether it is an image file, which libvirt must not relabel.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DiskFile {
    pub path: String,
    pub image: bool,
}

impl DiskFile {
    /// The file at `path`, an image file when it is under the images folder `images`.
    #[must_use]
    pub fn new(path: impl Into<String>, images: &Path) -> Self {
        let path = path.into();
        let image = Path::new(&path).starts_with(images);
        Self { path, image }
    }
}

/// The base an overlay disk is backed by.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DiskBacking {
    pub file: DiskFile,
    pub format: DiskFormats,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct NodeDisk {
    pub disk_device: DiskDevices,
    pub driver_name: DiskDrivers,
    pub driver_format: DiskFormats,
    pub source: DiskFile,
    pub backing: Option<DiskBacking>,
    pub target_dev: DiskTargets,
    pub target_bus: DiskBuses,
    pub serial: Option<String>,
    pub read_only: bool,
}

/// A QEMU command-line argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QemuCommand {
    pub param: String,
    pub value: String,
}
impl QemuCommand {
    #[must_use]
    pub fn juniper_router() -> Vec<Self> {
        vec![Self {
            param: "-smbios".to_owned(),
            value: "type=1,product=VM-VMX,family=lab".to_owned(),
        }]
    }
    #[must_use]
    pub fn juniper_switch() -> Vec<Self> {
        vec![Self {
            param: "-smbios".to_owned(),
            value: "type=1,product=VM-VEX".to_owned(),
        }]
    }
    #[must_use]
    pub fn juniper_srxv3() -> Vec<Self> {
        vec![Self {
            param: "-machine".to_owned(),
            value: "smbios-entry-point-type=32".to_owned(),
        }]
    }
    #[must_use]
    pub fn juniper_evolved() -> Vec<Self> {
        vec![
            Self {
            param: "-smbios".to_owned(),
            value: "type=0,vendor=Bochs,version=Bochs".to_owned(),
        },
            Self {
            param: "-smbios".to_owned(),
            value: "type=3,manufacturer=Bochs".to_owned(),
        },
            Self {
            param: "-smbios".to_owned(),
            value: "type=1,manufacturer=Bochs,product=Bochs,serial=chassis_no=0:slot=0:type=1:assembly_id=0x0D20:platform=251:master=0:channelized=no".to_owned(),
        },
        ]
    }
}
