fn main() {
    println!("cargo:rerun-if-changed=assets/platform/windows/makudon-shuttle.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/platform/windows/makudon-shuttle.ico")
            .set("ProductName", "Makudon Shuttle")
            .set("FileDescription", "Makudon Shuttle · Offline ZIP")
            .set("LegalCopyright", "Copyright © 2026 Xrisium. MIT License.")
            .set_manifest(r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0"><assemblyIdentity version="0.1.0.0" name="Makudon.Shuttle" type="win32"/><trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo><compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility></assembly>"#);
        res.compile().expect("Windows icon and version resource");
    }
}
