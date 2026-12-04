fn main() {
    println!("cargo:rustc-link-arg-cdylib=/DELAYLOAD:phoenix-probe-delayed.dll");
    println!("cargo:rustc-link-lib=delayimp");
}
