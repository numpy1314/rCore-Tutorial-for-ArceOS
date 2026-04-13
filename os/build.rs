static TARGET_PATH: &str = "../user/target/riscv64gc-unknown-none-elf/release/";

fn main() {
    println!("cargo:rerun-if-changed=../user/src/");
    println!("cargo:rerun-if-changed={}", TARGET_PATH);
    println!("cargo:rerun-if-changed=../bridge-user/src/");
    println!("cargo:rerun-if-env-changed=RCORE_BRIDGE");
    println!("cargo:rerun-if-env-changed=RCORE_BRIDGE_PROC");
    println!("cargo:rerun-if-env-changed=RCORE_FS_BACKEND");
    println!("cargo:rerun-if-env-changed=AX_PLATFORM");
    println!("cargo:rerun-if-env-changed=AX_SMP");
}
