// SPDX-License-Identifier: GPL-3.0-or-later
//! Compila la biblioteca C de algoritmos clásicos (`kernels/c`) con `zig cc` y la enlaza
//! de forma estática. Sin crates de terceros: solo `std::process::Command`.
//!
//! El compilador se puede cambiar con la variable de entorno `BFORTHEN_ZIG`.

use std::env;
use std::path::PathBuf;
use std::process::Command;

const SOURCES: [&str; 5] = [
    "ck_big.c",
    "ck_catalogo.c",
    "ck_combinatoria.c",
    "ck_numeros.c",
    "ck_recurrencias.c",
];

/// Triple de Rust → objetivo de Zig.
fn zig_target(target: &str) -> String {
    let arch = target.split('-').next().unwrap_or("x86_64");
    let os_abi = if target.contains("windows-msvc") {
        "windows-msvc"
    } else if target.contains("windows-gnu") {
        "windows-gnu"
    } else if target.contains("linux-musl") {
        "linux-musl"
    } else if target.contains("linux") {
        "linux-gnu"
    } else if target.contains("apple") {
        "macos"
    } else {
        panic!("objetivo no soportado por build.rs: {target}");
    };
    format!("{arch}-{os_abi}")
}

fn run(cmd: &mut Command) {
    let shown = format!("{cmd:?}");
    match cmd.status() {
        Ok(s) if s.success() => {}
        Ok(s) => panic!("falló ({s}): {shown}"),
        Err(e) => panic!(
            "no se pudo ejecutar zig ({e}). Bforthen necesita Zig ≥ 0.14 en el PATH \
             (o en BFORTHEN_ZIG) para compilar kernels/c.\n{shown}"
        ),
    }
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ckdir = manifest.join("..").join("kernels").join("c");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target = env::var("TARGET").unwrap();
    let zig = env::var("BFORTHEN_ZIG").unwrap_or_else(|_| "zig".into());
    let ztarget = zig_target(&target);
    let msvc = target.contains("msvc");

    println!("cargo:rerun-if-env-changed=BFORTHEN_ZIG");
    println!(
        "cargo:rerun-if-changed={}",
        ckdir.join("include").join("ck.h").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        ckdir.join("src").join("ck_internal.h").display()
    );

    let mut objects = Vec::new();
    for src in SOURCES {
        let path = ckdir.join("src").join(src);
        println!("cargo:rerun-if-changed={}", path.display());
        let obj = out.join(src.replace(".c", if msvc { ".obj" } else { ".o" }));
        run(Command::new(&zig)
            .args(["cc", "-target", &ztarget, "-std=c11", "-O2"])
            .args(["-Wall", "-Wextra", "-Wpedantic", "-Werror"])
            .args(["-fno-sanitize=undefined", "-fno-stack-protector"])
            .arg("-I")
            .arg(ckdir.join("include"))
            .arg("-c")
            .arg(&path)
            .arg("-o")
            .arg(&obj));
        objects.push(obj);
    }

    let lib = out.join(if msvc { "ck.lib" } else { "libck.a" });
    let _ = std::fs::remove_file(&lib);
    run(Command::new(&zig)
        .args(["ar", "rcs"])
        .arg(&lib)
        .args(&objects));

    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=ck");

    build_zig(&manifest, &out, &zig, &ztarget, msvc);
    build_fortran(&manifest, &out);
    build_spark(&manifest, &out);
}

/// Kernels Zig (`kernels/zig/zk.zig`): biblioteca estática con compiler-rt incluido
/// (aporta la aritmética `f128` por software).
fn build_zig(
    manifest: &std::path::Path,
    out: &std::path::Path,
    zig: &str,
    ztarget: &str,
    msvc: bool,
) {
    let src = manifest
        .join("..")
        .join("kernels")
        .join("zig")
        .join("zk.zig");
    // zk.zig importa los demás .zig de la carpeta: se vigilan todos
    if let Some(dir) = src.parent().and_then(|d| std::fs::read_dir(d).ok()) {
        for f in dir.flatten() {
            if f.path().extension().is_some_and(|e| e == "zig") {
                println!("cargo:rerun-if-changed={}", f.path().display());
            }
        }
    }
    let lib = out.join(if msvc { "zk.lib" } else { "libzk.a" });
    let _ = std::fs::remove_file(&lib);
    let mut emit = std::ffi::OsString::from("-femit-bin=");
    emit.push(&lib);
    run(Command::new(zig)
        .args([
            "build-lib",
            "-static",
            "-O",
            "ReleaseFast",
            "-target",
            ztarget,
        ])
        .args(["-fcompiler-rt", "-fno-emit-h"])
        .arg(&src)
        .arg(emit)
        .current_dir(out));
    println!("cargo:rustc-link-lib=static=zk");

    // En x86-64, los kernels que ganan con AVX2 (`zk_v3.zig`) van en otra biblioteca compilada
    // para x86-64-v3; Rust solo la llama si la CPU lo admite. Sin compiler-rt: ya lo trae `zk`.
    if ztarget.starts_with("x86_64") {
        let lib = out.join(if msvc { "zk_v3.lib" } else { "libzk_v3.a" });
        let _ = std::fs::remove_file(&lib);
        let mut emit = std::ffi::OsString::from("-femit-bin=");
        emit.push(&lib);
        run(Command::new(zig)
            .args([
                "build-lib",
                "-static",
                "-O",
                "ReleaseFast",
                "-target",
                ztarget,
                "-mcpu",
                "x86_64_v3",
            ])
            .args(["-fno-compiler-rt", "-fno-emit-h"])
            .arg(src.with_file_name("zk_v3.zig"))
            .arg(emit)
            .current_dir(out));
        println!("cargo:rustc-link-lib=static=zk_v3");
    }
}

