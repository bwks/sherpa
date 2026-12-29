-- Add the `micro_vm` node kind: widen the `interface_mtu` and `ztp` CHECK constraints on
-- `node_image` to accept `micro_vm`, add `kernel` and `boot_args` columns for `micro_vm` images,
-- and add `micro_vm_kernel` and `micro_vm_boot_args` columns on `node` for lab definitions.
--
-- `node.image` references `node_image`, so widened columns are added under temporary names,
-- populated in one UPDATE, dropped and renamed. Each CHECK uses AND and OR for Turso STRICT
-- table schema parsing compatibility.
ALTER TABLE node_image ADD COLUMN interface_mtu_micro_vm INTEGER
    CHECK (((kind IN ('virtual_machine', 'unikernel', 'micro_vm')
            AND interface_mtu_micro_vm IS NOT NULL)
        OR (kind NOT IN ('virtual_machine', 'unikernel', 'micro_vm')
            AND interface_mtu_micro_vm IS NULL))
        AND (interface_mtu_micro_vm IS NULL OR interface_mtu_micro_vm BETWEEN 576 AND 9600));
ALTER TABLE node_image ADD COLUMN ztp_micro_vm TEXT
    CHECK ((kind IN ('virtual_machine', 'container', 'micro_vm') AND ztp_micro_vm IS NOT NULL)
        OR (kind NOT IN ('virtual_machine', 'container', 'micro_vm') AND ztp_micro_vm IS NULL));
ALTER TABLE node_image ADD COLUMN kernel TEXT
    CHECK (kernel IS NULL OR kind = 'micro_vm');
ALTER TABLE node_image ADD COLUMN boot_args TEXT
    CHECK (boot_args IS NULL OR kind = 'micro_vm');

UPDATE node_image SET
    interface_mtu_micro_vm = interface_mtu,
    ztp_micro_vm = ztp;

ALTER TABLE node_image DROP COLUMN interface_mtu;
ALTER TABLE node_image DROP COLUMN ztp;

ALTER TABLE node_image RENAME COLUMN interface_mtu_micro_vm TO interface_mtu;
ALTER TABLE node_image RENAME COLUMN ztp_micro_vm TO ztp;

ALTER TABLE node ADD COLUMN micro_vm_kernel TEXT;
ALTER TABLE node ADD COLUMN micro_vm_boot_args TEXT;
