use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/mock_pjsip.c");
    println!("cargo:rerun-if-env-changed=PKG_CONFIG_PATH");
    println!("cargo:rerun-if-env-changed=PJSIP_PKGCONFIG");

    let system_pjsip_linked = try_link_libpjproject_from_pc()
        || pkg_config::Config::new()
            .cargo_metadata(true)
            .probe("libpjproject")
            .is_ok();

    if !system_pjsip_linked {
        cc::Build::new()
            .file("src/mock_pjsip.c")
            .warnings(false)
            .compile("mock_pjsip");
        println!("cargo:warning=libpjproject not found, using built-in mock PJSIP backend");
    }

    // Link required frameworks on macOS for audio interactions.
    println!("cargo:rustc-link-lib=framework=CoreAudio");
    println!("cargo:rustc-link-lib=framework=AudioToolbox");
    println!("cargo:rustc-link-lib=framework=Foundation");
}

fn try_link_libpjproject_from_pc() -> bool {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(path) = env::var("PJSIP_PKGCONFIG") {
        candidates.push(PathBuf::from(path));
    }

    if let Ok(paths) = env::var("PKG_CONFIG_PATH") {
        for dir in env::split_paths(&paths) {
            candidates.push(dir.join("libpjproject.pc"));
        }
    }

    // Common local vendored location for this workspace.
    candidates.push(PathBuf::from(
        "../.vendor/pjproject/local/lib/pkgconfig/libpjproject.pc",
    ));

    for pc_path in candidates {
        if pc_path.is_file() {
            if emit_link_directives_from_pc(&pc_path).is_ok() {
                return true;
            }
        }
    }

    false
}

fn emit_link_directives_from_pc(pc_path: &Path) -> Result<(), String> {
    let content = fs::read_to_string(pc_path)
        .map_err(|e| format!("failed to read {}: {}", pc_path.display(), e))?;

    let mut libs_lines: Vec<&str> = Vec::new();
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("Libs:") {
            libs_lines.push(rest.trim());
        } else if let Some(rest) = line.strip_prefix("Libs.private:") {
            libs_lines.push(rest.trim());
        }
    }

    if libs_lines.is_empty() {
        return Err(format!("missing Libs in {}", pc_path.display()));
    }

    for line in libs_lines {
        let mut it = line.split_whitespace();
        while let Some(tok) = it.next() {
            if let Some(path) = tok.strip_prefix("-L") {
                println!("cargo:rustc-link-search=native={}", path);
                continue;
            }

            if tok == "-framework" {
                if let Some(name) = it.next() {
                    println!("cargo:rustc-link-lib=framework={}", name);
                }
                continue;
            }

            if let Some(lib) = tok.strip_prefix("-l") {
                println!("cargo:rustc-link-lib={}", lib);
            }
        }
    }

    println!(
        "cargo:warning=using libpjproject from {}",
        pc_path.display()
    );
    Ok(())
}
