#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let _ = bootloom_core::devices::parse_inventory(data);
});
