//! Shared zero-unsafe binary parsers for SMBIOS/DMI tables, Display EDID blobs, NVMe SMART, and ATA SMART.

pub mod ata_smart;
pub mod edid;
pub mod nvme;
pub mod smbios;
