#![cfg(windows)]

include!("../build.rs");

#[test]
fn opus_nested_include_resolves_on_windows() {
    // Preserve the slash in vq.h's #include, just as clang-cl does.
    let mut header = opus_source_dir().join("celt").into_os_string();
    header.push(r"\x86/vq_sse.h");
    std::fs::File::open(&header).unwrap_or_else(|err| panic!("{header:?}: {err}"));
}
