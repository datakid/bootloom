#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    if let Ok(mut disk) = bootloom_core::disk::VirtualDisk::new(std::io::Cursor::new(data)) {
        let _ = disk.mbr();
    }
});
