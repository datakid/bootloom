# Isolate prototype data from physical storage

The browser implementation explores BL-SPEC-001 workflows only. Virtual state is metadata, not a block backend. Keep imported files read-only and never execute image content. A native release requires a separately reviewed Rust architecture, privilege separation, target identity validation, capability negotiation and virtual disk tests before any physical writes. Do not promote preview exports to deployable configurations without validation and migration support.
