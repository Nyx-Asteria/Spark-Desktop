fn main() {
    // A distribution is a compile-time property, never inferred from an
    // executable's filename or installation directory. Keep unmarked dev
    // builds ineligible for automatic application replacement.
    println!("cargo:rerun-if-env-changed=SPARK_DISTRIBUTION");
    if let Some(marker) = std::env::var_os("SPARK_DISTRIBUTION") {
        let target = std::env::var("CARGO_CFG_TARGET_OS").expect("target OS");
        let marker = marker.to_str().expect("ASCII distribution marker");
        assert!(matches!((target.as_str(), marker),
            ("windows", "portable") | ("windows", "installed") | ("linux", "debian")),
            "SPARK_DISTRIBUTION is invalid for the target OS");
        println!("cargo:rustc-env=SPARK_DISTRIBUTION={marker}");
    }
    // One canonical SVG, rasterized deterministically for native OS resources.
    const SOURCE: &str = "../ui/spark.svg";
    println!("cargo:rerun-if-changed={SOURCE}");
    let svg = std::fs::read(SOURCE).expect("SPARK SVG");
    let tree = resvg::usvg::Tree::from_data(&svg, &resvg::usvg::Options::default()).expect("valid SPARK SVG");
    std::fs::create_dir_all("icons").expect("icon directory");
    fn render(tree: &resvg::usvg::Tree, size: u32) -> Vec<u8> {
        let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).expect("icon pixmap");
        let scale = size as f32 / 128.0;
        resvg::render(tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
        pixmap.encode_png().expect("PNG icon")
    }
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let images: Vec<_> = sizes.iter().map(|&size| render(&tree, size)).collect();
    // ICO directory with PNG-encoded RGBA entries, supported by modern Windows.
    let mut ico = vec![0, 0, 1, 0];
    ico.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + sizes.len() as u32 * 16;
    for (&size, png) in sizes.iter().zip(&images) {
        ico.extend_from_slice(&[size as u8, size as u8, 0, 0]);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(png.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for png in &images { ico.extend_from_slice(png); }
    std::fs::write("icons/icon.ico", ico).expect("ICO icon");
    std::fs::write("icons/icon.png", &images[6]).expect("PNG icon");
    tauri_build::build()
}
