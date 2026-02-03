fn main() {
    tauri_build::build();

    // macOSの場合のみ、ネイティブコードをコンパイル
    if cfg!(target_os = "macos") {
        println!("cargo:rerun-if-changed=native/audio_capture.mm");
        println!("cargo:rerun-if-changed=native/audio_capture.h");

        // Objective-C++ファイルをコンパイル
        cc::Build::new()
            .file("native/audio_capture.mm")
            .flag("-std=c++17")
            .flag("-ObjC++")
            .flag("-mmacosx-version-min=12.0")  // ScreenCaptureKitはmacOS 12.3+が必要
            .cpp(true)  // C++モードを有効化
            .compile("audio_capture");

        // C++標準ライブラリをリンク
        println!("cargo:rustc-link-lib=c++");

        // macOSフレームワークをリンク
        println!("cargo:rustc-link-lib=framework=ScreenCaptureKit");
        println!("cargo:rustc-link-lib=framework=AVFoundation");
        println!("cargo:rustc-link-lib=framework=CoreMedia");
        println!("cargo:rustc-link-lib=framework=CoreAudio");
        println!("cargo:rustc-link-lib=framework=Foundation");
    }
}
