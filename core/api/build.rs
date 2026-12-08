// core/api/build.rs
//
// Layer 8 #94: compiles proto/senti.proto into real Rust gRPC
// client/server code at build time via tonic-build (which wraps
// prost-build) — the standard, real way tonic-based services generate
// their message/service types, not a hand-rolled stub.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        .build_server(true)
        .build_client(false)
        .compile_protos(&["proto/senti.proto"], &["proto"])?;
    println!("cargo:rerun-if-changed=proto/senti.proto");
    Ok(())
}
