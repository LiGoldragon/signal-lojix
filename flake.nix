{
  description = "signal-lojix — generated ordinary Lojix Signal contract";

  inputs.base.url = "github:LiGoldragon/build-base";

  outputs =
    { self, base }:
    base.lib.workspaceOutputs {
      cargoNix = ./Cargo.nix;
      # Every test runs with every feature on; test-default runs them without.
      memberChecks =
        { check, ... }:
        {
          signal-lojix = check "signal-lojix" [
            "default"
            "datom"
          ];
        };
      extraChecks =
        {
          pkgs,
          toolchain,
          check,
          doc,
          ...
        }:
        let
          manifest = builtins.fromTOML (builtins.readFile ./Cargo.toml);
          source =
            files:
            pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions files;
            };
          rust = source [
            ./build.rs
            ./src
            ./tests
          ];
          law =
            name:
            pkgs.runCommand "signal-lojix-${name}" { src = source [ ./src ]; } (
              builtins.readFile (./checks + "/${name}.sh")
            );
        in
        {
          test-default = check "signal-lojix" [ "default" ];
          fmt = pkgs.runCommand "signal-lojix-fmt" { nativeBuildInputs = [ toolchain ]; } ''
            rustfmt --check --edition ${manifest.package.edition} ${rust}/build.rs ${rust}/src/lib.rs ${rust}/tests/*.rs
            touch $out
          '';
          doc = doc "signal-lojix" [
            "default"
            "datom"
          ] [ "-D" "warnings" ];
          no-free-functions = law "no-free-functions";
          no-inherent-methods = law "no-inherent-methods";
        };
    };
}
