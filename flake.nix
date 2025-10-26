{
  inputs = {
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, fenix, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        name = "imports";

        pkgs = import nixpkgs { inherit system; };

        rustChannel = fenix.packages.${system}.stable;
        rustToolchain = rustChannel.withComponents [
          "cargo"
          "rustc"
          "rust-src"
          "rust-std"
          "rustfmt"
          "clippy"
        ];

        f = with fenix.packages.${system}; combine [
          # stable toolchain so host + wasm32 stdlib share the same rustc version
          rustToolchain
          targets.wasm32-unknown-unknown.stable.rust-std
        ];


      in
      rec {
        # nix develop
        devShell = pkgs.mkShell {
          PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
          packages = with pkgs; [
            f
            trunk
          ];
        };
      });
}
