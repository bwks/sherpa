UPDATE node_image
SET "default" = 1
WHERE rowid = (SELECT max(rowid) FROM node_image WHERE model = ?1 AND kind = ?2)
RETURNING id, model, version, kind, cpu_count, memory, data_interface_count, management_interface,
    reserved_interface_count, "default", os_variant, cpu_architecture, cpu_model, vmx_enabled,
    machine_type, bios, hdd_bus, cdrom, cdrom_bus, interface_type, repo, boot_mode,
    interface_mtu, ztp, kernel, boot_args
