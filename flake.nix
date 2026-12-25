{
  description = "Ouroboros — CLI/TUI and plaintext config tool for Antigravity frontier-model orchestrators";

  inputs = {
    # Pin to 26.05 so all four target systems (including x86_64-darwin, dropped in 26.11) evaluate cleanly.
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-26.05-darwin";
  };

  outputs = { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
      version = cargoToml.package.version;
    in
    {
      packages = forAllSystems (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = cargoToml.package.name;
          inherit version;
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
        };
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            rustc
            cargo
            clippy
            rustfmt
            mandoc
          ];
        };
      });

      checks = forAllSystems (pkgs:
        let
          cargoDeps = pkgs.rustPlatform.importCargoLock {
            lockFile = ./Cargo.lock;
          };
        in
        {
          package = self.packages.${pkgs.stdenv.hostPlatform.system}.default;

          clippy = pkgs.stdenv.mkDerivation {
            pname = "${cargoToml.package.name}-clippy";
            inherit version cargoDeps;
            src = ./.;
            nativeBuildInputs = with pkgs; [
              rustPlatform.cargoSetupHook
              cargo
              rustc
              clippy
            ];
            buildPhase = ''
              runHook preBuild
              cargo clippy --offline --all-targets -- -D warnings
              runHook postBuild
            '';
            installPhase = ''
              runHook preInstall
              touch $out
              runHook postInstall
            '';
          };

          fmt = pkgs.runCommand "${cargoToml.package.name}-fmt" {
            nativeBuildInputs = [
              pkgs.cargo
              pkgs.rustfmt
            ];
          } ''
            cargo fmt --manifest-path ${./.}/Cargo.toml --check
            touch $out
          '';
        });
    };
}
