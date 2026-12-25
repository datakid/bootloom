use bootloom_core::devices::{parse_inventory, Classification};
use bootloom_core::disk::VirtualDisk;
use std::io::Cursor;

#[test]
fn system_mount_beats_usb_even_when_nested() {
    let inventory = br#"{"blockdevices":[
        {"name":"sda","size":1024,"type":"disk","tran":"usb","rm":true,"children":[
            {"name":"p1","size":512,"type":"part","children":[
                {"name":"root","size":512,"type":"crypt","mountpoints":[null,"/"]}
            ]}
        ]},
        {"name":"Disk 1","size":4096,"type":"disk","tran":"USB","children":[]},
        {"name":"Disk 2","size":4096,"type":"disk","mountpoints":["[SYSTEM]"]},
        {"name":"sdb","size":2048,"type":"disk","rm":true},
        {"name":"sdc","size":2048,"type":"disk"},
        {"name":"loop0","size":4096,"type":"loop"}
    ]}"#;
    let rows = parse_inventory(inventory).unwrap();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0].class, Classification::System);
    assert_eq!(rows[1].class, Classification::Usb);
    assert_eq!(rows[2].class, Classification::System);
    assert_eq!(rows[3].class, Classification::Removable);
    assert_eq!(rows[4].class, Classification::Other);
}

#[test]
fn invalid_inventory_is_not_an_empty_success() {
    assert!(parse_inventory(b"{}").is_err());
    assert!(parse_inventory(br#"{"blockdevices":[{}]}"#).is_err());
    assert!(parse_inventory(br#"{"blockdevices":[]}"#)
        .unwrap()
        .is_empty());
}

fn disk() -> Vec<u8> {
    let mut bytes = vec![0; 512 * 10];
    bytes[510..512].copy_from_slice(&[85, 170]);
    bytes[446] = 128;
    bytes[450] = 12;
    bytes[454] = 1;
    bytes[458] = 9;
    bytes
}

#[test]
fn exact_boundary_is_valid() {
    let mut image = VirtualDisk::new(Cursor::new(disk())).unwrap();
    let rows = image.mbr().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].sectors, 9);
    assert!(rows[0].active);
    assert!(image.sector(9).is_ok());
    assert!(image.sector(10).is_err());
    assert!(image.sector(u64::MAX).is_err());
    assert!(VirtualDisk::new(Cursor::new(vec![0; 513])).is_err());
}

#[test]
fn rejects_malformed_and_unsupported_layouts() {
    for (offset, value) in [
        (510, 0),
        (450, 238),
        (450, 5),
        (454, 0),
        (458, 10),
        (446, 1),
    ] {
        let mut bytes = disk();
        bytes[offset] = value;
        let mut image = VirtualDisk::new(Cursor::new(bytes)).unwrap();
        assert!(image.mbr().is_err());
    }
}

#[test]
fn rejects_overlapping_primaries() {
    let mut bytes = disk();
    bytes.copy_within(446..462, 462);
    let mut image = VirtualDisk::new(Cursor::new(bytes)).unwrap();
    assert!(image.mbr().is_err());
}
