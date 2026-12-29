#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let mut report = bootloom_core::Report::default();
    bootloom_core::markers(data, &mut report);
});
