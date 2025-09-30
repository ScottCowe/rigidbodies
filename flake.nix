{
  description = "rigidbody sim";
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";

    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };
  outputs =
    {
      self,
      nixpkgs,
      fenix,
      ...
    }@inputs:
    let
      supportedSystems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs supportedSystems;
      pkgsFor = nixpkgs.legacyPackages;
      fenixFor = fenix.packages;
    in
    {
      packages = forAllSystems (
        system:
        let
          rust-toolchain =
            with fenixFor.${system};
            combine [
              default.toolchain
              complete.rust-src
            ];

          rust-platform = pkgsFor.${system}.makeRustPlatform {
            rustc = rust-toolchain;
            cargo = rust-toolchain;
          };
        in
        {
          default =
            let
              manifest = (pkgsFor.${system}.lib.importTOML ./Cargo.toml).package;
            in
            rust-platform.buildRustPackage {
              pname = manifest.name;
              version = manifest.version;
              cargoLock.lockFile = ./Cargo.lock;
              src = pkgsFor.${system}.lib.cleanSource ./.;
            };
        }
      );

      devShells = forAllSystems (system: {
        default = pkgsFor.${system}.callPackage ./shell.nix {
          pkgs = (pkgsFor.${system});
          fenix = (fenixFor.${system});
        };
      });
    };
}
