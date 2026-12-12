fn main() {
    println!("cargo::rerun-if-changed=packaging/windows/app.rc");
    println!("cargo::rerun-if-changed=assets/icon.ico");

    // does nothing when the target is not Windows
    embed_resource::compile(
        "packaging/windows/app.rc",
        embed_resource::ParamsIncludeDirs(["assets"]),
    )
    .manifest_required()
    .unwrap();
}
