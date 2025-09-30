{
  pkgs,
  fenix,
}:
let
  rust-toolchain =
    with fenix;
    combine [
      default.toolchain
      complete.rust-src
    ];
in
with pkgs;
pkgs.mkShell rec {
  buildInputs = [
    rust-toolchain
    rust-analyzer
    rustfmt
    clippy
    udev
    alsa-lib-with-plugins
    vulkan-loader
    xorg.libX11
    xorg.libXcursor
    xorg.libXi
    xorg.libXrandr # To use the x11 feature
    libxkbcommon
    wayland # To use the wayland feature
  ];

  nativeBuildInputs = [
    pkg-config
  ];

  LD_LIBRARY_PATH = lib.makeLibraryPath buildInputs;
}
