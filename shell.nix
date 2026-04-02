{ pkgs ? import <nixpkgs> { } }:

let
  lib = pkgs.lib;

  linuxLibs = with pkgs; [
    alsa-lib
    libdrm
    mesa
    libxkbcommon
    libva
    vulkan-loader
    wayland
    xorg.libX11
    xorg.libxcb
  ];
in
pkgs.mkShell {
  nativeBuildInputs = with pkgs; [
    cmake
    pkg-config
    rustPlatform.bindgenHook
  ];

  buildInputs = with pkgs; [
    fontconfig
    freetype
    openssl
    zlib
  ] ++ lib.optionals pkgs.stdenv.isLinux linuxLibs;

  shellHook = ''
    export RUST_BACKTRACE=1
    export LD_LIBRARY_PATH="${lib.makeLibraryPath linuxLibs}:$LD_LIBRARY_PATH"
  '';
}
