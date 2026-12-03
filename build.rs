use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/noorgates.rc");
    println!("cargo:rerun-if-changed=assets/noorgates.ico");
    println!("cargo:rerun-if-changed=assets/noorgates.manifest");

    #[cfg(target_os = "windows")]
    {
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let res_obj = format!("{out_dir}/noorgates_res.o");
        let status = Command::new("windres")
            .args(["assets/noorgates.rc", "-O", "coff", "-o", &res_obj])
            .status();

        if let Ok(s) = status
            && s.success()
        {
            println!("cargo:rustc-link-arg={res_obj}");
        }
    }
}
