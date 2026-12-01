fn main() {
    println!("cargo:rerun-if-changed=assets/favicon.ico");
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/favicon.ico");
        res.set("ProductName", "Aion Emulator Generator - Lost Academy Group");
        res.set(
            "FileDescription",
            "Plataforma Universal de Engenharia, Auditoria, Correção e Geração de Emuladores",
        );
        res.set("CompanyName", "Lost Academy Group");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Falha ao embutir recurso Windows (.ico): {e}");
        }
    }
}
