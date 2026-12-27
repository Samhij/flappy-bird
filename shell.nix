{ pkgs ? import <nixpkgs> {} }:
pkgs.mkShell {
    packages = with pkgs; [ libGL libx11 libxi libxkbcommon ];
    shellHook = ''
        export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:${pkgs.lib.makeLibraryPath [ pkgs.libGL pkgs.libx11 pkgs.libxi pkgs.libxkbcommon ]}:/run/opengl-driver/lib"
    '';
}