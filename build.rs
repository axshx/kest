fn main() {
    // pick up new themes without touching src/
    println!("cargo:rerun-if-changed=themes");
}
