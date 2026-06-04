{
  description = "quix development shell";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      for_each_system = f:
        nixpkgs.lib.genAttrs systems (
          system:
          f {
            pkgs = import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            };
          }
        );
    in {
      devShells = for_each_system ({ pkgs }: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            bacon
            cargo
            clippy
            nixfmt-rfc-style
            rust-analyzer
            rustc
            rustfmt
            taplo
          ];
        };
      });

      formatter = for_each_system ({ pkgs }: pkgs.nixfmt-rfc-style);
    };
}