/// Verificador Fortran (`verify/fortran/cfverify.f90`): ejecutable aparte. Es opcional: si
/// no hay `gfortran` (o `BFORTHEN_GFORTRAN`), el núcleo funciona y avisa de que falta.
fn build_fortran(manifest: &std::path::Path, out: &std::path::Path) {
    let src = manifest
        .join("..")
        .join("verify")
        .join("fortran")
        .join("cfverify.f90");
    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rerun-if-env-changed=BFORTHEN_GFORTRAN");
    let gf = env::var("BFORTHEN_GFORTRAN").unwrap_or_else(|_| "gfortran".into());
    let exe = out.join(if cfg!(windows) {
        "bforthen-cfverify.exe"
    } else {
        "bforthen-cfverify"
    });
    let status = Command::new(&gf)
        .args(["-std=f2008", "-Wall", "-Werror", "-O2", "-static"])
        .arg(&src)
        .arg("-o")
        .arg(&exe)
        .current_dir(out)
        .status();
    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-env=BFORTHEN_CFVERIFY={}", exe.display());
        }
        _ => {
            println!(
                "cargo:warning=verificador Fortran no compilado ({gf} no disponible o falló): \
                 las fracciones continuas se confirmarán solo con Zig"
            );
            println!("cargo:rustc-env=BFORTHEN_CFVERIFY=");
        }
    }
}

/// Directorio `bin` de GNAT: `BFORTHEN_GNAT_BIN`, `gnatmake` en el PATH o la cadena que
/// instala Alire (`%LOCALAPPDATA%/alire/cache/toolchains/gnat_native_*`, la más reciente).
/// Alire solo se usa para obtener el compilador: el código no depende de ningún crate suyo.
fn find_gnat_bin() -> Option<PathBuf> {
    if let Ok(d) = env::var("BFORTHEN_GNAT_BIN") {
        return Some(PathBuf::from(d));
    }
    let exe = if cfg!(windows) {
        "gnatmake.exe"
    } else {
        "gnatmake"
    };
    if let Some(path) = env::var_os("PATH") {
        for d in env::split_paths(&path) {
            if d.join(exe).is_file() {
                return Some(d);
            }
        }
    }
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)?
        .join("alire")
        .join("cache")
        .join("toolchains");
    let mut found: Vec<PathBuf> = std::fs::read_dir(base)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("gnat_native_"))
                && p.join("bin").join(exe).is_file()
        })
        .collect();
    found.sort();
    found.pop().map(|p| p.join("bin"))
}

/// Referencia Ada/SPARK (`verify/spark`): ejecutable aparte con la aritmética demostrada.
/// Opcional: sin GNAT el núcleo funciona y avisa de que falta.
fn build_spark(manifest: &std::path::Path, out: &std::path::Path) {
    let src = manifest.join("..").join("verify").join("spark").join("src");
    for f in [
        "bforthen.ads",
        "bforthen-arith.ads",
        "bforthen-arith.adb",
        "bforthen-factors.ads",
        "bforthen-factors.adb",
        "bforthen_spark.adb",
    ] {
        println!("cargo:rerun-if-changed={}", src.join(f).display());
    }
    println!("cargo:rerun-if-env-changed=BFORTHEN_GNAT_BIN");
    let ada = manifest.join("..").join("verify").join("ada");
    println!(
        "cargo:rerun-if-changed={}",
        ada.join("bforthen_torres.adb").display()
    );
    gnatmake(
        out,
        &src,
        "bforthen_spark.adb",
        "BFORTHEN_SPARK",
        "referencia SPARK",
    );
    gnatmake(
        out,
        &ada,
        "bforthen_torres.adb",
        "BFORTHEN_ADA_TORRES",
        "contraste Ada de A198683",
    );
}

/// Compila un programa Ada y deja su ruta en la variable `var` (vacía si no hay GNAT o falla).
fn gnatmake(out: &std::path::Path, src: &std::path::Path, main: &str, var: &str, que: &str) {
    let name = main.trim_end_matches(".adb").replace('_', "-");
    let exe = out.join(if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.clone()
    });
    let obj = out.join(format!("{name}_obj"));
    let _ = std::fs::create_dir_all(&obj);
    let ok = find_gnat_bin().is_some_and(|bin| {
        let mut path = std::ffi::OsString::from(bin.as_os_str());
        if let Some(p) = env::var_os("PATH") {
            path.push(if cfg!(windows) { ";" } else { ":" });
            path.push(p);
        }
        let mut src_inc = std::ffi::OsString::from("-aI");
        src_inc.push(src);
        Command::new(bin.join("gnatmake"))
            .env("PATH", path)
            .args(["-q", "-O2", "-gnat2022", "-gnatwa", "-gnatwe", "-D"])
            .arg(&obj)
            .arg(src_inc)
            .arg(src.join(main))
            .arg("-o")
            .arg(&exe)
            .args(["-largs", "-static-libgcc", "-static"])
            .current_dir(out)
            .status()
            .is_ok_and(|s| s.success())
    });
    if ok {
        println!("cargo:rustc-env={var}={}", exe.display());
    } else {
        println!("cargo:warning={que}: no se compiló (GNAT no encontrado o falló)");
        println!("cargo:rustc-env={var}=");
    }
}
